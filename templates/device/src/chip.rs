//! What the device's bytes mean. Nothing here touches the machine, so `godspeed test` runs its tests on this one (`tests/`).

/// Is there a device behind the ports? One that is absent reads as all ones.
pub fn answers(state: u8) -> bool {
    state != 0xFF
}
