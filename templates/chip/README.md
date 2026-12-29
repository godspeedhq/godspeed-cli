# {{name}}

A GodspeedOS driver for the PCI device `{{pci}}`, made by `godspeed new driver {{name}} --pci {{pci}} --class {{class}}` against GodspeedOS {{tag}}.

| File | What is in it |
|---|---|
| `contracts/{{name}}.toml` | what the driver asks for: its device, by class and ID and never by address, and the log |
| `src/main.rs` | the driver, on `gs::driver` |
| `src/chip.rs` | what the registers mean, with no device in it |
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

`gs::driver` has the registers, the interrupt (`irq`), memory the device writes by itself (`arena`) and bounded waits (`wait`). The guide is
`docs/driver-library.md` in GodspeedOS. `godspeed new driver <name>` without `--pci` writes one that uses all of them, on a device QEMU has.
