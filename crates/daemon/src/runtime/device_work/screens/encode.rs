#[cfg(target_os = "macos")]
mod ios;

use std::time::{Duration, Instant};

use bytes::Bytes;
use daemon_core::device_screen::{Display, FrameReference, Orientation, ScreenFrame, avcc::Packet};
#[cfg(target_os = "macos")]
pub(super) use ios::Pictures;
use uuid::Uuid;

use crate::device_leases::android::{AndroidAvccBatch, AndroidDisplayRotation};

const OBSERVATION_WINDOW: Duration = Duration::from_secs(25);

pub(super) struct Pixels {
    pub(super) display: Display,
    pub(super) config: Option<Bytes>,
    pub(super) picture: Bytes,
    pub(super) key: bool,
}

pub(super) fn emulator(batch: AndroidAvccBatch) -> Option<Pixels> {
    let rotation = batch.rotation?;
    let orientation = android_orientation(rotation, batch.width.get(), batch.height.get())?;
    let display = Display {
        width: batch.width,
        height: batch.height,
        orientation,
    };
    let mut packets = batch.packets.into_iter();
    let config = packets.next()?;
    let picture = packets.next()?;
    if !matches!(Packet::decode(&config), Ok(Packet::Configuration(_)))
        || !matches!(Packet::decode(&picture), Ok(Packet::KeyFrame(_)))
    {
        return None;
    }
    Some(Pixels {
        display,
        config: Some(config),
        picture,
        key: true,
    })
}

fn android_orientation(
    rotation: AndroidDisplayRotation,
    width: u16,
    height: u16,
) -> Option<Orientation> {
    use AndroidDisplayRotation::{Degrees0, Degrees90, Degrees180, Degrees270};
    if width == height {
        return None;
    }
    let sideways = matches!(rotation, Degrees90 | Degrees270);
    let native_landscape = (width > height) != sideways;
    Some(match (rotation, native_landscape) {
        (Degrees0, false) | (Degrees270, true) => Orientation::Portrait,
        (Degrees90, false) | (Degrees0, true) => Orientation::LandscapeLeft,
        (Degrees180, false) | (Degrees90, true) => Orientation::PortraitUpsideDown,
        (Degrees270, false) | (Degrees180, true) => Orientation::LandscapeRight,
    })
}

pub(super) struct Observation {
    id: Uuid,
    began: Instant,
    display: Option<Display>,
    number: u64,
}

impl Default for Observation {
    fn default() -> Self {
        Self {
            id: Uuid::now_v7(),
            began: Instant::now(),
            display: None,
            number: 0,
        }
    }
}

impl Observation {
    pub(super) fn frame(
        &mut self,
        generation: std::num::NonZeroU32,
        display: Display,
    ) -> Option<ScreenFrame> {
        let now = Instant::now();
        if self.display != Some(display) || now.duration_since(self.began) >= OBSERVATION_WINDOW {
            self.id = Uuid::now_v7();
            self.began = now;
            self.display = Some(display);
        }
        self.number = self.number.checked_add(1)?;
        Some(ScreenFrame {
            reference: FrameReference {
                observation: self.id,
                generation,
                number: self.number,
            },
            display,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU16;

    use super::*;

    const CONFIG: &[u8] = &[0, 0, 0, 8, 1, 1, 66, 0, 30, 0xff, 0, 0];
    const KEY: &[u8] = &[0, 0, 0, 7, 2, 0, 0, 0, 2, 0x65, 0x80];

    fn batch(rotation: Option<AndroidDisplayRotation>) -> AndroidAvccBatch {
        AndroidAvccBatch {
            width: NonZeroU16::new(720).unwrap(),
            height: NonZeroU16::new(1280).unwrap(),
            rotation,
            packets: vec![Bytes::from_static(CONFIG), Bytes::from_static(KEY)],
        }
    }

    #[test]
    fn emulator_preview_uses_the_observed_rotation_and_exact_keyframe() {
        let frame = emulator(batch(Some(AndroidDisplayRotation::Degrees180))).unwrap();
        assert_eq!(frame.display.orientation, Orientation::PortraitUpsideDown);
        assert_eq!(
            (frame.display.width.get(), frame.display.height.get()),
            (720, 1280)
        );
        assert_eq!(frame.picture.as_ref(), KEY);
        assert_eq!(frame.config.unwrap().as_ref(), CONFIG);
        assert!(emulator(batch(None)).is_none());
    }
}
