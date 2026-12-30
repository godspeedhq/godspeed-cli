//! {{name}}: a Godspeed driver for the USB device {{usb}}.
//!
//! It reads the device's name and says it, then answers whoever asks with the same. Replace both with what the device does.
//! It is started when the device is attached, and stopped when it leaves.

#![deny(unsafe_code)]
#![no_std]
#![no_main]

mod device;

use godspeed::driver::bus::{UsbDevice, UsbError};
use godspeed::ipc::{self, Message, Request};
use godspeed::ServiceContext;

// `#[no_mangle]` is what lets the loader find the entry point, and counts as unsafe code; nothing else here may be.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn {{entry}}(ctx: ServiceContext) -> ! {
    // The device, through the host it is plugged into: `None` when none was granted, and then there is nothing to drive.
    let Some(dev) = UsbDevice::granted(&ctx) else {
        ctx.log("{{name}}: no USB device was granted - nothing to drive");
        ipc::park(&ctx)
    };
    let mut buf = [0u8; 64];
    let name = match product(&dev, &mut buf) {
        Ok(n) => n,
        Err(e) => {
            ctx.log_fmt(format_args!("{{name}}: the device was not read - {}", e.as_str()));
            ipc::park(&ctx)
        }
    };
    ctx.log_fmt(format_args!("{{name}}: ready, {{usb}} on {} is \"{}\"", dev.host(), name));

    loop {
        let r = Request::of(&ctx, ipc::recv(&ctx));
        // A message with nothing to answer on is not a question.
        let Some(to) = r.reply else { continue };
        // One that stopped waiting has nothing to be told.
        let _ = ipc::reply(&ctx, to, &Message::from_bytes(name.as_bytes()));
    }
}

/// The device's own name, by two requests every USB device answers: its descriptor, and the text that names.
/// Beside `control_in` there are `control_out`, `bulk_in`, `bulk_out` and, on `ehci`, `interrupt_in`.
fn product<'a>(dev: &UsbDevice, name: &'a mut [u8; 64]) -> Result<&'a str, UsbError> {
    let mut d = [0u8; 18];
    let n = dev.control_in([0x80, 6, 0, 1, 0, 0, 18, 0], &mut d)?;
    let Some(index) = device::product_index(&d[..n]) else { return Ok("unnamed") };
    let mut s = [0u8; 255];
    let n = dev.control_in([0x80, 6, index, 3, 0x09, 0x04, 255, 0], &mut s)?;
    Ok(device::text(&s[..n], name))
}
