//! The test device as a program, for the bench of the gateway (`quality/src/bench/gateway`): it writes its address, and
//! paints its whole screen in blocks of many colours for each client that signs in. Then it answers keys: `a` draws one
//! letter, `b` shows another desktop on the whole screen, and `c` changes the size of the screen.
//! With `--clipboard` it takes each text of the client and writes `pasted` and its bytes; `d` offers that text back, after a line `offered`.

use anima_gateway::rdp::KeyEvent;
use anima_gateway::screen::Area;
use rdp_test_device::{Device, Offered, Seen, Setup, compressed};

const SIZE: (u16, u16) = (1920, 1080);
const SMALLER: (u16, u16) = (1280, 720);
const BLOCKS: (usize, usize) = (16, 9);
/// The keys `a`, `b`, `c` and `d` on a US keyboard, as scan codes.
const LETTER: u8 = 0x1e;
const DESKTOP: u8 = 0x30;
const RESIZE: u8 = 0x2e;
const COPY: u8 = 0x20;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    // Made before the first key, so that the device's own work is not in the times.
    let desktops = [0, 1].map(|which| desktop(SIZE, which));
    let smaller = desktop(SMALLER, 0);
    let setup = Setup {
        size: SIZE,
        offered: Offered::Nla {
            username: "bench",
            password: "bench-pw",
        },
    };
    let mut device = if std::env::args().any(|arg| arg == "--clipboard") {
        Device::start_with_clipboard(setup)
    } else {
        Device::start(setup)
    };
    println!("{}", device.address);
    let (mut letters, mut shown, mut full_size) = (0, 0, true);
    loop {
        match device.next().await {
            // The lock keys are the first thing a client sends once its session is active.
            Seen::Locks(_) => paint_blocks(&mut device).await,
            Seen::Copied(text) => println!("pasted {}", text.len()),
            Seen::Key(KeyEvent::Scancode {
                code,
                pressed: true,
                ..
            }) => match code {
                LETTER => {
                    device.show(letter(letters)).await;
                    letters += 1;
                }
                DESKTOP => {
                    shown += 1;
                    device.show(desktops[shown % 2].clone()).await;
                }
                RESIZE => {
                    full_size = !full_size;
                    let ((width, height), picture) = if full_size {
                        (SIZE, &desktops[0])
                    } else {
                        (SMALLER, &smaller)
                    };
                    device.resize(width, height).await;
                    device.show(picture.clone()).await;
                }
                COPY => {
                    println!("offered");
                    device.offer_text().await;
                }
                _ => {}
            },
            _ => {}
        }
    }
}

async fn paint_blocks(device: &mut Device) {
    let (width, height) = (
        usize::from(SIZE.0) / BLOCKS.0,
        usize::from(SIZE.1) / BLOCKS.1,
    );
    for (block, shade) in (0..BLOCKS.0 * BLOCKS.1).zip((40..=u8::MAX).cycle()) {
        let area = Area {
            x: block % BLOCKS.0 * width,
            y: block / BLOCKS.0 * height,
            width,
            height,
        };
        device
            .paint(area, [shade, shade.rotate_left(3), shade.rotate_left(6)])
            .await;
    }
}

fn letter(typed: usize) -> Vec<u8> {
    let area = Area {
        x: 320 + typed % 100 * 8,
        y: 480,
        width: 8,
        height: 16,
    };
    compressed(area, |x, y| ink(x + typed * 5, y, 250))
}

/// Windows of text on shaded paper, on a shaded wall: more than 256 colours. Each pixel differs between two desktops.
fn desktop((width, height): (u16, u16), which: usize) -> Vec<u8> {
    let area = Area {
        x: 0,
        y: 0,
        width: usize::from(width),
        height: usize::from(height),
    };
    compressed(area, |x, y| {
        let (left, top) = (x % 960, y % 540);
        if left < 12 || top < 12 {
            return [30 + which * 24, 60 + y / 12, 140 - which * 24].map(level);
        }
        if top < 44 {
            return [
                200 - which * 24 + top,
                206 - top / 2 - which,
                214 + top / 2 - which,
            ]
            .map(level);
        }
        ink(x, y + which * 720, 252 - which * 6 - top / 30)
    })
}

/// A pixel of a line of text of 18 pixels, on paper of one grey level.
fn ink(x: usize, y: usize, paper: usize) -> [u8; 3] {
    let in_word = grain(x / 8, y / 18) > 40 && x % 8 < 7 && (3..15).contains(&(y % 18));
    let dark = if in_word { grain(x, y) } else { 0 };
    let shade = if dark < 130 {
        paper
    } else {
        paper * (255 - dark) / 140 + 20
    };
    [shade, shade, shade.saturating_sub(4)].map(level)
}

fn level(value: usize) -> u8 {
    u8::try_from(value).unwrap_or(u8::MAX)
}

/// A repeatable number from 0 to 255 for one place.
fn grain(x: usize, y: usize) -> usize {
    let mixed = (x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663)).wrapping_mul(0x9e37_79b1);
    (mixed >> 13) & 0xff
}
