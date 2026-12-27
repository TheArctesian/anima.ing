//! What the answers of the client say about the path: how long it is, and how much it carries.

/// The shortest answer of the last 10 to 20 seconds, so that a path that becomes longer is noticed.
#[derive(Debug, Default)]
pub(super) struct Shortest {
    before: Option<u64>,
    latest: Option<u64>,
    since: u64,
}

impl Shortest {
    const KEPT: u64 = 10_000;
    /// Answers differ by a few ms with nothing in their way.
    const NOISE: u64 = 10;

    /// Notes an answer that took `took` ms; true when the shortest of the last seconds is longer than the one before.
    pub(super) fn see(&mut self, took: u64, now: u64) -> bool {
        let mut longer = false;
        if now.saturating_sub(self.since) >= Self::KEPT {
            longer = self
                .before
                .zip(self.latest)
                .is_some_and(|(before, latest)| latest > before + Self::NOISE);
            if self.latest.is_some() {
                self.before = self.latest.take();
            }
            self.since = now;
        }
        self.latest = Some(self.latest.map_or(took, |latest| latest.min(took)));
        longer
    }

    /// The path was measured at `now`: only its `length` in ms counts.
    pub(super) const fn start_again(&mut self, length: u64, now: u64) {
        *self = Self {
            before: None,
            latest: Some(length),
            since: now,
        };
    }

    pub(super) fn get(&self) -> Option<u64> {
        match (self.before, self.latest) {
            (Some(before), Some(latest)) => Some(before.min(latest)),
            (before, latest) => before.or(latest),
        }
    }
}

/// The latest bytes, with the time that the path was busy with them.
#[derive(Debug, Default)]
pub(super) struct Carried {
    bytes: u64,
    ms: u64,
}

impl Carried {
    /// Long enough to even out some answers, short enough that a path that becomes narrow shows at once.
    const KEPT: u64 = 100;

    pub(super) fn see(&mut self, bytes: u64, ms: u64) {
        if self.ms > Self::KEPT {
            self.bytes = self.bytes * Self::KEPT / self.ms;
            self.ms = Self::KEPT;
        }
        self.bytes += bytes;
        self.ms += ms;
    }

    /// In bits each second.
    pub(super) fn each_second(&self) -> u32 {
        u32::try_from(self.bytes * 8 * 1000 / self.ms.max(1)).unwrap_or(u32::MAX)
    }
}

/// Two answers, each to a frame that had the path for itself.
#[derive(Debug, Default)]
pub(super) struct Alone {
    first: Option<(u64, u64)>,
}

impl Alone {
    /// Sizes and times that differ by less say nothing about how much the path carries.
    const LEAST: (u64, u64) = (4096, 5);

    /// Notes an answer to `bytes` that took `took` ms. The second one gives the length of the path in ms and, when the
    /// larger frame shows it, how many bits each second it carries.
    pub(super) fn see(&mut self, bytes: u64, took: u64) -> Option<(u64, Option<u32>)> {
        let Some(first) = self.first else {
            self.first = Some((bytes, took));
            return None;
        };
        let (small, large) = if first.0 < bytes {
            (first, (bytes, took))
        } else {
            ((bytes, took), first)
        };
        let more = large.0 - small.0;
        let longer = large.1.saturating_sub(small.1).max(Self::LEAST.1);
        let carries = u32::try_from(more * 8 * 1000 / longer).unwrap_or(u32::MAX);
        Some((
            small.1.min(large.1),
            (more >= Self::LEAST.0).then_some(carries),
        ))
    }
}
