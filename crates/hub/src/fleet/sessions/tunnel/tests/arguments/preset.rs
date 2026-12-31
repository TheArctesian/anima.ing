//! The quality preset of a device in guacd's arguments (K4 Section 3, RA-069).

use super::{Desktop, connect_for, device};
use crate::fleet::devices::QualityPreset;

const EFFECTS: [&str; 6] = [
    "enable-wallpaper",
    "enable-theming",
    "enable-font-smoothing",
    "enable-full-window-drag",
    "enable-desktop-composition",
    "enable-menu-animations",
];

/// The effects, the colour depth, the DPI and the lossless switch guacd gets for `preset`.
fn rdp_values(preset: QualityPreset) -> Vec<(String, String)> {
    let mut device = device("desk");
    device.quality_preset = preset;
    let values = connect_for(Desktop::Rdp, &device);
    EFFECTS
        .iter()
        .chain(&["color-depth", "dpi", "force-lossless"])
        .map(|name| ((*name).to_owned(), values[*name].clone()))
        .filter(|(_, value)| !value.is_empty())
        .collect()
}

fn set(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

#[test]
fn ra_069_balanced_keeps_the_gateway_defaults() {
    assert_eq!(rdp_values(QualityPreset::Balanced), set(&[]));
}

#[test]
fn ra_069_low_has_no_effect_16_bit_colour_and_the_hidpi_switch_off() {
    assert_eq!(
        rdp_values(QualityPreset::Low),
        set(&[("color-depth", "16"), ("dpi", "96")])
    );
}

#[test]
fn ra_069_sharp_smooths_fonts_with_theming_and_desktop_composition() {
    assert_eq!(
        rdp_values(QualityPreset::Sharp),
        set(&[
            ("enable-theming", "true"),
            ("enable-font-smoothing", "true"),
            ("enable-desktop-composition", "true"),
        ])
    );
}

#[test]
fn ra_069_lossless_turns_every_effect_on_and_forces_lossless_pictures() {
    let mut expected: Vec<(&str, &str)> = EFFECTS.iter().map(|name| (*name, "true")).collect();
    expected.push(("force-lossless", "true"));
    assert_eq!(rdp_values(QualityPreset::Lossless), set(&expected));
}

#[test]
fn ra_069_vnc_gets_only_the_lossless_switch() {
    let mut device = device("desk");
    device.quality_preset = QualityPreset::Lossless;
    assert_eq!(connect_for(Desktop::Vnc, &device)["force-lossless"], "true");
    device.quality_preset = QualityPreset::Low;
    assert_eq!(connect_for(Desktop::Vnc, &device)["force-lossless"], "");
}
