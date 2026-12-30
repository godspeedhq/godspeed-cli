# {{name}}

A GodspeedOS driver for the USB device `{{usb}}`, made by `godspeed new driver {{name}} --usb {{usb}}` against GodspeedOS {{tag}}.

| File | What is in it |
|---|---|
| `contracts/{{name}}.toml` | what the driver asks for: its device, by vendor and product, and the log |
| `src/main.rs` | the driver, on `gs::driver` |
| `src/device.rs` | what the bytes mean, with no device in it |
| `tests/` | tests of `src/device.rs`, for `godspeed test` |
| `gdcs.toml` | what the driver claims, for the conformance suite |

## Trying it

    godspeed test                     # what needs no machine, here
    godspeed run                      # on a machine whose console is open here: send it, start it, show what it says

Or by hand: `godspeed package --local` makes one signed file. Get it onto the machine (`download`), and there, at `gsh>`:

    godspeed trust add <publisher> <the key `package` printed>      # once
    godspeed install {{name}}-0.1.0.gsp

The log then says `{{name}}: ready`. If the driver dies it is started again, up to five times a boot.

It runs while the device is attached: `hardware usb` shows what is plugged in, with the vendor and product to put in the contract.

## What it can use

`gs::driver::bus::UsbDevice` asks the device's host for one transfer at a time: `control_in` and `control_out`, `control_out_once` for a write
that must not reach it twice, `bulk_in`, `bulk_out`, and `interrupt_in` on `ehci`. A `bulk_in` or `interrupt_in` with nothing to say answers 0
bytes after a short wait: ask again. The guide is `docs/driver-library.md` in GodspeedOS, and `templates/driver/README.md` in godspeed-cli says
which devices each host gives to a driver.
