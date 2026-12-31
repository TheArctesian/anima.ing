//! The system around the record: network cards, the gate and the units.
use std::{
    fs,
    io::Write as _,
    path::Path,
    process::{Command, Output, Stdio},
    sync::LazyLock,
    time::{Duration, Instant},
};

use anima_os_folders::known::SAMBA;

use crate::{
    Error, Result,
    network::{self, Hardware, Link},
    plan::gate::TABLE,
};

pub trait Host {
    fn links(&self) -> Result<Vec<Link>>;
    /// The time since some fixed moment.
    fn now(&self) -> Duration;
    /// Ask the router for its hardware address now. `None` when it does not answer.
    fn router(&self, link: &Link) -> Result<Option<String>>;
    fn load_gate(&self, rules: &str) -> Result<()>;
    fn has_gate(&self) -> bool;
    /// Start Samba with the files as they are, and wait until it listens.
    fn start(&self) -> Result<()>;
    /// End Samba with each open connection, and wait until it is gone.
    fn stop(&self) -> Result<()>;
    /// Let new connections see the new files.
    fn reload(&self) -> Result<()>;
    fn runs(&self) -> bool;
}

pub struct Linux;

impl Host for Linux {
    fn now(&self) -> Duration {
        static BEGAN: LazyLock<Instant> = LazyLock::new(Instant::now);
        BEGAN.elapsed()
    }

    fn links(&self) -> Result<Vec<Link>> {
        let addresses = succeeded("ip", &["-json", "address", "show"])?;
        let routes = succeeded("ip", &["-json", "-4", "route", "show", "default"])?;
        network::links(&addresses, &routes, |card| {
            hardware(&Path::new("/sys/class/net").join(card))
        })
    }

    fn router(&self, link: &Link) -> Result<Option<String>> {
        let router = link.router.to_string();
        // It ends with an error when nobody answers.
        let words = ["-c", "1", "-w", "1", "-I", &link.place.interface, &router];
        let answer = run("arping", &words)?;
        let text = String::from_utf8_lossy(&answer.stdout);
        Ok(network::hardware_address(&text))
    }

    fn load_gate(&self, rules: &str) -> Result<()> {
        let mut nft = limited("nft", &["-f", "-"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()?;
        // The pipe closes at the end of this line, so that the program sees the end of the rules.
        let sent = nft
            .stdin
            .take()
            .map(|mut pipe| pipe.write_all(rules.as_bytes()));
        let loaded = nft.wait()?.success();
        if loaded && matches!(sent, Some(Ok(()))) {
            Ok(())
        } else {
            Err(Error::Command("nft"))
        }
    }

    fn has_gate(&self) -> bool {
        succeeded("nft", &["list", "table", "inet", TABLE]).is_ok()
    }

    fn start(&self) -> Result<()> {
        succeeded("systemctl", &["start", SAMBA]).map(drop)
    }

    fn stop(&self) -> Result<()> {
        succeeded("systemctl", &["stop", SAMBA]).map(drop)
    }

    fn reload(&self) -> Result<()> {
        succeeded("systemctl", &["reload", SAMBA]).map(drop)
    }

    fn runs(&self) -> bool {
        succeeded("systemctl", &["is-active", SAMBA]).is_ok()
    }
}

/// `None` for a network card that is not a device, such as a bridge of Docker or a tunnel.
fn hardware(card: &Path) -> Option<Hardware> {
    if !card.join("device").exists() {
        return None;
    }
    let changes = fs::read_to_string(card.join("carrier_changes")).ok()?;
    Some(Hardware {
        wifi: card.join("wireless").exists(),
        changes: changes.trim().parse().ok()?,
    })
}

fn succeeded(program: &'static str, words: &[&str]) -> Result<Vec<u8>> {
    let output = run(program, words)?;
    if output.status.success() {
        Ok(output.stdout)
    } else {
        Err(Error::Command(program))
    }
}

/// The errors of the programs go to the journal. No argument holds a name or a password.
fn run(program: &str, words: &[&str]) -> Result<Output> {
    Ok(limited(program, words)
        .stdin(Stdio::null())
        .stderr(Stdio::inherit())
        .output()?)
}

fn limited(program: &str, words: &[&str]) -> Command {
    let mut command = Command::new("timeout");
    command
        .args(["--kill-after=5", "30", program])
        .args(words)
        .env("LC_ALL", "C.UTF-8");
    command
}
