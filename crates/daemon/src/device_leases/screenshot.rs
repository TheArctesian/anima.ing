//! Validate and normalize a bounded screenshot before it leaves the native adapter.

use std::io::Cursor;

use std::time::Duration;

use tokio::time::Instant;

pub(super) const MAX_BYTES: usize = 8 * 1024 * 1024;
const MAX_DECODE: usize = 32 * 1024 * 1024;
const MAX_PIXELS: u32 = 8 * 1024 * 1024;
const MAX_EDGE: u32 = 1280;

pub struct DeviceScreenshot {
    pub width: u32,
    pub height: u32,
    pub png: Vec<u8>,
}

pub(super) fn deadline(authority: Instant) -> Option<Instant> {
    let now = Instant::now();
    (authority > now).then(|| authority.min(now + Duration::from_secs(5)))
}

pub(super) fn decode(bytes: Vec<u8>) -> Option<DeviceScreenshot> {
    if bytes.len() > MAX_BYTES {
        return None;
    }
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_limits(png::Limits { bytes: MAX_DECODE });
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().ok()?;
    let header = reader.info();
    if header.animation_control().is_some()
        || header
            .width
            .checked_mul(header.height)
            .is_none_or(|pixels| pixels == 0 || pixels > MAX_PIXELS)
    {
        return None;
    }
    let size = reader
        .output_buffer_size()
        .filter(|size| *size <= MAX_DECODE)?;
    let mut source_pixels = vec![0; size];
    let frame = reader.next_frame(&mut source_pixels).ok()?;
    let (width, height) = fit(frame.width, frame.height);
    let color = frame.color_type;
    let pixels = resize(
        &source_pixels[..frame.buffer_size()],
        (frame.width, frame.height),
        (width, height),
        color.samples(),
    );
    let png = encode(&pixels, width, height, color)?;
    Some(DeviceScreenshot { width, height, png })
}

fn fit(width: u32, height: u32) -> (u32, u32) {
    let longest = width.max(height);
    if longest <= MAX_EDGE {
        return (width, height);
    }
    let scale = |side| {
        let scaled = u64::from(side) * u64::from(MAX_EDGE) / u64::from(longest);
        u32::try_from(scaled.max(1)).unwrap_or(MAX_EDGE)
    };
    (scale(width), scale(height))
}

fn resize(source: &[u8], from: (u32, u32), to: (u32, u32), samples: usize) -> Vec<u8> {
    if from == to {
        return source.to_vec();
    }
    let (width, height) = (from.0 as usize, from.1 as usize);
    let (scaled_width, scaled_height) = (to.0 as usize, to.1 as usize);
    let mut pixels = Vec::with_capacity(scaled_width * scaled_height * samples);
    for row in 0..scaled_height {
        let offset = row * height / scaled_height * width;
        for column in 0..scaled_width {
            let index = (offset + column * width / scaled_width) * samples;
            pixels.extend_from_slice(&source[index..index + samples]);
        }
    }
    pixels
}

fn encode(pixels: &[u8], width: u32, height: u32, color: png::ColorType) -> Option<Vec<u8>> {
    let mut png = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut png, width, height);
        encoder.set_color(color);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        let mut output = encoder.write_header().ok()?;
        output.write_image_data(pixels).ok()?;
        output.finish().ok()?;
    }
    if png.len() > MAX_BYTES {
        return None;
    }
    Some(png)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn th143_decoder_bounds_dimensions_and_refuses_invalid_png() {
        assert_eq!(fit(u32::MAX, 1), (1280, 1));
        assert!(decode(vec![0; 16]).is_none());
        assert!(decode(vec![0; MAX_BYTES + 1]).is_none());
        let frame = encode(&vec![45; 1600 * 800 * 3], 1600, 800, png::ColorType::Rgb).unwrap();
        let screenshot = decode(frame).unwrap();
        assert_eq!((screenshot.width, screenshot.height), (1280, 640));
        let checked = png::Decoder::new(Cursor::new(screenshot.png))
            .read_info()
            .unwrap();
        assert_eq!((checked.info().width, checked.info().height), (1280, 640));
    }
}
