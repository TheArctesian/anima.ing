//! A window that follows the pointer of a client that decodes video, over a slow link between the two (DRS-005).
//! The screen shows the number of the last pointer that the device heard, so the time from an input
//! to the picture that shows it is read from the picture. It needs no server, but it does need a computer
//! that is not busy: it runs with the lab.

mod desk;

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use anima_gateway::session::{Settings, serve};
use guac_protocol::Instruction;
use tokio::net::{TcpListener, TcpStream};
use tokio::time::{Instant, MissedTickBehavior, interval, sleep_until};

use desk::{HEIGHT, WIDTH, follow_the_pointer, number_on, picture_at, pointer_of};

use super::slow_link::{Profile, SlowLink, profiles};
use super::{is_up, measure, number, record, text};
use crate::drawn::Drawn;
use crate::session::device::{Device, SignIn};
use crate::session::hub_side::{HubSide, values};

const EACH: Duration = Duration::from_micros(33_333);
/// The rate finds the path in this time, which is not measured.
const SETTLING: usize = 90;
const MEASURED: usize = 300;
/// The client draws a frame of pictures and copies in this time, and decodes and draws one of video in that time: the
/// medians of the client in `WebKitGTK`, which played the frames of these tests.
const DRAWS_PICTURES: Duration = Duration::from_millis(12);
const DRAWS_VIDEO: Duration = Duration::from_millis(28);
/// The picture is exact at the latest this long after the last input. It needs about half a second, but a computer that
/// stops for a moment must not count as a wrong picture.
const EXACT: Duration = Duration::from_secs(10);

/// A path, and the size of the client's view.
#[derive(Clone, Copy)]
struct Scene {
    profile: Profile,
    view: (usize, usize),
}

struct Dragged {
    /// From each measured input to the first picture that shows it or a later one.
    delays: Vec<Duration>,
    pictures: usize,
    /// The longest round trip that the gateway told the client: the number that the app shows.
    round_trip: usize,
    bits_each_second: u64,
    sharp_after: Duration,
}

/// The gateway behind the slow link, with a client that decodes video.
async fn open(device: &Device, scene: Scene) -> (HubSide<TcpStream>, SlowLink) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
    let gateway = listener.local_addr().expect("its address");
    tokio::spawn(async move {
        let (hub, _) = listener.accept().await.expect("a hub");
        hub.set_nodelay(true).expect("no delay");
        serve(hub, "$test", &Settings::default()).await
    });
    let link = SlowLink::start(gateway, scene.profile).await;
    let stream = TcpStream::connect(link.address).await.expect("the link");
    // As a web view does: an input does not wait for the answer to the one before it.
    stream.set_nodelay(true).expect("no delay");
    let mut hub = HubSide::on(stream);
    hub.video = &["video/vp8"];
    hub.open("vnc", values(device.address, &[]))
        .await
        .expect("ready");
    let view = [scene.view.0, scene.view.1].map(|side| side.to_string());
    hub.send(&Instruction::new("size", view)).await;
    (hub, link)
}

/// A frame, and when the client had drawn it.
type Frame = (Vec<Instruction>, Instant);

/// Draws the frames beside the session, as the slow decoder of the tests must not make the client slow: the client,
/// and each number with the time when it was shown in a picture of this `width`. `exact` says whether the client shows
/// `wanted`.
fn watch(
    frames: &std::sync::mpsc::Receiver<Frame>,
    (wanted, width): (&[u8], usize),
    exact: &AtomicBool,
) -> (Drawn, Vec<(usize, Instant)>) {
    let mut client = Drawn::default();
    let mut shown = Vec::new();
    for (frame, at) in frames {
        client.receive(&frame);
        if client.width == width {
            shown.push((number_on(&client), at));
            exact.store(client.rgb == wanted, Ordering::Relaxed);
        }
    }
    (client, shown)
}

/// What the client sent and got: the time of each input with the bytes that the link had carried, and when the last
/// frame was drawn.
struct Client {
    sent: Vec<Instant>,
    carried: Vec<u64>,
    drawn: Instant,
}

/// Moves the pointer, answers each frame when it is drawn, and gives the frames to `frames`, until the picture is
/// exact after the last input.
async fn move_pointer(
    (mut hub, link): (HubSide<TcpStream>, SlowLink),
    (scene, last): (Scene, usize),
    (frames, exact): (std::sync::mpsc::Sender<Frame>, &AtomicBool),
) -> Client {
    let mut ticks = interval(EACH);
    ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut client = Client {
        sent: Vec::new(),
        carried: Vec::new(),
        drawn: Instant::now(),
    };
    let mut frame = Vec::new();
    let mut answers: VecDeque<(Instant, Instruction)> = VecDeque::new();
    let mut begun = false;
    while client.sent.len() < last
        || !exact.load(Ordering::Relaxed) && client.sent[last - 1].elapsed() < EXACT
    {
        let answer = answers.front().map_or_else(Instant::now, |(at, _)| *at);
        tokio::select! {
            _ = ticks.tick() => if begun && client.sent.len() < last {
                client.sent.push(Instant::now());
                client.carried.push(link.carried());
                let place = pointer_of(client.sent.len(), scene.view.0).to_string();
                hub.send(&Instruction::new("mouse", [place, "500".to_owned(), "1".to_owned()])).await;
            },
            () = sleep_until(answer), if !answers.is_empty() => {
                let (_, sync) = answers.pop_front().expect("an answer");
                hub.send(&sync).await;
            }
            instruction = hub.next() => {
                let instruction = instruction.expect("the session goes on");
                begun |= instruction.opcode == "size" && instruction.args[1] == scene.view.0.to_string();
                frame.push(instruction.clone());
                if instruction.opcode == "sync" {
                    let video = frame.iter().any(|one| one.opcode == "areas");
                    let takes = if video { DRAWS_VIDEO } else { DRAWS_PICTURES };
                    client.drawn = client.drawn.max(Instant::now()) + takes;
                    answers.push_back((client.drawn, instruction));
                    frames.send((std::mem::take(&mut frame), client.drawn)).expect("the client draws");
                }
            }
        }
    }
    client
}

/// Where the client does not show `wanted`, as column and row.
fn wrong_pixels(client: &Drawn, wanted: &[u8]) -> Vec<(usize, usize)> {
    let pixels = client.rgb.chunks(3).zip(wanted.chunks(3)).enumerate();
    pixels
        .filter(|(_, (shown, wanted))| shown != wanted)
        .map(|(at, _)| (at % client.width, at / client.width))
        .collect()
}

async fn drag(scene: Scene) -> Dragged {
    let device = Device::start(SignIn::None).await;
    let connection = open(&device, scene).await;
    let last = SETTLING + MEASURED;
    let following = tokio::spawn(follow_the_pointer(device, last));
    let (frames, drawing) = std::sync::mpsc::channel::<Frame>();
    let wanted = Arc::new(picture_at(last, scene.view));
    let exact = Arc::new(AtomicBool::new(false));
    let (seen, compared) = (Arc::clone(&exact), Arc::clone(&wanted));
    let watching = std::thread::spawn(move || watch(&drawing, (&compared, scene.view.0), &seen));
    let client = move_pointer(connection, (scene, last), (frames, &exact)).await;

    let _device = following.await.expect("the device");
    let (picture, shown) = watching.join().expect("the client drew");
    let wrong = wrong_pixels(&picture, &wanted);
    assert!(
        wrong.is_empty(),
        "the picture is exact when it is still: {} pixels are not, from {:?} to {:?}",
        wrong.len(),
        wrong.first(),
        wrong.last()
    );
    let of = |number: usize| shown.iter().find(|(shown, _)| *shown >= number);
    let first = |number| of(number).expect("each input is shown").1;
    let measured = SETTLING + 1..=last;
    let mut numbers: Vec<_> = shown.iter().map(|(number, _)| *number).collect();
    numbers.retain(|number| measured.contains(number));
    numbers.dedup();
    let Client {
        sent,
        carried,
        drawn,
    } = client;
    let time = u64::try_from((sent[last - 1] - sent[SETTLING]).as_millis()).expect("short");
    Dragged {
        delays: measured
            .map(|number| first(number) - sent[number - 1])
            .collect(),
        pictures: numbers.len(),
        round_trip: picture.lags[3..]
            .iter()
            .map(|lag| lag[0] + lag[1])
            .max()
            .expect("reports"),
        bits_each_second: (carried[last - 1] - carried[SETTLING]) * 8 * 1000 / time,
        sharp_after: drawn - first(last),
    }
}

/// The most that the app may show as the round trip of a session while a window moves (the target of DRS-T5), in ms.
const MOST_SHOWN: usize = 250;

async fn stays_quick(scene: Scene) {
    if !is_up() {
        return;
    }
    let dragged = drag(scene).await;
    let [p50, p95, most] = [0.5, 0.95, 1.0].map(|part| measure::percentile(&dragged.delays, part));
    let seconds = EACH * u32::try_from(MEASURED).expect("a count");
    #[expect(clippy::cast_precision_loss, reason = "a count of pictures")]
    let each_second = dragged.pictures as f64 / seconds.as_secs_f64();
    let (width, height) = scene.view;
    record(
        "dragging",
        &[
            text("profile", scene.profile.name),
            text("view", &format!("{width}x{height}")),
            number("input_to_picture_p50_ms", p50.as_millis()),
            number("input_to_picture_p95_ms", p95.as_millis()),
            number("input_to_picture_most_ms", most.as_millis()),
            number("round_trip_most_ms", dragged.round_trip),
            number("pictures_each_second", format!("{each_second:.1}")),
            number("kbit_each_second", dragged.bits_each_second / 1000),
            number("sharp_after_ms", dragged.sharp_after.as_millis()),
        ],
    );
    assert!(dragged.round_trip < MOST_SHOWN, "{} ms", dragged.round_trip);
}

/// The whole screen of the device.
const FULL: (usize, usize) = (WIDTH, HEIGHT);
/// A view in which few moves are a whole number of pixels.
const SMALLER: (usize, usize) = (1360, 765);

#[tokio::test(flavor = "multi_thread")]
async fn drs_005_a_window_follows_the_pointer_over_a_far_narrow_path() {
    let profile = profiles::FAR_2_MBIT;
    stays_quick(Scene {
        profile,
        view: FULL,
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn drs_005_a_window_follows_the_pointer_over_a_far_narrow_path_in_a_smaller_view() {
    let profile = profiles::FAR_2_MBIT;
    let view = SMALLER;
    stays_quick(Scene { profile, view }).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn drs_005_a_window_follows_the_pointer_over_a_far_wide_path() {
    let profile = profiles::FAR_8_MBIT;
    stays_quick(Scene {
        profile,
        view: FULL,
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn drs_005_a_window_follows_the_pointer_over_a_near_narrow_path() {
    let profile = profiles::CAPPED;
    stays_quick(Scene {
        profile,
        view: FULL,
    })
    .await;
}
