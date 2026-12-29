//! The parts of the driver that do not touch the machine.
#![allow(dead_code)]
#[path = "../src/chip.rs"]
mod chip;

#[test]
fn a_window_of_ones_is_no_chip() {
    assert!(chip::answers(0));
    assert!(!chip::answers(0xFFFF_FFFF));
}
