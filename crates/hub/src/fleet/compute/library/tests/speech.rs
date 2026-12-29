//! A speech model of voice control in the library (VOC-022; voice-models contract, Section 7). The answer is written by
//! hand in the form of Hugging Face; its hashes are not those of a real model.

use serde_json::{Value, json};

use super::super::capability::Capability;
use super::super::fetch::{Fetch, FetchError};
use super::super::model::{Format, Refusal};
use super::super::reading::{self, Trust};
use super::super::{Error, naming};

const REPOSITORY: &str = "someone/speech-int8";

struct Speech(Vec<Value>);

fn weights(name: &str) -> Value {
    json!({ "rfilename": name, "size": 9, "lfs": { "sha256": "c".repeat(64), "size": 9 } })
}

fn whole() -> Vec<Value> {
    vec![
        json!({ "rfilename": "README.md", "size": 4 }),
        weights("test_wavs/en.wav"),
        weights("joiner.int8.onnx"),
        weights("encoder.int8.onnx"),
        weights("decoder.int8.onnx"),
        json!({ "rfilename": "tokens.txt", "size": 5 }),
    ]
}

#[expect(
    clippy::unused_async_trait_impl,
    reason = "a written answer needs no wait"
)]
impl Fetch for Speech {
    async fn repository(&self, _: &str) -> Result<Vec<u8>, FetchError> {
        let answer = json!({ "id": REPOSITORY, "sha": "a".repeat(40), "siblings": self.0,
            "tags": ["license:cc-by-4.0"] });
        Ok(answer.to_string().into_bytes())
    }

    async fn file(&self, _: &str, _: &str, path: &str) -> Result<Vec<u8>, FetchError> {
        assert_eq!(path, "tokens.txt", "each other file has its hash");
        Ok(b"a 0\n".to_vec())
    }
}

async fn read(files: Vec<Value>) -> Result<reading::Read, Error> {
    let source = naming::repository(REPOSITORY).expect("a repository");
    reading::read(
        &Speech(files),
        &source,
        "speech".to_owned(),
        Trust::Confirmed,
    )
    .await
}

#[tokio::test]
async fn voc_022_the_four_files_of_a_speech_model_are_one_variant() {
    let read = read(whole()).await.expect("a model");
    let [variant] = read.variants.as_slice() else {
        panic!("one variant")
    };
    assert_eq!(
        (variant.format, variant.tag.as_str()),
        (Format::OnnxTransducer, "int8")
    );
    let mut paths: Vec<_> = variant
        .files
        .iter()
        .map(|file| file.path.as_str())
        .collect();
    paths.sort_unstable();
    assert_eq!(paths, daemon_core::model_work::files::SPEECH_FILES);
    assert_eq!(read.facts.capabilities, [Capability::Transcription]);
    assert_eq!(read.facts.licence.as_deref(), Some("cc-by-4.0"));
}

#[tokio::test]
async fn voc_022_a_part_of_a_speech_model_is_not_a_variant() {
    let mut files = whole();
    files.pop();
    let refused = read(files).await;
    assert!(matches!(refused, Err(Error::Refused(Refusal::NoVariant))));
}
