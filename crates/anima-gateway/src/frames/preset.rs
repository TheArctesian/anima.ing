//! The quality preset of a session (RA-069): how its pictures trade sharpness for bytes.

use std::time::Duration;

use super::{Formats, Pace};

/// The JPEG quality of Balanced: text edges stay readable and a photograph is about a third of its PNG.
const BALANCED_JPEG: u8 = 80;
/// Low: a photograph is about a sixth of its PNG, and text in it shows its blocks.
const LOW_JPEG: u8 = 40;
/// Sharp: close to the PNG to the eye, at about half its bytes.
const SHARP_JPEG: u8 = 92;
/// The highest rate of a session with video, in bits each second. Low is for a path that costs money; above the
/// others the picture does not get better to the eye.
const LOW_RATE: u32 = 1_500_000;
const BALANCED_RATE: u32 = 16_000_000;
const SHARP_RATE: u32 = 40_000_000;
/// Low sends at most 15 frames each second.
const LOW_LEAST_INTERVAL: Duration = Duration::from_millis(66);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Preset {
    Low,
    #[default]
    Balanced,
    Sharp,
    Lossless,
}

impl Preset {
    /// The preset by the hub's name (K4 Sections 3 and 4); empty, from a hub before R-911, is Balanced.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "low" => Some(Self::Low),
            "" | "balanced" => Some(Self::Balanced),
            "sharp" => Some(Self::Sharp),
            "lossless" => Some(Self::Lossless),
            _ => None,
        }
    }

    /// The JPEG quality, or `None` when every picture is lossless.
    #[must_use]
    pub const fn jpeg_quality(self) -> Option<u8> {
        match self {
            Self::Low => Some(LOW_JPEG),
            Self::Balanced => Some(BALANCED_JPEG),
            Self::Sharp => Some(SHARP_JPEG),
            Self::Lossless => None,
        }
    }

    /// The formats of the pictures: what the client draws, narrowed by the preset.
    #[must_use]
    pub const fn formats(self, client: Formats) -> Formats {
        match self.jpeg_quality() {
            Some(quality) => Formats {
                jpeg_quality: quality,
                ..client
            },
            None => Formats {
                jpeg: false,
                video: false,
                ..client
            },
        }
    }

    /// The highest rate of the pictures and the video together, in bits each second (DRS-005).
    #[must_use]
    pub const fn most_rate(self) -> u32 {
        match self {
            Self::Low => LOW_RATE,
            Self::Balanced => BALANCED_RATE,
            Self::Sharp | Self::Lossless => SHARP_RATE,
        }
    }

    /// The limits of the frames: Low halves the frame rate of the gateway's own limit.
    #[must_use]
    pub fn pace(self, base: Pace) -> Pace {
        match self {
            Self::Low => Pace {
                least_interval: base.least_interval.max(LOW_LEAST_INTERVAL),
                ..base
            },
            Self::Balanced | Self::Sharp | Self::Lossless => base,
        }
    }
}

impl Default for Formats {
    /// PNG only, until the client's `image` and `video` instructions list more.
    fn default() -> Self {
        Self {
            jpeg: false,
            jpeg_quality: BALANCED_JPEG,
            video: false,
        }
    }
}
