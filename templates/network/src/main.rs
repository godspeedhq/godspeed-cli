//! {{name}}: a Godspeed driver for the network card {{pci}}.
//!
//! What is below says a card is there and carries nothing. Fill in `start` and the four answers, and the machine has a network:
//! addresses, connections and the choice between cable and WiFi are the system's.

#![deny(unsafe_code)]
#![no_std]
#![no_main]

mod chip;

use godspeed::driver::{net, Layout, Registers};
use godspeed::{self as gs, ServiceContext};

/// The card, once it is running.
struct Card {
    regs: Registers,
    /// The memory the card reads and writes by itself. `take` a part of it for each ring and each set of buffers.
    room: Layout,
}

impl Card {
    /// Reset the card, hand it its rings, and turn it on. Bound every wait (`gs::driver::wait`).
    fn start(ctx: &ServiceContext) -> Result<Card, &'static str> {
        // Its register window: none when no card was granted, and then there is nothing to drive.
        let regs = gs::driver::registers(ctx).ok_or("no card was granted")?;
        let room = gs::driver::arena(ctx).ok_or("no memory was granted")?.layout();
        if !chip::answers(regs.read32(0)) {
            return Err("the card does not answer - every register reads as ones");
        }
        Ok(Card { regs, room })
    }
}

impl net::Card for Card {
    /// Its own address, from its registers.
    fn address(&mut self) -> [u8; 6] {
        [0; 6]
    }

    /// Is a cable in, and the other end there?
    fn link(&mut self) -> bool {
        false
    }

    /// Hand a frame to the card. `false` when it has no room for one now: the caller sends it again.
    fn send(&mut self, _frame: &[u8]) -> bool {
        false
    }

    /// The oldest frame that has arrived and has not been read, and how long it is: 0 for none. Do not wait for one.
    fn receive(&mut self, _into: &mut [u8]) -> usize {
        0
    }
}

// `#[no_mangle]` is what lets the loader find the entry point, and counts as unsafe code; nothing else here may be.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn service_main(ctx: ServiceContext) -> ! {
    match Card::start(&ctx) {
        Ok(mut card) => {
            ctx.log_fmt(format_args!(
                "{{name}}: ready, {} bytes of registers and {} of memory",
                card.regs.len(),
                card.room.len()
            ));
            net::serve(&ctx, &mut card)
        }
        Err(why) => {
            ctx.log_fmt(format_args!("{{name}}: nothing to drive - {why}"));
            gs::ipc::park(&ctx)
        }
    }
}
