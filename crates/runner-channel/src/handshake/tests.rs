use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::json;
use tokio::io::duplex;

use super::{Distrust, Refusal, admit, prove};
use crate::{
    frame,
    message::{FromHub, Version, decode_from_hub},
    proof::{Nonce, Token},
};

fn token(byte: u8) -> Token {
    Token::from_file_text(STANDARD.encode([byte; 32]).as_bytes()).expect("a token")
}

fn version(text: &str) -> Version {
    Version::new(text).expect("a version")
}

#[tokio::test]
async fn k12_4_2_a_runner_with_the_token_and_the_hub_admit_each_other() {
    let (mut hub_end, mut runner_end) = duplex(4096);
    let hub = tokio::spawn(async move { admit(&mut hub_end, &token(1), &version("0.9.3")).await });
    let runner = prove(&mut runner_end, &token(1), &version("0.9.2")).await;
    assert_eq!(runner, Ok(version("0.9.3")));
    assert_eq!(hub.await.expect("joined"), Ok(version("0.9.2")));
}

#[tokio::test]
async fn k12_4_2_a_runner_with_a_different_token_is_refused_with_no_answer() {
    let (mut hub_end, mut runner_end) = duplex(4096);
    let hub = tokio::spawn(async move {
        let refused = admit(&mut hub_end, &token(1), &version("1")).await;
        drop(hub_end);
        refused
    });
    let runner = prove(&mut runner_end, &token(2), &version("1")).await;
    assert_eq!(hub.await.expect("joined"), Err(Refusal::Proof));
    assert_eq!(
        runner,
        Err(Distrust::Malformed),
        "the hub closed without a welcome"
    );
}

#[tokio::test]
async fn k12_4_2_a_hub_whose_proof_is_wrong_is_not_trusted() {
    let (mut hub_end, mut runner_end) = duplex(4096);
    // A false hub: it sends a challenge, then a welcome with a proof made without the token.
    let hub = tokio::spawn(async move {
        let hello = json!({"type": "hello", "protocol": 2, "challenge": STANDARD.encode([3; 32])});
        frame::write(&mut hub_end, &serde_json::to_vec(&hello).expect("json"))
            .await
            .expect("sent");
        frame::read(&mut hub_end)
            .await
            .expect("read")
            .expect("the runner's hello");
        let welcome =
            json!({"type": "welcome", "proof": STANDARD.encode([5; 32]), "hubVersion": "1"});
        frame::write(&mut hub_end, &serde_json::to_vec(&welcome).expect("json"))
            .await
            .expect("sent");
    });
    let runner = prove(&mut runner_end, &token(1), &version("1")).await;
    hub.await.expect("joined");
    assert_eq!(runner, Err(Distrust::Proof));
}

/// Plays a runner by hand: reads the hello, sends `answer` as its own hello frame.
async fn runner_sends(
    answer: impl FnOnce(&crate::proof::Challenge) -> Vec<u8>,
) -> (Result<Version, Refusal>, Option<FromHub>) {
    let (mut hub_end, mut runner_end) = duplex(4096);
    let hub = tokio::spawn(async move { admit(&mut hub_end, &token(1), &version("1")).await });
    let hello = frame::read(&mut runner_end)
        .await
        .expect("read")
        .expect("hello");
    let Ok(FromHub::Hello(hello)) = decode_from_hub(&hello) else {
        panic!("a hello");
    };
    frame::write(&mut runner_end, &answer(&hello.challenge))
        .await
        .expect("written");
    let refused = hub.await.expect("joined");
    let reply = frame::read(&mut runner_end)
        .await
        .ok()
        .flatten()
        .and_then(|reply| decode_from_hub(&reply).ok());
    (refused, reply)
}

fn hello_frame(proof: &[u8; 32], nonce: &[u8; 32], protocol: u32) -> Vec<u8> {
    serde_json::to_vec(&json!({
        "type": "hello", "proof": STANDARD.encode(proof), "nonce": STANDARD.encode(nonce),
        "protocol": protocol, "runnerVersion": "2.0.0"
    }))
    .expect("json")
}

#[tokio::test]
async fn k12_11_a_runner_of_a_different_protocol_gets_refused_protocol() {
    let (refused, reply) = runner_sends(|_| hello_frame(&[0; 32], &[0; 32], 3)).await;
    assert_eq!(
        refused,
        Err(Refusal::Protocol {
            version: version("2.0.0"),
            protocol: 3
        })
    );
    let Some(FromHub::Welcome(welcome)) = reply else {
        panic!("a welcome");
    };
    assert!(welcome.proof.is_none());
    assert_eq!(
        welcome.refused.map(|code| code.as_str().to_owned()),
        Some("protocol".to_owned())
    );
}

#[tokio::test]
async fn k12_4_2_a_replayed_hello_of_an_old_challenge_is_refused() {
    let nonce = [4; 32];
    let mut captured = Vec::new();
    let (first, _) = runner_sends(|challenge| {
        let proof = token(1).runner_proof(challenge, &Nonce::from_bytes(nonce));
        captured = hello_frame(
            crate::proof::Base64Bytes::bytes(&proof),
            &nonce,
            crate::PROTOCOL,
        );
        captured.clone()
    })
    .await;
    assert!(first.is_ok(), "the first connection is honest");
    let (replayed, reply) = runner_sends(|_| captured).await;
    assert_eq!(replayed, Err(Refusal::Proof));
    assert!(reply.is_none(), "a wrong proof gets no welcome");
}

#[tokio::test]
async fn k12_4_3_a_first_frame_that_is_not_a_hello_is_malformed() {
    let (refused, _) = runner_sends(|_| br#"{"type":"ping"}"#.to_vec()).await;
    assert_eq!(refused, Err(Refusal::Malformed));
    let (refused, _) = runner_sends(|_| b"not json".to_vec()).await;
    assert_eq!(refused, Err(Refusal::Malformed));
}
