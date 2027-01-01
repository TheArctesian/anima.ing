pub mod copy;
mod cutover;
pub mod retention;
#[cfg(test)]
mod tests;

use crate::{Error, Result, command, feed, state};
use anima_os_hardware::safe_graphics;
pub use anima_os_maintenance::cutover::BOOT_ENTRIES as ENTRIES;
use anima_os_maintenance::cutover::require_entry;
use std::{
    fs,
    io::{self, Read as _},
    path::Path,
};

/// Seconds the menu waits; `boot.loader.timeout` in the image must hold the same value.
const MENU_TIMEOUT: u8 = 1;
/// The signed release version that the image build writes into the system, when it does.
const RELEASE_VERSION: &str = "etc/anima-release-version";

pub fn current() -> Result<String> {
    let current = fs::canonicalize("/run/current-system")?;
    current
        .to_str()
        .map(str::to_owned)
        .ok_or(Error::Refused("The current system path is invalid."))
}

pub fn pin(name: &str, system: &str) -> Result<()> {
    let root = Path::new("/nix/var/nix/gcroots").join(format!("anima-{name}"));
    let temporary = root.with_extension("tmp");
    if temporary.symlink_metadata().is_ok() {
        fs::remove_file(&temporary)?;
    }
    std::os::unix::fs::symlink(system, &temporary)?;
    fs::rename(temporary, root)?;
    fs::File::open("/nix/var/nix/gcroots")?.sync_all()?;
    Ok(())
}

/// Write the boot entry of a system. It keeps the safe graphics of the running system: without them
/// the screen of this computer can stay black after the restart.
fn entry(system: &str, name: &str, title: &str, version: u8) -> Result<()> {
    if !feed::valid_system(system) {
        return Err(Error::Refused("The boot system path is invalid."));
    }
    let source = Path::new(system);
    let hash = retention::asset_name(system)
        .ok_or(Error::Refused("The boot system identity is invalid."))?;
    let destination = Path::new(retention::ASSETS).join(hash);
    fs::create_dir_all(&destination)?;
    for asset in ["kernel", "initrd"] {
        let temporary = destination.join(format!("{asset}.tmp"));
        fs::copy(source.join(asset), &temporary)?;
        fs::File::open(&temporary)?.sync_all()?;
        fs::rename(temporary, destination.join(asset))?;
    }
    fs::File::open(&destination)?.sync_all()?;
    let body = entry_text(system, hash, title, version)?;
    state::atomic(&Path::new(ENTRIES).join(name), body.as_bytes())
}

/// The boot entry of a system whose kernel is in the folder `hash` of the boot partition.
fn entry_text(system: &str, hash: &str, title: &str, version: u8) -> Result<String> {
    let source = Path::new(system);
    let params = String::from_utf8(state::read_bounded(&source.join("kernel-params"), 65536)?)
        .map_err(|_| Error::Refused("The kernel parameters are invalid."))?;
    let params = if safe_graphics::active()? {
        safe_graphics::added_to(&params)
    } else {
        params
    };
    Ok(format!(
        "title {title}\nsort-key zz-anima\nversion {version}\nlinux /EFI/anima/{hash}/kernel\ninitrd /EFI/anima/{hash}/initrd\noptions init={system}/init {}\n",
        params.trim()
    ))
}

fn loader(pattern: &str) -> String {
    format!("default {pattern}\ntimeout {MENU_TIMEOUT}\neditor no\n")
}

pub async fn select(pattern: &str) -> Result<()> {
    state::atomic(
        Path::new("/boot/loader/loader.conf"),
        loader(pattern).as_bytes(),
    )?;
    command::run("bootctl", &["set-default", ""]).await?;
    Ok(())
}

pub async fn stage(system: &str) -> Result<String> {
    let current = current()?;
    if let Some(format) = cutover::required()? {
        cutover::generation(&current, format)?;
        cutover::generation(system, format)?;
    }
    pin("previous", &current)?;
    pin("candidate", system)?;
    entry(
        &current,
        "anima-current.conf",
        "Anima OS · previous system",
        1,
    )?;
    select("anima-current.conf").await?;
    remove_candidates()?;
    entry(
        system,
        "anima-candidate+2.conf",
        "Anima OS · preview update",
        2,
    )?;
    Ok(current)
}

fn remove_candidates() -> Result<()> {
    for old in fs::read_dir(ENTRIES)? {
        let old = old?;
        let name = old.file_name();
        let name = name.to_string_lossy();
        if name.starts_with("anima-candidate") && name.ends_with(".conf") {
            fs::remove_file(old.path())?;
        }
    }
    fs::File::open(ENTRIES)?.sync_all()?;
    Ok(())
}

/// Take back a staged release: the previous system stays the default and no candidate entry
/// remains (AOS-027). The retention of its kernels follows the next staging.
pub async fn unstage() -> Result<()> {
    select("anima-current.conf").await?;
    remove_candidates()
}

pub fn check_activation(candidate: &str, previous: &str) -> Result<()> {
    let entries = Path::new(ENTRIES);
    let staged = entries.join("anima-candidate+2.conf");
    if !staged.is_file() {
        return Err(Error::Refused("No staged update is ready to restart."));
    }
    let format = cutover::required()?;
    require_entry(&staged, Some(candidate), format)?;
    cutover::fallback(entries, previous, format)
}

/// The candidate entry still has its first count: the boot loader never tried it.
pub fn candidate_untried() -> bool {
    Path::new(ENTRIES).join("anima-candidate+2.conf").is_file()
}

pub fn check_rollback(previous: &str) -> Result<()> {
    require_entry(
        &Path::new(ENTRIES).join("anima-current.conf"),
        Some(previous),
        cutover::required()?,
    )?;
    Ok(())
}

/// Going back to a system without the start rule would let it mount an old copy (OS3-R42).
pub async fn check_start_rule(previous: &str) -> Result<()> {
    if copy::mirrored().await? && !Path::new(previous).join("anima-start-drives").is_file() {
        return Err(Error::Refused(
            "The previous system cannot start from two drives. It stays unused.",
        ));
    }
    Ok(())
}

pub fn check_boot_retry(previous: &str) -> Result<()> {
    if let Some(format) = cutover::required()? {
        cutover::fallback(Path::new(ENTRIES), previous, Some(format))?;
    }
    Ok(())
}

pub fn check_current(system: &str) -> Result<()> {
    if let Some(format) = cutover::required()? {
        cutover::generation(system, format)?;
    }
    Ok(())
}

pub async fn activate() -> Result<()> {
    select("anima-*.conf").await?;
    reboot().await
}

pub async fn reboot() -> Result<()> {
    command::run("systemctl", &["--no-block", "reboot"])
        .await
        .map(drop)
}

pub async fn profile(system: &str) -> Result<()> {
    if !feed::valid_system(system) {
        return Err(Error::Refused("The retained system path is invalid."));
    }
    check_current(system)?;
    command::run(
        "nix-env",
        &["--profile", "/nix/var/nix/profiles/system", "--set", system],
    )
    .await
    .map(drop)
}

/// The release version that a system carries, if its image wrote one.
pub fn release_version(system: &str) -> Result<Option<String>> {
    let file = match fs::File::open(Path::new(system).join(RELEASE_VERSION)) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let mut text = String::new();
    file.take(64).read_to_string(&mut text)?;
    release_version_text(&text)
        .map(|version| Some(version.to_owned()))
        .ok_or(Error::Refused("The installed release version is invalid."))
}

fn release_version_text(text: &str) -> Option<&str> {
    let version = text.trim_end_matches('\n');
    (version.len() == 14 && version.bytes().all(|c| c.is_ascii_digit())).then_some(version)
}

/// Mark a counted boot good. A boot with no counter, or one already good, needs nothing.
pub async fn bless() -> Result<()> {
    let program = std::env::var("ANIMA_BLESS_BOOT")
        .unwrap_or_else(|_| "/run/current-system/sw/lib/systemd/systemd-bless-boot".into());
    let status = command::run(&program, &["status"]).await?;
    if needs_blessing(&status) {
        command::run(&program, &["good"]).await?;
    }
    Ok(())
}

fn needs_blessing(status: &str) -> bool {
    status.trim() == "indeterminate"
}
