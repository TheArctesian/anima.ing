use super::{Missed, Notes, Removing, State, Why};
use uuid::Uuid;

#[test]
fn saved_notes_read_back_the_same() {
    let place = tempfile::tempdir().unwrap();
    let path = place.path().join("daily.json");
    assert_eq!(Notes::load(&path), Notes::default());
    let mut notes = Notes::default();
    let (folder, point) = (Uuid::now_v7(), Uuid::now_v7());
    notes.count_removed(folder, 7);
    let code = Why::ClockNotSet;
    notes.folders.entry(folder).or_default().missed = Some(Missed { code, at: None });
    notes.room.state = State::OtherFiles;
    notes.room.removing = Some(Removing {
        folder,
        point,
        volume: 300,
        at: 7,
        free_before: 1,
        alone: None,
    });
    notes.save(&path).unwrap();
    assert_eq!(Notes::load(&path), notes);
}

#[test]
fn damaged_notes_start_again_and_newer_ones_are_read() {
    let place = tempfile::tempdir().unwrap();
    let path = place.path().join("daily.json");
    std::fs::write(&path, "{").unwrap();
    assert_eq!(Notes::load(&path), Notes::default());
    std::fs::write(&path, r#"{"room":{"state":"removing","new":1},"new":1}"#).unwrap();
    assert_eq!(Notes::load(&path).room.state, State::Removing);
}
