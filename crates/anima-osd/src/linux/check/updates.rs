use super::{super::status::read_text, Finding, UnitState, unit};
use anima_os_maintenance::update_window::UPDATE_STATE;
use std::{io, path::Path};

pub async fn check() -> Finding {
    let (search, health) = tokio::join!(
        unit("anima-update-check.service"),
        unit("anima-update-health.service")
    );
    judge(phase(Path::new(UPDATE_STATE)).as_deref(), search, health)
}

/// The retained phase of the updater. A computer that never staged an update has no record.
fn phase(path: &Path) -> Option<String> {
    let text = match read_text(path, 65_536) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Some("idle".into()),
        Err(_) => return None,
    };
    let state: serde_json::Value = serde_json::from_str(&text).ok()?;
    Some(state["phase"].as_str()?.to_owned())
}

fn judge(phase: Option<&str>, search: UnitState, health: UnitState) -> Finding {
    if phase == Some("rolled-back") {
        return Finding::problem(
            "The last update did not start correctly, so this computer went back to the version before it. It works as before; look in Updates for a newer release.",
        );
    }
    if health == UnitState::Failed {
        return Finding::problem(
            "The check after the last update failed. Restart this computer, then open Updates.",
        );
    }
    if search == UnitState::Failed {
        return Finding::problem(
            "The last search for updates failed. Check the network, then choose Check for updates in Updates.",
        );
    }
    if search == UnitState::Unknown || health == UnitState::Unknown {
        return Finding::unchecked("The state of the update service could not be read.");
    }
    match phase {
        Some("booting") => Finding::unchecked(
            "A new version is still being confirmed. Check again in a few minutes.",
        ),
        Some("staged") => {
            Finding::ok("An update is ready. Restart into it from Updates when it suits you.")
        }
        Some("idle" | "current" | "withdrawn") => Finding::ok("No update has failed."),
        _ => Finding::unchecked("The update record could not be read."),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        super::State,
        UnitState::{Active, Failed, Inactive, Unknown},
        judge, phase,
    };
    use std::fs;

    #[test]
    fn a_failed_update_or_search_is_a_problem_and_an_unread_part_is_never_ok() {
        for (phase, search, health, state) in [
            (Some("idle"), Inactive, Active, State::Ok),
            (Some("current"), Inactive, Active, State::Ok),
            (Some("staged"), Inactive, Active, State::Ok),
            (Some("rolled-back"), Inactive, Active, State::Problem),
            (Some("current"), Failed, Active, State::Problem),
            (Some("current"), Inactive, Failed, State::Problem),
            (Some("booting"), Inactive, Active, State::CouldNotCheck),
            (Some("unheard-of"), Inactive, Active, State::CouldNotCheck),
            (Some("current"), Unknown, Active, State::CouldNotCheck),
            (Some("current"), Inactive, Unknown, State::CouldNotCheck),
            (None, Inactive, Active, State::CouldNotCheck),
        ] {
            assert_eq!(judge(phase, search, health).state, state, "{phase:?}");
        }
    }

    #[test]
    fn a_missing_record_is_idle_and_a_damaged_one_is_unknown() {
        let folder = tempfile::tempdir().unwrap();
        let record = folder.path().join("state.json");
        assert_eq!(phase(&record).as_deref(), Some("idle"));
        fs::write(&record, r#"{"phase":"staged"}"#).unwrap();
        assert_eq!(phase(&record).as_deref(), Some("staged"));
        fs::write(&record, "{").unwrap();
        assert_eq!(phase(&record), None);
    }
}
