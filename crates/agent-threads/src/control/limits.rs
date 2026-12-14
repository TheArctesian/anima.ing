//! The soft limits of the threads of this computer (THR-114).

use serde::{Deserialize, Serialize};

/// The soft limits of the threads of this computer (THR-114): guidance, raised by the person.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limits {
    pub depth: u32,
    pub children: u32,
    pub running: u32,
}

/// One of the three soft limits (THR-071, THR-114).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Guidance {
    /// The depth of a tree: how many parents are above its deepest thread.
    Depth,
    /// The children of one thread.
    Children,
    /// The threads of this computer that run at one time.
    Running,
}

impl Guidance {
    /// The limit in words for the person, with its number in `limits`.
    #[must_use]
    pub fn words(self, limits: Limits) -> String {
        match self {
            Self::Depth => format!("a tree deeper than {} threads", limits.depth),
            Self::Children => format!("more than {} children of one thread", limits.children),
            Self::Running => format!("more than {} threads at one time", limits.running),
        }
    }
}

/// The words of the operator at a limit (THR-114, R-308).
pub const OVER_LIMIT: &str = "You are over the recommended guidance and at risk of cyberpsychosis from running this many sessions. Do you want to raise the limit?";

impl Limits {
    pub const FIRST: Self = Self {
        depth: 3,
        children: 5,
        running: 10,
    };

    /// The limit that a new thread at `depth` (0 for a root), as child number `children` + 1
    /// of its parent, with `running` threads that run already, would pass; none when it stays
    /// within the guidance.
    #[must_use]
    pub fn passed_by(self, depth: usize, children: usize, running: u32) -> Option<Guidance> {
        let over =
            |count: usize, most: u32| u32::try_from(count).map_or(true, |count| count > most);
        if over(depth, self.depth) {
            Some(Guidance::Depth)
        } else if over(children.saturating_add(1), self.children) {
            Some(Guidance::Children)
        } else if running >= self.running {
            Some(Guidance::Running)
        } else {
            None
        }
    }

    /// The next step: 5, 10, 15 after the first; then each step doubles the one before it, with
    /// no end: 10, 20, 30, then 20, 40, 60 (THR-114, the answer of the operator "Keep doubling").
    #[must_use]
    pub const fn raised(self) -> Self {
        if self.depth == Self::FIRST.depth
            && self.children == Self::FIRST.children
            && self.running == Self::FIRST.running
        {
            return Self {
                depth: 5,
                children: 10,
                running: 15,
            };
        }
        Self {
            depth: self.depth.saturating_mul(2),
            children: self.children.saturating_mul(2),
            running: self.running.saturating_mul(2),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Guidance, Limits};

    #[test]
    fn thr_114_a_new_thread_passes_the_first_limit_that_it_would_go_over() {
        let limits = Limits::FIRST;
        assert_eq!(
            limits.passed_by(3, 4, 9),
            None,
            "depth 3, child 5, thread 10"
        );
        assert_eq!(limits.passed_by(4, 0, 0), Some(Guidance::Depth));
        assert_eq!(limits.passed_by(1, 5, 0), Some(Guidance::Children));
        assert_eq!(limits.passed_by(1, 0, 10), Some(Guidance::Running));
        assert_eq!(
            limits.raised().passed_by(4, 5, 10),
            None,
            "5, 10 and 15 after a yes"
        );
        assert_eq!(
            Guidance::Children.words(limits),
            "more than 5 children of one thread"
        );
    }

    #[test]
    fn thr_114_the_soft_limits_go_to_5_10_15_then_double_with_no_end() {
        let steps: Vec<(u32, u32, u32)> =
            std::iter::successors(Some(Limits::FIRST), |limits| Some(limits.raised()))
                .take(5)
                .map(|limits| (limits.depth, limits.children, limits.running))
                .collect();
        assert_eq!(
            steps,
            [
                (3, 5, 10),
                (5, 10, 15),
                (10, 20, 30),
                (20, 40, 60),
                (40, 80, 120)
            ]
        );
        let top = Limits {
            depth: u32::MAX,
            children: u32::MAX,
            running: u32::MAX,
        };
        assert_eq!(top.raised(), top, "no overflow at the end of the numbers");
    }
}
