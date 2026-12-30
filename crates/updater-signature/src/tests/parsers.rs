use base64::{Engine, engine::general_purpose::STANDARD};
use proptest::prelude::*;

use super::tauri_key_file;
use crate::{PublicKey, SecretKey, SignatureCheck, SignatureError};

proptest! {
    #[test]
    fn bld_045_any_text_is_read_as_a_key_file_without_a_panic(text in ".{0,512}") {
        let _ = SecretKey::from_key_file(text.as_bytes(), None);
        let _ = SecretKey::from_key_file(STANDARD.encode(&text).as_bytes(), Some("pw"));
        let _ = PublicKey::from_key_file(&text);
        let _ = PublicKey::from_key_file(&STANDARD.encode(&text));
    }

    #[test]
    fn bld_046_any_signature_text_is_read_without_a_panic(text in ".{0,512}") {
        let (file, _) = tauri_key_file(None);
        let key = SecretKey::from_key_file(file.as_bytes(), None).unwrap();
        for given in [text.clone(), STANDARD.encode(&text)] {
            if let Ok(check) = SignatureCheck::new(&key.public_key(), &given) {
                let stream = check.stream();
                prop_assert!(stream.is_err() || stream.unwrap().finish("0.1.12").is_err());
            }
        }
    }
}

#[test]
fn bld_046_an_oversized_signature_text_is_refused_unread() {
    let (file, _) = tauri_key_file(None);
    let key = SecretKey::from_key_file(file.as_bytes(), None).unwrap();
    let huge = "A".repeat(8192);
    assert_eq!(
        SignatureCheck::new(&key.public_key(), &huge).err(),
        Some(SignatureError::Signature)
    );
}
