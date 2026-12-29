//! What the chip's registers mean. Nothing here touches the machine, so `godspeed test` runs its tests on this one (`tests/`).

/// Is there a chip behind the window? One that is absent, or switched off, reads as all ones.
pub fn answers(first: u32) -> bool {
    first != 0xFFFF_FFFF
}
