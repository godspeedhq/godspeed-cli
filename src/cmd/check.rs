//! `godspeed check`: validate the project without building or publishing anything.
//!
//! Collects every problem rather than stopping at the first, so one run shows everything to fix.

use crate::diag::{Diagnostic, Kind, Result, Stage};
use crate::platform::Platform;
use crate::project::{Project, ProjectKind};

fn problem(reason: String) -> Diagnostic {
    Diagnostic::new(Kind::InvalidProject, Stage::Validation, "check the project", reason)
}

pub fn run(platform: &Platform, project: &Project) -> Result<()> {
    let mut problems = Vec::new();

    let Some(cargo_name) = project.cargo_name() else {
        return Err(problem("Cargo.toml has no [package] name.".into()).into());
    };

    check_toolchain(platform, project, &mut problems);
    check_stdlib(platform, project, &mut problems);
    if project.kind.runs() {
        check_contract(platform, project, cargo_name, &mut problems);
        check_entry_point(project, &platform.entry, &mut problems);
    }

    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems)
    }
}

/// The project must be built with the compiler its OS release is built with.
pub fn check_toolchain(platform: &Platform, project: &Project, problems: &mut Vec<Diagnostic>) {
    match project.toolchain() {
        Some(ch) if ch == platform.toolchain => {}
        Some(ch) => problems.push(
            problem(format!(
                "rust-toolchain.toml pins {ch}, but GodspeedOS {} is built with {}.",
                platform.version, platform.toolchain
            ))
            .expected(format!("channel = \"{}\"", platform.toolchain))
            .next("Set the channel to the OS's pin, or point `--os` at the OS release this project targets."),
        ),
        None => problems.push(
            problem("rust-toolchain.toml is missing or has no channel.".into())
                .expected(format!("[toolchain] channel = \"{}\"", platform.toolchain)),
        ),
    }
}

/// If the project depends on the stdlib, it must be the release of the OS it is built against.
fn check_stdlib(platform: &Platform, project: &Project, problems: &mut Vec<Diagnostic>) {
    let Some(dep) = project.stdlib_dependency() else {
        if project.kind.runs() {
            problems.push(
                problem("Cargo.toml does not depend on `godspeed`, the Godspeed standard library.".into())
                    .expected(format!(
                        "godspeed = {{ git = \"{}\", tag = \"{}\" }}",
                        crate::platform::OS_GIT_URL,
                        platform.tag()
                    ))
                    .next("A service is written on the public stdlib and nothing below it."),
            );
        }
        return;
    };
    match dep.get("tag").and_then(|t| t.as_str()) {
        Some(tag) if tag == platform.tag() => {}
        // Built against a checkout, whose own stdlib replaces the tag's (`stdlib_patch`): a release at or
        // before the checkout's only has to exist for Cargo to resolve. A checkout ahead of its last release
        // can name that release until its own is tagged.
        Some(tag) if super::patches_stdlib(platform) && released_at_or_before(tag, &platform.version) => {}
        Some(tag) => problems.push(
            problem(format!(
                "Cargo.toml uses the stdlib at {tag}, but the OS checkout is {}.",
                platform.tag()
            ))
            .expected(format!("tag = \"{}\"", platform.tag()))
            .next("Change the tag to match, or point `--os` at a checkout of that release."),
        ),
        None => problems.push(
            problem(
                "The `godspeed` dependency is not pinned to an OS release tag, so which stdlib it builds against \
             cannot be checked."
                    .into(),
            )
            .expected(format!(
                "godspeed = {{ git = \"{}\", tag = \"{}\" }}",
                crate::platform::OS_GIT_URL,
                platform.tag()
            )),
        ),
    }
    // Every library taken from the OS's repository must be from the SAME release: each brings the standard library
    // beside it, and two of those in one program do not fit together. Cargo's own error names a type, not the cause.
    let tag = |d: &toml::Value| d.get("tag").and_then(|t| t.as_str()).map(str::to_string);
    for (name, lib) in project.os_libraries() {
        if tag(lib) != tag(dep) {
            problems.push(
                problem(format!(
                    "`{name}` and `godspeed` in Cargo.toml are from different GodspeedOS releases."
                ))
                .expected(format!("the same `tag` on both, tag = \"{}\"", platform.tag()))
                .next("Give every dependency on the GodspeedOS repository the same tag."),
            );
        }
    }
}

/// Is `tag` (`vX.Y.Z`) a release at or before `version` (`X.Y.Z`)?
fn released_at_or_before(tag: &str, version: &str) -> bool {
    let (Some(t), Ok(v)) = (
        tag.strip_prefix('v')
            .and_then(|t| t.parse::<godspeed_package::Version>().ok()),
        version.parse::<godspeed_package::Version>(),
    ) else {
        return false;
    };
    t <= v
}

fn check_contract(platform: &Platform, project: &Project, cargo_name: &str, problems: &mut Vec<Diagnostic>) {
    let rel = project.contract.as_ref().expect("a service always has a contract path");
    let path = project.root.join(rel);
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => {
            problems.push(
                problem(format!("The contract {} cannot be read: {e}", rel.display()))
                    .next(format!("Create it, or fix `contract` in {}.", crate::project::MANIFEST)),
            );
            return;
        }
    };
    let contract: toml::Value = match text.parse::<toml::Table>() {
        Ok(t) => toml::Value::Table(t),
        Err(e) => {
            problems.push(problem(format!(
                "The contract {} is not valid TOML: {}",
                rel.display(),
                e.message()
            )));
            return;
        }
    };

    // A machine reads a contract line by line, so a list is written on one: TOML allows several, and GodspeedOS does not.
    for (i, line) in text.lines().enumerate() {
        let value = line.split_once('=').map_or("", |(_, v)| v.trim_start());
        if !line.trim_start().starts_with('#') && value.starts_with('[') && !value.contains(']') {
            problems.push(
                problem(format!(
                    "Line {} of the contract {} begins a list that does not end on that line, and GodspeedOS refuses it.",
                    i + 1,
                    rel.display()
                ))
                .next("Write the whole list on one line."),
            );
        }
    }

    // The devices a driver is for, said plainly: the schema's own words for a bad list name no ID and no rule.
    let mut bad_ids = Vec::new();
    for (key, one) in [("hw_pci_id", "10ec:8139"), ("hw_usb", "0403:6001")] {
        let Some(value) = contract.get("capabilities").and_then(|c| c.get(key)) else {
            continue;
        };
        let each = match value {
            toml::Value::Array(a) => a.iter().map(|v| v.as_str().unwrap_or("")).collect(),
            v => vec![v.as_str().unwrap_or("")],
        };
        if !super::new::ids_ok(each) {
            bad_ids.push(format!("/capabilities/{key}"));
            problems.push(
                problem(format!(
                    "`{key}` in the contract {} is not one device's ID, nor a list of up to {} different ones.",
                    rel.display(),
                    super::new::IDS_MAX
                ))
                .expected(format!(
                    "`{key} = \"{one}\"`: the maker and the part, four hex digits each, in either letter case"
                )),
            );
        }
    }

    for msg in schema_errors(platform, &contract) {
        if bad_ids.iter().any(|at| msg.contains(at)) {
            continue;
        }
        problems.push(
            problem(format!(
                "The contract {} does not satisfy the GodspeedOS contract schema: {msg}",
                rel.display()
            ))
            .expected("a contract valid against contracts/schema/service.schema.json in the OS checkout"),
        );
    }

    // `handover` (a hot upgrade) is a SERVICE's: a utility runs for one command, an app is reloaded by its user when
    // a new version is installed, and a driver is always stopped and started - two drivers side by side would
    // program one device. The OS refuses it on a driver at every start; this says so before anything is built.
    let handover = contract
        .get("capabilities")
        .and_then(|c| c.get("handover"))
        .and_then(|h| h.as_bool())
        .unwrap_or(false);
    if handover && project.kind != ProjectKind::Service {
        let kind = project.kind.as_str();
        problems.push(
            problem(format!(
                "The contract {} declares `handover`, and this project is a{} {kind}: only a service is upgraded hot.",
                rel.display(),
                if kind.starts_with('a') { "n" } else { "" },
            ))
            .next("Remove `handover` from [capabilities]. A new version of this project replaces the old one by a stop and start."),
        );
    }

    // `machine_facts` says that the driver answers `hardware status`, and `net_frames` that it answers for a network card.
    // Without `ipc_receive` it cannot be asked, and the machine then has no such facts, or no network, with nothing to say why.
    // `settings` is given its file as a message, so it is the same: it would never have one.
    let asked = contract.get("capabilities");
    let tells = ["machine_facts", "net_frames", "settings"].into_iter().find(|key| {
        asked
            .and_then(|c| c.get(key))
            .and_then(|h| h.as_bool())
            .unwrap_or(false)
    });
    let receives = asked
        .and_then(|c| c.get("ipc_receive"))
        .and_then(|r| r.as_array())
        .is_some_and(|r| !r.is_empty());
    if let Some(key) = tells.filter(|_| !receives) {
        problems.push(
            problem(format!(
                "The contract {} declares `{key}`, and has no `ipc_receive`: nothing could reach it.",
                rel.display(),
            ))
            .next(format!(
                "Add ipc_receive = [\"{}\"] to [capabilities].",
                contract.get("name").and_then(|n| n.as_str()).unwrap_or("<its name>"),
            )),
        );
    }

    // `settings` is for what runs on: a utility is over before its file would come, and an app is given none.
    let keeps = asked
        .and_then(|c| c.get("settings"))
        .and_then(|h| h.as_bool())
        .unwrap_or(false);
    if keeps && !matches!(project.kind, ProjectKind::Service | ProjectKind::Driver) {
        problems.push(
            problem(format!(
                "The contract {} declares `settings`, which only a service or a driver is given.",
                rel.display(),
            ))
            .next("Remove `settings` from [capabilities]."),
        );
    }

    // `pci_cfg` (reading ANY PCI device's configuration) is the SYSTEM's: bus discovery is its job, and a driver is
    // told where its own device is. No package is given it - GodspeedOS refuses one that asks, at `godspeed verify`,
    // at install and at every start (`services/godspeed-pm/src/check.rs`, 2026-12-04). The schema allows the key
    // because the OS's own drivers' contracts use it, so this says so before anything is built.
    let pci_cfg = contract
        .get("capabilities")
        .and_then(|c| c.get("pci_cfg"))
        .and_then(|h| h.as_bool())
        .unwrap_or(false);
    if pci_cfg {
        problems.push(
            problem(format!(
                "The contract {} asks for `pci_cfg`, reading every PCI device's configuration: that is the system's \
                 alone, and GodspeedOS refuses a package that asks for it.",
                rel.display(),
            ))
            .next(
                "Remove `pci_cfg` from [capabilities]. A driver names its device with `hw_pci_class`, and the \
                   system finds it and grants that one device.",
            ),
        );
    }

    // `console_push` (typing into the shell's input, as a keyboard does) is the SYSTEM's too: keystrokes are
    // commands, so a holder is inside the shell's trust perimeter (GodspeedOS CLAUDE.md 6.4, SEC-2). The OS's own USB
    // hosts hold it, and one kind of package may: the driver of a PC's built-in keyboard, which the operator is asked
    // about by itself at install (CLAUDE.md 14.1, 2026-12-29). GodspeedOS refuses any other package that asks, at
    // `godspeed verify`, at install and at every start (`services/godspeed-pm/src/check.rs`). It is not needed to print.
    let console_push = contract
        .get("capabilities")
        .and_then(|c| c.get("console_push"))
        .and_then(|h| h.as_bool())
        .unwrap_or(false);
    let drives_keyboard = project.kind == crate::project::ProjectKind::Driver
        && contract
            .get("capabilities")
            .and_then(|c| c.get("hw_device"))
            .and_then(|k| k.as_str())
            == Some("keyboard_controller");
    if console_push && !drives_keyboard {
        problems.push(
            problem(format!(
                "The contract {} asks for `console_push`, typing into the shell's input as a keyboard does: only \
                 the driver of a PC's built-in keyboard (`hw_device = \"keyboard_controller\"`) may ask, and \
                 GodspeedOS refuses any other package that does.",
                rel.display(),
            ))
            .next(
                "Remove `console_push` from [capabilities]. Printing needs only `log_write`; a USB keyboard is \
                   read by the system's own USB host.",
            ),
        );
    }

    // `hw_confine = false` (a PCI device left out of the IOMMU) is the SYSTEM's too: only a built-in driver with its
    // reason recorded may have it. `hw_usb_class` (any USB stick or disk) is a driver's, in place of `hw_usb`. GodspeedOS
    // refuses a package that breaks either rule, at `godspeed verify`, at install and at every start
    // (`services/godspeed-pm/src/check.rs`). The schema allows both because the OS's own `block-driver` uses them.
    let caps = contract.get("capabilities");
    let names = |key| caps.and_then(|c| c.get(key)).is_some();
    if names("hw_usb_class") && (project.kind != crate::project::ProjectKind::Driver || names("hw_usb")) {
        problems.push(
            problem(format!(
                "The contract {} asks for `hw_usb_class`, any USB stick or disk: that is for a driver, in place of \
                 `hw_usb` and not beside it, and GodspeedOS refuses a package that asks for it otherwise.",
                rel.display(),
            ))
            .next(
                "Remove `hw_usb_class` from [capabilities]. A USB device driver names its device by vendor and \
                   product with `hw_usb`.",
            ),
        );
    }
    if caps.and_then(|c| c.get("hw_confine")).and_then(|h| h.as_bool()) == Some(false) {
        problems.push(
            problem(format!(
                "The contract {} asks not to be confined by the IOMMU (`hw_confine = false`): only a built-in \
                 driver with a recorded reason may be, and GodspeedOS refuses a package that asks.",
                rel.display(),
            ))
            .next(
                "Remove `hw_confine` from [capabilities]. A driver's DMA is confined where the machine can confine it.",
            ),
        );
    }

    // A PEER THAT IS A PACKAGE MUST BE REQUIRED (GodspeedOS docs/developer-services-design.md 16.2): a built-in
    // service has a plain name and comes with the OS; one named publisher/name is installed by someone, and a
    // package that talks to it without requiring it would install, start, and find nobody there.
    let peers = contract
        .get("capabilities")
        .and_then(|c| c.get("ipc_send"))
        .and_then(|p| p.as_array())
        .map(|a| a.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>())
        .unwrap_or_default();
    for p in peers.iter().filter(|p| p.contains('/')) {
        if !project.requires.iter().any(|(n, _)| n == p) {
            problems.push(
                problem(format!(
                    "The contract sends to the package {p}, and {} does not require it.",
                    crate::project::MANIFEST
                ))
                .next(format!(
                    "Add it under [requires] in {}: \"{p}\" = \"^<the version you built against>\".",
                    crate::project::MANIFEST
                )),
            );
        }
    }

    let cname = contract.get("name").and_then(|n| n.as_str());
    if let Some(cname) = cname {
        if cname != cargo_name {
            problems.push(problem(format!(
                "The contract names the service \"{cname}\" and Cargo.toml names the package \"{cargo_name}\"."
            )));
        }
        let expected_file = format!("{cname}.toml");
        if rel.file_name().and_then(|f| f.to_str()) != Some(expected_file.as_str()) {
            problems.push(
                problem(format!("The contract for \"{cname}\" is in {}.", rel.display())).expected(format!(
                    "contracts/{expected_file}, the file name the OS uses for a service's contract"
                )),
            );
        }
        // The whole package name is what it runs under and is reached by on the machine, so it is held to the
        // machine's limit here, before anything is built - not first at `package`.
        if let Some(publisher) = &project.publisher {
            let full = format!("{publisher}/{cname}");
            if full.len() > godspeed_package::FULL_MAX {
                problems.push(
                    problem(format!(
                        "The package name \"{full}\" is {} bytes, and a package name is at most {} in all: it is the name the program runs under and is reached by on a GodspeedOS machine.",
                        full.len(),
                        godspeed_package::FULL_MAX
                    ))
                    .next("Shorten the service's name (in the contract and Cargo.toml), or the publisher."),
                );
            }
        }
    }
    if let (Some(cv), Some(pv)) = (
        contract.get("version").and_then(|v| v.as_str()),
        project.cargo_version(),
    ) {
        if cv != pv {
            problems.push(
                problem(format!("The contract says version {cv} and Cargo.toml says {pv}."))
                    .next("Keep them equal: they are one release of one service."),
            );
        }
    }
}

/// Every message the schema produces for this contract, with where in the contract it applies.
pub fn schema_errors(platform: &Platform, contract: &toml::Value) -> Vec<String> {
    let instance = match serde_json::to_value(contract) {
        Ok(v) => v,
        Err(e) => return vec![format!("it cannot be read as data: {e}")],
    };
    let schema = match jsonschema::JSONSchema::compile(&platform.schema) {
        Ok(s) => s,
        Err(e) => {
            return vec![format!(
                "the OS's schema itself does not compile ({e}), so nothing can be checked"
            )]
        }
    };
    let result = schema.validate(&instance);
    match result {
        Ok(()) => Vec::new(),
        Err(errors) => errors
            .map(|e| {
                let at = e.instance_path.to_string();
                if at.is_empty() {
                    e.to_string()
                } else {
                    format!("at {at}: {e}")
                }
            })
            .collect(),
    }
}

/// The one mistake that compiles, links and then fails silently at boot: an unexported entry point. `entry` is
/// the release's entry symbol (its platform file's, or `service_main` for a release that has none).
fn check_entry_point(project: &Project, entry: &str, problems: &mut Vec<Diagnostic>) {
    let path = project.root.join("src/main.rs");
    let signature = format!("`pub extern \"C\" fn {entry}(ctx: ServiceContext) -> !`");
    let Ok(src) = std::fs::read_to_string(&path) else {
        problems
            .push(problem("src/main.rs is missing.".into()).expected(format!("a service entry point: {signature}")));
        return;
    };
    if !src.contains(&format!("fn {entry}")) {
        problems.push(
            problem(format!("src/main.rs has no `{entry}`."))
                .expected(format!("{signature} - where every service starts")),
        );
    } else if !src.contains("no_mangle") {
        problems.push(
            problem(format!("`{entry}` is not marked `#[no_mangle]`.")).expected(format!(
                "#[no_mangle] on `{entry}`. Without it the loader cannot find the entry point; the \
                       service would start at address 0 and fault before its first line"
            )),
        );
    }
}
