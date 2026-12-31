//! The bench: the built gateway with a server behind the slow link of each profile. It records
//! the time to the first frame, the time from a key to its frame (the median and the 95th
//! percentile), and for a busy picture, in each phase of the link, the frames each second, the
//! frozen gaps, the longest gap and the bits each second from the server. The bounds are wide, so
//! that a loaded runner does not fail them: the numbers are the result.

use std::time::Duration;

use tokio::time::Instant;

use super::gateway::Gateway;
use super::hub::Hub;
use super::inside;
use super::measure::{self, Phase};
use super::servers::Server;
use super::slow_link::profiles::PHASES;
use super::slow_link::{Profile, SlowLink};
use super::{is_up, number, record, text};

const VIEW: (u32, u32) = (1280, 800);
const KEYS: usize = 20;
const OVER_THE_TERMINAL: (usize, usize) = (120, 120);
/// How long a busy picture is measured on a link with one phase.
const BUSY: Duration = Duration::from_secs(8);
/// Each phase but a blackout has at least this many frames each second.
const LEAST_FRAMES_EACH_SECOND: f64 = 1.0;
/// The stream comes back this soon after a blackout ends.
const RECOVERED_WITHIN: Duration = Duration::from_secs(5);

const fn seconds(count: u64) -> Duration {
    Duration::from_secs(count)
}

/// The phases of a busy picture that starts `now` after the start of the link.
fn phases(profile: &Profile, now: Duration) -> Vec<Phase> {
    let start = now + seconds(1);
    let names = if profile.blackout.is_some() {
        [
            "before the blackout",
            "the blackout and 3 s after it",
            "after that",
        ]
    } else if profile.steps.len() > 1 {
        ["the first rate", "the second rate", "the third rate"]
    } else {
        return vec![Phase {
            name: "busy",
            from: start,
            to: start + BUSY,
        }];
    };
    assert!(
        start + seconds(2) < PHASES[1],
        "the session opened in time for the first phase"
    );
    let ends = [PHASES[1], PHASES[2], PHASES[2] + seconds(6)];
    let froms = [start, PHASES[1], PHASES[2]];
    (0..3)
        .map(|at| Phase {
            name: names[at],
            from: froms[at],
            to: ends[at],
        })
        .collect()
}

/// Takes the frames through each phase; the bits from the server in each.
async fn through(hub: &mut Hub, link: &SlowLink, phases: &[Phase]) -> Vec<u64> {
    let left = |time: Duration| (link.started + time).saturating_duration_since(Instant::now());
    hub.listen(left(phases[0].from)).await;
    let mut before = link.carried();
    let mut bits = Vec::new();
    for phase in phases {
        hub.listen(left(phase.to)).await;
        let now = link.carried();
        bits.push((now - before) * 8);
        before = now;
    }
    bits
}

async fn bench(server: &Server, profile: Profile) {
    if !is_up() {
        return;
    }
    let gateway = Gateway::start().await;
    let link = SlowLink::start(inside::address(server).await, profile).await;
    let opened = gateway.open(server, link.address, VIEW).await;
    let mut hub = opened.expect("the gateway takes the handshake");
    let drew = hub.until(seconds(30), |hub| !hub.frames.is_empty()).await;
    assert!(
        drew,
        "{} through {}: a first frame; {:?}",
        server.name, profile.name, hub.end
    );
    let run = Run {
        server,
        profile: &profile,
        link: &link,
    };
    let first = hub.frames[0] - link.started;
    // A link that changes over time is measured in its phases, with a busy picture only.
    let keys = if profile.steps.len() > 1 || profile.blackout.is_some() {
        None
    } else {
        hub.point(OVER_THE_TERMINAL.0, OVER_THE_TERMINAL.1).await;
        let settle = Duration::from_millis(200) + 4 * (profile.one_way + profile.jitter);
        Some(measure::key_to_frame(&mut hub, KEYS, settle).await)
    };
    check_keys(&run, first, keys.as_deref());
    inside::start_busy(server).await;
    let phases = phases(&profile, link.started.elapsed());
    let bits = through(&mut hub, &link, &phases).await;
    inside::stop_busy(server).await;
    for (phase, bits) in phases.iter().zip(bits) {
        check_phase(&run, &hub.frames, *phase, bits);
    }
}

/// Records the first frame and the times from a key to its frame, and checks their bounds.
fn check_keys(run: &Run<'_>, first: Duration, keys: Option<&[Duration]>) {
    let Run {
        server, profile, ..
    } = run;
    let measured = keys.unwrap_or_default();
    let (typical, slow) = (
        measure::percentile(measured, 0.5),
        measure::percentile(measured, 0.95),
    );
    let mut fields = vec![text("server", server.name), text("profile", profile.name)];
    fields.push(number("first_frame_ms", first.as_millis()));
    fields.push(number("keys", measured.len()));
    fields.push(number("key_to_frame_p50_ms", typical.as_millis()));
    fields.push(number("key_to_frame_p95_ms", slow.as_millis()));
    record("bench", &fields);
    assert!(first < seconds(30), "the first frame in time: {first:?}");
    if keys.is_some() {
        let bound = 4 * profile.one_way + 2 * profile.jitter + seconds(2);
        let shown = measured.len();
        assert!(shown >= KEYS / 2, "most keys show a frame: {shown}");
        assert!(
            slow < bound,
            "the 95th percentile from a key to its frame: {slow:?}"
        );
    }
}

/// One server behind one slow link.
struct Run<'a> {
    server: &'a Server,
    profile: &'a Profile,
    link: &'a SlowLink,
}

fn check_phase(run: &Run<'_>, frames: &[Instant], phase: Phase, bits: u64) {
    let Run {
        server,
        profile,
        link,
    } = run;
    let counted = measure::frames_in(frames, link.started, phase);
    #[expect(clippy::cast_precision_loss, reason = "a count of bits")]
    let rate = bits as f64 / phase.length().as_secs_f64();
    let mut fields = vec![text("server", server.name), text("profile", profile.name)];
    fields.push(text("phase", phase.name));
    fields.push(number(
        "frames_each_second",
        format!("{:.1}", counted.each_second),
    ));
    fields.push(number("frozen", counted.frozen));
    fields.push(number("longest_gap_ms", counted.longest_gap.as_millis()));
    fields.push(number("mbit_each_second", format!("{:.2}", rate / 1e6)));
    let blackout = profile
        .blackout
        .filter(|blackout| phase.from == blackout.at);
    if let Some(blackout) = blackout {
        let end = link.started + blackout.at + blackout.lasting;
        let back = measure::first_frame_after(frames, end);
        fields.push(number(
            "recovered_ms",
            back.map_or(-1, |time| {
                i64::try_from(time.as_millis()).unwrap_or(i64::MAX)
            }),
        ));
        record("bench-phase", &fields);
        assert!(
            back.is_some_and(|time| time < RECOVERED_WITHIN),
            "frames after the blackout: {back:?}"
        );
        return;
    }
    record("bench-phase", &fields);
    let at = phase.from + phase.length() / 2;
    if let Some(cap) = profile.rate_at(at) {
        #[expect(clippy::cast_precision_loss, reason = "a rate in bits")]
        let most = cap as f64 * 1.15;
        assert!(
            rate <= most,
            "the link keeps its rate in {}: {rate}",
            phase.name
        );
    }
    assert!(
        counted.each_second >= LEAST_FRAMES_EACH_SECOND,
        "{}: {counted:?}",
        phase.name
    );
}

/// One test for each profile, for one server.
macro_rules! bench {
    ($module:ident = $server:ident: $($test:ident = $profile:ident),+ $(,)?) => {
        mod $module {
            $(
                #[tokio::test]
                async fn $test() {
                    let server = super::super::servers::$server;
                    super::bench(&server, super::super::slow_link::profiles::$profile).await;
                }
            )+
        }
    };
}

bench!(tigervnc = TIGERVNC:
    clean = CLEAN,
    added_40_ms = ADDED_40_MS,
    round_trip_240_ms = ROUND_TRIP_240_MS,
    added_160_ms = ADDED_160_MS,
    jitter = JITTER,
    capped_4_mbit = CAPPED,
    stepped_20_4_15 = STEPPED_20_4_15,
    stepped_20_2_10 = STEPPED_20_2_10,
    wifi_stalls = WIFI,
    blackout_3_s = BLACKOUT,
);

bench!(xrdp = XRDP:
    clean = CLEAN,
    added_40_ms = ADDED_40_MS,
    round_trip_240_ms = ROUND_TRIP_240_MS,
    added_160_ms = ADDED_160_MS,
    jitter = JITTER,
    capped_4_mbit = CAPPED,
    stepped_20_4_15 = STEPPED_20_4_15,
    stepped_20_2_10 = STEPPED_20_2_10,
    wifi_stalls = WIFI,
    blackout_3_s = BLACKOUT,
);
