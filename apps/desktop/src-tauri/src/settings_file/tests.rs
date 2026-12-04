use super::{SettingsError, read, write};
use serde_json::json;

#[test]
fn manual_edits_and_invalid_documents_survive_a_save() {
    let folder = tempfile::tempdir().expect("temporary folder");
    let first = write(
        folder.path(),
        None,
        &json!({"version":1,"appearance":{"theme":"dark"}}),
    )
    .expect("first save");
    let edited = "{\"version\":1,\"appearance\":{\"theme\":\"light\"}}";
    std::fs::write(folder.path().join("settings.json"), edited).expect("manual edit");
    assert!(matches!(
        write(folder.path(), first.text.as_deref(), &json!({"version":1})),
        Err(SettingsError::Changed)
    ));
    assert_eq!(
        read(folder.path()).expect("read edit").text.as_deref(),
        Some(edited)
    );
    std::fs::write(folder.path().join("settings.json"), "unfinished {").expect("unfinished edit");
    assert!(matches!(
        write(folder.path(), Some(edited), &json!({"version":1})),
        Err(SettingsError::Invalid)
    ));
    assert_eq!(
        std::fs::read_to_string(folder.path().join("settings.json")).expect("unchanged"),
        "unfinished {"
    );
}

#[test]
fn settings_round_trip_without_changing_the_cli_file() {
    let folder = tempfile::tempdir().expect("temporary folder");
    std::fs::write(folder.path().join("config.json"), "cli contexts").expect("CLI fixture");
    let value = json!({"version":1,"code":{"fontSize":18},"hubs":{"https://hub.example.com":{"retention":{"AUDIT_LOG":90}}}});
    write(folder.path(), None, &value).expect("write settings");
    let shown = read(folder.path()).expect("read settings");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&shown.text.expect("saved text")).expect("JSON"),
        value
    );
    assert_eq!(
        std::fs::read_to_string(folder.path().join("config.json")).expect("CLI unchanged"),
        "cli contexts"
    );
}
