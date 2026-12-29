use super::*;

fn at(text: &str) -> DateTime<Utc> {
    text.parse().unwrap()
}

fn stored(complete: bool) -> Copied {
    Copied {
        copy: "ab".repeat(32).parse().unwrap(),
        files: 1,
        bytes: 1,
        added: 1,
        unreadable: 0,
        complete,
    }
}

#[test]
fn a_try_that_did_not_finish_keeps_the_newest_good_copy() {
    let (turn, first) = (at("2026-06-10T03:00:00Z"), at("2026-06-10T03:05:00Z"));
    let mut history = History::default();
    history.record((turn, first), &Ok(stored(true)));
    let later = at("2026-06-10T04:00:00Z");
    history.record((turn, later), &Ok(stored(false)));
    assert_eq!(history.copied, Some(first));
    assert_eq!(history.failure, Some(Reason::Incomplete));
    history.record((turn, later), &Ok(stored(true)));
    assert_eq!(history.failure, None);
}

#[test]
fn the_wait_for_an_absent_place_starts_again_each_turn() {
    let away = Err(Reason::TargetAway.into());
    let (turn, first) = (at("2026-06-10T03:00:00Z"), at("2026-06-10T03:00:10Z"));
    let mut history = History::default();
    history.record((turn, first), &away);
    history.record((turn, at("2026-06-10T03:15:00Z")), &away);
    assert_eq!(history.away_since, Some(first));
    let (turn, second) = (at("2026-06-11T03:00:00Z"), at("2026-06-11T03:00:10Z"));
    history.record((turn, second), &away);
    assert_eq!(history.away_since, Some(second));
}

#[test]
fn the_record_survives_a_restart_and_damage_is_reported() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("state.json");
    assert_eq!(State::read(&path).unwrap(), State::default());

    let mut state = State::default();
    let moment = at("2026-06-10T03:00:00Z");
    let history = state.things.entry("app:photos".parse().unwrap());
    history
        .or_default()
        .record((moment, moment), &Ok(stored(true)));
    state.write(&path).unwrap();
    assert_eq!(State::read(&path).unwrap(), state);

    let written = fs::read_to_string(&path).unwrap();
    for damage in [
        written[..written.len() / 2].to_owned(),
        written.replace("\"version\":1", "\"version\":2"),
    ] {
        fs::write(&path, damage).unwrap();
        assert_eq!(State::read(&path).unwrap_err().reason, Reason::NeedsPerson);
    }
}
