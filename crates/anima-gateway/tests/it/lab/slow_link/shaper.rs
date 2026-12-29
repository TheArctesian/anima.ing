//! When each piece of bytes leaves the slow link, from its profile and a seed. Pure: the caller
//! gives the time, counted from the start of the link, so the same seed gives the same times.

use std::time::Duration;

/// A seeded source of numbers that gives the same numbers for the same seed (`SplitMix64`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Seeded(u64);

impl Seeded {
    pub(crate) const fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub(crate) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        mixed ^ (mixed >> 31)
    }

    /// A number from 0 up to, and not including, 1.
    pub(crate) fn unit(&mut self) -> f64 {
        const STEPS: f64 = 9_007_199_254_740_992.0; // 2^53
        #[expect(clippy::cast_precision_loss, reason = "53 bits fit an f64 exactly")]
        let top = (self.next() >> 11) as f64;
        top / STEPS
    }
}

/// The rate of the link from a time on, counted from the start of the link.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Step {
    pub(crate) from: Duration,
    pub(crate) bits_per_second: u64,
}

/// Short times when no byte passes in either direction, as on a busy Wi-Fi: each gap between two
/// stalls and each stall has a length between its two bounds, from the seed.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stalls {
    pub(crate) gap: [Duration; 2],
    pub(crate) lasting: [Duration; 2],
}

/// One long time when no byte passes, as when a tunnel drops and comes back.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Blackout {
    pub(crate) at: Duration,
    pub(crate) lasting: Duration,
}

/// How the link is slow. Each direction gets the same profile.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Profile {
    pub(crate) name: &'static str,
    /// Added in each direction.
    pub(crate) one_way: Duration,
    /// Each piece is up to this much earlier or later, but never before the piece in front of it.
    pub(crate) jitter: Duration,
    /// The rates over time; none: no limit.
    pub(crate) steps: &'static [Step],
    pub(crate) stalls: Option<Stalls>,
    pub(crate) blackout: Option<Blackout>,
    pub(crate) seed: u64,
}

impl Profile {
    /// The rate at `time`, in bits each second; `None`: no limit.
    pub(crate) fn rate_at(&self, time: Duration) -> Option<u64> {
        self.steps
            .iter()
            .rev()
            .find(|step| step.from <= time)
            .map(|step| step.bits_per_second)
    }
}

/// The times of one direction of one connection.
pub(crate) struct Shaper {
    profile: Profile,
    jitter: Seeded,
    /// The stalls are the same for each direction and each connection: they come from the seed.
    stalls: Seeded,
    /// The next stall, start and end, or the time after which none was made yet.
    next_stall: Option<(Duration, Duration)>,
    /// When the link has sent the last piece and is free for the next.
    free_at: Duration,
    /// When the last piece left: none leaves before the piece in front of it.
    last: Duration,
}

impl Shaper {
    /// `stream` makes the jitter of each direction of each connection its own.
    pub(crate) fn new(profile: Profile, stream: u64) -> Self {
        let mut shaper = Self {
            profile,
            jitter: Seeded::new(profile.seed ^ stream.wrapping_mul(0x2545_f491_4f6c_dd1d)),
            stalls: Seeded::new(profile.seed),
            next_stall: None,
            free_at: Duration::ZERO,
            last: Duration::ZERO,
        };
        shaper.next_stall = shaper.stall_after(Duration::ZERO);
        shaper
    }

    /// When `bytes` that came at `arrival` leave the far end of the link.
    pub(crate) fn release(&mut self, arrival: Duration, bytes: usize) -> Duration {
        let start = self.held_until(arrival.max(self.free_at));
        let sent = start + self.sending_time(start, bytes);
        self.free_at = sent;
        let release = (sent + self.late()).max(self.last);
        self.last = release;
        release
    }

    fn sending_time(&self, at: Duration, bytes: usize) -> Duration {
        let Some(rate) = self.profile.rate_at(at) else {
            return Duration::ZERO;
        };
        #[expect(
            clippy::cast_precision_loss,
            reason = "a piece and a rate are far below 2^52"
        )]
        let seconds = (bytes as f64 * 8.0) / rate as f64;
        Duration::from_secs_f64(seconds)
    }

    /// The added latency of one piece, with its jitter.
    fn late(&mut self) -> Duration {
        let one_way = self.profile.one_way.as_secs_f64();
        let jitter = self.profile.jitter.as_secs_f64() * 2.0f64.mul_add(self.jitter.unit(), -1.0);
        Duration::from_secs_f64((one_way + jitter).max(0.0))
    }

    /// `at`, or the end of the stall or the blackout that holds it.
    fn held_until(&mut self, at: Duration) -> Duration {
        let mut held = at;
        loop {
            let mut moved = self.after_stalls(held);
            if let Some(blackout) = self.profile.blackout {
                let end = blackout.at + blackout.lasting;
                if (blackout.at..end).contains(&moved) {
                    moved = end;
                }
            }
            if moved == held {
                return held;
            }
            held = moved;
        }
    }

    fn after_stalls(&mut self, at: Duration) -> Duration {
        while let Some((start, end)) = self.next_stall {
            if at < start {
                return at;
            }
            if at < end {
                return end;
            }
            self.next_stall = self.stall_after(end);
        }
        at
    }

    /// The next stall after `time`.
    fn stall_after(&mut self, time: Duration) -> Option<(Duration, Duration)> {
        let stalls = self.profile.stalls?;
        let start = time + between(stalls.gap, self.stalls.unit());
        Some((start, start + between(stalls.lasting, self.stalls.unit())))
    }
}

/// The time at `part` (0 to 1) of the way from the first bound to the second.
fn between([least, most]: [Duration; 2], part: f64) -> Duration {
    least + most.saturating_sub(least).mul_f64(part)
}
