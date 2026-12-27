//! The rate of the video against a simulated path (DRS-005): the answers of a full path take longer, and the rate
//! goes down until they do not.

use std::collections::VecDeque;
use std::time::Duration;

use anima_gateway::frames::{Next, Rate};

const MOST: u32 = 16_000_000;
/// The time between two frames of 30 a second.
const FRAME: u64 = 33;

/// A path that carries `kbits` each second in order, and brings an answer `round_trip` ms after the frame left.
#[derive(Clone, Copy)]
struct Path {
    kbits: u64,
    round_trip: u64,
    /// The most ms that an answer comes later, spread evenly.
    jitter: u64,
}

const fn path(kbits: u64, round_trip: u64) -> Path {
    Path {
        kbits,
        round_trip,
        jitter: 0,
    }
}

struct Session {
    rate: Rate,
    now: u64,
    free: u64,
    next_frame: u64,
    answers: VecDeque<(u64, u64)>,
    seed: u32,
}

/// What a client saw in some seconds: how much longer than the path its answers took, and the bits it got.
struct Seen {
    waits: Vec<u64>,
    kbits: u64,
}

impl Seen {
    /// The wait that 19 of 20 frames stay below.
    fn most_waits(&self) -> u64 {
        let mut waits = self.waits.clone();
        waits.sort_unstable();
        waits.get(waits.len() * 19 / 20).copied().unwrap_or(0)
    }
}

impl Session {
    fn new() -> Self {
        Self {
            rate: Rate::new(MOST),
            now: 1,
            free: 0,
            next_frame: 0,
            answers: VecDeque::new(),
            seed: 1,
        }
    }

    fn random(&mut self, below: u64) -> u64 {
        self.seed = self.seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        u64::from(self.seed >> 16) % below
    }

    /// The frames of an encoder differ in size; the first one of a session is the largest.
    fn frame(&mut self, share: u64) -> u64 {
        if self.now == 1 && self.next_frame == 0 {
            return 150_000;
        }
        let part = 40 + self.random(121);
        self.rate.frame_bytes() as u64 * share / 100 * part / 100
    }

    /// Sends frames that fill `share` percent of their part of the rate for `seconds`.
    fn plays(&mut self, path: Path, seconds: u64, share: u64) -> Seen {
        let mut seen = Seen {
            waits: Vec::new(),
            kbits: 0,
        };
        let mut bytes_carried = 0;
        for now in self.now..self.now + seconds * 1000 {
            while let Some(&(at, timestamp)) = self.answers.front()
                && at <= now
            {
                self.answers.pop_front();
                seen.waits
                    .push((now - timestamp).saturating_sub(path.round_trip));
                self.rate
                    .answered(&timestamp.to_string(), Duration::from_millis(now));
            }
            if now >= self.next_frame && self.rate.next(Duration::from_millis(now)) == Next::Now {
                let bytes = self.frame(share);
                self.rate
                    .sent(now, usize::try_from(bytes).expect("a frame"));
                self.free = self.free.max(now) + bytes * 8 / path.kbits;
                let late = self.random(path.jitter + 1);
                let before = self.answers.back().map_or(0, |answer| answer.0);
                self.answers
                    .push_back(((self.free + path.round_trip + late).max(before), now));
                self.next_frame = now + FRAME;
                bytes_carried += bytes;
            }
        }
        self.now += seconds * 1000;
        seen.kbits = bytes_carried * 8 / (seconds * 1000);
        seen
    }
}

#[test]
fn drs_005_the_frames_fill_a_path_and_do_not_wait_on_it() {
    for (kbits, round_trip) in [
        (500, 20),
        (500, 160),
        (2_000, 20),
        (2_000, 160),
        (2_000, 300),
        (8_000, 160),
        (12_000, 40),
    ] {
        let mut session = Session::new();
        session.plays(path(kbits, round_trip), 15, 100);
        let seen = session.plays(path(kbits, round_trip), 30, 100);
        let (waits, got) = (seen.most_waits(), seen.kbits);
        assert!(
            waits < 90,
            "{waits} ms on {kbits} kbit/s of {round_trip} ms"
        );
        assert!(
            got * 2 > kbits,
            "{got} kbit/s of {kbits} with {round_trip} ms"
        );
    }
}

#[test]
fn drs_005_a_path_that_becomes_narrow_is_free_again_in_two_seconds() {
    let mut session = Session::new();
    session.plays(path(10_000, 80), 15, 100);
    session.plays(path(1_000, 80), 2, 100);
    let seen = session.plays(path(1_000, 80), 10, 100);
    assert!(seen.most_waits() < 90, "{} ms", seen.most_waits());
    session.plays(path(10_000, 80), 40, 100);
    let again = session.plays(path(10_000, 80), 10, 100);
    assert!(again.kbits > 4_000, "{} kbit/s", again.kbits);
}

#[test]
fn drs_005_a_longer_path_is_not_taken_for_a_full_one_for_long() {
    let mut session = Session::new();
    session.plays(path(8_000, 20), 15, 100);
    session.plays(path(8_000, 200), 45, 100);
    let seen = session.plays(path(8_000, 200), 10, 100);
    assert!(seen.kbits > 3_000, "{} kbit/s", seen.kbits);
}

#[test]
fn drs_005_late_answers_of_an_empty_path_do_not_bring_the_rate_down() {
    let uneven = Path {
        jitter: 120,
        ..path(50_000, 60)
    };
    let mut session = Session::new();
    session.plays(uneven, 20, 5);
    assert!(session.rate.now() >= 1_500_000, "{}", session.rate.now());
}

/// A stream of 1.4 Mbit/s says nothing about a path of 6: with a rate that high, one large frame fills the path.
#[test]
fn drs_005_a_stream_with_few_frames_does_not_bring_the_rate_far_above_it() {
    let path = path(2_000, 160);
    let mut rate = Rate::new(MOST);
    let mut answers = VecDeque::new();
    let (bytes, every) = (10_000, 57);
    for now in 1..10_000 {
        if let Some(&(at, timestamp)) = answers.front()
            && at <= now
        {
            answers.pop_front();
            rate.answered(&u64::to_string(&timestamp), Duration::from_millis(now));
        }
        if now % every == 0 && rate.next(Duration::from_millis(now)) == Next::Now {
            rate.sent(now, bytes);
            answers.push_back((now + bytes as u64 * 8 / path.kbits + path.round_trip, now));
        }
        assert!(rate.now() < 4_000_000, "{} at {now} ms", rate.now());
    }
    assert!(rate.now() > 1_400_000, "{}", rate.now());
}

#[test]
fn drs_005_the_rate_stays_inside_its_limits() {
    let mut session = Session::new();
    session.plays(path(1_000_000, 5), 30, 100);
    assert_eq!(session.rate.now(), MOST);
    session.rate.set_most(1_500_000);
    assert_eq!(session.rate.now(), 1_500_000);
    let mut session = Session::new();
    session.plays(path(20, 20), 60, 100);
    assert!(session.rate.now() >= 100_000, "{}", session.rate.now());
}
