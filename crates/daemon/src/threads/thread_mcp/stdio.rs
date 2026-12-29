//! A stdio MCP adapter: it sends each call of the program, as a frame with the credential of its
//! thread, to the runner. The folder of the credential says which tools it has: those of a tree,
//! which it lists itself, or those of the lead of a workstream, which the hub lists.

use std::io::{self, BufRead as _, Read as _};
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;
use std::process::ExitCode;

use rustix::fs::{Mode, OFlags};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::UnixStream;
use tokio::runtime::Runtime;
use zeroize::Zeroizing;

use agent_threads::lead::LeadCall;
use agent_threads::tree::{self, BadCall, TOKEN_BYTES, TreeCall};

use super::{ANSWER_TIME, Answer, Door, LEAD, TREE, UNAVAILABLE, read_reply};

/// The most bytes of one line of the program: a call with its text and the JSON-RPC around it.
const TREE_LINE: u64 = tree::MOST_CALL_BYTES as u64 + 4096;
/// The same for a lead. A call past its bound then gets words, and the adapter goes on.
const LEAD_LINE: u64 = 1024 * 1024;

pub fn run(args: &[String]) -> ExitCode {
    let [path] = args else {
        return ExitCode::FAILURE;
    };
    if serve(Path::new(path), io::stdin().lock(), io::stdout().lock()) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Whether the credential at `path` is one of the lead of a workstream.
fn leads(path: &Path) -> bool {
    path.parent()
        .and_then(Path::file_name)
        .is_some_and(|name| name == LEAD.folder)
}

/// Answers each line of `input` until its end; false for a line that is not a call.
pub(in crate::threads) fn serve(
    path: &Path,
    input: impl io::BufRead,
    mut output: impl io::Write,
) -> bool {
    let most = if leads(path) { LEAD_LINE } else { TREE_LINE };
    let Ok(client) = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()
    else {
        return false;
    };

    let mut input = input.take(most);
    let mut line = Vec::new();
    loop {
        line.clear();
        input.set_limit(most);
        match input.read_until(b'\n', &mut line) {
            Ok(0) => return true,
            Ok(_) if line.ends_with(b"\n") => {}
            _ => return false,
        }
        let Ok(request) = serde_json::from_slice::<Value>(&line) else {
            return false;
        };
        if let Some(response) = respond(&request, path, &client)
            && (serde_json::to_writer(&mut output, &response).is_err()
                || writeln!(output).is_err()
                || output.flush().is_err())
        {
            return false;
        }
    }
}

fn respond(request: &Value, path: &Path, client: &Runtime) -> Option<Value> {
    let id = request
        .get("id")
        .filter(|id| id.is_number() || id.is_string())?;
    let result = match request["method"].as_str() {
        Some("initialize") => json!({
            "protocolVersion": request["params"]["protocolVersion"].as_str().filter(|version| {
                matches!(*version, "2024-11-05" | "2025-03-26" | "2025-06-18" | "2025-11-25")
            }).unwrap_or("2024-11-05"),
            "capabilities": {"tools": {}},
            "serverInfo": {"name": if leads(path) { "anima-workstream" } else { "anima-thread" }, "version": env!("CARGO_PKG_VERSION")}
        }),
        Some("ping") => json!({}),
        Some("tools/list") if leads(path) => {
            match call_runner(path, &LEAD, &LeadCall::List.wire(), client) {
                Ok(list) => list,
                Err(words) => return Some(failure(id, -32603, &words)),
            }
        }
        Some("tools/list") => tree::tool_list(),
        Some("resources/list") => json!({"resources": []}),
        Some("resources/templates/list") => json!({"resourceTemplates": []}),
        Some("tools/call") => match called(path, &request["params"], client) {
            Ok(answer) => tool_result(&answer),
            Err(bad) => return Some(failure(id, -32602, &bad.to_string())),
        },
        _ => return Some(failure(id, -32601, "Method not found.")),
    };
    Some(json!({"jsonrpc": "2.0", "id": id, "result": result}))
}

fn failure(id: &Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

/// The answer to a call of the program, or why the call does not read.
fn called(path: &Path, params: &Value, client: &Runtime) -> Result<Answer, BadCall> {
    if leads(path) {
        let call = LeadCall::tool(params)?;
        return Ok(call_runner(path, &LEAD, &call.wire(), client));
    }
    let name = params["name"].as_str().unwrap_or_default();
    let call = TreeCall::parse(name, params.get("arguments"))?;
    Ok(call_runner(path, &TREE, &call.wire(), client))
}

/// The result for the program: text as it is, any other JSON as its text.
fn tool_result(answer: &Answer) -> Value {
    match answer {
        Ok(Value::String(text)) => json!({"content": [{"type": "text", "text": text}]}),
        Ok(result) => json!({"content": [{"type": "text", "text": result.to_string()}]}),
        Err(words) => json!({"isError": true, "content": [{"type": "text", "text": words}]}),
    }
}

fn call_runner<C>(path: &Path, door: &Door<C>, call: &Value, client: &Runtime) -> Answer {
    let Some(token) = read_token(path, door.folder) else {
        return Err(UNAVAILABLE.to_owned());
    };
    let Some(frame) = tree::seal(&token, call, door.most_call).map(Zeroizing::new) else {
        return Err("The call is too large.".to_owned());
    };
    drop(token);
    let dir = path.parent().and_then(Path::parent);
    let Some(socket) = dir.map(|dir| door.socket_in(dir)) else {
        return Err(UNAVAILABLE.to_owned());
    };
    client
        .block_on(async {
            let reply = read_result(&socket, frame, door.most_reply);
            tokio::time::timeout(ANSWER_TIME + REPLY_SLACK, reply)
                .await
                .ok()
                .flatten()
        })
        .unwrap_or_else(|| Err(UNAVAILABLE.to_owned()))
}

/// The time past the wait of the runner that the adapter waits for the frame of its answer.
const REPLY_SLACK: std::time::Duration = std::time::Duration::from_secs(5);

fn read_token(path: &Path, named: &str) -> Option<Zeroizing<[u8; TOKEN_BYTES]>> {
    let folder = path
        .parent()
        .filter(|dir| dir.file_name().is_some_and(|name| name == named))?;
    if !path.is_absolute() || !crate::config::private_file::folder_private(folder).ok()? {
        return None;
    }
    let file = rustix::fs::open(
        path,
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .ok()?;
    let mut file = std::fs::File::from(file);
    let meta = file.metadata().ok()?;
    if !meta.is_file()
        || meta.len() != u64::try_from(TOKEN_BYTES).ok()?
        || crate::config::private_file::exposed(
            meta.mode(),
            meta.uid(),
            rustix::process::geteuid().as_raw(),
        )
    {
        return None;
    }
    let mut token = Zeroizing::new([0; TOKEN_BYTES]);
    file.read_exact(token.as_mut()).ok()?;
    Some(token)
}

async fn read_result(socket: &Path, frame: Zeroizing<Vec<u8>>, most: usize) -> Option<Answer> {
    let mut stream = UnixStream::connect(socket).await.ok()?;
    let peer = stream.peer_cred().ok()?;
    if peer.uid() != rustix::process::geteuid().as_raw() {
        return None;
    }
    stream.write_all(&frame).await.ok()?;
    drop(frame);
    stream.shutdown().await.ok()?;
    let mut head = [0; 4];
    stream.read_exact(&mut head).await.ok()?;
    let length = tree::length(head, most).ok()?;
    let mut json = vec![0; length];
    stream.read_exact(&mut json).await.ok()?;
    read_reply(&json)
}
