//! A client that decodes video: large changes come as H.264, small ones and still ones as pictures (DRS-004, DRS-006).

use std::time::Duration;

use anima_gateway::screen::Area;
use anima_gateway::session::Settings;
use guac_protocol::Instruction;
use tokio::io::DuplexStream;
use tokio::time::{Instant, timeout};

use super::device::{ASKED_FOR_ALL, Device, SignIn, Tell};
use super::hub_side::{HubSide, session, values};
use super::{draw_frame, heard};
use crate::drawn::Drawn;
use crate::vnc::rfb;

const WIDTH: usize = 640;
const HEIGHT: usize = 480;
const WHOLE: Area = Area {
    x: 0,
    y: 0,
    width: WIDTH,
    height: HEIGHT,
};
const WAIT: Duration = Duration::from_secs(20);

/// Dots of two colours: exact as a PNG, and too many of them for the first rate.
fn dots(area: Area, seed: u32) -> Vec<u8> {
    let mut state = seed.wrapping_mul(2_654_435_761) | 1;
    (0..area.width * area.height)
        .flat_map(|at| {
            if at % 2 == 0 {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
            }
            if state & 0x100 == 0 {
                [20, 40, 90]
            } else {
                [220, 230, 240]
            }
        })
        .collect()
}

struct Open {
    device: Device,
    hub: HubSide<DuplexStream>,
    client: Drawn,
}

/// A session with a device of 640 by 480 that shows one colour.
async fn open(video: &'static [&'static str], extra: &[(&str, &str)]) -> Open {
    let device = Device::start(SignIn::None).await;
    let (mut hub, _served) = session(Settings::default());
    hub.video = video;
    hub.open("vnc", values(device.address, extra))
        .await
        .expect("ready");
    let mut open = Open {
        device,
        hub,
        client: Drawn::default(),
    };
    draw_frame(&mut open.hub, &mut open.client).await;
    open.resize(WIDTH, HEIGHT).await;
    open.show(WHOLE, &[60, 60, 60].repeat(WIDTH * HEIGHT)).await;
    open.draw_until(|client| {
        client.width == WIDTH && client.rgb == [60, 60, 60].repeat(WIDTH * HEIGHT)
    })
    .await;
    open.client = std::mem::take(&mut open.client).counted_from_here();
    open
}

impl Open {
    async fn tell(&self, bytes: Vec<u8>) {
        self.device
            .tell
            .send(Tell::Bytes(bytes))
            .await
            .expect("told");
    }

    /// The device answers the gateway's request for the whole new screen before anything that a test shows on it.
    async fn resize(&self, width: usize, height: usize) {
        let requests = |device: &Device| {
            let asked = device.asked();
            asked.iter().filter(|note| *note == ASKED_FOR_ALL).count()
        };
        let before = requests(&self.device);
        self.tell(rfb::update(&[rfb::desktop_size(width, height)]))
            .await;
        while requests(&self.device) == before {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }

    async fn show(&self, area: Area, rgb: &[u8]) {
        self.tell(rfb::update(&[rfb::raw(area, rgb)])).await;
    }

    async fn draw_until(&mut self, done: impl Fn(&Drawn) -> bool) {
        let drawing = async {
            while !done(&self.client) {
                draw_frame(&mut self.hub, &mut self.client).await;
            }
        };
        timeout(WAIT, drawing).await.expect("the client shows it");
    }

    fn count(&self, opcode: &str) -> usize {
        let opcodes = self.client.opcodes.iter();
        opcodes.filter(|drawn| *drawn == opcode).count()
    }
}

const H264: &[&str] = &["video/h264"];

fn mean_difference(a: &[u8], b: &[u8]) -> usize {
    assert_eq!(a.len(), b.len());
    let sum: usize = a
        .iter()
        .zip(b)
        .map(|(a, b)| usize::from(a.abs_diff(*b)))
        .sum();
    sum / a.len()
}

#[tokio::test]
async fn drs_004_a_large_change_comes_as_video_and_is_exact_when_it_is_still() {
    let mut open = open(H264, &[]).await;
    let dots = dots(WHOLE, 1);
    open.show(WHOLE, &dots).await;
    open.draw_until(|client| client.opcodes.iter().any(|drawn| drawn == "areas"))
        .await;
    assert_eq!(open.count("video"), 1);
    assert!(open.client.rgb != dots, "video is not exact");
    assert!(mean_difference(&open.client.rgb, &dots) < 60);

    open.draw_until(|client| client.rgb == dots).await;
    assert_eq!(open.count("video"), 1, "one stream for one size");
}

#[tokio::test]
async fn drs_004_a_small_change_is_a_picture_and_exact_at_once() {
    let mut open = open(H264, &[]).await;
    let word = Area {
        x: 100,
        y: 100,
        width: 90,
        height: 20,
    };
    open.show(word, &dots(word, 3)).await;
    draw_frame(&mut open.hub, &mut open.client).await;
    assert_eq!((open.count("areas"), open.count("img")), (0, 1));
    assert_eq!(
        open.client.rgb[(100 * WIDTH + 100) * 3..][..270],
        dots(word, 3)[..270]
    );
}

#[tokio::test]
async fn drs_004_a_client_that_cannot_decode_gets_pictures_and_so_does_lossless() {
    for (video, extra) in [
        (&[][..], &[][..]),
        (&["video/vp9"], &[]),
        (H264, &[("quality-preset", "lossless")]),
    ] {
        let mut open = open(video, extra).await;
        let dots = dots(WHOLE, 4);
        open.show(WHOLE, &dots).await;
        open.draw_until(|client| client.rgb == dots).await;
        assert_eq!(open.count("areas"), 0, "{video:?} {extra:?}");
    }
}

#[tokio::test]
async fn drs_004_a_client_whose_decoder_fails_gets_the_whole_screen_as_pictures() {
    let mut open = open(H264, &[]).await;
    open.show(WHOLE, &dots(WHOLE, 5)).await;
    open.hub.next_of("areas").await;
    let first = open.hub.next_of("sync").await;
    open.hub.send(&Instruction::new("video", ["off"])).await;
    open.hub.send(&first).await;
    // It drew nothing of the video, so only pictures can bring it to the screen of the device.
    open.draw_until(|client| client.rgb == dots(WHOLE, 5)).await;
    let last = dots(WHOLE, 6);
    let videos = open.count("areas");
    open.show(WHOLE, &last).await;
    open.draw_until(|client| client.rgb == last).await;
    assert_eq!(open.count("areas"), videos);
}

#[tokio::test]
async fn drs_004_a_new_size_starts_a_new_stream() {
    let mut open = open(H264, &[]).await;
    open.show(WHOLE, &dots(WHOLE, 7)).await;
    open.draw_until(|client| client.opcodes.iter().any(|drawn| drawn == "areas"))
        .await;
    open.resize(480, 400).await;
    let area = Area {
        width: 480,
        height: 400,
        ..WHOLE
    };
    let dots = dots(area, 8);
    open.show(area, &dots).await;
    open.draw_until(|client| client.width == 480 && client.rgb == dots)
        .await;
    assert_eq!(open.count("video"), 2);
}

#[tokio::test]
async fn drs_006_a_still_part_gets_sharp_while_another_part_never_stops() {
    let mut open = open(H264, &[]).await;
    open.show(WHOLE, &dots(WHOLE, 9)).await;
    // The moving part ends where a tile ends: a tile is still only as a whole.
    let still = WIDTH * 192 * 3;
    let wanted = dots(WHOLE, 9)[still..].to_vec();
    let moving = Area {
        height: 192,
        ..WHOLE
    };
    let end = Instant::now() + WAIT;
    let mut seed = 10;
    while open.client.rgb[still..] != wanted {
        assert!(Instant::now() < end, "the lower part is not sharp in time");
        open.show(moving, &dots(moving, seed)).await;
        seed += 1;
        draw_frame(&mut open.hub, &mut open.client).await;
    }
    assert!(open.count("areas") > 3, "the upper part came as video");
}

#[tokio::test]
async fn drs_005_input_reaches_the_device_while_video_plays() {
    let mut open = open(H264, &[]).await;
    let before = open.device.heard().len();
    let mut wanted = Vec::new();
    for step in 0..20 {
        open.show(WHOLE, &dots(WHOLE, 20 + step)).await;
        for x in [2 * step, 2 * step + 1] {
            let mouse = Instruction::new("mouse", [x.to_string(), "7".to_owned(), "0".to_owned()]);
            open.hub.send(&mouse).await;
            wanted.push(format!("pointer {x} 7 0"));
        }
        draw_frame(&mut open.hub, &mut open.client).await;
    }
    let heard = heard(&open.device, before + wanted.len()).await;
    assert_eq!(heard.last(), wanted.last());
    let last = dots(WHOLE, 39);
    open.draw_until(|client| client.rgb == last).await;
}
