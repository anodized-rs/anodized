#![cfg_attr(anodized_charon, feature(register_tool))]
#![cfg_attr(anodized_charon, register_tool(charon))]
#![allow(unused)]

use anodized::spec;

#[cfg(any(anodized_embed_specs, anodized_charon))]
#[test]
fn captures_exprs_see_entry_time_values() {
    #[spec(captures: old_x = *x, ensures: *x != old_x)]
    fn flip(x: &mut bool) {
        *x = !*x;
    }

    for mut x in [false, true] {
        assert!(__anodized_fn_requires_flip(&mut x));
        let mut entry = x;
        let logical_input_clones = (&mut entry,);
        #[allow(clippy::let_unit_value)]
        let output = flip(&mut x);
        assert!(__anodized_fn_ensures_flip(
            &mut x,
            logical_input_clones,
            output,
        ));
    }
}

// Test simple identifier capturing.
#[spec(captures: old_count = count, ensures: |output| old_count <= output)]
fn increment_counter(count: u32) -> u32 {
    count + 1
}

// Struct for testing
struct Container {
    value: i32,
    counter: u32,
    items: Vec<String>,
    capacity: usize,
}

#[spec]
impl Container {
    fn new() -> Self {
        Container {
            value: 0,
            counter: 0,
            items: Vec::new(),
            capacity: 10,
        }
    }

    fn is_valid(&self) -> bool {
        self.counter < 100
    }

    #[spec(captures: initial_value = self.value, ensures: self.value == initial_value + amount)]
    fn add_to_value(&mut self, amount: i32) {
        self.value += amount;
    }

    #[spec(
        captures: original_items = self.items.clone(),
        ensures: self.items.len() == original_items.len()
            || self.items.len() == original_items.len() + 1,
    )]
    fn maybe_push(&mut self, item: String, should_push: bool) {
        if should_push {
            self.items.push(item);
        }
    }

    #[spec(
        captures: [
            original_len = self.items.len(),
            original_cap = self.capacity,
        ],
        ensures: [
            self.items.len() == original_len + 1,
            self.capacity >= original_cap,
        ],
    )]
    fn push_item(&mut self, item: String) {
        if self.items.len() == self.capacity {
            self.capacity *= 2;
        }
        self.items.push(item);
    }

    #[spec(
        requires: self.is_valid(),
        captures: old_counter = self.counter,
        ensures: self.counter == old_counter + 1,
    )]
    fn increment_if_valid(&mut self) {
        self.counter += 1;
    }
}

#[test]
fn simple_capture() {
    assert_eq!(increment_counter(5), 6);
    assert_eq!(increment_counter(0), 1);
}

#[test]
fn capture_with_explicit_alias() {
    let mut container = Container::new();
    container.value = 10;
    container.add_to_value(5);
    assert_eq!(container.value, 15);
}

#[test]
fn multiple_captures() {
    let mut container = Container::new();

    // Add items up to capacity
    for i in 0..10 {
        container.push_item(format!("item_{}", i));
    }
    assert_eq!(container.items.len(), 10);
    assert_eq!(container.capacity, 10);

    // This should trigger capacity doubling
    container.push_item("item_10".to_string());
    assert_eq!(container.items.len(), 11);
    assert_eq!(container.capacity, 20);
}

#[test]
fn captures_with_preconditions() {
    let mut container = Container::new();
    container.counter = 50;

    container.increment_if_valid();
    assert_eq!(container.counter, 51);
}

#[cfg(anodized_panic)]
#[test]
#[should_panic(expected = "postcondition failed")]
fn capture_postcondition_failure() {
    #[spec(captures: old_value = *value, ensures: *value == old_value + 10)]
    fn bad_increment(value: &mut i32) {
        // Wrong! Should add 10
        *value += 5
    }

    let mut val = 5;
    bad_increment(&mut val);
}

#[cfg(anodized_panic)]
#[test]
#[should_panic(expected = "precondition failed")]
fn precondition_runs_before_captures() {
    struct TestStruct {
        counter: u32,
    }

    #[spec]
    impl TestStruct {
        #[spec(
            requires: self.counter < 100,
            captures: old_counter = self.counter,
            ensures: self.counter == old_counter + 1,
        )]
        fn increment(&mut self) {
            self.counter += 1;
        }
    }

    let mut test = TestStruct { counter: 100 };
    // Should panic on precondition, not reach captures
    test.increment();
}

#[test]
fn explicit_clone_for_non_copy_types() {
    let mut container = Container::new();
    container.items.push("first".to_string());
    container.items.push("second".to_string());

    // Should not push
    container.maybe_push("third".to_string(), false);
    assert_eq!(container.items.len(), 2);

    // Should push
    container.maybe_push("third".to_string(), true);
    assert_eq!(container.items.len(), 3);
}

#[derive(Debug, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

#[spec(
    captures: [first, second, third] = arr,
    ensures: [
        first == arr[0],
        second == arr[1],
        third == arr[2],
    ],
)]
fn match_array(arr: [i32; 3]) {
    println!("Array elements: {}, {}, {}", arr[0], arr[1], arr[2]);
}

#[spec(
    captures: (a, b, c) = tuple,
    ensures: [
        a + b + c == tuple.0 + tuple.1 + tuple.2,
    ],
)]
fn match_tuple(tuple: (i32, i32, i32)) {
    let (a, b, c) = tuple;
    println!("Sum: {}, Product: {}", a + b + c, a * b * c);
}

#[spec(
    captures: Point { x, y } = point,
    ensures: [
        x == point.x,
        y == point.y,
    ],
)]
fn match_struct(point: Point) {
    println!("Point: ({}, {})", point.x, point.y);
}

#[spec(
    captures: slice = [a, b, c],
    ensures: [
        slice[0] == a,
        slice[1] == b,
        slice[2] == c,
    ],
)]
fn capture_as_array(a: i32, b: i32, c: i32) {
    println!("Captured as array: {:?}", [a, b, c]);
}

#[test]
fn match_array_success() {
    let numbers = [1, 2, 3];
    match_array(numbers);
}

#[test]
fn match_tuple_success() {
    let coords = (3, 4, 5);
    match_tuple(coords);
}

#[test]
fn match_struct_success() {
    let point = Point { x: 5, y: -3 };
    match_struct(point);
}

#[test]
fn capture_as_array_success() {
    capture_as_array(10, 20, 30);
}

#[cfg(not(any(anodized_print, anodized_panic)))]
#[test]
fn captures_are_inert_without_runtime_checks() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    static CAPTURE_SIDE_EFFECTS: AtomicUsize = AtomicUsize::new(0);

    // The capture expression counts its evaluations. With runtime checks
    // disabled, it must not run at all, like the conditions around it.
    #[spec(
        captures: old_count = {
            CAPTURE_SIDE_EFFECTS.fetch_add(1, Ordering::SeqCst);
            count
        },
        ensures: |output| old_count <= output,
    )]
    fn increment(count: u8) -> u8 {
        count + 1
    }

    assert_eq!(increment(1), 2);
    assert_eq!(increment(2), 3);
    assert_eq!(CAPTURE_SIDE_EFFECTS.load(Ordering::SeqCst), 0);
}

#[cfg(not(any(anodized_print, anodized_panic)))]
#[test]
fn an_inert_capture_may_read_an_input_the_body_consumes() {
    // The capture reads `input` ahead of the body, in a branch that never runs,
    // so the body may move `input` afterwards.
    #[spec(
        captures: input_len = input.len(),
        ensures: |output| output.len() == input_len,
    )]
    fn do_stuff<T: Sized>(input: Vec<T>) -> Vec<T> {
        input
    }

    assert_eq!(do_stuff(vec![1, 2, 3]), vec![1, 2, 3]);
}
