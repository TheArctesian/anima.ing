//! The slow link itself, with no server of the lab: its times repeat for a seed, follow the rate,
//! the latency, the stalls and the blackout of the profile, and its bytes arrive whole and in order.

use std::time::Duration;

use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::Instant;

use super::slow_link::profiles::{
    ADDED_40_MS, BLACKOUT, CAPPED, JITTER, PHASES, STEPPED_20_2_10, WIFI,
};
use super::slow_link::shaper::Seeded;
use super::slow_link::{Profile, Shaper, SlowLink};

const fn milliseconds(count: u64) -> Duration {
    Duration::from_millis(count)
}

/// The release of one small piece every `each`, for `pieces` pieces.
fn releases(
    profile: Profile,
    stream: u64,
    each: Duration,
    pieces: u32,
) -> Vec<(Duration, Duration)> {
    let mut shaper = Shaper::new(profile, stream);
    (0..pieces)
        .map(|index| {
            let arrival = each * index;
            (arrival, shaper.release(arrival, 100))
        })
        .collect()
}

#[test]
fn the_same_seed_gives_the_same_times_and_another_seed_other_times() {
    for profile in [JITTER, WIFI] {
        let once = releases(profile, 3, milliseconds(7), 2_000);
        assert_eq!(once, releases(profile, 3, milliseconds(7), 2_000));
        let reseeded = Profile {
            seed: profile.seed + 1,
            ..profile
        };
        assert_ne!(once, releases(reseeded, 3, milliseconds(7), 2_000));
    }
}

#[test]
fn pieces_leave_in_their_order_and_never_before_the_least_latency() {
    let times = releases(JITTER, 1, milliseconds(1), 5_000);
    let least = JITTER.one_way.saturating_sub(JITTER.jitter);
    for pair in times.windows(2) {
        assert!(pair[1].1 >= pair[0].1, "in order: {pair:?}");
    }
    assert!(
        times
            .iter()
            .all(|(arrival, release)| *release >= *arrival + least)
    );
    let most = times
        .iter()
        .map(|(arrival, release)| release.saturating_sub(*arrival))
        .max();
    assert!(most > Some(JITTER.one_way), "the jitter is used: {most:?}");
}

#[test]
fn a_capped_link_takes_the_time_that_its_rate_needs() {
    let mut shaper = Shaper::new(CAPPED, 1);
    // 500,000 bytes at 4 Mbit/s are one second on the wire.
    let last = (0..500)
        .map(|_| shaper.release(Duration::ZERO, 1_000))
        .last();
    let expected = Duration::from_secs(1) + CAPPED.one_way;
    let last = last.expect("pieces");
    assert!(
        last >= expected && last < expected + milliseconds(5),
        "{last:?}"
    );
}

#[test]
fn the_rate_follows_its_steps() {
    // 25,000 bytes are 200 kbit: 10 ms at 20 Mbit/s, 100 ms at 2 and 20 ms at 10.
    let sending = |at: Duration| {
        Shaper::new(STEPPED_20_2_10, 1)
            .release(at, 25_000)
            .saturating_sub(at)
    };
    let one_way = STEPPED_20_2_10.one_way;
    let close = |got: Duration, wanted: Duration| got.abs_diff(wanted + one_way) < milliseconds(1);
    assert!(close(sending(milliseconds(1_000)), milliseconds(10)));
    assert!(close(
        sending(PHASES[1] + milliseconds(1)),
        milliseconds(100)
    ));
    assert!(close(
        sending(PHASES[2] + milliseconds(1)),
        milliseconds(20)
    ));
}

#[test]
fn a_blackout_holds_each_piece_until_it_ends() {
    let blackout = BLACKOUT.blackout.expect("a blackout");
    let mut shaper = Shaper::new(BLACKOUT, 1);
    let close = |got: Duration, wanted: Duration| got.abs_diff(wanted) < Duration::from_micros(1);
    let end = blackout.at + blackout.lasting;
    let inside = shaper.release(blackout.at + milliseconds(500), 100);
    assert!(close(inside, end + BLACKOUT.one_way), "{inside:?}");
    let after = shaper.release(end + milliseconds(500), 100);
    assert!(
        close(after, end + milliseconds(500) + BLACKOUT.one_way),
        "{after:?}"
    );
}

#[test]
fn wifi_stalls_hold_pieces_for_60_to_120_ms_a_few_times_each_minute() {
    let times = releases(WIFI, 1, milliseconds(5), 12_000);
    let held: Vec<Duration> = times
        .iter()
        .map(|(arrival, release)| release.saturating_sub(*arrival + WIFI.one_way))
        .collect();
    let longest = held.iter().max().copied().unwrap_or_default();
    assert!(
        longest >= milliseconds(55) && longest <= milliseconds(121),
        "{longest:?}"
    );
    // A stall starts where the hold jumps up; 60 s of gaps of 0.55 to 2.8 s hold 21 to 109 stalls.
    let stalls = held
        .windows(2)
        .filter(|pair| pair[1] > pair[0] + milliseconds(30))
        .count();
    assert!((21..=109).contains(&stalls), "{stalls} stalls");
}

#[test]
fn seeded_numbers_are_spread_from_zero_to_one() {
    let mut seeded = Seeded::new(7);
    let numbers: Vec<f64> = (0..10_000).map(|_| seeded.unit()).collect();
    assert!(numbers.iter().all(|number| (0.0..1.0).contains(number)));
    let below_half = numbers.iter().filter(|number| **number < 0.5).count();
    assert!((4_800..=5_200).contains(&below_half), "{below_half}");
}

/// A server on 127.0.0.1 that sends back each byte it gets.
async fn echo() -> std::net::SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
    let address = listener.local_addr().expect("its address");
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            tokio::spawn(async move {
                let (mut from, mut to) = stream.split();
                let _ = tokio::io::copy(&mut from, &mut to).await;
            });
        }
    });
    address
}

/// Sends `bytes` through `profile` to the echo server and back; the time it took.
async fn round_trip(profile: Profile, bytes: &[u8]) -> Duration {
    let link = SlowLink::start(echo().await, profile).await;
    let stream = TcpStream::connect(link.address)
        .await
        .expect("the link accepts");
    let (mut from, mut to) = stream.into_split();
    let started = Instant::now();
    let sent = bytes.to_vec();
    let sending = tokio::spawn(async move { to.write_all(&sent).await.expect("sent") });
    let mut back = vec![0; bytes.len()];
    from.read_exact(&mut back)
        .await
        .expect("all bytes come back");
    sending.await.expect("the sender ends");
    let took = started.elapsed();
    assert!(back == bytes, "the bytes come back whole and in order");
    // The link counts a piece just after it wrote it, so the count can come a moment later.
    let all = bytes.len() as u64;
    for _ in 0..100 {
        if link.carried() == all {
            break;
        }
        tokio::time::sleep(milliseconds(10)).await;
    }
    assert_eq!(
        link.carried(),
        all,
        "the link counts each byte that it gave back"
    );
    took
}

#[tokio::test]
async fn the_link_carries_each_byte_in_order_with_its_latency() {
    let mut seeded = Seeded::new(11);
    let bytes: Vec<u8> = (0..200_000)
        .map(|_| seeded.next().to_le_bytes()[0])
        .collect();
    let took = round_trip(ADDED_40_MS, &bytes).await;
    assert!(
        took >= 2 * ADDED_40_MS.one_way && took < Duration::from_secs(5),
        "{took:?}"
    );
}

#[tokio::test]
async fn a_capped_link_slows_a_transfer_to_its_rate() {
    // 250,000 bytes at 4 Mbit/s take half a second in each direction; the two overlap.
    let took = round_trip(CAPPED, &vec![7; 250_000]).await;
    assert!(
        took >= milliseconds(500) && took < Duration::from_secs(5),
        "{took:?}"
    );
}
