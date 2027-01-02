use super::{bus_identifier, cards, configuration, nvidia_module};
use crate::pci::PciDevice;
use std::{
    fs,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
};

/// A sysfs tree with the cards of one computer.
struct Computer(tempfile::TempDir);

impl Computer {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("drm")).unwrap();
        Self(root)
    }

    fn drm(&self) -> PathBuf {
        self.0.path().join("drm")
    }

    /// Adds a card with one connector, as Linux lays them out. The state is its driver, whether the
    /// firmware used it, and the status of its connector.
    fn card(self, number: u8, place: &str, state: (&str, bool, &str)) -> Self {
        let (driver, boot, status) = state;
        let name = format!("card{number}");
        let device = self.0.path().join("devices").join(place);
        let drivers = self.0.path().join("drivers").join(driver);
        let card = device.join("drm").join(&name);
        fs::create_dir_all(&card).unwrap();
        fs::create_dir_all(&drivers).unwrap();
        fs::write(device.join("boot_vga"), if boot { "1\n" } else { "0\n" }).unwrap();
        symlink(&drivers, device.join("driver")).unwrap();
        symlink(&device, card.join("device")).unwrap();
        symlink(&card, self.drm().join(&name)).unwrap();
        let connector = self.drm().join(format!("{name}-DP-1"));
        fs::create_dir(&connector).unwrap();
        fs::write(connector.join("status"), format!("{status}\n")).unwrap();
        self
    }

    fn attempt(&self, attempt: usize) -> String {
        configuration(&cards(&self.drm()).unwrap(), attempt)
    }
}

const ON: &str = "connected";
const OFF: &str = "disconnected";
const FIRST: &str = "0000:01:00.0";
const INNER: &str = "0000:00:02.0";

#[track_caller]
fn assert_uses(configuration: &str, driver: &str, card: &str) {
    assert!(
        configuration.contains(&format!("Driver \"{driver}\"\n")),
        "{configuration}"
    );
    let bus = configuration.lines().find(|line| line.contains("BusID"));
    assert!(
        bus.is_some_and(|line| line.contains(card)),
        "{configuration}"
    );
}

#[test]
fn an_nvidia_gpu_gets_its_own_driver_alone_and_beside_an_integrated_gpu() {
    let alone = Computer::new().card(1, FIRST, ("nvidia", true, ON));
    assert_uses(&alone.attempt(1), "nvidia", "PCI:1@0:0:0");
    let beside =
        Computer::new()
            .card(0, INNER, ("i915", false, OFF))
            .card(1, FIRST, ("nvidia", true, ON));
    assert_uses(&beside.attempt(1), "nvidia", "PCI:1@0:0:0");
    assert!(!beside.attempt(1).contains("AllowEmptyInitialConfiguration"));
}

#[test]
fn the_monitor_decides_and_not_the_gpu_that_the_firmware_used() {
    let moved =
        Computer::new()
            .card(0, INNER, ("i915", false, ON))
            .card(1, FIRST, ("nvidia", true, OFF));
    assert_uses(&moved.attempt(1), "modesetting", "card0");
}

#[test]
fn a_laptop_panel_on_the_integrated_gpu_does_not_open_the_nvidia_gpu() {
    let laptop =
        Computer::new()
            .card(0, FIRST, ("nvidia", false, OFF))
            .card(1, INNER, ("amdgpu", true, ON));
    let configuration = laptop.attempt(1);
    assert_uses(&configuration, "modesetting", "card1");
    assert!(configuration.contains("\"AutoAddGPU\" \"off\""));
}

#[test]
fn two_gpus_without_nvidia_keep_the_monitors_of_both() {
    let computer =
        Computer::new()
            .card(0, INNER, ("i915", true, ON))
            .card(1, FIRST, ("amdgpu", false, ON));
    let configuration = computer.attempt(1);
    assert_uses(&configuration, "modesetting", "card0");
    assert!(configuration.contains("\"AutoAddGPU\" \"on\""));
}

#[test]
fn a_gpu_without_a_kernel_driver_uses_the_picture_of_the_firmware() {
    let computer =
        Computer::new().card(0, "simple-framebuffer.0", ("simple-framebuffer", false, ON));
    assert_uses(
        &computer.attempt(1),
        "modesetting",
        "simple-framebuffer.0/drm/card0",
    );
    let both = Computer::new()
        .card(0, "simple-framebuffer.0", ("simple-framebuffer", false, ON))
        .card(1, FIRST, ("nvidia", true, ON));
    assert_uses(&both.attempt(1), "nvidia", "PCI:1@0:0:0");
}

#[test]
fn a_server_without_a_monitor_still_starts_on_nvidia() {
    let server = Computer::new().card(1, FIRST, ("nvidia", true, OFF));
    assert!(
        server
            .attempt(1)
            .contains("\"AllowEmptyInitialConfiguration\" \"on\"")
    );
}

#[test]
fn each_later_attempt_draws_without_acceleration_on_the_next_card() {
    let computer =
        Computer::new()
            .card(0, INNER, ("i915", false, OFF))
            .card(1, FIRST, ("nvidia", true, ON));
    for (attempt, card) in [(2, "card1"), (3, "card0"), (4, "card1")] {
        let configuration = computer.attempt(attempt);
        assert_uses(&configuration, "modesetting", card);
        assert!(configuration.contains("\"AccelMethod\" \"none\""));
        assert!(configuration.contains("\"AutoAddGPU\" \"off\""));
    }
}

#[test]
fn a_computer_without_a_card_leaves_the_choice_to_x() {
    let missing = cards(Path::new("/nonexistent/drm")).unwrap();
    for attempt in [1, 2, 3] {
        let configuration = configuration(&missing, attempt);
        assert!(configuration.contains("Driver \"modesetting\""));
        assert!(!configuration.contains("BusID"));
    }
}

#[test]
fn the_bus_identifier_is_decimal() {
    assert_eq!(
        bus_identifier("0001:c1:1f.7").as_deref(),
        Some("PCI:193@1:31:7")
    );
    assert_eq!(bus_identifier("simple-framebuffer.0"), None);
}

#[test]
fn nvidia_gpus_before_turing_need_nouveau() {
    let gpu = |vendor, device| PciDevice {
        vendor,
        device,
        class: 0x03_0000,
    };
    // GTX 1080 and Titan V; then RTX 2080, GTX 1650 and RTX 5060.
    for old in [0x1b80, 0x1d81] {
        assert_eq!(nvidia_module(&[gpu(0x10de, old)]), Some("nouveau"));
    }
    for new in [0x1e87, 0x1f82, 0x2d05] {
        assert_eq!(nvidia_module(&[gpu(0x10de, new)]), Some("nvidia_drm"));
    }
    assert_eq!(nvidia_module(&[gpu(0x1002, 0x744c)]), None);
}
