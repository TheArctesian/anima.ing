//! What an agent program can do in Code (THR-214), as `anima code models` says it to a person.

use agent_threads::control::ProgramState;
use agent_threads::drive::{Capabilities, Control, Mode};

/// One line for a program whose runner said what it can do.
pub(super) fn line(program: &str, state: &ProgramState) -> Option<String> {
    let can = state.can.as_ref()?;
    Some(format!(
        "{program}: modes {}; {}.",
        modes(can),
        controls(can)
    ))
}

fn modes(can: &Capabilities) -> String {
    let words: Vec<&str> = can.modes.iter().map(|mode| mode_words(*mode)).collect();
    words.join(", ")
}

/// Each control, with the version at which it was seen or "not measured".
fn controls(can: &Capabilities) -> String {
    let words: Vec<String> = can
        .controls
        .iter()
        .filter(|held| held.control != Control::Unknown)
        .map(|held| {
            let seen = held
                .seen_at
                .as_deref()
                .map_or_else(|| "not measured".to_owned(), |at| format!("seen at {at}"));
            format!("{} ({seen})", control_words(held.control))
        })
        .collect();
    words.join(", ")
}

const fn mode_words(mode: Mode) -> &'static str {
    match mode {
        Mode::FullAccess => "Full access",
        Mode::AcceptEdits => "Accept edits",
        Mode::Ask => "Ask",
        Mode::Plan => "Plan",
    }
}

const fn control_words(control: Control) -> &'static str {
    match control {
        Control::ForkEachTurn => "side chat from any turn",
        Control::Steer => "steer",
        Control::Approvals => "approvals",
        Control::Questions => "questions",
        Control::PlanSteps => "plan steps",
        Control::Images => "images",
        Control::Limits => "limits",
        Control::Models => "models",
        Control::Unknown => "a newer control",
    }
}
