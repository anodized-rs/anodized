#![cfg_attr(anodized_charon, feature(register_tool))]
#![cfg_attr(anodized_charon, register_tool(charon))]
#![allow(clippy::unit_cmp, clippy::needless_return)]

use anodized::spec;
use std::cell::RefCell;

struct ExecLog(RefCell<Vec<&'static str>>);

#[allow(unused)]
impl ExecLog {
    fn new() -> Self {
        Self(RefCell::new(Vec::new()))
    }

    fn push(&self, entry: &'static str) {
        self.0.borrow_mut().push(entry);
    }

    fn into_vec(self) -> Vec<&'static str> {
        self.0.into_inner()
    }
}

#[spec(
    requires: [
        return {
            log.push("requires1");
            conditions_pass
        },
        return {
            log.push("requires2");
            conditions_pass
        },
    ],
    maintains: [
        return {
            log.push("maintains1");
            conditions_pass
        },
        return {
            log.push("maintains2");
            conditions_pass
        },
    ],
    captures: [
        _alias1 = return log.push("captures1"),
        _alias2 = return log.push("captures2"),
    ],
    ensures: [
        return {
            log.push("ensures1");
            conditions_pass
        },
        return {
            log.push("ensures2");
            conditions_pass
        },
    ],
)]
#[allow(unused)]
fn func(log: &ExecLog, conditions_pass: bool) {
    log.push("body");
    return;
}

#[cfg(not(any(anodized_panic, anodized_print)))]
#[test]
fn only_the_body_runs_without_runtime_checks() {
    let log = ExecLog::new();
    func(&log, true);
    assert_eq!(log.into_vec(), ["body"]);
}

#[cfg(any(anodized_panic, anodized_print))]
#[test]
fn execution_order_all_conditions_pass() {
    let log = ExecLog::new();
    func(&log, true);

    // Verify the exact execution order
    assert_eq!(
        log.into_vec(),
        [
            "requires1",
            "requires2",
            "maintains1",
            "maintains2",
            "captures1",
            "captures2",
            "body",
            "maintains1",
            "maintains2",
            "ensures1",
            "ensures2",
        ]
    );
}

#[cfg(all(anodized_print, not(anodized_panic)))]
#[test]
fn execution_order_short_circuits_on_false() {
    let log = ExecLog::new();
    func(&log, false);

    // Each phase stops at its first false condition; captures and the body still run
    // because print-only mode does not abort on a contract failure.
    assert_eq!(
        log.into_vec(),
        ["requires1", "captures1", "captures2", "body", "maintains1"]
    );
}

#[spec(
    requires: [
        log.push("requires1") == (),
        log.push("requires2") == (),
    ],
    maintains: [
        log.push("maintains1") == (),
        log.push("maintains2") == (),
    ],
    captures: [
        _alias1 = log.push("captures1"),
        _alias2 = log.push("captures2"),
    ],
    ensures: [
        log.push("ensures1") == (),
        log.push("ensures2") == (),
    ],
)]
#[allow(unused)]
async fn async_func(log: &ExecLog) {
    log.push("body");
    return;
}

#[cfg(not(any(anodized_panic, anodized_print)))]
#[test]
fn only_the_async_body_runs_without_runtime_checks() {
    let log = ExecLog::new();
    pollster::block_on(async_func(&log));
    assert_eq!(log.into_vec(), ["body"]);
}

#[cfg(any(anodized_panic, anodized_print))]
#[test]
fn async_execution_order() {
    let log = ExecLog::new();
    pollster::block_on(async_func(&log));

    assert_eq!(
        log.into_vec(),
        [
            "requires1",
            "requires2",
            "maintains1",
            "maintains2",
            "captures1",
            "captures2",
            "body",
            "maintains1",
            "maintains2",
            "ensures1",
            "ensures2",
        ]
    );
}

#[spec(
    maintains: {
        self.log.push(self.label);
        true
    },
)]
#[cfg_attr(anodized_hax, allow(dead_code))]
pub struct TypeWithSpec<'a> {
    label: &'static str,
    log: &'a ExecLog,
}

#[spec(
    requires: {
        i2.log.push("pre");
        true
    },
    ensures: {
        i2.log.push("post");
        true
    },
)]
#[cfg_attr(anodized_hax, allow(unused_variables))]
pub fn func_io<'a>(
    i1: Spec!(TypeWithSpec<'a>),
    i2: Spec!(&mut TypeWithSpec, inout),
    _i3: Spec!(&TypeWithSpec),
) -> Spec!(TypeWithSpec<'a>) {
    TypeWithSpec {
        label: "out",
        log: i1.log,
    }
}

#[cfg(anodized_panic)]
#[test]
fn type_spec_check_execution_order() {
    let log = ExecLog::new();

    let i1 = TypeWithSpec {
        label: "in1",
        log: &log,
    };
    let mut i2 = TypeWithSpec {
        label: "in2",
        log: &log,
    };
    let i3 = TypeWithSpec {
        label: "in3",
        log: &log,
    };
    let _ = func_io(i1, &mut i2, &i3);

    assert_eq!(
        log.into_vec(),
        ["in1", "in2", "in3", "pre", "out", "in2", "post"]
    );
}
