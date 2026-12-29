//! `godspeed run`: put the program on a real machine, start it there, and show what it says.
//!
//! The machine is the one whose serial console is open in GodspeedOS's `scripts/board_console.py`, so nothing here
//! knows a port or a network. It is the four steps a developer would type - package, send, install, look - and no
//! other authority: the machine must already trust the key, and a question the install asks is left to its operator.

use crate::cmd::package;
use crate::diag::{Diagnostic, Kind, Result, Stage};
use crate::platform::{Platform, Source};
use crate::project::{Project, ProjectKind};
use crate::signing;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The one question that `yes` on the install line leaves to the operator: may it type?
const ASKED: &str = "Let it type?";
/// Where the package is put on the machine, until it is installed.
const THERE: &str = "/users/default/godspeed-run.gsp";
const HEADLINE: &str = "run the program on the machine";

fn refuse(why: impl Into<String>, next: impl Into<String>) -> Vec<Diagnostic> {
    Diagnostic::new(Kind::Environment, Stage::Setup, HEADLINE, why.into())
        .next(next.into())
        .into()
}

pub fn run(platform: &Platform, project: &Project, arch: Option<&str>, secs: u64) -> Result<()> {
    let script = platform.root.join("scripts/board_console.py");
    if !matches!(platform.source, Source::Checkout) || !script.is_file() {
        return Err(refuse(
            "The machine is reached through GodspeedOS's `scripts/board_console.py`, and no checkout of GodspeedOS is named.",
            "Clone GodspeedOS, open the console from it (its docs/connecting.md), and name the clone with `--os <path>` or GODSPEED_OS.",
        ));
    }
    if !project.kind.runs() {
        return Err(refuse("A library is not a program.", "Run a program that uses it."));
    }
    let console = Console { script };
    let status = console.ask(&["status"])?;
    // The log the console writes, and how much of it is there already.
    let log = status
        .lines()
        .find_map(|l| l.strip_prefix("log ").map(|p| PathBuf::from(p.trim())));
    let start = |p: &Path| std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);

    let arches = crate::cmd::build::select(platform, Some(arch.unwrap_or("x86_64")), false)?;
    let dir = package::run(platform, project, &arches, None)?;
    crate::cmd::sign::sign_dir(&dir, &signing::load()?)?;
    // Beside the package's folder, not in it: a folder with anything else in it is not replaced the next time.
    let file = package::write_gsp(&dir, dir.parent().unwrap_or(&dir))?;
    let leaf = file.file_name().unwrap_or_default().to_string_lossy().into_owned();

    eprintln!("Sending {leaf}...");
    // One name for them all, taken away afterwards: a file for each version tried would fill the machine's folder, and the machine
    // refuses to write over the last one. A run that was stopped may have left one.
    let tidy = || console.ask(&["send", &format!("delete {THERE}"), "--until", "gsh>", "--timeout", "10"]);
    tidy()?;
    console.show(&["put".as_ref(), file.as_os_str(), "--to".as_ref(), THERE.as_ref()])?;
    eprintln!("Installing...");
    let from = log.as_deref().map(start).unwrap_or(0);
    let said = console.ask(&[
        "send",
        &format!("godspeed install {THERE} yes"),
        "--until",
        "gsh>",
        "--until",
        ASKED,
        "--timeout",
        "60",
    ])?;
    if said.contains(ASKED) {
        print!("{said}");
        println!();
        return Err(refuse(
            "The machine asks a question that `yes` does not answer.",
            "Answer it in the console window. The program is started then.",
        ));
    }
    tidy()?;
    if !said.contains("(installed)") {
        print!("{said}");
        return Err(refuse(
            "The machine did not install it; what it said is above.",
            "If it does not trust your key, type the `godspeed trust add` line above in the console window, once.",
        ));
    }
    let name = project.cargo_name().unwrap_or("the program").to_string();
    if !matches!(project.kind, ProjectKind::Service | ProjectKind::Driver) {
        println!("Installed. Type `{name}` at the machine's prompt.");
        return Ok(());
    }
    let Some(log) = log else {
        println!("Installed and started. The console window shows what it logs.");
        return Ok(());
    };
    println!("Installed and started. What {name} says, for {secs} s:");
    let (mut at, end, mut any) = (from, Instant::now() + Duration::from_secs(secs), false);
    let mark = format!("{name}: ");
    loop {
        let last = Instant::now() >= end;
        for line in new_lines(&log, &mut at) {
            // A line begins with the console's time stamp. What the program said begins with its name.
            if let Some(i) = line.find(&mark) {
                any = true;
                println!("  {}", &line[i..]);
            } else if line.contains(&format!("/{name}' ")) && line.contains("died")
                || line.contains(&format!("/{name} died"))
            {
                any = true;
                println!("  {line}");
            }
        }
        if last {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    if !any {
        println!("  (nothing)");
    }
    Ok(())
}

/// The whole lines added to the log since `at`.
fn new_lines(log: &Path, at: &mut u64) -> Vec<String> {
    let mut b = Vec::new();
    let read = std::fs::File::open(log).and_then(|mut f| {
        f.seek(SeekFrom::Start(*at))?;
        f.read_to_end(&mut b)
    });
    let Some(whole) = read.ok().and_then(|_| b.iter().rposition(|c| *c == b'\n')) else {
        return Vec::new();
    };
    *at += whole as u64 + 1;
    String::from_utf8_lossy(&b[..whole])
        .lines()
        .map(str::to_string)
        .collect()
}

struct Console {
    script: PathBuf,
}

impl Console {
    fn command(&self) -> Command {
        let mut c = Command::new(if cfg!(windows) { "python" } else { "python3" });
        c.arg(&self.script);
        c
    }

    /// One command to the console, and everything it printed.
    fn ask(&self, args: &[&str]) -> Result<String> {
        let o = self
            .command()
            .args(args)
            .output()
            .map_err(|e| refuse(format!("Python could not be run: {e}"), "Install Python 3."))?;
        if !o.status.success() {
            print!("{}", String::from_utf8_lossy(&o.stdout));
            return Err(refuse(
                String::from_utf8_lossy(&o.stderr).trim().to_string(),
                "Open the machine's console from GodspeedOS (its docs/connecting.md): `python scripts/board_console.py open --port <port>`. The machine must be at its `gsh>` prompt.",
            ));
        }
        Ok(String::from_utf8_lossy(&o.stdout).into_owned())
    }

    /// The same, shown as it comes.
    fn show(&self, args: &[&std::ffi::OsStr]) -> Result<()> {
        let ok = self
            .command()
            .args(args)
            .stdin(Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
        if !ok {
            return Err(refuse(
                "The file was not sent.",
                "The line above says why. If the machine is at its `gsh>` prompt, run this again.",
            ));
        }
        Ok(())
    }
}
