use super::{super::status, Finding, finding::gibibytes};
use anima_os_maintenance::{Error, pressure};

/// Below this share of available memory, the kernel is about to stop programs.
const LOW_PERCENT: u64 = 5;

#[derive(Clone, Copy)]
enum Pressure {
    Clear,
    Held,
    Unknown,
}

pub fn check() -> Finding {
    let (total, available) = status::memory();
    let pressure = match pressure::require_clear() {
        Ok(()) => Pressure::Clear,
        Err(Error::HostingPressure) => Pressure::Held,
        Err(_) => Pressure::Unknown,
    };
    judge(total.zip(available), pressure)
}

fn judge(memory: Option<(u64, u64)>, pressure: Pressure) -> Finding {
    if matches!(pressure, Pressure::Held) {
        return Finding::problem(
            "Hosted applications are short of memory, so new agent work and builds wait. Stop a workload that you do not need.",
        );
    }
    let Some((total, available)) = memory else {
        return Finding::unchecked("The memory of this computer could not be read.");
    };
    let share = format!(
        "{} of {} memory is available",
        gibibytes(available),
        gibibytes(total)
    );
    if available < total / 100 * LOW_PERCENT {
        return Finding::problem(format!(
            "Only {share}. Stop a workload that you do not need."
        ));
    }
    match pressure {
        Pressure::Unknown => Finding::unchecked(format!(
            "{share}, but the memory protection of hosted applications gave no recent reading. Check again in a minute."
        )),
        Pressure::Clear | Pressure::Held => Finding::ok(format!("{share}.")),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        super::{State, finding::GIB},
        Pressure, judge,
    };

    #[test]
    fn memory_is_ok_only_with_room_and_a_clear_reading_of_the_pressure() {
        let (roomy, full) = (Some((16 * GIB, 8 * GIB)), Some((16 * GIB, GIB / 2)));
        for (memory, pressure, state) in [
            (roomy, Pressure::Clear, State::Ok),
            (full, Pressure::Clear, State::Problem),
            (full, Pressure::Unknown, State::Problem),
            (roomy, Pressure::Held, State::Problem),
            (None, Pressure::Held, State::Problem),
            (roomy, Pressure::Unknown, State::CouldNotCheck),
            (None, Pressure::Clear, State::CouldNotCheck),
        ] {
            let finding = judge(memory, pressure);
            assert_eq!(finding.state, state, "{}", finding.reason);
        }
    }
}
