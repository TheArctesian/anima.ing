//! The test device as a program, for the bench of the gateway (`quality/src/bench/gateway`): it writes its address, and
//! paints its whole screen in blocks of many colours for each client that signs in.

use anima_gateway::screen::Area;
use rdp_test_device::{Device, Offered, Seen, Setup};

const SIZE: (u16, u16) = (1920, 1080);
const BLOCKS: (usize, usize) = (16, 9);

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let mut device = Device::start(Setup {
        size: SIZE,
        offered: Offered::Nla {
            username: "bench",
            password: "bench-pw",
        },
    });
    println!("{}", device.address);
    let (width, height) = (
        usize::from(SIZE.0) / BLOCKS.0,
        usize::from(SIZE.1) / BLOCKS.1,
    );
    loop {
        // The lock keys are the first thing a client sends once its session is active.
        if !matches!(device.next().await, Seen::Locks(_)) {
            continue;
        }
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
}
