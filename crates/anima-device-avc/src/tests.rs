use daemon_core::device_screen::avcc::Packet;

use super::{EncodeError, Encoder, Frame};

fn png(width: u32, height: u32, value: u8) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(png::ColorType::Rgb);
    let mut write = encoder.write_header().unwrap();
    write
        .write_image_data(&vec![value; (width * height * 3) as usize])
        .unwrap();
    write.finish().unwrap();
    bytes
}

fn packet(tag: u8, bytes: &[u8]) -> Vec<u8> {
    let mut wire = u32::try_from(bytes.len() + 1)
        .unwrap()
        .to_be_bytes()
        .to_vec();
    wire.push(tag);
    wire.extend_from_slice(bytes);
    wire
}

fn key(frame: Frame) {
    assert!(frame.key);
    let configuration = frame.configuration.unwrap();
    assert_eq!(
        Packet::decode(&packet(1, &configuration)),
        Ok(Packet::Configuration(&configuration))
    );
    assert_eq!(
        Packet::decode(&packet(2, &frame.picture)),
        Ok(Packet::KeyFrame(&frame.picture))
    );
}

#[test]
fn th142_videotoolbox_emits_configuration_key_delta_and_forced_key() {
    let mut encoder = Encoder::new(95, 65).unwrap();
    assert_eq!(encoder.dimensions(), (96, 66));
    key(encoder.encode_png(&png(95, 65, 44), true).unwrap());
    let delta = encoder.encode_png(&png(95, 65, 85), false).unwrap();
    assert!(!delta.key && delta.configuration.is_none());
    assert_eq!(
        Packet::decode(&packet(3, &delta.picture)),
        Ok(Packet::DeltaFrame(&delta.picture))
    );
    key(encoder.encode_png(&png(95, 65, 121), true).unwrap());
}

#[test]
fn th142_codec_refuses_unbounded_or_mismatched_images() {
    assert_eq!(Encoder::new(1281, 2).err(), Some(EncodeError::Image));
    let mut encoder = Encoder::new(96, 64).unwrap();
    assert_eq!(
        encoder.encode_png(b"not png", true).unwrap_err(),
        EncodeError::Image
    );
    assert_eq!(
        encoder.encode_png(&png(95, 64, 121), true).unwrap_err(),
        EncodeError::Incomplete
    );
    key(encoder.encode_png(&png(96, 64, 97), true).unwrap());
}
