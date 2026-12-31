//! {{name}}: a Godspeed driver for a machine's {{device}}.
//!
//! It says what state the device is in, then answers whoever asks with the same. Replace both with what the device does.
//!
//! The device answers at two I/O ports, and GodspeedOS uses them for this driver a byte at a time (`gs::driver::ports`). A command that
//! reaches past the device is refused: `command` then answers false.

#![deny(unsafe_code)]
#![no_std]
#![no_main]

mod chip;

use godspeed::ipc::{self, Message, Request};
use godspeed::{self as gs, ServiceContext};

// `#[no_mangle]` is what lets the loader find the entry point, and counts as unsafe code; nothing else here may be.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn {{entry}}(ctx: ServiceContext) -> ! {
    // `None` when no device was granted, and then there is nothing to drive.
    let Some(ports) = gs::driver::ports(&ctx) else {
        ctx.log("{{name}}: no device was granted - nothing to drive");
        ipc::park(&ctx)
    };
    let state = ports.status();
    if !chip::answers(state) {
        ctx.log("{{name}}: the device does not answer - its state reads as ones");
        ipc::park(&ctx)
    }
    ctx.log_fmt(format_args!("{{name}}: ready, its state is {:#04x}", state));

    loop {
        let r = Request::of(&ctx, ipc::recv(&ctx));
        // A message with nothing to answer on is not a question.
        let Some(to) = r.reply else { continue };
        // One that stopped waiting has nothing to be told.
        let _ = ipc::reply(&ctx, to, &Message::from_bytes(&[ports.status()]));
    }
}
