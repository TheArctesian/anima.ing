//! Normalize bounded Android SDK Annex B recordings into K4 AVCC packets.

mod sps;

use std::num::NonZeroU16;

use bytes::Bytes;
use daemon_core::device_screen::avcc::{MAX_MESSAGE_BYTES, Packet, Sequence};
use tokio::time::{Instant, timeout_at};

use super::{AndroidDisplayRotation, EmulatorError, EmulatorLeases, LeaseKey, Stage, screenshot};

const MAX_NALS: usize = 1024;
const CONFIGURATION: u8 = 1;
const KEY_FRAME: u8 = 2;
const DELTA_FRAME: u8 = 3;

#[derive(Debug)]
pub struct AndroidAvccBatch {
    pub width: NonZeroU16,
    pub height: NonZeroU16,
    pub rotation: Option<AndroidDisplayRotation>,
    pub packets: Vec<Bytes>,
}

impl EmulatorLeases {
    /// Collects one short, read-only recording from the running owned AVD. The caller holds
    /// a current K4 viewing permit and must recheck it before publishing the returned packets.
    ///
    /// # Errors
    /// Refuses stale scopes, unowned processes, expired permits, and undecodable recordings.
    pub async fn capture_avcc(
        &mut self,
        lease: LeaseKey,
        authority_until: Instant,
    ) -> Result<AndroidAvccBatch, EmulatorError> {
        let deadline = screenshot::deadline(authority_until).ok_or(EmulatorError::Ended)?;
        let entry = self.journal.exact(lease)?;
        if !matches!(entry.stage, Stage::Ready { .. }) {
            return Err(EmulatorError::Ended);
        }
        let scope = self.journal.scope(&entry)?;
        let binding = entry.binding.ok_or(EmulatorError::Ownership)?;
        scope.verify_bound(binding)?;
        let owned = self
            .running
            .get_mut(&lease.lease)
            .ok_or(EmulatorError::Unconfirmed)?;
        timeout_at(deadline, async {
            let (recording, rotation) = self.sdk.capture_video(&scope, owned).await?;
            let mut batch = tokio::task::spawn_blocking(move || normalize(&recording))
                .await
                .map_err(|_| EmulatorError::Tool)??;
            scope.verify_bound(binding)?;
            if Instant::now() >= deadline {
                return Err(EmulatorError::Unconfirmed);
            }
            batch.rotation = rotation;
            Ok(batch)
        })
        .await
        .map_err(|_| EmulatorError::Unconfirmed)?
    }
}

fn normalize(mut input: &[u8]) -> Result<AndroidAvccBatch, EmulatorError> {
    if input.len() > MAX_MESSAGE_BYTES {
        return Err(EmulatorError::Tool);
    }
    let start = delimiter(input).ok_or(EmulatorError::Tool)?;
    if !input[..start].iter().all(|byte| *byte == 0) {
        return Err(EmulatorError::Tool);
    }
    input = &input[start + 3..];
    let mut stream = Recording::default();
    for _ in 0..MAX_NALS {
        let next = delimiter(input);
        let (unit, remaining) = input.split_at(next.unwrap_or(input.len()));
        let size = unit
            .iter()
            .rposition(|byte| *byte != 0)
            .ok_or(EmulatorError::Tool)?
            + 1;
        stream.push(&unit[..size])?;
        if next.is_none() {
            return stream.finish();
        }
        input = &remaining[3..];
    }
    Err(EmulatorError::Tool)
}

fn delimiter(bytes: &[u8]) -> Option<usize> {
    bytes.windows(3).position(|window| window == [0, 0, 1])
}

#[derive(Default)]
struct Recording<'a> {
    sequence: Sequence,
    parameter_sets: (Option<&'a [u8]>, Option<&'a [u8]>),
    picture: Vec<u8>,
    picture_tag: Option<u8>,
    packets: Vec<Bytes>,
}

impl<'a> Recording<'a> {
    fn push(&mut self, unit: &'a [u8]) -> Result<(), EmulatorError> {
        if unit[0] & 0x80 != 0 {
            return Err(EmulatorError::Tool);
        }
        match unit[0] & 0x1f {
            7 => remember(&mut self.parameter_sets.0, unit),
            8 => remember(&mut self.parameter_sets.1, unit),
            9 => self.flush_picture(),
            1 => self.push_slice(DELTA_FRAME, unit),
            5 => self.push_slice(KEY_FRAME, unit),
            6 | 10..=12 => Ok(()),
            _ => Err(EmulatorError::Tool),
        }
    }

    fn push_slice(&mut self, tag: u8, unit: &[u8]) -> Result<(), EmulatorError> {
        // first_mb_in_slice is an unsigned Exp-Golomb value. A leading one encodes zero.
        let starts_picture = unit.get(1).ok_or(EmulatorError::Tool)? & 0x80 != 0;
        if starts_picture {
            self.flush_picture()?;
            self.picture_tag = Some(tag);
        }
        if self.picture_tag != Some(tag)
            || self.parameter_sets.0.is_none()
            || self.parameter_sets.1.is_none()
        {
            return Err(EmulatorError::Tool);
        }
        let length = u32::try_from(unit.len()).map_err(|_| EmulatorError::Tool)?;
        self.picture.extend_from_slice(&length.to_be_bytes());
        self.picture.extend_from_slice(unit);
        Ok(())
    }

    fn flush_picture(&mut self) -> Result<(), EmulatorError> {
        let Some(tag) = self.picture_tag.take() else {
            return Ok(());
        };
        if self.packets.is_empty() {
            let (Some(sps), Some(pps)) = self.parameter_sets else {
                return Err(EmulatorError::Tool);
            };
            let config = configuration(sps, pps)?;
            self.packet(CONFIGURATION, &config)?;
        }
        let picture = std::mem::take(&mut self.picture);
        self.packet(tag, &picture)
    }

    fn packet(&mut self, tag: u8, payload: &[u8]) -> Result<(), EmulatorError> {
        if payload.len() > Packet::MAX_PAYLOAD {
            return Err(EmulatorError::Tool);
        }
        let length = u32::try_from(payload.len() + 1).map_err(|_| EmulatorError::Tool)?;
        let mut envelope = Vec::with_capacity(payload.len() + 5);
        envelope.extend_from_slice(&length.to_be_bytes());
        envelope.push(tag);
        envelope.extend_from_slice(payload);
        let packet = Packet::decode(&envelope).map_err(|_| EmulatorError::Tool)?;
        if !self.sequence.admits(packet) {
            return Err(EmulatorError::Tool);
        }
        self.packets.push(envelope.into());
        Ok(())
    }

    fn finish(mut self) -> Result<AndroidAvccBatch, EmulatorError> {
        self.flush_picture()?;
        if self.sequence != Sequence::Decoding {
            return Err(EmulatorError::Tool);
        }
        let (width, height) = self
            .parameter_sets
            .0
            .and_then(sps::dimensions)
            .ok_or(EmulatorError::Tool)?;
        Ok(AndroidAvccBatch {
            width,
            height,
            rotation: None,
            packets: self.packets,
        })
    }
}

fn remember<'a>(slot: &mut Option<&'a [u8]>, unit: &'a [u8]) -> Result<(), EmulatorError> {
    if slot.is_some_and(|previous| previous != unit) {
        return Err(EmulatorError::Tool);
    }
    *slot = Some(unit);
    Ok(())
}

fn configuration(sps: &[u8], pps: &[u8]) -> Result<Vec<u8>, EmulatorError> {
    let [_, profile, compatibility, level, ..] = *sps else {
        return Err(EmulatorError::Tool);
    };
    let sps_length = u16::try_from(sps.len()).map_err(|_| EmulatorError::Tool)?;
    let pps_length = u16::try_from(pps.len()).map_err(|_| EmulatorError::Tool)?;
    if pps.len() < 2 || sps.len() + pps.len() > 16 * 1024 - 11 {
        return Err(EmulatorError::Tool);
    }
    let mut config = vec![1, profile, compatibility, level, 0xff, 0xe1];
    config.extend_from_slice(&sps_length.to_be_bytes());
    config.extend_from_slice(sps);
    config.push(1);
    config.extend_from_slice(&pps_length.to_be_bytes());
    config.extend_from_slice(pps);
    Ok(config)
}

#[cfg(test)]
mod tests;
