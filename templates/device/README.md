# {{name}}

A GodspeedOS driver for a machine's `{{device}}`, a device on no bus, made by `godspeed new driver {{name}} --device {{device}}` against GodspeedOS {{tag}}.

| File | What is in it |
|---|---|
| `contracts/{{name}}.toml` | what the driver asks for: its device, by kind and never by address, and the log |
| `src/main.rs` | the driver, on `gs::driver` |
| `src/chip.rs` | what the device's bytes mean, with no device in it |
| `tests/` | tests of `src/chip.rs`, for `godspeed test` |
| `gdcs.toml` | what the driver claims, for the conformance suite |

## Trying it

    godspeed test                     # what needs no machine, here
    godspeed run                      # on a machine whose console is open here: send it, start it, show what it says

Or by hand: `godspeed package --local` makes one signed file. Get it onto the machine (`download`), and there, at `gsh>`:

    godspeed trust add <publisher> <the key `package` printed>      # once
    godspeed install {{name}}-0.1.0.gsp

The log then says `{{name}}: ready`. If the driver dies it is started again, up to five times a boot.

## What it can use

`gs::driver` has the device (`ports` for one that answers at I/O ports, `registers` for one with a window) and bounded waits (`wait`). The guide is
`docs/driver-library.md` in GodspeedOS, and what is known of each device is in `docs/ps2-keyboard.md`, `docs/embedded-controller.md` and
`docs/random-numbers.md`.
