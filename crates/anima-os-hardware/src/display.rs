//! The display choice at each start: the GPU that draws the desktop, and the X configuration for
//! it. X gives a GPU to the first driver in its configuration, which is wrong on a computer with
//! an NVIDIA GPU, so the configuration names one GPU and one driver.

#[cfg(test)]
mod tests;

use crate::{pci::PciDevice, profiles::Profile};
use std::{
    fmt::Write as _,
    io,
    path::{Path, PathBuf},
};

/// The sysfs folder of the graphics cards and their connectors.
pub const CARDS: &str = "/sys/class/drm";
/// The name of the layout that `configuration` writes.
pub const LAYOUT: &str = "anima";
/// NVIDIA's open kernel modules need the GPU system processor of Turing, whose first identifier
/// this is. Each older GPU has a lower one.
const FIRST_TURING: u16 = 0x1e00;
const NVIDIA: &str = "nvidia";
/// The picture of the firmware (simpledrm): it works on each GPU and has no acceleration.
const FIRMWARE_PICTURE: &str = "simple-framebuffer";

/// The kernel driver that the NVIDIA GPUs of this computer need, or `None` without such a GPU.
#[must_use]
pub fn nvidia_module(devices: &[PciDevice]) -> Option<&'static str> {
    let mut gpus = devices
        .iter()
        .filter(|device| device.is_display() && device.vendor == Profile::Nvidia.vendor())
        .peekable();
    gpus.peek()?;
    Some(if gpus.any(|gpu| gpu.device >= FIRST_TURING) {
        "nvidia_drm"
    } else {
        "nouveau"
    })
}

/// One graphics card that a kernel driver runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    /// The card in `/sys/devices`, which X compares with a `platform:` bus identifier.
    path: PathBuf,
    driver: String,
    /// The PCI address, such as `0000:01:00.0`.
    pci: Option<String>,
    /// The firmware started the computer on this card.
    boot: bool,
    /// A monitor is connected.
    connected: bool,
}

/// Reads each card under `root`, the best one for the desktop first: a card with a monitor, then
/// a real driver before the picture of the firmware, then the card that the firmware used.
///
/// # Errors
/// The folder of the cards cannot be read.
pub fn cards(root: &Path) -> io::Result<Vec<Card>> {
    let mut names: Vec<String> = match std::fs::read_dir(root) {
        Ok(entries) => entries
            .map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()))
            .collect::<io::Result<_>>()?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    names.sort();
    let mut cards: Vec<Card> = names
        .iter()
        .filter(|name| is_card(name))
        .filter_map(|name| card(root, name, &names))
        .collect();
    cards.sort_by_key(|card| (!card.connected, card.driver == FIRMWARE_PICTURE, !card.boot));
    Ok(cards)
}

fn is_card(name: &str) -> bool {
    name.strip_prefix("card")
        .is_some_and(|number| !number.is_empty() && number.bytes().all(|c| c.is_ascii_digit()))
}

/// A card that goes away while it is read is not a card.
fn card(root: &Path, name: &str, names: &[String]) -> Option<Card> {
    let path = root.join(name).canonicalize().ok()?;
    let device = path.join("device").canonicalize().ok()?;
    let driver = device.join("driver").canonicalize().ok()?;
    let address = device.file_name()?.to_string_lossy().into_owned();
    let connectors = format!("{name}-");
    Some(Card {
        driver: driver.file_name()?.to_string_lossy().into_owned(),
        pci: bus_identifier(&address).is_some().then_some(address),
        boot: read(&device.join("boot_vga")) == "1",
        connected: names
            .iter()
            .filter(|other| other.starts_with(&connectors))
            .any(|connector| read(&root.join(connector).join("status")) == "connected"),
        path,
    })
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .trim()
        .to_owned()
}

/// The PCI address in the decimal form that X reads: `PCI:bus@domain:device:function`.
fn bus_identifier(address: &str) -> Option<String> {
    let (place, function) = address.split_once('.')?;
    let mut parts = place.split(':').map(|part| u32::from_str_radix(part, 16));
    let (domain, bus, device) = (
        parts.next()?.ok()?,
        parts.next()?.ok()?,
        parts.next()?.ok()?,
    );
    let function: u32 = function.parse().ok()?;
    parts
        .next()
        .is_none()
        .then(|| format!("PCI:{bus}@{domain}:{device}:{function}"))
}

/// The X configuration of one attempt. The first uses the best driver of the best card. Each
/// later one draws without acceleration, which needs the least of a GPU, on each card in turn.
#[must_use]
pub fn configuration(cards: &[Card], attempt: usize) -> String {
    let first = attempt <= 1;
    let card = if first || cards.is_empty() {
        cards.first()
    } else {
        cards.get((attempt - 2) % cards.len())
    };
    let nvidia_bus = card
        .filter(|card| first && card.driver == NVIDIA)
        .and_then(|card| card.pci.as_deref())
        .and_then(bus_identifier);
    let (driver, bus) = match nvidia_bus {
        Some(bus) => (NVIDIA, Some(bus)),
        None => (
            "modesetting",
            card.map(|card| format!("platform:{}", card.path.display())),
        ),
    };
    let mut device = String::new();
    if let Some(bus) = bus {
        let _ = writeln!(device, "  BusID \"{bus}\"");
    }
    if !first {
        device.push_str("  Option \"AccelMethod\" \"none\"\n");
    }
    // NVIDIA's driver refuses to start with no monitor, as in a server.
    if driver == NVIDIA && !cards.iter().any(|card| card.connected) {
        device.push_str("  Option \"AllowEmptyInitialConfiguration\" \"on\"\n");
    }
    // X also opens each other GPU, for its monitors, and ends when that fails. It fails on NVIDIA.
    let others = first && cards.iter().all(|card| card.driver != NVIDIA);
    format!(
        "Section \"Device\"\n  Identifier \"{LAYOUT}\"\n  Driver \"{driver}\"\n{device}EndSection\n\
         Section \"Screen\"\n  Identifier \"{LAYOUT}\"\n  Device \"{LAYOUT}\"\nEndSection\n\
         Section \"ServerLayout\"\n  Identifier \"{LAYOUT}\"\n  Screen \"{LAYOUT}\"\n  \
         Option \"AutoAddGPU\" \"{}\"\nEndSection\n",
        if others { "on" } else { "off" }
    )
}
