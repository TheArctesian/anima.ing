//! The private MCP transport of the tools of a thread (TH82, THR-069, THR-127): the runner issues
//! a credential for each thread, the program starts the stdio adapter with the path of that
//! credential, and the adapter sends each call to the runner as a frame on a private socket.
//!
//! The tools of a tree and the tools of the lead of a workstream (WKS-014) each have a [`Door`]:
//! a folder of credentials and a socket of their own, so a credential of one opens nothing of the
//! other.

mod broker;
mod stdio;

pub(super) use broker::{Broker, Issued, Request};
pub use stdio::run;
#[cfg(test)]
pub(super) use stdio::serve;

use std::{
    path::{Path, PathBuf},
    time::Duration,
};

use agent_threads::lead::{self, LeadCall};
use agent_threads::tree::{self, BadCall, TreeCall};
use serde_json::{Value, json};

/// Where the tools of one kind are reached, how a call of them reads, and its bounds.
pub(super) struct Door<C> {
    folder: &'static str,
    socket: &'static str,
    most_call: usize,
    most_reply: usize,
    read: fn(&Value) -> Result<C, BadCall>,
}

/// The tools of the tree of a thread, which the runner answers itself.
pub(super) static TREE: Door<TreeCall> = Door {
    folder: "tree-credentials",
    socket: "tree.sock",
    most_call: tree::MOST_CALL_BYTES,
    most_reply: tree::MOST_REPLY_BYTES,
    read: TreeCall::from_wire,
};

/// The tools of the lead of a workstream, which the hub answers (K10 Section 6.5 E).
pub(super) static LEAD: Door<LeadCall> = Door {
    folder: "lead-credentials",
    socket: "lead.sock",
    most_call: lead::MOST_CALL_BYTES,
    // The answer of the hub, with the member that the frame puts around it.
    most_reply: crate::hub::remote_code::MOST_TOOLS_REPLY + 4096,
    read: LeadCall::from_wire,
};

impl<C> Door<C> {
    fn socket_in(&self, dir: &Path) -> PathBuf {
        dir.join(self.socket)
    }
}

/// The longest wait for the frame of a call.
const READ_TIME: Duration = Duration::from_secs(3);
/// The longest wait for the answer of the runner: a start waits for its program, and a call of a
/// lead for the hub.
const ANSWER_TIME: Duration = Duration::from_secs(60);
/// The words of each refusal of a credential, so that a call learns nothing of the others.
pub(super) const UNAVAILABLE: &str = "This thread's runner credential is unavailable.";

/// The answer of the runner to one call: the JSON of the result, or words of a refusal for the
/// agent. Neither holds a secret.
pub(super) type Answer = Result<Value, String>;

/// The frame of an answer: its length in four bytes, big end first, then its JSON. An answer
/// past `most` bytes goes as a refusal.
fn reply_frame(answer: &Answer, most: usize) -> Vec<u8> {
    let body = |answer: &Answer| {
        let value = match answer {
            Ok(result) => json!({ "result": result }),
            Err(words) => json!({ "refused": words }),
        };
        serde_json::to_vec(&value).unwrap_or_default()
    };
    let mut json = body(answer);
    if json.len() > most {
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

    const MOST: usize = agent_threads::tree::MOST_REPLY_BYTES;

    #[test]
    fn thr_127_an_answer_reads_back_from_its_frame_and_a_huge_one_is_refused() {
        for answer in [Ok(json!({ "thread": 1 })), Err("refused".to_owned())] {
            let frame = reply_frame(&answer, MOST);
            assert_eq!(read_reply(&frame[4..]), Some(answer));
        }
        let huge = Ok(json!("a".repeat(MOST)));
        let frame = reply_frame(&huge, MOST);
        assert_eq!(
            read_reply(&frame[4..]),
            Some(Err("The answer was too large.".to_owned()))
        );
        assert_eq!(read_reply(br#"{"result":1,"refused":"x"}"#), None);
    }
}
