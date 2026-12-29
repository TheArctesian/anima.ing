//! The hub's updater key (R-117, LOG-007, SEC-004).

use base64::{Engine as _, engine::general_purpose::STANDARD};
use chrono::DateTime;
use updater_signature::SignatureError;

use super::tauri_key;
use crate::{
    config::Releases,
    fleet::builds::publishing::{
        signature::signed_time,
        transfer::Stop,
        updater_key::{UpdaterKey, UpdaterKeyError},
    },
};

const PASSWORD: &str = "correct horse battery";

#[test]
fn r_117_an_encrypted_key_opens_with_its_password_file() {
    let (file, public) = tauri_key(Some(PASSWORD));
    for password in [
        PASSWORD.to_owned(),
        format!("{PASSWORD}\n"),
        format!("{PASSWORD}\r\n"),
    ] {
        assert!(UpdaterKey::from_parts(file.as_bytes(), password.as_bytes(), &public).is_ok());
    }
    let (open, public) = tauri_key(None);
    assert!(UpdaterKey::from_parts(open.as_bytes(), b"", &public).is_ok());
}

#[test]
fn r_117_a_wrong_or_missing_password_turns_publishing_off_with_a_fixed_error() {
    let (file, public) = tauri_key(Some(PASSWORD));
    let open = |password: &[u8]| UpdaterKey::from_parts(file.as_bytes(), password, &public).err();
    assert_eq!(
        open(b"wrong password"),
        Some(UpdaterKeyError::Open(SignatureError::WrongPassword))
    );
    assert_eq!(
        open(format!("{PASSWORD} ").as_bytes()),
        Some(UpdaterKeyError::Open(SignatureError::WrongPassword))
    );
    assert_eq!(
        open(b""),
        Some(UpdaterKeyError::Open(SignatureError::PasswordNeeded))
    );
    assert_eq!(
        open(&[0xff, 0xfe]),
        Some(UpdaterKeyError::PasswordFile(
            std::io::ErrorKind::InvalidData
        ))
    );
}

#[test]
fn r_117_a_key_that_is_not_the_configured_public_key_is_refused() {
    let (file, _) = tauri_key(None);
    let (_, other_public) = tauri_key(None);
    assert_eq!(
        UpdaterKey::from_parts(file.as_bytes(), b"", &other_public).err(),
        Some(UpdaterKeyError::Mismatch)
    );
    for public in [
        "",
        "REPLACE_WITH_OPERATOR_PUBLIC_KEY",
        &STANDARD.encode("not a key"),
    ] {
        assert_eq!(
            UpdaterKey::from_parts(file.as_bytes(), b"", public).err(),
            Some(UpdaterKeyError::PublicKey)
        );
    }
    assert_eq!(
        UpdaterKey::from_parts(b"not a key file", b"", &tauri_key(None).1).err(),
        Some(UpdaterKeyError::Open(SignatureError::Format))
    );
}

fn releases(folder: &std::path::Path, public: Option<String>) -> Releases {
    Releases {
        endpoint: "http://127.0.0.1:9".to_owned(),
        bucket: "anima-releases".to_owned(),
        public_base: "http://127.0.0.1:9".to_owned(),
        access_key_id_file: folder.join("id"),
        secret_access_key_file: folder.join("secret"),
        updater_public_key: public,
        updater_key_file: folder.join("updater_key"),
        updater_key_password_file: folder.join("updater_key_password"),
    }
}

#[test]
fn r_117_sec_004_the_key_and_its_password_are_read_from_their_files() {
    let folder = tempfile::tempdir().unwrap();
    let (file, public) = tauri_key(Some(PASSWORD));
    let releases = releases(folder.path(), Some(public.clone()));
    assert_eq!(
        UpdaterKey::open(&releases).err(),
        Some(UpdaterKeyError::KeyFile(std::io::ErrorKind::NotFound))
    );
    std::fs::write(&releases.updater_key_file, &file).unwrap();
    assert_eq!(
        UpdaterKey::open(&releases).err(),
        Some(UpdaterKeyError::PasswordFile(std::io::ErrorKind::NotFound))
    );
    std::fs::write(&releases.updater_key_password_file, format!("{PASSWORD}\n")).unwrap();
    assert!(UpdaterKey::open(&releases).is_ok());
    let unset = self::releases(folder.path(), None);
    assert_eq!(
        UpdaterKey::open(&unset).err(),
        Some(UpdaterKeyError::NoPublicKey)
    );
    std::fs::write(&releases.updater_key_file, "A".repeat(4097)).unwrap();
    assert_eq!(
        UpdaterKey::open(&releases).err(),
        Some(UpdaterKeyError::KeyFile(std::io::ErrorKind::InvalidData))
    );
}

#[test]
fn log_007_the_key_has_no_debug_and_no_error_carries_key_text() {
    static_assertions::assert_not_impl_any!(UpdaterKey: std::fmt::Debug, std::fmt::Display, Clone);
    let (file, public) = tauri_key(Some(PASSWORD));
    let failures = [
        UpdaterKey::from_parts(file.as_bytes(), b"wrong password", &public).err(),
        UpdaterKey::from_parts(file.as_bytes(), PASSWORD.as_bytes(), &tauri_key(None).1).err(),
        UpdaterKey::from_parts(file.as_bytes(), PASSWORD.as_bytes(), &file).err(),
        UpdaterKey::from_parts(public.as_bytes(), PASSWORD.as_bytes(), &public).err(),
    ];
    let key_line = String::from_utf8(STANDARD.decode(&file).unwrap()).unwrap();
    let key_line = key_line.lines().nth(1).unwrap().to_owned();
    for error in failures {
        let error = error.unwrap();
        let shown = format!("{error} {error:?}");
        for secret in [file.as_str(), key_line.as_str(), PASSWORD, "wrong password"] {
            assert!(!shown.contains(secret), "{shown}");
        }
    }
}

#[test]
fn r_117_a_job_time_before_1970_is_refused_not_signed_as_1970() {
    let at = DateTime::from_timestamp(1_888_000_000, 0).unwrap();
    assert!(matches!(signed_time(at), Ok(1_888_000_000)));
    let epoch = DateTime::from_timestamp(0, 0).unwrap();
    assert!(matches!(signed_time(epoch), Ok(0)));
    let before = DateTime::from_timestamp(-1, 0).unwrap();
    assert!(matches!(signed_time(before), Err(Stop::Refused(reason)) if reason.contains("1970")));
}
