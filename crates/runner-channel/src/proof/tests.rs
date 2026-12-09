use base64::{Engine as _, engine::general_purpose::STANDARD};
use hmac::{Hmac, KeyInit as _, Mac as _};
use sha2::Sha256;

use super::{Base64Bytes as _, Challenge, Nonce, Token, TokenError};

fn token(byte: u8) -> Token {
    Token::from_file_text(STANDARD.encode([byte; 32]).as_bytes()).expect("a token")
}

#[test]
fn k12_4_2_the_runner_proof_is_the_hmac_of_its_label_the_challenge_and_the_nonce() {
    let challenge = Challenge::from_bytes([1; 32]);
    let nonce = Nonce::from_bytes([2; 32]);
    let mut mac = Hmac::<Sha256>::new_from_slice(&[7; 32]).expect("a key");
    mac.update(b"anima-runner/1 runner");
    mac.update(&[1; 32]);
    mac.update(&[2; 32]);
    let expected: [u8; 32] = mac.finalize().into_bytes().into();
    assert_eq!(token(7).runner_proof(&challenge, &nonce).bytes(), &expected);
}

#[test]
fn k12_4_2_the_hub_proof_differs_from_the_runner_proof() {
    let (challenge, nonce) = (Challenge::from_bytes([1; 32]), Nonce::from_bytes([2; 32]));
    let token = token(7);
    let runner = token.runner_proof(&challenge, &nonce);
    let hub = token.hub_proof(&nonce, &challenge);
    assert!(
        !runner.matches(&hub),
        "a runner proof must not open the hub side"
    );
    assert!(hub.matches(&token.hub_proof(&nonce, &challenge)));
}

#[test]
fn k12_4_2_a_different_token_or_challenge_gives_a_different_proof() {
    let nonce = Nonce::from_bytes([2; 32]);
    let first = token(7).runner_proof(&Challenge::from_bytes([1; 32]), &nonce);
    let other_token = token(8).runner_proof(&Challenge::from_bytes([1; 32]), &nonce);
    let old_challenge = token(7).runner_proof(&Challenge::from_bytes([9; 32]), &nonce);
    assert!(!first.matches(&other_token));
    assert!(
        !first.matches(&old_challenge),
        "a replayed proof of an old challenge fails"
    );
}

#[test]
fn k12_4_2_each_challenge_is_new() {
    let first = Challenge::random().expect("random");
    let second = Challenge::random().expect("random");
    assert_ne!(first.bytes(), second.bytes());
}

#[test]
fn sec_004_the_token_file_holds_the_base64_of_32_bytes() {
    let text = format!("  {}\n", STANDARD.encode([3; 32]));
    assert!(Token::from_file_text(text.as_bytes()).is_ok());
    let short = STANDARD.encode([3; 31]);
    assert_eq!(
        Token::from_file_text(short.as_bytes()).err(),
        Some(TokenError::Size)
    );
    assert_eq!(
        Token::from_file_text(b"not base64!").err(),
        Some(TokenError::NotBase64)
    );
    assert_eq!(Token::from_file_text(b"").err(), Some(TokenError::Size));
}

#[test]
fn log_007_a_token_error_names_no_byte_of_the_file() {
    let secret = "c2VjcmV0LXRva2VuLXRleHQ=";
    let Err(error) = Token::from_file_text(secret.as_bytes()) else {
        panic!("refused");
    };
    assert!(!error.to_string().contains(secret));
    assert!(!format!("{error:?}").contains(secret));
}
