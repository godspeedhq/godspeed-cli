//! The parts of the driver that do not touch the machine.
#![allow(dead_code)]
#[path = "../src/device.rs"]
mod device;

#[test]
fn a_name_is_read_and_a_short_answer_is_not_trusted() {
    let mut b = [0u8; 4];
    assert_eq!(device::text(&[8, 3, b'a', 0, 0xE9, 0, b'c', 0], &mut b), "a?c");
    // It claims more than came, and more than fits.
    assert_eq!(device::text(&[40, 3, b'a', 0, b'b'], &mut b), "a");
    assert_eq!(device::text(&[14, 3, b'a', 0, b'b', 0, b'c', 0, b'd', 0, b'e', 0, b'f', 0], &mut b), "abcd");
    assert_eq!(device::text(&[], &mut b), "");
}

#[test]
fn a_device_may_have_no_name() {
    assert_eq!(device::product_index(&[0; 18]), None);
    assert_eq!(device::product_index(&[18, 1]), None);
}
