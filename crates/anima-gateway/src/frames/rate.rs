//! How many bits each second the path to the client takes, from when its answers come (DRS-005). A frame that waits
//! on the path is only old, so the rate goes down when frames wait for each other, before the path drops anything.
//!
//! The caller gives the time, counted from the start of the session.

mod path;

use std::collections::VecDeque;
use std::time::Duration;

use super::Next;
use path::{Alone, Carried, Shortest};

const LEAST: u32 = 200_000;
/// Most paths take this. A path that takes more shows it within a second.
const FIRST: u32 = 2_000_000;
/// A frame that waits this long for the ones before it, in ms, shows that the path is full.
const WAITS: u64 = 20;
/// Up to this wait, in ms, the path has room.
const FLOWS: u64 = 5;
/// When each frame waited for this long, in ms, the path is measured again: it may have become longer.
const LASTS: u64 = 1000;
/// An answer that is late by this much, in ms, holds the next frame back: the path may have become narrow.
const LATE: u64 = 60;
/// The rate is read again after a round trip, and after this time in ms on a short path.
const LEAST_CHECK: u64 = 100;
/// The frames of one second at the full speed; one frame gets its share of the rate.
const FRAMES: u32 = 30;

#[derive(Debug)]
pub struct Rate {
    now: u32,
    most: u32,
    /// Until the first sign of a full path the rate goes up in large steps.
    searches: bool,
    shortest: Shortest,
    carried: Carried,
    /// The frames on their way, oldest first.
    unanswered: VecDeque<Sent>,
    /// When the path had taken the latest answered frame, in ms.
    left: u64,
    /// When the path has taken all frames at this rate, in ms.
    free_at: u64,
    /// Set while the length of the path is measured: at the start, and when a lower rate does not help.
    measures: Option<Alone>,
    waiting: Option<Waiting>,
    checked: Checked,
}

#[derive(Debug)]
struct Sent {
    timestamp: u64,
    bytes: u64,
    /// The bytes on the way in front of this frame when it went.
    in_front: u64,
}

/// The latest frames all waited: when the first of them went, in ms, and the rate then.
#[derive(Clone, Copy, Debug)]
struct Waiting {
    since: u64,
    rate: u32,
}

/// The frames sent since the rate was last changed, at `at` ms.
#[derive(Debug, Default)]
struct Checked {
    at: u64,
    frames: u64,
    bytes: u64,
}

impl Rate {
    /// `most` is the highest rate, in bits each second.
    #[must_use]
    pub fn new(most: u32) -> Self {
        let most = most.max(LEAST);
        Self {
            now: FIRST.min(most),
            most,
            searches: true,
            shortest: Shortest::default(),
            carried: Carried::default(),
            unanswered: VecDeque::new(),
            left: 0,
            free_at: 0,
            measures: Some(Alone::default()),
            waiting: None,
            checked: Checked::default(),
        }
    }

    pub fn set_most(&mut self, most: u32) {
        self.most = most.max(LEAST);
        self.now = self.now.min(self.most);
    }

    /// In bits each second, as they go on the wire.
    #[must_use]
    pub const fn now(&self) -> u32 {
        self.now
    }

    /// The bytes of one frame at this rate.
    #[must_use]
    pub const fn frame_bytes(&self) -> usize {
        (self.now / FRAMES / 8) as usize
    }

    /// The shortest answer of the last seconds, in ms: the path with nothing in its way.
    #[must_use]
    pub fn shortest(&self) -> Option<u64> {
        self.shortest.get()
    }

    /// When the next frame may go: one that goes before the path is free only waits behind the others.
    #[must_use]
    pub fn next(&self, now: Duration) -> Next {
        let free_at = Duration::from_millis(self.free_at);
        let holds = self.unanswered.front().is_some_and(|oldest| {
            let answer = self.left.max(oldest.timestamp)
                + self.time_of(oldest.bytes)
                + self.shortest.get().unwrap_or(0);
            self.measures.is_some() || Duration::from_millis(answer + LATE) < now
        });
        if holds {
            Next::AfterAnswer
        } else if free_at > now {
            Next::At(free_at)
        } else {
            Next::Now
        }
    }

    /// A frame of `bytes` went out with the `sync` of `timestamp`.
    pub fn sent(&mut self, timestamp: u64, bytes: usize) {
        let bytes = bytes as u64;
        let in_front = self.unanswered.iter().map(|sent| sent.bytes).sum();
        self.unanswered.push_back(Sent {
            timestamp,
            bytes,
            in_front,
        });
        self.free_at = self.free_at.max(timestamp) + self.time_of(bytes);
        self.checked.frames += 1;
        self.checked.bytes += bytes;
    }

    /// The client's `sync` with `timestamp` came at `now`. A timestamp of no frame on its way changes nothing.
    pub fn answered(&mut self, timestamp: &str, now: Duration) {
        let Ok(timestamp) = timestamp.parse::<u64>() else {
            return;
        };
        let Some(at) = self
            .unanswered
            .iter()
            .position(|sent| sent.timestamp == timestamp)
        else {
            return;
        };
        let in_front = self.unanswered[at].in_front;
        let bytes = self.unanswered.drain(..=at).map(|sent| sent.bytes).sum();
        let now = u64::try_from(now.as_millis()).unwrap_or(u64::MAX);
        let took = now.saturating_sub(timestamp);
        if self.measures.is_some() {
            self.measure((in_front, bytes, took), now);
        } else {
            self.follow((in_front, bytes, took), now);
        }
        self.free_at = self.unanswered.iter().fold(self.left, |free, sent| {
            free.max(sent.timestamp) + self.time_of(sent.bytes)
        });
    }

    /// Two frames that went alone give the length of the path, and how much it carries when their sizes differ.
    fn measure(&mut self, (in_front, bytes, took): (u64, u64, u64), now: u64) {
        let Some(alone) = self.measures.as_mut().filter(|_| in_front == 0) else {
            return;
        };
        let Some((shortest, carries)) = alone.see(bytes, took) else {
            return;
        };
        self.measures = None;
        let before = self.shortest.get();
        self.shortest.start_again(shortest, now);
        self.left = now.saturating_sub(shortest);
        let waiting = self.waiting.take();
        match (before, carries) {
            // The path is longer, so nothing was wrong with the rate.
            (Some(before), _) if shortest > before + WAITS => {
                self.change(waiting.map_or(self.now, |waiting| waiting.rate), now);
            }
            (None, Some(carries)) => self.change(carries / 10 * 9, now),
            _ => {}
        }
    }

    fn follow(&mut self, (in_front, bytes, took): (u64, u64, u64), now: u64) {
        if self.shortest.see(took, now) {
            // The shortest answer became longer: a longer path, or frames that always wait. A short dip shows which.
            self.change(self.now / 10 * 7, now);
        }
        let timestamp = now - took;
        // The answer needs the empty path; what is more than that is the time until the path had taken the frame.
        let left = now - self.shortest.get().unwrap_or(took).min(took);
        let waited = self.left.saturating_sub(timestamp);
        self.carried
            .see(bytes, left.saturating_sub(self.left.max(timestamp)));
        self.left = self.left.max(left);
        self.notice_longer(took.saturating_sub(self.time_of(bytes)), timestamp);
        if waited < FLOWS {
            self.speed_up(timestamp, now);
        } else if self.time_of(in_front) * 4 >= self.shortest.get().unwrap_or(took) + FLOWS {
            // Fewer bytes on the way cannot fill a path of this rate: then something else is in the way.
            self.slow_down(waited, timestamp, now);
        }
    }

    /// Measures the path again when no answer comes in the time that it needs with nothing in its way: `took` is
    /// without the time for the frame itself.
    fn notice_longer(&mut self, took: u64, timestamp: u64) {
        if took <= self.shortest.get().unwrap_or(took) + WAITS {
            self.waiting = None;
            return;
        }
        let first = Waiting {
            since: timestamp,
            rate: self.now,
        };
        if timestamp - self.waiting.get_or_insert(first).since >= LASTS {
            self.measures = Some(Alone::default());
        }
    }

    /// The path carries less than the rate: a frame sent at `timestamp` `waited` for the ones in front of it.
    fn slow_down(&mut self, waited: u64, timestamp: u64, now: u64) {
        let carries = self.carried.each_second();
        let rate = if waited > WAITS {
            carries / 5 * 4
        } else {
            carries
        };
        // One answer that is late for another reason must not take the whole rate away.
        let rate = rate.max(self.now / 4);
        // An answer to a frame from before the last change says only how much the path carries, not that the new rate
        // is too high.
        if rate >= self.now || timestamp < self.checked.at && rate > self.now / 5 * 4 {
            return;
        }
        self.searches = false;
        self.change(rate, now);
    }

    fn speed_up(&mut self, timestamp: u64, now: u64) {
        let wait = self.shortest.get().unwrap_or(0).max(LEAST_CHECK);
        if timestamp < self.checked.at || now - self.checked.at < wait {
            return;
        }
        // Frames much smaller than their share do not show what the path takes.
        let share = self.frame_bytes() as u64 * self.checked.frames;
        let used = self.checked.frames > 0 && self.checked.bytes * 2 >= share;
        let step = if self.searches { 4 } else { 24 };
        let rate = if used {
            self.now + self.now / step
        } else {
            self.now
        };
        self.change(rate, now);
    }

    fn change(&mut self, rate: u32, now: u64) {
        self.now = rate.clamp(LEAST, self.most);
        self.checked = Checked {
            at: now,
            ..Checked::default()
        };
    }

    /// How many ms the path needs for `bytes` at this rate.
    const fn time_of(&self, bytes: u64) -> u64 {
        bytes * 8 * 1000 / self.now as u64
    }
}
