use super::*;

#[test]
fn failed_first_setup_restores_krfb_but_a_confirmed_local_choice_survives_retries() {
    let folder = tempfile::tempdir().unwrap();
    let home = Home::at(folder.path().join("daemon"));
    home.ensure().unwrap();
    drop(Selection::start(&home).unwrap());
    assert!(
        !selected(&home),
        "failed first enable must not disable krfb forever"
    );
    let mut accepted = Selection::start(&home).unwrap();
    accepted.keep();
    drop(accepted);
    assert!(selected(&home));
    drop(Selection::start(&home).unwrap());
    assert!(
        selected(&home),
        "a failed retry must not restore remote control"
    );
}
