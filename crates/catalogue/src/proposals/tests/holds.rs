use super::{crate_folder, entry, shipped};
use crate::{
    proposals::{HoldsError, holds},
    shipped as catalogue,
};

/// The static test of the hold list that ships: each hold names an entry of the catalogue at
/// the version that the entry has, once, with a reason.
#[test]
fn h318_each_hold_of_the_list_names_an_entry_at_its_version() {
    let text = std::fs::read_to_string(crate_folder().join("holds.json")).expect("holds.json");
    let found = holds(&text, &catalogue()).expect("the hold list is of its form");
    for hold in &found {
        assert_eq!(
            entry(&shipped(&hold.entry)).version,
            hold.version,
            "{}",
            hold.entry
        );
    }
}

fn read(text: &str) -> Result<usize, HoldsError> {
    holds(text, &catalogue()).map(|found| found.len())
}

fn list(holds: &[String]) -> String {
    format!(r#"{{"holds": [{}]}}"#, holds.join(", "))
}

fn hold(entry: &str, version: &str, reason: &str) -> String {
    format!(r#"{{"entry": "{entry}", "version": "{version}", "reason": "{reason}"}}"#)
}

const REASON: &str = "Its next release moves its data.";

/// The hold of Ollama at its version, and that version.
fn kept() -> (String, String) {
    let version = entry(&shipped("ollama")).version;
    (hold("ollama", &version, REASON), version)
}

/// Runtipi named two images in one string, `"nextcloud, grav"`, and so held neither, with no
/// word, for four months (runtipi/runtipi-appstore#11856).
#[test]
fn h318_a_hold_of_no_entry_or_of_an_other_version_refuses_the_whole_list() {
    let (kept, version) = kept();
    assert_eq!(read(&list(std::slice::from_ref(&kept))).ok(), Some(1));
    let two = hold("ollama, immich", &version, REASON);
    assert!(matches!(
        read(&list(&[kept.clone(), two])),
        Err(HoldsError::NoEntry(_))
    ));
    let old = hold("ollama", "0.0.1", REASON);
    assert!(matches!(
        read(&list(&[old])),
        Err(HoldsError::NotAtVersion(_))
    ));
    let silent = hold("ollama", &version, " ");
    assert!(matches!(
        read(&list(&[silent])),
        Err(HoldsError::NoReason(_))
    ));
    assert!(matches!(
        read(&list(&[kept.clone(), kept])),
        Err(HoldsError::Twice(_))
    ));
}

#[test]
fn h318_a_key_that_is_not_of_the_form_refuses_the_whole_list() {
    let (kept, _) = kept();
    let typed = kept.replace("\"entry\"", "\"entyr\"");
    assert!(
        matches!(read(&list(&[typed])), Err(HoldsError::NotReadable(_))),
        "a key typed wrong"
    );
    let extra = kept.replace('}', r#", "until": "2027-01-01"}"#);
    assert!(
        matches!(read(&list(&[extra])), Err(HoldsError::NotReadable(_))),
        "an unknown key"
    );
    assert!(matches!(
        read(r#"{"hold": []}"#),
        Err(HoldsError::NotReadable(_))
    ));
}
