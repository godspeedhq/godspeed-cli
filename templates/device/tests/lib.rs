//! The parts of the driver that do not touch the machine.
#![allow(dead_code)]
#[path = "../src/chip.rs"]
mod chip;

#[test]
fn a_state_of_ones_is_no_device() {
    assert!(chip::answers(0));
    assert!(!chip::answers(0xFF));
}
