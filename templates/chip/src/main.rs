//! {{name}}: a Godspeed driver for the PCI device {{pci}}.
//!
//! It reads the first register and says it, then answers whoever asks with the same. Replace both with what the chip does.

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
    // Its register window: `None` when no device was granted, and then there is nothing to drive.
    let Some(regs) = gs::driver::registers(&ctx) else {
        ctx.log("{{name}}: no device was granted - nothing to drive");
        ipc::park(&ctx)
    };
    let first = regs.read32(0);
    if !chip::answers(first) {
        ctx.log("{{name}}: the chip does not answer - every register reads as ones");
        ipc::park(&ctx)
    }
    ctx.log_fmt(format_args!("{{name}}: ready, {} bytes of registers, the first is {:#010x}", regs.len(), first));

    loop {
        let r = Request::of(&ctx, ipc::recv(&ctx));
        // A message with nothing to answer on is not a question.
        let Some(to) = r.reply else { continue };
        // One that stopped waiting has nothing to be told.
        let _ = ipc::reply(&ctx, to, &Message::from_bytes(&regs.read32(0).to_le_bytes()));
    }
}
