use super::{Detection, Profile, ProfileSet, UnknownSet, Warning, compare, detect};
use crate::pci::PciDevice;

const VGA: u32 = 0x03_0000;
const THREE_D: u32 = 0x03_0200;

fn display(vendor: u16, class: u32) -> PciDevice {
    PciDevice {
        vendor,
        device: 0,
        class,
    }
}

fn set(name: &str) -> ProfileSet {
    name.parse().unwrap()
}

#[test]
fn a_laptop_with_intel_and_nvidia_needs_both_profiles() {
    let devices = [
        display(0x8086, VGA),
        display(0x10de, THREE_D),
        display(0x8086, 0x02_8000),
    ];
    assert_eq!(detect(&devices).profiles.to_string(), "intel-nvidia");
}

#[test]
fn a_virtual_machine_or_server_chip_needs_no_profile() {
    let devices = [
        display(0x1af4, VGA),
        display(0x1a03, VGA),
        display(0x1234, VGA),
    ];
    assert_eq!(detect(&devices), Detection::default());
    assert_eq!(detect(&devices).profiles.to_string(), "base");
}

#[test]
fn an_unknown_gpu_vendor_is_reported_once() {
    let devices = [display(0x5143, VGA), display(0x5143, THREE_D)];
    assert_eq!(detect(&devices).unsupported, [0x5143]);
}

#[test]
fn only_display_controllers_count() {
    let devices = [
        display(0x8086, 0x02_0000),
        display(0x1002, 0x04_0300),
        display(0x10de, 0x0c_0330),
    ];
    assert_eq!(detect(&devices), Detection::default());
}

#[test]
fn each_set_name_reads_back_to_the_same_set() {
    for name in [
        "base",
        "amd",
        "intel",
        "nvidia",
        "amd-intel",
        "amd-nvidia",
        "intel-nvidia",
        "amd-intel-nvidia",
    ] {
        assert_eq!(set(name).to_string(), name);
    }
    assert_eq!(ProfileSet::every().to_string(), "amd-intel-nvidia");
}

#[test]
fn a_set_has_one_name() {
    for name in ["nvidia-amd", "amd-amd", "", "amd-", "radeon"] {
        assert_eq!(name.parse::<ProfileSet>(), Err(UnknownSet(name.to_owned())));
    }
}

#[test]
fn the_installed_set_that_matches_gives_no_warning() {
    let found = detect(&[display(0x1002, VGA)]);
    assert_eq!(compare(&set("amd"), &found), []);
}

#[test]
fn a_new_gpu_and_an_old_profile_are_both_warnings() {
    let found = detect(&[display(0x10de, VGA)]);
    let warnings = compare(&set("amd"), &found);
    assert_eq!(
        warnings,
        [
            Warning::Missing(Profile::Nvidia),
            Warning::Unused(Profile::Amd)
        ]
    );
    assert_eq!(warnings[0].id(), "os.hardware.profile-missing");
    assert_eq!(warnings[1].id(), "os.hardware.profile-unused");
}

#[test]
fn an_unsupported_gpu_is_a_warning_with_its_vendor() {
    let found = detect(&[display(0x5143, VGA)]);
    let warnings = compare(&ProfileSet::default(), &found);
    assert_eq!(warnings, [Warning::Unsupported(0x5143)]);
    assert!(warnings[0].reason().contains("0x5143"));
}
