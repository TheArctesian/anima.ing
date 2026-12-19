//! When the next frame may go to the client: while the client is behind, a frame waits, so the next one holds only the newest pixels.
//! The answers to `sync` also give the client's lag (RA-067), as guacd computes it.
//!
//! The caller gives the time, counted from the start of the session.

use std::collections::VecDeque;
use std::time::Duration;

/// The shortest time between two reports of the lag to the client (RA-067).
const REPORT_INTERVAL: Duration = Duration::from_secs(1);

/// The limits of one session's frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pace {
    /// The shortest time from one frame to the next: the frame rate limit.
    pub least_interval: Duration,
    /// How many frames may be on their way to the client and not yet answered.
    pub most_unanswered: usize,
}

impl Default for Pace {
    /// Two frames on their way, one drawn and one behind it, so a fast client never waits for the gateway.
    fn default() -> Self {
        Self {
            least_interval: Duration::from_millis(33),
            most_unanswered: 2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    Now,
    At(Duration),
    /// When the client answers a frame it has.
    AfterAnswer,
}

/// How far behind the client is, from its answers to `sync` (RA-067).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lag {
    /// From a frame to its answer, with no drawing: the network, from the gateway to the client and back.
    pub round_trip: Duration,
    /// How much longer than `round_trip` the newest answer took: the client draws behind the frames.
    pub processing: Duration,
}

/// The frames of one session that the client has not answered yet.
#[derive(Debug)]
pub struct Pacing {
    pace: Pace,
    /// The timestamps of the unanswered frames, oldest first.
    unanswered: VecDeque<u64>,
    /// When the latest frame was sent, and its timestamp.
    latest: Option<(Duration, u64)>,
    answers: Answers,
    /// When the lag was last reported, and whether an answer came after it.
    reported: Option<Duration>,
    answered_since_report: bool,
}

impl Pacing {
    /// A limit of no unanswered frames would send nothing; it counts as one.
    #[must_use]
    pub fn new(pace: Pace) -> Self {
        let pace = Pace {
            most_unanswered: pace.most_unanswered.max(1),
            ..pace
        };
        Self {
            pace,
            unanswered: VecDeque::new(),
            latest: None,
            answers: Answers::default(),
            reported: None,
            answered_since_report: false,
        }
    }

    /// A new limit for the next frames (RA-069); the frames on their way stay counted.
    pub fn set_pace(&mut self, pace: Pace) {
        self.pace = Pace {
            most_unanswered: pace.most_unanswered.max(1),
            ..pace
        };
    }

    #[must_use]
    pub fn next(&self, now: Duration) -> Next {
        if self.unanswered.len() >= self.pace.most_unanswered {
            return Next::AfterAnswer;
        }
        let earliest = self
            .latest
            .map(|(sent, _)| sent.saturating_add(self.pace.least_interval));
        match earliest {
            Some(earliest) if now < earliest => Next::At(earliest),
            _ => Next::Now,
        }
    }

    /// Notes a frame sent at `now` and gives the timestamp for its `sync`; `None` when no frame may be sent now.
    /// Each timestamp is above 0 and the one before: the client starts at 0 and answers only a
    /// timestamp that differs from its own (guacamole-common-js `Guacamole.Client`).
    pub fn send(&mut self, now: Duration) -> Option<u64> {
        if self.next(now) != Next::Now {
            return None;
        }
        let timestamp = millis(now).max(self.newest_sent().saturating_add(1));
        self.latest = Some((now, timestamp));
        self.unanswered.push_back(timestamp);
        Some(timestamp)
    }

    /// The client's `sync` with `timestamp`, which came at `now`: it has drawn that frame and every frame
    /// before it. Text that is not a timestamp, and a timestamp the gateway did not send yet, answer nothing.
    pub fn answered(&mut self, timestamp: &str, now: Duration) {
        let Ok(drawn) = timestamp.parse::<u64>() else {
            return;
        };
        if drawn > self.newest_sent() {
            return;
        }
        while self.unanswered.front().is_some_and(|sent| *sent <= drawn) {
            self.unanswered.pop_front();
        }
        if self.answers.answer(drawn, millis(now)) {
            self.answered_since_report = true;
        }
    }

    /// The client's lag, from the answers so far; `None` before the first answer.
    #[must_use]
    pub const fn lag(&self) -> Option<Lag> {
        self.answers.lag
    }

    /// The lag to report at `now`: at most once each second, and only after a new answer (RA-067).
    pub fn report(&mut self, now: Duration) -> Option<Lag> {
        let due = self
            .reported
            .is_none_or(|reported| now >= reported.saturating_add(REPORT_INTERVAL));
        if !due || !self.answered_since_report {
            return None;
        }
        let lag = self.answers.lag?;
        self.reported = Some(now);
        self.answered_since_report = false;
        Some(lag)
    }

    fn newest_sent(&self) -> u64 {
        self.latest.map_or(0, |(_, timestamp)| timestamp)
    }
}

fn millis(time: Duration) -> u64 {
    u64::try_from(time.as_millis()).unwrap_or(u64::MAX)
}

// The arithmetic of `Answers::answer` is from Apache Guacamole (github.com/apache/guacamole-server),
// `src/libguac/user-handlers.c` at bb1ba8e, lines 120-151 (`__guac_handle_sync`).
// Apache Guacamole, Copyright 2020 The Apache Software Foundation. This product includes software
// developed at The Apache Software Foundation (http://www.apache.org/). Licensed to the Apache
// Software Foundation under the Apache License, Version 2.0 (crates/shortening/LICENSE-APACHE).
// Changed by Anima.ing, 2026: in Rust, with saturating whole milliseconds; the gateway keeps the
// result for its reports and logs nothing.

/// The answers so far, as guacd keeps them for one user.
#[derive(Debug, Default)]
struct Answers {
    /// The newest timestamp answered (`last_received_timestamp`).
    newest: u64,
    /// The round trip of the answer before, in ms; 0 before the first (`last_frame_duration`).
    last_frame_duration: u64,
    lag: Option<Lag>,
}

impl Answers {
    /// Reads one answer that came at `now`; false for an answer older than the newest, which changes nothing.
    fn answer(&mut self, timestamp: u64, now: u64) -> bool {
        if timestamp < self.newest {
            return false;
        }
        self.newest = timestamp;
        // The length of the frame, with the network and the client's drawing.
        let frame_duration = now.saturating_sub(timestamp);
        // The part that is drawing: the length over the frame before, which is the baseline.
        let frame_processing_lag = if self.last_frame_duration == 0 {
            0
        } else {
            frame_duration.saturating_sub(self.last_frame_duration)
        };
        let estimated_rtt = frame_duration - frame_processing_lag;
        self.last_frame_duration = estimated_rtt;
        let processing_lag = now
            .saturating_sub(self.newest)
            .saturating_sub(estimated_rtt);
        self.lag = Some(Lag {
            round_trip: Duration::from_millis(estimated_rtt),
            processing: Duration::from_millis(processing_lag),
        });
        true
    }
}
