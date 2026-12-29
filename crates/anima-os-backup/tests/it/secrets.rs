//! Planted secrets must reach restic and nothing else.
use std::{fs, net::TcpListener, time::Duration};

use anima_os_backup::{CopySource, History, Location, Login, Secret, State};

use crate::fake::{COPY, Fake, manifest};

const PLANTED: [&str; 3] = ["PLANTED-KEY", "PLANTED-LOGIN", "PLANTED-FILE-NAME"];

/// restic puts every secret into its answers.
fn planted() -> (Fake, TcpListener) {
    let answer = format!(
        r#"
echo '{{"message_type":"error","error":{{"message":"open PLANTED-FILE-NAME: PLANTED-LOGIN"}},"during":"archival","item":"/PLANTED-FILE-NAME"}}' >&2
echo 'Fatal: PLANTED-KEY' >&2
if [ "$3" = snapshots ]; then exit 12; fi
echo '{{"message_type":"status","current_files":["/PLANTED-FILE-NAME"]}}'
echo '{{"message_type":"summary","snapshot_id":"{COPY}"}}'
exit 3"#
    );
    let mut fake = Fake::new(&answer);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    fs::write(&fake.place.password_file, PLANTED[0]).unwrap();
    fake.place.location = Location::Server {
        address: listener.local_addr().unwrap(),
        repository: "attic".into(),
        login: Login {
            user: "attic".into(),
            password: Secret::new(PLANTED[1]),
        },
    };
    (fake, listener)
}

#[test]
fn a_planted_secret_is_in_no_argument_record_or_message() {
    let (fake, _listener) = planted();

    let manifest_file = fake.path("manifest.json");
    let source = CopySource {
        manifest: &manifest("app:photos"),
        manifest_file: &manifest_file,
        server: "attic",
        paths: &[fake.path("source")],
        limit: Duration::from_secs(60),
    };
    let mut steps = Vec::new();
    let copied = fake.repository().copy(&source, &mut |step| {
        steps.push(serde_json::to_string(&step).unwrap());
    });
    let failure = fake.repository().copies(None).unwrap_err();

    let mut history = History::default();
    let now = "2026-06-10T03:00:00Z".parse().unwrap();
    history.record((now, now), &copied);
    let mut state = State::default();
    let place = state.places.entry(uuid::Uuid::now_v7()).or_default();
    place.things.insert("app:photos".parse().unwrap(), history);
    let state_file = fake.path("state.json");
    state.write(&state_file).unwrap();

    let shown = [
        fake.arguments(),
        fs::read_to_string(state_file).unwrap(),
        fs::read_to_string(manifest_file).unwrap(),
        steps.concat(),
        serde_json::to_string(&copied.unwrap()).unwrap(),
        serde_json::to_string(&failure).unwrap(),
        format!("{failure} {failure:?} {:?} {:?}", fake.place, fake.engine),
    ];
    for (place, text) in shown.iter().enumerate() {
        assert!(!text.is_empty(), "place {place} was not searched");
        for secret in PLANTED {
            assert!(!text.contains(secret), "{secret} is in place {place}");
        }
    }
    let environment = fs::read_to_string(fake.path("environment")).unwrap();
    assert!(environment.contains("RESTIC_REST_PASSWORD=PLANTED-LOGIN"));
    assert!(!environment.contains("PLANTED-KEY"));
}

#[test]
fn restic_gets_nothing_of_the_environment_of_this_program() {
    let fake = Fake::new("exit 1");
    assert!(std::env::var_os("CARGO_MANIFEST_DIR").is_some());
    let _ = fake.repository().copies(None);
    let environment = fs::read_to_string(fake.path("environment")).unwrap();
    assert!(environment.contains("RESTIC_PASSWORD_FILE="));
    assert!(!environment.contains("CARGO"), "{environment}");
}
