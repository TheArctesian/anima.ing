//! The numbers of one session: the time from a key to the frame that shows it, and the frames
//! of a busy picture in a phase of the slow link. Pure but for the session that it drives.

use std::time::Duration;

use tokio::time::Instant;

use super::hub::Hub;

/// No frame for longer than this while the picture changes is a frozen picture.
pub(crate) const FROZEN: Duration = Duration::from_millis(500);
const BACKSPACE: u32 = 0xff08;

/// A part of the time of the link, counted from its start.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Phase {
    pub(crate) name: &'static str,
    pub(crate) from: Duration,
    pub(crate) to: Duration,
}

impl Phase {
    pub(crate) const fn length(&self) -> Duration {
        self.to.saturating_sub(self.from)
    }
}

#[derive(Debug)]
pub(crate) struct Frames {
    pub(crate) each_second: f64,
    /// The gaps between frames longer than [`FROZEN`].
    pub(crate) frozen: usize,
    pub(crate) longest_gap: Duration,
}

/// For each of `count` keys, the time from the key to the next frame. The keys type and erase a
/// letter in the terminal under the pointer, so each one changes the picture. Before each key the
/// session waits for `settle`, longer than the frames of the key before it take to come.
pub(crate) async fn key_to_frame(hub: &mut Hub, count: usize, settle: Duration) -> Vec<Duration> {
    let mut times = Vec::with_capacity(count);
    for index in 0..count {
        // The picture is still before each key, so the next frame is the key's.
        hub.listen(settle).await;
        let keysym = if index % 2 == 0 {
            u32::from('x')
        } else {
            BACKSPACE
        };
        let before = hub.frames.len();
        let sent = Instant::now();
        hub.press(keysym, true).await;
        hub.press(keysym, false).await;
        if hub
            .until(Duration::from_secs(10), |hub| hub.frames.len() > before)
            .await
        {
            times.push(hub.frames[before] - sent);
        }
    }
    times
}

/// The time below which `part` (0 to 1) of `times` are: the nearest rank.
pub(crate) fn percentile(times: &[Duration], part: f64) -> Duration {
    let mut sorted = times.to_vec();
    sorted.sort_unstable();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "a rank of a few dozen times"
    )]
    let rank = ((part * sorted.len() as f64).ceil() as usize).clamp(1, sorted.len().max(1));
    sorted.get(rank - 1).copied().unwrap_or_default()
}

/// The frames that came in `phase` of a link that started at `started`.
pub(crate) fn frames_in(frames: &[Instant], started: Instant, phase: Phase) -> Frames {
    let (from, to) = (started + phase.from, started + phase.to);
    let mut times = vec![from];
    times.extend(
        frames
            .iter()
            .copied()
            .filter(|time| (from..to).contains(time)),
    );
    let count = times.len() - 1;
    times.push(to);
    let gaps: Vec<Duration> = times.windows(2).map(|pair| pair[1] - pair[0]).collect();
    #[expect(clippy::cast_precision_loss, reason = "a count of frames")]
    let each_second = count as f64 / phase.length().as_secs_f64();
    Frames {
        each_second,
        frozen: gaps.iter().filter(|gap| **gap > FROZEN).count(),
        longest_gap: gaps.iter().max().copied().unwrap_or_default(),
    }
}

/// The time from `after` to the first frame that came after it.
pub(crate) fn first_frame_after(frames: &[Instant], after: Instant) -> Option<Duration> {
    frames
        .iter()
        .find(|time| **time > after)
        .map(|time| *time - after)
}
