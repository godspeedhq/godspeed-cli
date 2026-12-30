//! What the device's bytes mean. Nothing here touches the machine, so `godspeed test` runs its tests on this one (`tests/`).

/// Which text of the device's is its product name, from its device descriptor. `None`: it has none.
pub fn product_index(descriptor: &[u8]) -> Option<u8> {
    descriptor.get(15).copied().filter(|&i| i != 0)
}

/// The text in a string descriptor, which is UTF-16: what is not plain ASCII is shown as `?`, and what does not fit is cut.
pub fn text<'a>(descriptor: &[u8], out: &'a mut [u8]) -> &'a str {
    let end = descriptor.first().map_or(0, |&n| usize::from(n)).min(descriptor.len());
    let mut n = 0;
    for c in descriptor.get(2..end).unwrap_or(&[]).chunks_exact(2) {
        let Some(to) = out.get_mut(n) else { break };
        *to = if c[1] == 0 && (0x20..0x7F).contains(&c[0]) { c[0] } else { b'?' };
        n += 1;
    }
    core::str::from_utf8(&out[..n]).unwrap_or("?")
}
