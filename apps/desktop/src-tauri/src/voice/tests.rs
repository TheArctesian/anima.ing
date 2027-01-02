use std::{fs, os::unix::net::UnixStream, path::Path, thread};

use anima_cli::model_address::{HearError, NotReady};
use anima_microphone::message::{Order, Permission, Reply};
use zeroize::Zeroizing;

use super::{
    bar::Line,
    error::VoiceError,
    microphone::Microphone,
    place::{APP, FILES, carried, copy, same},
    saved::{self, Choice, TalkKey},
    turn::{no_words, waits_to_try},
};
use crate::carried::DevFolders;

/// A microphone program that answers each order with these replies.
fn program(answers: fn(Order) -> Vec<Reply>) -> Microphone {
    let (ours, mut theirs) = UnixStream::pair().unwrap();
    thread::spawn(move || {
        while let Ok(Some(order)) = Order::read(&mut theirs) {
            for reply in answers(order) {
                reply.write(&mut theirs).unwrap();
            }
        }
    });
    Microphone::over(ours).unwrap()
}

fn samples(byte: u8) -> Reply {
    Reply::Samples(Zeroizing::new(vec![byte; 4]))
}

#[test]
fn a_recording_is_all_the_samples_in_their_order() {
    let mut microphone = program(|order| match order {
        Order::Tell => vec![Reply::Permission(Permission::Allowed)],
        Order::Start => vec![samples(1), samples(2)],
        Order::Stop => vec![samples(3), Reply::Stopped],
        Order::Ask => vec![],
    });
    for _ in 0..2 {
        microphone.record().unwrap();
        assert_eq!(
            microphone.finish().unwrap().as_slice(),
            [1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3]
        );
    }
}

#[test]
fn without_the_permission_the_microphone_is_never_told_to_open() {
    let mut microphone = program(|order| match order {
        Order::Tell => vec![Reply::Permission(Permission::Denied)],
        Order::Start => panic!("the microphone was told to open"),
        _ => vec![Reply::Stopped],
    });
    assert_eq!(microphone.record(), Err(VoiceError::MicrophoneOff));
}

#[test]
fn a_microphone_that_does_not_open_or_a_program_that_ends_is_a_failure() {
    let mut closed = program(|order| match order {
        Order::Tell => vec![Reply::Permission(Permission::Allowed)],
        Order::Start => vec![Reply::NotOpened],
        _ => vec![Reply::Stopped],
    });
    closed.record().unwrap();
    assert_eq!(closed.finish().unwrap_err(), VoiceError::NoMicrophone);

    let (ours, theirs) = UnixStream::pair().unwrap();
    drop(theirs);
    let mut gone = Microphone::over(ours).unwrap();
    assert_eq!(gone.permission(), Err(VoiceError::MicrophoneProgram));
}

#[test]
fn the_choice_is_kept_and_a_broken_file_means_off() {
    let folder = tempfile::tempdir().unwrap();
    assert_eq!(saved::load(folder.path()), Choice::default());
    assert!(!Choice::default().talk);
    let choice = Choice {
        talk: true,
        key: TalkKey::RightCommand,
    };
    saved::save(folder.path(), choice).unwrap();
    assert_eq!(saved::load(folder.path()), choice);
    fs::write(folder.path().join("voice-control.json"), "{").unwrap();
    assert_eq!(saved::load(folder.path()), Choice::default());
}

#[test]
fn ext_025_the_extension_set_off_ends_the_listening_and_keeps_the_key() {
    let listens = Choice {
        talk: true,
        key: TalkKey::F5,
    };
    let silent = listens.silenced().unwrap();
    assert_eq!((silent.talk, silent.key), (false, TalkKey::F5));
    assert_eq!(silent.silenced(), None);
}

fn bundle(at: &Path, text: &str) {
    for file in FILES {
        fs::create_dir_all(at.join(file).parent().unwrap()).unwrap();
        fs::write(at.join(file), text).unwrap();
    }
}

#[test]
fn a_new_build_replaces_the_microphone_program_and_the_same_build_does_not() {
    let room = tempfile::tempdir().unwrap();
    // The checks of a folder that others can change need the real path.
    let room = room.path().canonicalize().unwrap();
    let (new, placed) = (room.join("new"), room.join("placed").join(APP));
    bundle(&new, "two");
    fs::create_dir_all(room.join("placed")).unwrap();
    bundle(&placed, "one");
    fs::write(placed.join("left-over"), "x").unwrap();
    assert!(!same(&new, &placed));

    // The system's folder for temporary files can be one that others may write; then the copy is refused as a whole.
    if copy(&new, &placed).is_ok() {
        assert!(same(&new, &placed));
        assert!(!placed.join("left-over").exists());
    } else {
        assert_eq!(fs::read_to_string(placed.join(FILES[0])).unwrap(), "one");
    }
}

#[test]
fn a_release_takes_the_microphone_program_from_its_own_bundle_only() {
    let room = tempfile::tempdir().unwrap();
    let contents = room.path().join("Anima.ing.app/Contents");
    let executable = contents.join("MacOS/anima-desktop");
    let resources = contents.join("Resources/microphone").join(APP);
    fs::create_dir_all(&resources).unwrap();
    let dev = DevFolders {
        programs: Some(room.path().to_path_buf()),
        tree: None,
    };
    assert_eq!(carried(&executable, true, &dev), Some(resources));
    assert_eq!(carried(&executable, false, &dev), None);
    assert_eq!(carried(&executable, false, &DevFolders::default()), None);
}

#[test]
fn each_reason_of_the_daemon_has_a_sentence() {
    for reason in [
        "memory_busy",
        "quiet_hours",
        "copy_changed",
        "a_later_reason",
    ] {
        let text = no_words(&HearError::NotReady(NotReady::Stopped(reason.to_owned())));
        assert!(text.ends_with('.') && !text.contains('_'));
    }
}

#[test]
fn the_key_asks_again_only_for_a_model_that_the_daemon_would_try_later() {
    let stopped = |reason: &str| NotReady::Stopped(reason.to_owned());
    for reason in ["load_failed", "memory_busy"] {
        assert!(waits_to_try(&stopped(reason)), "{reason}");
    }
    for reason in [
        "probe_failed",
        "stopped_by_hub",
        "quiet_hours",
        "switch_off",
    ] {
        assert!(!waits_to_try(&stopped(reason)), "{reason}");
    }
    assert!(!waits_to_try(&NotReady::Loading));
    assert!(!waits_to_try(&NotReady::Off));
}

#[test]
fn the_voice_bar_distinguishes_listening_from_transcribing() {
    for (line, kind, text) in [
        (Line::live(), "live", "Listening"),
        (Line::work(), "work", "Reading your words"),
    ] {
        assert_eq!(
            serde_json::to_value(line).unwrap(),
            serde_json::json!({ "kind": kind, "text": text, "detail": "" })
        );
    }
}

#[test]
fn the_voice_bar_keeps_transcripts_and_errors_distinct() {
    let words = "Open \"Café\"\n次へ";
    assert_eq!(
        serde_json::to_value(Line::heard(words)).unwrap(),
        serde_json::json!({
            "kind": "heard",
            "text": words,
            "detail": "Anima cannot press controls yet."
        })
    );
    let error = "Stopped. Nothing was pressed.";
    assert_eq!(
        serde_json::to_value(Line::bad(error)).unwrap(),
        serde_json::json!({ "kind": "bad", "text": error, "detail": "" })
    );
}
