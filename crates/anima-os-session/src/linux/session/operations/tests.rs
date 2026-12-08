use super::{super::Session, Kind, OPERATIONS, kind, published};
use crate::linux::{Error, operator_activity::Action};
use serde_json::json;

#[test]
fn each_operation_is_listed_once() {
    let mut names: Vec<_> = OPERATIONS.iter().map(|(name, _)| *name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), OPERATIONS.len());
}

#[test]
fn the_status_poll_and_the_network_scan_never_hold_the_page_busy() {
    assert_eq!(kind("status"), Some(Kind::Background));
    assert_eq!(kind("scan"), Some(Kind::Background));
    let published = published();
    assert_eq!(published["status"], "background");
    assert_eq!(published["restart"], "destructive");
    assert_eq!(published["displays"], "read");
    assert_eq!(published["update-download"], "change");
    assert_eq!(
        published.as_object().map(serde_json::Map::len),
        Some(OPERATIONS.len())
    );
}

#[test]
fn an_operation_that_records_activity_is_never_a_read() {
    for (name, kind) in OPERATIONS {
        if Action::for_operation(name).is_some() {
            assert!(!kind.reads(), "{name} records activity but runs as a read");
        }
    }
}

#[test]
fn reads_run_beside_a_change_and_a_second_change_waits() {
    let session = Session::new();
    let change = session.mutation_guard(Kind::Change).expect("first change");
    assert!(change.is_some());
    assert!(matches!(session.mutation_guard(Kind::Read), Ok(None)));
    assert!(matches!(session.mutation_guard(Kind::Background), Ok(None)));
    assert!(session.mutation_guard(Kind::Change).is_err());
    assert!(
        session
            .mutation_guard(Kind::Destructive("Confirm."))
            .is_err()
    );
}

#[tokio::test]
async fn a_destructive_operation_without_confirmation_is_refused_before_it_runs() {
    let session = Session::new();
    for (name, kind) in OPERATIONS {
        let Kind::Destructive(message) = kind else {
            continue;
        };
        for args in [
            json!({}),
            json!({"confirmed": false}),
            json!({"confirmed": "true"}),
        ] {
            match session.dispatch(name, args).await {
                Err(Error::Refused(text)) => assert_eq!(text, *message, "{name}"),
                other => panic!("{name} was not refused: {:?}", other.map(|_| ())),
            }
        }
    }
}

#[tokio::test]
async fn an_unknown_operation_is_refused() {
    let session = Session::new();
    for name in ["", "STATUS", "status ", "unlock", "lock", "shell"] {
        assert!(matches!(
            session.dispatch(name, json!({})).await,
            Err(Error::Refused("Unsupported operation."))
        ));
    }
}

/// The browser tests of the console answer the unlock with this copy of the list.
#[test]
fn the_console_test_fixture_holds_the_published_list() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../os/tests/console/operations.json");
    let expected = format!(
        "{}\n",
        serde_json::to_string_pretty(&published()).expect("list")
    );
    if std::env::var_os("ANIMA_WRITE_OPERATIONS").is_some() {
        std::fs::write(&path, &expected).expect("write the fixture");
    }
    let Ok(actual) = std::fs::read_to_string(&path) else {
        // The Nix build of the session copies only the crates, not the console tests.
        assert!(!path.parent().is_some_and(std::path::Path::exists));
        return;
    };
    assert_eq!(
        actual,
        expected,
        "run ANIMA_WRITE_OPERATIONS=1 cargo test -p anima-os-session to write {}",
        path.display()
    );
}
