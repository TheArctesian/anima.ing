//! The private MCP transport of the tools of a tree (TH82, THR-069, THR-127): the runner issues
//! a credential for each thread, the program starts the stdio adapter with the path of that
//! credential, and the adapter sends each call to the runner as a frame on a private socket.

mod broker;
mod stdio;

pub(super) use broker::{Broker, Request};
pub use stdio::run;

use std::{path::Path, time::Duration};

use agent_threads::tree::MOST_REPLY_BYTES;
use serde_json::{Value, json};

const FOLDER: &str = "tree-credentials";
const SOCKET: &str = "tree.sock";
/// The longest wait for the frame of a call.
const READ_TIME: Duration = Duration::from_secs(3);
/// The longest wait for the answer of the runner: a start waits for its program.
const ANSWER_TIME: Duration = Duration::from_secs(60);
/// The words of each refusal of a credential, so that a call learns nothing of the others.
pub(super) const UNAVAILABLE: &str = "This thread's runner credential is unavailable.";

/// The answer of the runner to one call: the JSON of the result, or words of a refusal for the
/// agent. Neither holds a secret.
pub(super) type Answer = Result<Value, String>;

fn socket(dir: &Path) -> std::path::PathBuf {
    dir.join(SOCKET)
}

/// The frame of an answer: its length in four bytes, big end first, then its JSON. An answer
/// past [`MOST_REPLY_BYTES`] goes as a refusal.
fn reply_frame(answer: &Answer) -> Vec<u8> {
    let body = |answer: &Answer| {
        let value = match answer {
            Ok(result) => json!({ "result": result }),
            Err(words) => json!({ "refused": words }),
        };
        serde_json::to_vec(&value).unwrap_or_default()
    };
    let mut json = body(answer);
    if json.len() > MOST_REPLY_BYTES {
        json = body(&Err("The answer was too large.".to_owned()));
    }
    let mut frame = u32::try_from(json.len())
        .unwrap_or(0)
        .to_be_bytes()
        .to_vec();
    frame.extend(json);
    frame
}

/// The answer in the JSON of a reply frame; `None` for JSON that is not an answer.
fn read_reply(json: &[u8]) -> Option<Answer> {
    let value: Value = serde_json::from_slice(json).ok()?;
    let object = value.as_object().filter(|object| object.len() == 1)?;
    if let Some(result) = object.get("result") {
        return Some(Ok(result.clone()));
    }
    Some(Err(object.get("refused")?.as_str()?.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::{read_reply, reply_frame};
    use serde_json::json;

    #[test]
    fn thr_127_an_answer_reads_back_from_its_frame_and_a_huge_one_is_refused() {
        for answer in [Ok(json!({ "thread": 1 })), Err("refused".to_owned())] {
            let frame = reply_frame(&answer);
            assert_eq!(read_reply(&frame[4..]), Some(answer));
        }
        let huge = Ok(json!("a".repeat(agent_threads::tree::MOST_REPLY_BYTES)));
        let frame = reply_frame(&huge);
        assert_eq!(
            read_reply(&frame[4..]),
            Some(Err("The answer was too large.".to_owned()))
        );
        assert_eq!(read_reply(br#"{"result":1,"refused":"x"}"#), None);
    }
}
