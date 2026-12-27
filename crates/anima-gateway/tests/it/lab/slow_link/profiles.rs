//! The profiles of the bench. The numbers follow the tests and the benchmark of `TailRemote`
//! (ideas only): one-way +40 ms and +160 ms, a round trip of 240 ms, steps of 20, 4 and 15 and of
//! 20, 2 and 10 Mbit/s, Wi-Fi stalls of 60 to 120 ms every 0.55 to 2.8 s, and a blackout. TCP has
//! no loss, so stalls and the cap take the place of its loss.

use std::time::Duration;

use super::shaper::{Blackout, Profile, Stalls, Step};

const fn milliseconds(count: u64) -> Duration {
    Duration::from_millis(count)
}

const MEGABIT: u64 = 1_000_000;

/// The proxy with nothing added: what the proxy itself costs.
pub(crate) const CLEAN: Profile = Profile {
    name: "clean",
    one_way: Duration::ZERO,
    jitter: Duration::ZERO,
    steps: &[],
    stalls: None,
    blackout: None,
    seed: 0x414e_494d_4101,
};

pub(crate) const ADDED_40_MS: Profile = Profile {
    name: "one-way +40 ms",
    one_way: milliseconds(40),
    seed: 0x414e_494d_4102,
    ..CLEAN
};

pub(crate) const ROUND_TRIP_240_MS: Profile = Profile {
    name: "round trip +240 ms",
    one_way: milliseconds(120),
    seed: 0x414e_494d_4103,
    ..CLEAN
};

pub(crate) const ADDED_160_MS: Profile = Profile {
    name: "one-way +160 ms",
    one_way: milliseconds(160),
    seed: 0x414e_494d_4104,
    ..CLEAN
};

pub(crate) const JITTER: Profile = Profile {
    name: "one-way +40 ms, jitter 30 ms",
    one_way: milliseconds(40),
    jitter: milliseconds(30),
    seed: 0x414e_494d_4105,
    ..CLEAN
};

pub(crate) const CAPPED: Profile = Profile {
    name: "4 Mbit/s, one-way +20 ms",
    one_way: milliseconds(20),
    steps: &[Step {
        from: Duration::ZERO,
        bits_per_second: 4 * MEGABIT,
    }],
    seed: 0x414e_494d_4106,
    ..CLEAN
};

/// A path to a far place with little room (DRS-005).
pub(crate) const FAR_2_MBIT: Profile = Profile {
    name: "2 Mbit/s, one-way +80 ms",
    one_way: milliseconds(80),
    steps: &[Step {
        from: Duration::ZERO,
        bits_per_second: 2 * MEGABIT,
    }],
    seed: 0x414e_494d_410c,
    ..CLEAN
};

pub(crate) const FAR_8_MBIT: Profile = Profile {
    name: "8 Mbit/s, one-way +80 ms",
    one_way: milliseconds(80),
    steps: &[Step {
        from: Duration::ZERO,
        bits_per_second: 8 * MEGABIT,
    }],
    seed: 0x414e_494d_410d,
    ..CLEAN
};

/// When the rate of a stepped profile changes, and when the blackout starts and ends: the
/// bench measures each phase between these times.
pub(crate) const PHASES: [Duration; 3] =
    [Duration::ZERO, milliseconds(10_000), milliseconds(16_000)];

const fn steps(rates: [u64; 3]) -> [Step; 3] {
    [
        Step {
            from: PHASES[0],
            bits_per_second: rates[0] * MEGABIT,
        },
        Step {
            from: PHASES[1],
            bits_per_second: rates[1] * MEGABIT,
        },
        Step {
            from: PHASES[2],
            bits_per_second: rates[2] * MEGABIT,
        },
    ]
}

pub(crate) const STEPPED_20_4_15: Profile = Profile {
    name: "20, then 4, then 15 Mbit/s, one-way +10 ms",
    one_way: milliseconds(10),
    steps: &steps([20, 4, 15]),
    seed: 0x414e_494d_4107,
    ..CLEAN
};

pub(crate) const STEPPED_20_2_10: Profile = Profile {
    name: "20, then 2, then 10 Mbit/s, one-way +10 ms",
    one_way: milliseconds(10),
    steps: &steps([20, 2, 10]),
    seed: 0x414e_494d_4108,
    ..CLEAN
};

pub(crate) const WIFI: Profile = Profile {
    name: "Wi-Fi stalls of 60 to 120 ms every 0.55 to 2.8 s, one-way +20 ms",
    one_way: milliseconds(20),
    stalls: Some(Stalls {
        gap: [milliseconds(550), milliseconds(2_800)],
        lasting: [milliseconds(60), milliseconds(120)],
    }),
    seed: 0x414e_494d_4109,
    ..CLEAN
};

/// Nothing passes from the second phase for 3 s; the third phase starts 3 s after that.
pub(crate) const BLACKOUT: Profile = Profile {
    name: "a blackout of 3 s, one-way +20 ms",
    one_way: milliseconds(20),
    blackout: Some(Blackout {
        at: PHASES[1],
        lasting: milliseconds(3_000),
    }),
    seed: 0x414e_494d_410a,
    ..CLEAN
};
