use tower::ServiceExt as _;

use super::*;
use crate::recognizer::Failed;

const KEY: &str = "a key of this test";

/// Says how many samples it got; it fails on a silent recording.
struct Counts;

impl Hears for Counts {
    fn hear(&mut self, samples: &[f32]) -> Result<Zeroizing<String>, Failed> {
        if samples.iter().all(|sample| *sample == 0.0) {
            return Err(Failed);
        }
        Ok(Zeroizing::new(format!(
            "{} samples, first {}",
            samples.len(),
            samples[0]
        )))
    }
}

async fn ask(key: Option<&str>, audio: Vec<u8>) -> (u16, serde_json::Value) {
    let mut request = Request::post(PATH);
    if let Some(key) = key {
        request = request.header(header::AUTHORIZATION, format!("Bearer {key}"));
    }
    let request = request.body(Body::from(audio)).expect("a request");
    let routes = routes(Zeroizing::new(KEY.to_owned()), Counts);
    let answer = routes.oneshot(request).await.expect("an answer");
    let status = answer.status().as_u16();
    let body = answer
        .into_body()
        .collect()
        .await
        .expect("a body")
        .to_bytes();
    (status, serde_json::from_slice(&body).expect("json"))
}

fn refused(code: &str) -> serde_json::Value {
    json!({ "error": { "code": code } })
}

#[tokio::test]
async fn voc_044_a_recording_gives_its_words() {
    let quarter = 8192i16.to_le_bytes().repeat(3);
    let heard = json!({ "text": "3 samples, first 0.25" });
    assert_eq!(ask(Some(KEY), quarter).await, (200, heard));
}

#[tokio::test]
async fn a_program_without_the_key_is_refused_whatever_it_sends() {
    let wrong = (401, refused("key_wrong"));
    assert_eq!(ask(None, vec![1, 0]).await, wrong);
    assert_eq!(ask(Some("a different key"), Vec::new()).await, wrong);
}

#[tokio::test]
async fn each_other_refusal_has_its_own_code() {
    let invalid = (400, refused("audio_invalid"));
    assert_eq!(ask(Some(KEY), Vec::new()).await, invalid);
    assert_eq!(ask(Some(KEY), vec![1, 0, 1]).await, invalid);
    let large = ask(Some(KEY), vec![1; MAX_BYTES + 2]).await;
    assert_eq!(large, (413, refused("too_large")));
    assert_eq!(
        ask(Some(KEY), vec![0; 4]).await,
        (500, refused("speech_failed"))
    );
}
