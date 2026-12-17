use std::{env, ffi::OsString, io, process::Command};

pub fn with_checks(subcommand: &str, args: Vec<OsString>) -> io::Result<()> {
    let mut cargo = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    cargo.arg(subcommand).args(args);

    // Cargo gives encoded flags precedence over RUSTFLAGS.
    let (key, mut flags, separator) = match env::var_os("CARGO_ENCODED_RUSTFLAGS") {
        Some(flags) => ("CARGO_ENCODED_RUSTFLAGS", flags, "\x1f"),
        None => (
            "RUSTFLAGS",
            env::var_os("RUSTFLAGS").unwrap_or_default(),
            " ",
        ),
    };
    for flag in ["--cfg", "anodized_panic", "--cfg", "anodized_print"] {
        if !flags.is_empty() {
            flags.push(separator);
        }
        flags.push(flag);
    }

    let status = cargo.env(key, flags).status()?;
    if !status.success() {
        std::process::exit(status.code().unwrap_or(1));
    }
    Ok(())
}
