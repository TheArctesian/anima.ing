use super::{CONTEXT, other_vault, secret, test_key, vault_from};
use crate::fleet::credentials::{Error, Sealed, Secret};

#[test]
fn sec_003_empty_secret_round_trips() {
    let vault = vault_from(test_key());
    let sealed = vault.seal(&Secret::new(Vec::new()), CONTEXT).unwrap();
    assert_eq!(vault.open(&sealed, CONTEXT).unwrap().expose(), b"");
}

#[test]
fn sec_003_sealing_twice_uses_fresh_nonces_and_ciphertexts() {
    let vault = vault_from(test_key());
    let first = vault.seal(&secret("same"), CONTEXT).unwrap();
    let second = vault.seal(&secret("same"), CONTEXT).unwrap();
    assert_ne!(first.nonce(), second.nonce());
    assert_ne!(first.ciphertext(), second.ciphertext());
}

#[test]
fn sec_003_wrong_key_fails() {
    let sealed = vault_from(test_key()).seal(&secret("s"), CONTEXT).unwrap();
    assert!(matches!(
        other_vault().open(&sealed, CONTEXT),
        Err(Error::WrongKey)
    ));
}

#[test]
fn sec_003_same_key_id_with_a_different_key_fails_to_decrypt() {
    let sealed = vault_from(test_key()).seal(&secret("s"), CONTEXT).unwrap();
    let other = other_vault();
    let forged = Sealed::from_parts(
        sealed.nonce(),
        sealed.ciphertext().to_vec(),
        other
            .seal(&secret("x"), CONTEXT)
            .unwrap()
            .key_id()
            .to_owned(),
    )
    .unwrap();
    assert!(matches!(other.open(&forged, CONTEXT), Err(Error::Decrypt)));
}

#[test]
fn sec_003_other_context_fails() {
    let vault = vault_from(test_key());
    let sealed = vault.seal(&secret("s"), b"device-a/ssh_password").unwrap();
    let opened = vault.open(&sealed, b"device-a/ssh_password");
    assert_eq!(opened.unwrap().expose(), b"s");
    for context in [
        &b"device-b/ssh_password"[..],
        b"device-a/ssh_passphrase",
        b"",
    ] {
        assert!(matches!(vault.open(&sealed, context), Err(Error::Decrypt)));
    }
}

fn bytes_from_hex(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap())
        .collect()
}

/// Known answer: it pins the associated-data encoding that every stored secret depends on.
#[test]
fn sec_003_known_sealed_value_still_opens() {
    let stored = bytes_from_hex(concat!(
        "011032343037393733626639663261333239826c7d6a1e9b21f907ccb2d9892a",
        "9038092a1be8ea4ddacd5a7f5a32caa874ce5ff1a2ff6c8ee9295514c2",
    ));
    let sealed = Sealed::from_bytes(&stored).unwrap();
    let opened = vault_from(test_key()).open(&sealed, b"credentials.secrets:dev:ssh_password");
    assert_eq!(opened.unwrap().expose(), b"kat");
}
