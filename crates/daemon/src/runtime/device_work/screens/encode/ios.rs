use std::num::NonZeroU16;

use anima_device_avc::{Encoder, Frame};
use bytes::Bytes;
use daemon_core::device_screen::{
    Display, Orientation,
    avcc::{Packet, Refused},
};
use tokio::sync::{mpsc, oneshot};

use super::Pixels;
use crate::device_leases::ios::SimulatorScreenshot;

struct Request {
    image: SimulatorScreenshot,
    force_key: bool,
    reply: oneshot::Sender<Option<Pixels>>,
}

pub(in crate::runtime::device_work::screens) struct Pictures(mpsc::Sender<Request>);

impl Pictures {
    pub(in crate::runtime::device_work::screens) fn open() -> Self {
        let (send, mut requests) = mpsc::channel::<Request>(1);
        tokio::task::spawn_blocking(move || {
            let mut encoder = None;
            while let Some(request) = requests.blocking_recv() {
                let picture = encode(&mut encoder, &request.image, request.force_key);
                if request.reply.send(picture).is_err() {
                    break;
                }
            }
        });
        Self(send)
    }

    pub(in crate::runtime::device_work::screens) async fn encode(
        &self,
        image: SimulatorScreenshot,
        force_key: bool,
    ) -> Option<Pixels> {
        let (reply, result) = oneshot::channel();
        self.0
            .send(Request {
                image,
                force_key,
                reply,
            })
            .await
            .ok()?;
        result.await.ok().flatten()
    }
}

fn encode(
    encoder: &mut Option<((u32, u32), Encoder)>,
    image: &SimulatorScreenshot,
    force_key: bool,
) -> Option<Pixels> {
    let input = (image.width, image.height);
    let changed = encoder.as_ref().is_none_or(|(size, _)| *size != input);
    if changed {
        *encoder = Some((
            input,
            Encoder::new(input.0.try_into().ok()?, input.1.try_into().ok()?).ok()?,
        ));
    }
    let (_, encoder) = encoder.as_mut()?;
    let (width, height) = encoder.dimensions();
    let Frame {
        configuration,
        picture,
        key,
    } = encoder.encode_png(&image.png, changed || force_key).ok()?;
    let display = Display {
        width: NonZeroU16::new(width)?,
        height: NonZeroU16::new(height)?,
        orientation: if width > height {
            Orientation::LandscapeLeft
        } else {
            Orientation::Portrait
        },
    };
    let config = configuration
        .as_ref()
        .map(|data| envelope(1, data))
        .transpose()
        .ok()?;
    Some(Pixels {
        display,
        config,
        picture: envelope(if key { 2 } else { 3 }, &picture).ok()?,
        key,
    })
}

fn envelope(tag: u8, payload: &[u8]) -> Result<Bytes, Refused> {
    if payload.len() > Packet::MAX_PAYLOAD {
        return Err(Refused::Length);
    }
    let length = u32::try_from(payload.len() + 1).map_err(|_| Refused::Length)?;
    let mut wire = Vec::with_capacity(payload.len() + 5);
    wire.extend_from_slice(&length.to_be_bytes());
    wire.push(tag);
    wire.extend_from_slice(payload);
    Packet::decode(&wire)?;
    Ok(wire.into())
}
