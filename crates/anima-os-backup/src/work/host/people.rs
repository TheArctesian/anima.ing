//! The people of the shared folders, through `anima-os-sharing`. That program alone changes them.
use std::{
    io::Write as _,
    path::PathBuf,
    process::{Command, Stdio},
};

use serde::Deserialize;
use serde_json::Value;

use crate::failure::{Failure, Reason};

pub trait People {
    /// Sends one request, which can hold the keys of passwords, and gives the `data` of the answer.
    ///
    /// # Errors
    /// The program does not run, or it refused the request.
    fn ask(&self, request: &Value) -> Result<Value, Failure>;
}

/// The `anima-os-sharing` program.
#[derive(Debug, Clone)]
pub struct SharingProgram(pub PathBuf);

#[derive(Deserialize)]
struct Reply {
    ok: bool,
    data: Option<Value>,
    error: Option<Refusal>,
}

#[derive(Deserialize)]
struct Refusal {
    code: String,
}

const UNREAD: Failure = Failure::internal("The program that shares folders gave no answer.");

impl People for SharingProgram {
    fn ask(&self, request: &Value) -> Result<Value, Failure> {
        let mut program = Command::new(&self.0)
            .arg("request")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| UNREAD)?;
        let input = program.stdin.take();
        // It can end without reading all. Then its answer says why.
        let _ = input.map(|mut input| input.write_all(request.to_string().as_bytes()));
        read(&program.wait_with_output().map_err(|_| UNREAD)?.stdout)
    }
}

fn read(answer: &[u8]) -> Result<Value, Failure> {
    let reply: Reply = serde_json::from_slice(answer).map_err(|_| UNREAD)?;
    if let (true, Some(data)) = (reply.ok, reply.data) {
        return Ok(data);
    }
    let code = reply.error.map_or_else(String::new, |error| error.code);
    Err(match &*code {
        "has_people" => Failure::new(
            Reason::NeedsPerson,
            "This server has people already. Remove them first, or add the others by hand.",
        ),
        "bad_copy" => Failure::refused(
            "The people in this copy are damaged or from a newer version of Anima OS. Nobody was added.",
        ),
        "not_running" => Failure::internal("Sharing does not run on this server."),
        "still_open" => Failure::internal(
            "The server could not end the open connections. Restart the server, then look at the list of people.",
        ),
        _ => Failure::internal("The program that shares folders refused the change."),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_answers_of_the_sharing_program_are_understood() {
        let good = read(br#"{"version":1,"ok":true,"data":{"id":null,"state":"no_network"}}"#);
        assert_eq!(good.unwrap()["state"], "no_network");
        let refused = |code: &str| {
            let text =
                format!(r#"{{"version":1,"ok":false,"error":{{"code":"{code}","message":"x"}}}}"#);
            read(text.as_bytes()).unwrap_err().reason
        };
        assert_eq!(refused("has_people"), Reason::NeedsPerson);
        assert_eq!(refused("bad_copy"), Reason::BadRequest);
        assert_eq!(refused("not_running"), Reason::Internal);
        assert_eq!(refused("failed"), Reason::Internal);
        // It can come before anybody was added, so it must not say that they are here.
        let open = br#"{"ok":false,"error":{"code":"still_open"}}"#;
        let told = serde_json::to_value(read(open).unwrap_err()).unwrap();
        assert_eq!(
            told["message"],
            "The server could not end the open connections. Restart the server, then look at the list of people."
        );
        assert!(read(b"").is_err());
    }
}
