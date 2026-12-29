//! The probe `speech_short` (`contracts/compute/voice-models.md`, Section 7): one recording with fixed words.

use serde_json::Value;

/// The path of the request of `anima_speech`.
pub const PATH: &str = "/anima/v1/speech";

/// 16-bit little-endian samples, one channel, 16,000 for each second. `speech_short.py` computes each sample from
/// formulas, so this is the voice of no person and of no speech product.
pub const RECORDING: &[u8] = include_bytes!("speech_short.pcm");

const WORDS: &str = "we are on our way home";

/// The answer has the words of the recording; capitals and punctuation do not count.
#[must_use]
pub fn answer_correct(answer: &[u8]) -> bool {
    let answer = serde_json::from_slice::<Value>(answer).unwrap_or_default();
    let Some(text) = answer["text"].as_str() else {
        return false;
    };
    let plain: String = text
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect();
    plain.split_whitespace().eq(WORDS.split(' '))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voc_044_only_the_words_of_the_recording_are_correct() {
        assert!(answer_correct(br#"{"text":"We are on our way home."}"#));
        for wrong in [
            r#"{"text":""}"#,
            r#"{"text":"We are on our way."}"#,
            r#"{"error":{"code":"speech_failed"}}"#,
            "no json",
        ] {
            assert!(!answer_correct(wrong.as_bytes()), "{wrong}");
        }
    }

    #[test]
    fn the_recording_is_a_few_seconds_of_whole_samples() {
        assert_eq!(RECORDING.len() % 2, 0);
        assert!((32_000..160_000).contains(&RECORDING.len()));
    }
}
