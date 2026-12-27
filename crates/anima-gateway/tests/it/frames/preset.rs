//! The quality presets of Anima's gateway (RA-069).

use std::time::Duration;

use anima_gateway::frames::{Formats, Pace, Preset};
use anima_gateway::rdp::effects;
use ironrdp_pdu::rdp::client_info::PerformanceFlags;

const CLIENT: Formats = Formats {
    jpeg: true,
    jpeg_quality: 80,
    video: true,
};

#[test]
fn ra_069_each_preset_has_its_jpeg_quality_and_lossless_has_none() {
    let formats = |preset: Preset| preset.formats(CLIENT);
    assert_eq!(formats(Preset::Low).jpeg_quality, 40);
    assert_eq!(formats(Preset::Balanced), CLIENT);
    assert_eq!(formats(Preset::Sharp).jpeg_quality, 92);
    assert!(!formats(Preset::Lossless).jpeg);
}

#[test]
fn drs_004_lossless_has_no_video_and_the_others_have_it_for_a_client_that_decodes_it() {
    for preset in [Preset::Low, Preset::Balanced, Preset::Sharp] {
        assert!(preset.formats(CLIENT).video, "{preset:?}");
        assert!(!preset.formats(Formats::default()).video, "{preset:?}");
    }
    assert!(!Preset::Lossless.formats(CLIENT).video);
}

#[test]
fn ra_069_a_client_without_jpeg_gets_none_from_any_preset() {
    let png_only = Formats::default();
    for preset in [
        Preset::Low,
        Preset::Balanced,
        Preset::Sharp,
        Preset::Lossless,
    ] {
        assert!(!preset.formats(png_only).jpeg, "{preset:?}");
    }
}

#[test]
fn ra_069_low_sends_at_most_15_frames_each_second_and_the_others_keep_the_limit() {
    let base = Pace::default();
    assert_eq!(
        Preset::Low.pace(base).least_interval,
        Duration::from_millis(66)
    );
    assert_eq!(Preset::Low.pace(base).most_unanswered, base.most_unanswered);
    for preset in [Preset::Balanced, Preset::Sharp, Preset::Lossless] {
        assert_eq!(preset.pace(base), base, "{preset:?}");
    }
    let slower = Pace {
        least_interval: Duration::from_millis(100),
        ..base
    };
    assert_eq!(Preset::Low.pace(slower), slower);
}

#[test]
fn ra_069_the_hub_names_each_preset_and_empty_is_balanced() {
    for (name, preset) in [
        ("low", Preset::Low),
        ("", Preset::Balanced),
        ("balanced", Preset::Balanced),
        ("sharp", Preset::Sharp),
        ("lossless", Preset::Lossless),
    ] {
        assert_eq!(Preset::named(name), Some(preset), "{name}");
    }
    assert_eq!(Preset::named("Low"), None);
}

#[test]
fn ra_069_low_draws_no_effect_and_lossless_draws_each() {
    assert!(effects(Preset::Low).contains(
        PerformanceFlags::DISABLE_WALLPAPER
            | PerformanceFlags::DISABLE_THEMING
            | PerformanceFlags::DISABLE_MENUANIMATIONS
    ));
    assert!(!effects(Preset::Low).contains(PerformanceFlags::ENABLE_FONT_SMOOTHING));
    assert_eq!(effects(Preset::Balanced), PerformanceFlags::default());
    assert!(effects(Preset::Sharp).contains(PerformanceFlags::ENABLE_FONT_SMOOTHING));
    assert!(effects(Preset::Sharp).contains(PerformanceFlags::DISABLE_WALLPAPER));
    assert_eq!(
        effects(Preset::Lossless),
        PerformanceFlags::ENABLE_FONT_SMOOTHING | PerformanceFlags::ENABLE_DESKTOP_COMPOSITION
    );
}
