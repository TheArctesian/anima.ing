//! Updates as a server sends them to a client of 32 bits a pixel: tiles in RDP 6.0 bitmap compression (MS-RDPEGDI 2.2.2.5.1).

use anima_gateway::screen::Area;
use ironrdp_core::encode_vec;
use ironrdp_graphics::rdp6::{BitmapStreamEncoder, RgbChannels};
use ironrdp_pdu::bitmap::{BitmapData, BitmapUpdateData, Compression};
use ironrdp_pdu::geometry::InclusiveRectangle;

use super::screen::{MOST_BYTES, fast_path, wire};

const TILE: usize = 64;

/// The updates that draw `area`, with the colour (red, green, blue) that `colour` gives each pixel of the screen.
///
/// # Panics
/// When a pixel is not a screen coordinate.
#[must_use]
pub fn compressed(area: Area, colour: impl Fn(usize, usize) -> [u8; 3]) -> Vec<u8> {
    let mut updates = Vec::new();
    let mut waiting: Vec<(Area, Vec<u8>)> = Vec::new();
    let mut bytes = 0;
    for y in (area.y..area.y + area.height).step_by(TILE) {
        for x in (area.x..area.x + area.width).step_by(TILE) {
            let tile = Area {
                x,
                y,
                width: TILE.min(area.x + area.width - x),
                height: TILE.min(area.y + area.height - y),
            };
            let packed = pack(tile, &colour);
            if bytes + packed.len() > MOST_BYTES {
                updates.extend(update(&std::mem::take(&mut waiting)));
                bytes = 0;
            }
            bytes += packed.len();
            waiting.push((tile, packed));
        }
    }
    updates.extend(update(&waiting));
    updates
}

/// The stream holds the rows from the bottom up.
fn pack(tile: Area, colour: &impl Fn(usize, usize) -> [u8; 3]) -> Vec<u8> {
    let pixels: Vec<u8> = (tile.y..tile.y + tile.height)
        .rev()
        .flat_map(|y| (tile.x..tile.x + tile.width).map(move |x| (x, y)))
        .flat_map(|(x, y)| colour(x, y))
        .collect();
    let mut packed = vec![0; pixels.len() * 2 + 1];
    let length = BitmapStreamEncoder::new(tile.width, tile.height)
        .encode_bitmap::<RgbChannels>(&pixels, &mut packed, true)
        .expect("a tile in twice its bytes");
    packed.truncate(length);
    packed
}

fn update(tiles: &[(Area, Vec<u8>)]) -> Vec<u8> {
    let rectangles = tiles
        .iter()
        .map(|(tile, packed)| BitmapData {
            rectangle: InclusiveRectangle {
                left: wire(tile.x),
                top: wire(tile.y),
                right: wire(tile.x + tile.width - 1),
                bottom: wire(tile.y + tile.height - 1),
            },
            width: wire(tile.width),
            height: wire(tile.height),
            bits_per_pixel: 32,
            compression_flags: Compression::BITMAP_COMPRESSION
                | Compression::NO_BITMAP_COMPRESSION_HDR,
            compressed_data_header: None,
            bitmap_data: packed,
        })
        .collect();
    fast_path(&encode_vec(&BitmapUpdateData { rectangles }).expect("a bitmap update"))
}
