//! `godspeed new <kind> <name>`: create the smallest valid project of a kind the OS can build.
//!
//! A template ships only for a kind GodspeedOS can actually run or build today. Every other kind gets a
//! refusal naming what the OS is missing and where that is tracked, never a template that pretends.

use crate::diag::{Diagnostic, Kind, Result, Stage};
use crate::platform::{Platform, OS_GIT_URL};
use crate::project::ProjectKind;
use std::path::{Path, PathBuf};

struct File {
    path: &'static str,
    body: &'static str,
}

const TOOLCHAIN: &str = include_str!("../../templates/common/rust-toolchain.toml");
const GITIGNORE: &str = include_str!("../../templates/common/gitignore");

// The template manifests are `Cargo.toml.template`, not `Cargo.toml`: a crate in this repository taken as a git
// dependency (the OS depends on `godspeed-package`) makes Cargo read every `Cargo.toml` here, and `{{name}}` is
// not a package name, so every build of the dependent printed two errors.

const SERVICE: &[File] = &[
    File {
        path: "godspeed.toml",
        body: include_str!("../../templates/service/godspeed.toml"),
    },
    File {
        path: "Cargo.toml",
        body: include_str!("../../templates/service/Cargo.toml.template"),
    },
    File {
        path: "contracts/{{name}}.toml",
        body: include_str!("../../templates/service/contracts/contract.toml"),
    },
    File {
        path: "src/main.rs",
        body: include_str!("../../templates/service/src/main.rs"),
    },
    File {
        path: "README.md",
        body: include_str!("../../templates/service/README.md"),
    },
    File {
        path: "rust-toolchain.toml",
        body: TOOLCHAIN,
    },
    File {
        path: ".gitignore",
        body: GITIGNORE,
    },
];

const UTILITY: &[File] = &[
    File {
        path: "godspeed.toml",
        body: include_str!("../../templates/utility/godspeed.toml"),
    },
    File {
        path: "Cargo.toml",
        body: include_str!("../../templates/service/Cargo.toml.template"),
    },
    File {
        path: "contracts/{{name}}.toml",
        body: include_str!("../../templates/utility/contracts/contract.toml"),
    },
    File {
        path: "src/main.rs",
        body: include_str!("../../templates/utility/src/main.rs"),
    },
    File {
        path: "README.md",
        body: include_str!("../../templates/utility/README.md"),
    },
    File {
        path: "rust-toolchain.toml",
        body: TOOLCHAIN,
    },
    File {
        path: ".gitignore",
        body: GITIGNORE,
    },
];

const APP: &[File] = &[
    File {
        path: "godspeed.toml",
        body: include_str!("../../templates/app/godspeed.toml"),
    },
    File {
        path: "Cargo.toml",
        body: include_str!("../../templates/service/Cargo.toml.template"),
    },
    File {
        path: "contracts/{{name}}.toml",
        body: include_str!("../../templates/utility/contracts/contract.toml"),
    },
    File {
        path: "src/main.rs",
        body: include_str!("../../templates/app/src/main.rs"),
    },
    File {
        path: "README.md",
        body: include_str!("../../templates/app/README.md"),
    },
    File {
        path: "rust-toolchain.toml",
        body: TOOLCHAIN,
    },
    File {
        path: ".gitignore",
        body: GITIGNORE,
    },
];

const DRIVER: &[File] = &[
    File {
        path: "godspeed.toml",
        body: include_str!("../../templates/driver/godspeed.toml"),
    },
    File {
        path: "Cargo.toml",
        body: include_str!("../../templates/service/Cargo.toml.template"),
    },
    File {
        path: "contracts/{{name}}.toml",
        body: include_str!("../../templates/driver/contracts/contract.toml"),
    },
    File {
        path: "gdcs.toml",
        body: include_str!("../../templates/driver/gdcs.toml"),
    },
    File {
        path: "src/main.rs",
        body: include_str!("../../templates/driver/src/main.rs"),
    },
    File {
        path: "README.md",
        body: include_str!("../../templates/driver/README.md"),
    },
    File {
        path: "rust-toolchain.toml",
        body: TOOLCHAIN,
    },
    File {
        path: ".gitignore",
        body: GITIGNORE,
    },
];

/// A driver for the PCI chip that `--pci` names: registers, a question answered, and its tests.
const CHIP: &[File] = &[
    File {
        path: "godspeed.toml",
        body: include_str!("../../templates/driver/godspeed.toml"),
    },
    File {
        path: "Cargo.toml",
        body: include_str!("../../templates/service/Cargo.toml.template"),
    },
    File {
        path: "contracts/{{name}}.toml",
        body: include_str!("../../templates/chip/contracts/contract.toml"),
    },
    File {
        path: "gdcs.toml",
        body: include_str!("../../templates/chip/gdcs.toml"),
    },
    File {
        path: "src/main.rs",
        body: include_str!("../../templates/chip/src/main.rs"),
    },
    File {
        path: "src/chip.rs",
        body: include_str!("../../templates/chip/src/chip.rs"),
    },
    File {
        path: "tests/Cargo.toml",
        body: include_str!("../../templates/chip/tests/Cargo.toml.template"),
    },
    File {
        path: "tests/lib.rs",
        body: include_str!("../../templates/chip/tests/lib.rs"),
    },
    File {
        path: "README.md",
        body: include_str!("../../templates/chip/README.md"),
    },
    File {
        path: "rust-toolchain.toml",
        body: TOOLCHAIN,
    },
    File {
        path: ".gitignore",
        body: GITIGNORE,
    },
];

/// What a USB device's driver (`--usb`) has instead of the same files of [`CHIP`], and beside them.
const USB: &[File] = &[
    File {
        path: "contracts/{{name}}.toml",
        body: include_str!("../../templates/usb/contracts/contract.toml"),
    },
    File {
        path: "src/main.rs",
        body: include_str!("../../templates/usb/src/main.rs"),
    },
    File {
        path: "src/device.rs",
        body: include_str!("../../templates/usb/src/device.rs"),
    },
    File {
        path: "tests/lib.rs",
        body: include_str!("../../templates/usb/tests/lib.rs"),
    },
    File {
        path: "README.md",
        body: include_str!("../../templates/usb/README.md"),
    },
];

/// What the driver of a device on no bus (`--device`) has instead of the same files of [`CHIP`].
const DEVICE: &[File] = &[
    File {
        path: "contracts/{{name}}.toml",
        body: include_str!("../../templates/device/contracts/contract.toml"),
    },
    File {
        path: "README.md",
        body: include_str!("../../templates/device/README.md"),
    },
    File {
        path: "src/main.rs",
        body: include_str!("../../templates/device/src/main.rs"),
    },
    File {
        path: "src/chip.rs",
        body: include_str!("../../templates/device/src/chip.rs"),
    },
    File {
        path: "tests/lib.rs",
        body: include_str!("../../templates/device/tests/lib.rs"),
    },
];

/// The devices on no bus that a package may drive, and whether one answers at I/O ports rather than in a window of registers.
const NO_BUS: &[(&str, bool)] = &[
    ("keyboard_controller", true),
    ("embedded_controller", true),
    ("security_chip", false),
    ("key_memory", true),
    ("processor_temperature", true),
    ("memory_sticks", true),
];

/// What a network card's driver (class 02) has instead of the same files of [`CHIP`]: it answers for the machine's network.
const NETWORK: &[File] = &[
    File {
        path: "contracts/{{name}}.toml",
        body: include_str!("../../templates/network/contracts/contract.toml"),
    },
    File {
        path: "src/main.rs",
        body: include_str!("../../templates/network/src/main.rs"),
    },
];

const LIBRARY: &[File] = &[
    File {
        path: "godspeed.toml",
        body: include_str!("../../templates/library/godspeed.toml"),
    },
    File {
        path: "Cargo.toml",
        body: include_str!("../../templates/library/Cargo.toml.template"),
    },
    File {
        path: "src/lib.rs",
        body: include_str!("../../templates/library/src/lib.rs"),
    },
    File {
        path: "README.md",
        body: include_str!("../../templates/library/README.md"),
    },
    File {
        path: "rust-toolchain.toml",
        body: TOOLCHAIN,
    },
    File {
        path: ".gitignore",
        body: GITIGNORE,
    },
];

/// Kinds the CLI knows and the OS cannot run yet: why, and where the OS tracks it. Empty since 2026-10-17, when
/// `driver` joined `service`, `utility` and `app`; kept, so the next kind the OS cannot run is refused with a reason.
const NOT_YET: &[(&str, &str, &str)] = &[];

const KINDS: &str = "service, utility, app, driver, library";

/// What a new driver is for: at most one of the three.
#[derive(Clone, Copy, Default)]
pub struct Drives<'a> {
    /// PCI: the maker and part, one or several, and the class.
    pub chip: Option<(&'a str, &'a str)>,
    pub usb: Option<&'a str>,
    /// A part on no bus, by the name the kernel has for its kind.
    pub device: Option<&'a str>,
}

pub fn run(
    platform: &Platform,
    kind: &str,
    name: &str,
    dir: Option<&Path>,
    publisher: Option<&str>,
    drives: Drives<'_>,
) -> Result<PathBuf> {
    let Drives { chip, usb, device } = drives;
    let kind = match kind {
        "service" => ProjectKind::Service,
        "utility" => ProjectKind::Utility,
        "app" => ProjectKind::App,
        "driver" => ProjectKind::Driver,
        "library" => ProjectKind::Library,
        other => {
            if let Some((k, why, tracked)) = NOT_YET.iter().find(|(k, ..)| *k == other) {
                return Err(Diagnostic::new(
                    Kind::NotProvidedByOs,
                    Stage::Validation,
                    format!("create a {k} project"),
                    *why,
                )
                .expected(format!("tracked in {tracked}"))
                .next("Create a `service` instead - every runnable program on Godspeed is a service today.")
                .into());
            }
            return Err(Diagnostic::new(
                Kind::InvalidProject,
                Stage::Validation,
                format!("create a \"{other}\" project"),
                "There is no such project kind.",
            )
            .expected(KINDS)
            .into());
        }
    };

    check_name(platform, name)?;
    if let Some((pci, class)) = chip {
        check_chip(kind, pci, class)?;
    }
    if let Some(usb) = usb {
        check_usb(kind, usb)?;
    }
    let ports = match device {
        Some(d) => check_device(kind, d)?,
        None => false,
    };
    if let Some(p) = publisher {
        check_publisher(kind, p)?;
    }

    let root = dir.map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from(name));
    if root.exists() && std::fs::read_dir(&root).map(|mut d| d.next().is_some()).unwrap_or(true) {
        return Err(Diagnostic::new(
            Kind::InvalidProject,
            Stage::Setup,
            format!("create {}", root.display()),
            "The directory already exists and is not empty. Nothing was written.",
        )
        .next("Choose another name, or pass an empty directory with `--dir`.")
        .into());
    }

    let files = match kind {
        ProjectKind::Service => SERVICE,
        ProjectKind::Utility => UTILITY,
        ProjectKind::App => APP,
        ProjectKind::Driver if chip.is_some() || usb.is_some() || device.is_some() => CHIP,
        ProjectKind::Driver => DRIVER,
        ProjectKind::Library => LIBRARY,
    };
    let targets = platform
        .targets
        .iter()
        .map(|t| format!("\"{t}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let (pci, class) = chip.unwrap_or_default();
    let (pci, class) = (pci.to_lowercase(), class.to_lowercase());
    let usb = usb.unwrap_or_default().to_lowercase();
    let what = device.map_or(format!("the PCI device {pci}"), |d| format!("a machine's {d}"));
    let fill = |s: &str| {
        s.replace("{{name}}", name)
            .replace("\"{{pci}}\"", &as_ids(&pci))
            .replace("{{pci}}", &pci)
            .replace("{{class}}", &class)
            .replace("\"{{usb}}\"", &as_ids(&usb))
            .replace("{{usb}}", &usb)
            .replace("{{what}}", &what)
            .replace("{{device}}", device.unwrap_or_default())
            .replace("{{tag}}", &platform.tag())
            .replace("{{os}}", &platform.version)
            .replace("{{git}}", OS_GIT_URL)
            .replace("{{toolchain}}", &platform.toolchain)
            .replace("{{targets}}", &targets)
            .replace("{{entry}}", &platform.entry)
    };

    // A USB driver has `src/device.rs` where a PCI chip's has `src/chip.rs`; the rest of its own files take a place in [`CHIP`].
    let usb_only = USB
        .iter()
        .filter(|u| !usb.is_empty() && !CHIP.iter().any(|c| c.path == u.path));
    for f in files
        .iter()
        .filter(|f| usb.is_empty() || f.path != "src/chip.rs")
        .chain(usb_only)
    {
        let path = root.join(fill(f.path));
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| Diagnostic::io("create the project", parent, &e))?;
        }
        let network = NETWORK.iter().find(|n| class.starts_with("02") && n.path == f.path);
        let bus = USB.iter().find(|u| !usb.is_empty() && u.path == f.path);
        // One with a window of registers is written as a PCI chip's is.
        let none = DEVICE
            .iter()
            .find(|d| device.is_some() && d.path == f.path && (ports || !d.path.ends_with(".rs")));
        let mut body = fill(network.or(bus).or(none).unwrap_or(f).body);
        if let Some(p) = publisher.filter(|_| f.path == "godspeed.toml") {
            body = body.replace(PUBLISHER_PLACEHOLDER, &format!("publisher = \"{p}\""));
        }
        std::fs::write(&path, body).map_err(|e| Diagnostic::io("create the project", &path, &e))?;
    }
    Ok(root)
}

/// The service template's commented-out publisher line, which `--publisher` fills in.
const PUBLISHER_PLACEHOLDER: &str = "# publisher = \"your-name\"";

/// A publisher is the first part of a package name, under the same rules; only a service is packaged.
fn check_publisher(kind: ProjectKind, publisher: &str) -> Result<()> {
    if kind == ProjectKind::Library {
        return Err(Diagnostic::new(
            Kind::InvalidProject,
            Stage::Validation,
            "create a library with a publisher",
            "A library is not packaged or published on its own, so it has no publisher.",
        )
        .next("Leave out --publisher.")
        .into());
    }
    if godspeed_package::PackageName::is_valid_part(publisher) {
        return Ok(());
    }
    Err(Diagnostic::new(
        Kind::InvalidProject,
        Stage::Validation,
        format!("use the publisher \"{publisher}\""),
        "A publisher is the first part of a package name (alice in alice/hello), and this is not one.",
    )
    .expected("at most 64 lowercase letters, digits and hyphens, starting with a letter")
    .into())
}

fn hex(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// The most devices one contract names (`services/godspeed-pm/src/check.rs`, `IDS_MAX`).
pub const IDS_MAX: usize = 16;

/// `--pci` or `--usb` as the contract writes it: one device's ID, or a list of them.
fn as_ids(ids: &str) -> String {
    let each: Vec<String> = ids.split(',').map(|id| format!("\"{id}\"")).collect();
    match each.as_slice() {
        [one] => one.clone(),
        many => format!("[{}]", many.join(", ")),
    }
}

/// Are these one device's ID or several, each a maker and a part, and none of them twice? Letter case does not tell two apart.
pub fn ids_ok<'a>(ids: impl IntoIterator<Item = &'a str>) -> bool {
    let ids: Vec<String> = ids.into_iter().map(str::to_lowercase).collect();
    let each = |id: &String| id.split_once(':').is_some_and(|(v, d)| hex(v, 4) && hex(d, 4));
    (1..=IDS_MAX).contains(&ids.len())
        && ids.iter().all(each)
        && ids.iter().enumerate().all(|(i, id)| !ids[..i].contains(id))
}

/// `--usb`, as the contract writes it.
fn check_usb(kind: ProjectKind, usb: &str) -> Result<()> {
    let problem = if kind != ProjectKind::Driver {
        "Only a driver is given a device."
    } else if !ids_ok(usb.split(',')) {
        "--usb is not a vendor and a product, nor up to 16 different ones with commas between them."
    } else {
        return Ok(());
    };
    Err(Diagnostic::new(
        Kind::InvalidProject,
        Stage::Validation,
        format!("create a project for the USB device {usb}"),
        problem,
    )
    .expected("godspeed new driver <name> --usb 0403:6001")
    .next("On the machine, `hardware usb` shows every device's.")
    .into())
}

/// `--device`: does it answer at I/O ports?
fn check_device(kind: ProjectKind, device: &str) -> Result<bool> {
    let known = NO_BUS.iter().find(|(d, _)| *d == device);
    if let (ProjectKind::Driver, Some(&(_, ports))) = (kind, known) {
        return Ok(ports);
    }
    Err(Diagnostic::new(
        Kind::InvalidProject,
        Stage::Validation,
        format!("create a project for the device {device}"),
        if known.is_some() {
            "Only a driver is given a device."
        } else {
            "There is no such device that a package may drive."
        },
    )
    .expected(NO_BUS.iter().map(|(d, _)| *d).collect::<Vec<_>>().join(", "))
    .next("One on the PCI bus is named by `--pci` and `--class`, and one on USB by `--usb`.")
    .into())
}

/// `--pci` and `--class`, as the contract writes them.
fn check_chip(kind: ProjectKind, pci: &str, class: &str) -> Result<()> {
    let problem = if kind != ProjectKind::Driver {
        "Only a driver is given a device."
    } else if !ids_ok(pci.split(',')) {
        "--pci is not a vendor and a device, nor up to 16 different ones with commas between them."
    } else if !hex(class, 6) {
        "--class is not six hex digits."
    } else {
        return Ok(());
    };
    Err(Diagnostic::new(
        Kind::InvalidProject,
        Stage::Validation,
        format!("create a project for the PCI device {pci}, class {class}"),
        problem,
    )
    .expected("godspeed new driver <name> --pci 8086:3b32 --class 118000")
    .next("On the machine, `hardware <device>` shows both numbers, as `vendor`, `device` and `class`.")
    .into())
}

/// The name must be one the OS contract schema accepts, checked against the schema's own pattern.
fn check_name(platform: &Platform, name: &str) -> Result<()> {
    let Some(pattern) = platform.name_pattern() else {
        return Ok(()); // the schema states no pattern, so there is nothing to hold the name to
    };
    let schema = serde_json::json!({ "type": "string", "pattern": pattern });
    let valid = jsonschema::JSONSchema::compile(&schema)
        .map(|s| s.is_valid(&serde_json::Value::String(name.to_string())))
        .unwrap_or(true);
    if valid {
        Ok(())
    } else {
        Err(Diagnostic::new(
            Kind::InvalidProject,
            Stage::Validation,
            format!("create a project named \"{name}\""),
            "The name does not match what the GodspeedOS contract schema accepts.",
        )
        .expected(format!(
            "a name matching {pattern}: lowercase letters, digits and hyphens, starting with a letter"
        ))
        .into())
    }
}
