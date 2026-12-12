//! A stdio MCP adapter: it lists the tools of a tree and sends each call, as a frame with the
//! credential of its thread, to the runner, which checks the call again.

use std::io::{self, BufRead as _, Read as _, Write as _};
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;
use std::process::ExitCode;

use rustix::fs::{Mode, OFlags};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::UnixStream;
use tokio::runtime::Runtime;
use zeroize::Zeroizing;

use agent_threads::tree::{self, MOST_CALL_BYTES, MOST_REPLY_BYTES, TOKEN_BYTES, TreeCall};

use super::{ANSWER_TIME, Answer, FOLDER, UNAVAILABLE, read_reply, socket};

/// The most bytes of one line of the program: a call with its text and the JSON-RPC around it.
const FRAME_BYTES: u64 = MOST_CALL_BYTES as u64 + 4096;

pub fn run(args: &[String]) -> ExitCode {
    let [path] = args else {
        return ExitCode::FAILURE;
    };
    let path = Path::new(path);
    let Ok(client) = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()
    else {
        return ExitCode::FAILURE;
    };

    let mut input = io::stdin().lock().take(FRAME_BYTES);
    let mut output = io::stdout().lock();
    let mut line = Vec::new();
    loop {
        line.clear();
        input.set_limit(FRAME_BYTES);
        match input.read_until(b'\n', &mut line) {
            Ok(0) => return ExitCode::SUCCESS,
            Ok(_) if line.ends_with(b"\n") => {}
            _ => return ExitCode::FAILURE,
        }
        let Ok(request) = serde_json::from_slice::<Value>(&line) else {
            return ExitCode::FAILURE;
        };
        if let Some(response) = respond(&request, path, &client)
            && (serde_json::to_writer(&mut output, &response).is_err()
                || writeln!(output).is_err()
                || output.flush().is_err())
        {
            return ExitCode::FAILURE;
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
            "serverInfo": {"name": "anima-thread", "version": env!("CARGO_PKG_VERSION")}
        }),
        Some("ping") => json!({}),
        Some("tools/list") => tree::tool_list(),
        Some("resources/list") => json!({"resources": []}),
        Some("resources/templates/list") => json!({"resourceTemplates": []}),
        Some("tools/call") => {
            let params = &request["params"];
            let name = params["name"].as_str().unwrap_or_default();
            match TreeCall::parse(name, params.get("arguments")) {
                Ok(call) => tool_result(&call_runner(path, &call, client)),
                Err(bad) => {
                    return Some(json!({"jsonrpc": "2.0", "id": id, "error": {
                        "code": -32602, "message": bad.to_string()
                    }}));
                }
            }
        }
        _ => {
            return Some(json!({"jsonrpc": "2.0", "id": id, "error": {
                "code": -32601, "message": "Method not found."
            }}));
        }
    };
    Some(json!({"jsonrpc": "2.0", "id": id, "result": result}))
}

fn tool_result(answer: &Answer) -> Value {
    match answer {
        Ok(result) => json!({"content": [{"type": "text", "text": result.to_string()}]}),
        Err(words) => json!({"isError": true, "content": [{"type": "text", "text": words}]}),
    }
}

fn call_runner(path: &Path, call: &TreeCall, client: &Runtime) -> Answer {
    let Some(token) = read_token(path) else {
        return Err(UNAVAILABLE.to_owned());
    };
    let Some(frame) = tree::call_frame(&token, call).map(Zeroizing::new) else {
        return Err("The call is too large.".to_owned());
    };
    drop(token);
    let Some(socket) = path.parent().and_then(Path::parent).map(socket) else {
        return Err(UNAVAILABLE.to_owned());
    };
    client
        .block_on(async {
            tokio::time::timeout(ANSWER_TIME + REPLY_SLACK, read_result(&socket, frame))
                .await
                .ok()
                .flatten()
        })
        .unwrap_or_else(|| Err(UNAVAILABLE.to_owned()))
}

/// The time past the wait of the runner that the adapter waits for the frame of its answer.
const REPLY_SLACK: std::time::Duration = std::time::Duration::from_secs(5);

fn read_token(path: &Path) -> Option<Zeroizing<[u8; TOKEN_BYTES]>> {
    let folder = path
        .parent()
        .filter(|dir| dir.file_name().is_some_and(|name| name == FOLDER))?;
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

async fn read_result(socket: &Path, frame: Zeroizing<Vec<u8>>) -> Option<Answer> {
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
    let length = tree::length(head, MOST_REPLY_BYTES).ok()?;
    let mut json = vec![0; length];
    stream.read_exact(&mut json).await.ok()?;
    read_reply(&json)
}
