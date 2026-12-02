#![cfg_attr(anodized_charon, feature(register_tool))]
#![cfg_attr(anodized_charon, register_tool(charon))]
#![allow(unused, unused_variables)]

use anodized::spec;

struct SafeBuffer<T> {
    items: Vec<T>,
    initialized: bool,
    locked: bool,
}

#[spec]
impl<T> SafeBuffer<T> {
    #[spec(
        requires: [
            self.initialized,
            !self.locked,
            index < self.items.len(),
        ],
        maintains: self.items.len() <= self.items.capacity(),
    )]
    fn get_element(&self, index: usize) -> &T {
        &self.items[index]
    }
}

#[test]
fn get_element_success() {
    let buffer = SafeBuffer {
        items: vec![10, 20, 30],
        initialized: true,
        locked: false,
    };
    buffer.get_element(1);
}

#[cfg(all(anodized_print, anodized_panic))]
#[test]
#[should_panic(expected = "precondition failed")]
fn get_element_panics_when_locked() {
    let buffer = SafeBuffer {
        items: vec![10, 20, 30],
        initialized: true,
        locked: true, // This will violate the precondition.
    };
    buffer.get_element(1);
}

#[cfg(all(anodized_print, anodized_panic))]
#[test]
#[should_panic(expected = "precondition failed")]
fn get_element_panics_on_out_of_bounds() {
    let buffer = SafeBuffer {
        items: vec![10, 20, 30],
        initialized: true,
        locked: false,
    };
    // This will violate the precondition.
    buffer.get_element(5);
}

// Print-only mode must skip dependent conditions without relying on failure handling
// to panic before they can be evaluated.
#[cfg(all(anodized_print, not(anodized_panic)))]
#[test]
fn dependent_conditions_short_circuit() {
    #[spec(requires: [i < v.len(), v[i] == 42])]
    fn precondition(v: &[u8], i: usize) {}

    #[spec(ensures: [i < v.len(), v[i] == 42])]
    fn postcondition(v: &[u8], i: usize) {}

    #[spec(ensures: |v| [!v.is_empty(), v[0] == 42])]
    fn owned_output(v: Vec<u8>) -> Vec<u8> {
        v
    }

    #[spec(ensures: |ref v| [!v.is_empty(), v[0] == 42])]
    fn borrowed_output(v: Vec<u8>) -> Vec<u8> {
        v
    }

    precondition(&[], 0);
    precondition(&[42], 0);
    postcondition(&[], 0);
    postcondition(&[42], 0);
    for v in [vec![], vec![42]] {
        assert_eq!(owned_output(v.clone()), v);
        assert_eq!(borrowed_output(v.clone()), v);
    }
}
