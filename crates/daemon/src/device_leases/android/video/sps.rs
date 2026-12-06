//! Visible dimensions from the sequence parameter set (ITU-T H.264 §7.4.2.1.1).

use std::num::NonZeroU16;

const MAX_SIDE: u32 = 8192;
const MAX_PARAMETER_SET: usize = 16 * 1024;

pub(super) fn dimensions(nal: &[u8]) -> Option<(NonZeroU16, NonZeroU16)> {
    if nal.len() > MAX_PARAMETER_SET {
        return None;
    }
    let [header, profile, flags, _, encoded @ ..] = nal else {
        return None;
    };
    if header & 0x9f != 7 || flags & 3 != 0 {
        return None;
    }
    let rbsp = unescape(encoded)?;
    let mut bits = Bits::new(&rbsp);
    if bits.ue()? > 31 {
        return None;
    }
    let chroma = match profile {
        66 | 77 | 88 => 1,
        44 | 83 | 86 | 100 | 110 | 118 | 122 | 128 | 134 | 135 | 138 | 139 | 144 | 244 => {
            chroma_format(&mut bits)?
        }
        _ => return None,
    };
    if bits.ue()? > 12 {
        return None;
    }
    order_count(&mut bits)?;
    bits.ue()?; // max_num_ref_frames
    bits.bit()?; // gaps_in_frame_num_value_allowed_flag
    picture_rectangle(&mut bits, chroma)
}

fn picture_rectangle(bits: &mut Bits<'_>, chroma: u32) -> Option<(NonZeroU16, NonZeroU16)> {
    let columns = bits.ue()?.checked_add(1)?;
    let rows = bits.ue()?.checked_add(1)?;
    let field_height = if bits.bit()? {
        1
    } else {
        bits.bit()?; // mb_adaptive_frame_field_flag
        2
    };
    bits.bit()?; // direct_8x8_inference_flag
    let (width, height) = (
        columns.checked_mul(16)?,
        rows.checked_mul(16 * field_height)?,
    );
    if width > MAX_SIDE || height > MAX_SIDE {
        return None;
    }
    let (width, height) = visible_rectangle(bits, (width, height), chroma, field_height)?;
    // VUI does not change the coded pixel rectangle. The video decoder validates its syntax.
    let vui_present = bits.bit()?;
    if !bits.bit()? && !vui_present {
        return None;
    }
    Some((
        NonZeroU16::new(u16::try_from(width).ok()?)?,
        NonZeroU16::new(u16::try_from(height).ok()?)?,
    ))
}

fn visible_rectangle(
    bits: &mut Bits<'_>,
    (width, height): (u32, u32),
    chroma: u32,
    field_height: u32,
) -> Option<(u32, u32)> {
    if !bits.bit()? {
        return Some((width, height));
    }
    let horizontal = if matches!(chroma, 1 | 2) { 2 } else { 1 };
    let vertical = (if chroma == 1 { 2 } else { 1 }) * field_height;
    Some((
        cropped(width, bits.ue()?, bits.ue()?, horizontal)?,
        cropped(height, bits.ue()?, bits.ue()?, vertical)?,
    ))
}

fn cropped(side: u32, before: u32, after: u32, unit: u32) -> Option<u32> {
    side.checked_sub(before.checked_add(after)?.checked_mul(unit)?)
}

fn unescape(encoded: &[u8]) -> Option<Vec<u8>> {
    let mut rbsp = Vec::with_capacity(encoded.len());
    let mut zeros = 0;
    for (index, &byte) in encoded.iter().enumerate() {
        if zeros == 2 {
            match byte {
                3 if encoded.get(index + 1).is_some_and(|next| *next <= 3) => {
                    zeros = 0;
                    continue;
                }
                0..=3 => return None,
                _ => {}
            }
        }
        zeros = if byte == 0 { zeros + 1 } else { 0 };
        rbsp.push(byte);
    }
    Some(rbsp)
}

fn chroma_format(bits: &mut Bits<'_>) -> Option<u32> {
    let chroma = bits.ue()?;
    if chroma > 3 {
        return None;
    }
    let separate = chroma == 3 && bits.bit()?;
    if bits.ue()? > 6 || bits.ue()? > 6 {
        return None;
    }
    bits.bit()?; // qpprime_y_zero_transform_bypass_flag
    if bits.bit()? {
        for index in 0..if chroma == 3 { 12 } else { 8 } {
            if bits.bit()? {
                scaling_list(bits, if index < 6 { 16 } else { 64 })?;
            }
        }
    }
    Some(if separate { 0 } else { chroma })
}

fn scaling_list(bits: &mut Bits<'_>, size: usize) -> Option<()> {
    let (mut last, mut next) = (8_i32, 8_i32);
    for _ in 0..size {
        if next != 0 {
            let value = bits.ue()?;
            let signed = i32::try_from(value.div_ceil(2)).ok()?;
            let delta = if value.is_multiple_of(2) {
                -signed
            } else {
                signed
            };
            next = (last + delta.rem_euclid(256)).rem_euclid(256);
        }
        if next != 0 {
            last = next;
        }
    }
    Some(())
}

fn order_count(bits: &mut Bits<'_>) -> Option<()> {
    match bits.ue()? {
        0 if bits.ue()? <= 12 => Some(()),
        1 => {
            bits.bit()?;
            bits.ue()?; // offset_for_non_ref_pic, signed code
            bits.ue()?; // offset_for_top_to_bottom_field, signed code
            let cycle = bits.ue()?;
            if cycle > 255 {
                return None;
            }
            for _ in 0..cycle {
                bits.ue()?; // offset_for_ref_frame, signed code
            }
            Some(())
        }
        2 => Some(()),
        _ => None,
    }
}

struct Bits<'a> {
    data: &'a [u8],
    offset: usize,
}

impl<'a> Bits<'a> {
    const fn new(data: &'a [u8]) -> Self {
        Self { data, offset: 0 }
    }

    fn bit(&mut self) -> Option<bool> {
        let byte = *self.data.get(self.offset / 8)?;
        let value = byte & (0x80 >> (self.offset % 8)) != 0;
        self.offset += 1;
        Some(value)
    }

    fn ue(&mut self) -> Option<u32> {
        let mut leading = 0;
        while !self.bit()? {
            leading += 1;
            if leading >= u32::BITS {
                return None;
            }
        }
        let mut value = 1;
        for _ in 0..leading {
            value = (value << 1) | u32::from(self.bit()?);
        }
        Some(value - 1)
    }
}
