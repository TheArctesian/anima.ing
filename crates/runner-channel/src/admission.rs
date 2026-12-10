//! Whether a runner takes runs (K12 Sections 2.4 and 9, OD-THR159 B). A runner starts on each
//! hub, but it takes no run while its route out is open, and none on a slice too small for one.
//! Both programs use this one rule: the runner to refuse a `start`, the hub for
//! `hubRunner.state`. The figures of the need are parameters ([`Need::PLACEHOLDER`] until TH219
//! measures a run).

use crate::message::{Egress, Limits};

/// The memory that one run and the hub with its database need, in MiB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Need {
    pub run_mib: u64,
    pub hub_mib: u64,
}

impl Need {
    /// 1,024 MiB for one run and 1,024 MiB for the hub and its database: placeholders that TH219
    /// replaces with measured figures (K12 Section 9).
    pub const PLACEHOLDER: Self = Self {
        run_mib: 1024,
        hub_mib: 1024,
    };
}

/// What the rule decides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Admission {
    /// The runner takes runs.
    Takes,
    /// The route out is open: the firewall step is missing (K12 Section 2.4).
    EgressOpen,
    /// The slice cannot hold one run, or leaves too little for the hub (K12 Section 9). Also
    /// when the runner sent no limits or has no slot.
    TooSmall,
}

/// Whether a runner with this route out, these limits and this count of slots takes runs. An
/// open route out wins over a small slice: it is the step that the operator must do first.
#[must_use]
pub fn judge(egress: Egress, limits: Option<&Limits>, slots: u32, need: Need) -> Admission {
    if egress == Egress::Open {
        return Admission::EgressOpen;
    }
    let Some(limits) = limits else {
        return Admission::TooSmall;
    };
    if slots == 0 {
        return Admission::TooSmall;
    }
    let each_run = limits.memory_mib / u64::from(slots);
    let left_for_hub = limits.host_memory_mib.saturating_sub(limits.memory_mib);
    if each_run < need.run_mib || left_for_hub < need.hub_mib {
        Admission::TooSmall
    } else {
        Admission::Takes
    }
}

#[cfg(test)]
mod tests {
    use super::{Admission, Need, judge};
    use crate::message::{Egress, Limits};

    fn limits(memory_mib: u64, host_memory_mib: u64) -> Limits {
        Limits {
            memory_mib,
            processors: 1.0,
            host_memory_mib,
            host_processors: 4,
            free_disk_mib: 18_000,
        }
    }

    #[test]
    fn k12_9_a_slice_that_holds_each_slot_takes_runs() {
        let taken = judge(
            Egress::Restricted,
            Some(&limits(2048, 7820)),
            2,
            Need::PLACEHOLDER,
        );
        assert_eq!(taken, Admission::Takes);
    }

    #[test]
    fn k12_9_too_little_memory_for_each_slot_is_too_small() {
        let judged = judge(
            Egress::Restricted,
            Some(&limits(2048, 7820)),
            3,
            Need::PLACEHOLDER,
        );
        assert_eq!(judged, Admission::TooSmall);
    }

    #[test]
    fn k12_9_a_hosted_hub_of_one_and_a_half_gib_is_too_small() {
        // HAG-002: 1.5 GiB in all; the runner gets at most 512 MiB after the hub.
        let judged = judge(
            Egress::Restricted,
            Some(&limits(512, 1536)),
            1,
            Need::PLACEHOLDER,
        );
        assert_eq!(judged, Admission::TooSmall);
    }

    #[test]
    fn k12_9_too_little_left_for_the_hub_is_too_small() {
        let judged = judge(
            Egress::Unknown,
            Some(&limits(4096, 4096)),
            1,
            Need::PLACEHOLDER,
        );
        assert_eq!(judged, Admission::TooSmall);
    }

    #[test]
    fn k12_9_no_limits_or_no_slot_is_too_small() {
        assert_eq!(
            judge(Egress::Restricted, None, 2, Need::PLACEHOLDER),
            Admission::TooSmall
        );
        assert_eq!(
            judge(
                Egress::Restricted,
                Some(&limits(8192, 16_384)),
                0,
                Need::PLACEHOLDER
            ),
            Admission::TooSmall
        );
    }

    #[test]
    fn k12_2_4_an_open_route_out_takes_no_run_whatever_the_size() {
        let judged = judge(
            Egress::Open,
            Some(&limits(8192, 16_384)),
            1,
            Need::PLACEHOLDER,
        );
        assert_eq!(judged, Admission::EgressOpen);
    }

    #[test]
    fn k12_2_4_an_unknown_route_out_still_takes_runs() {
        let judged = judge(
            Egress::Unknown,
            Some(&limits(2048, 7820)),
            1,
            Need::PLACEHOLDER,
        );
        assert_eq!(judged, Admission::Takes);
    }

    #[test]
    fn k12_9_the_need_is_a_parameter() {
        let small = Need {
            run_mib: 256,
            hub_mib: 256,
        };
        assert_eq!(
            judge(Egress::Restricted, Some(&limits(512, 1536)), 1, small),
            Admission::Takes
        );
    }
}
