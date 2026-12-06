//! A stdio MCP adapter for the runner’s scoped thread tools.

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

use super::{FOLDER, Operation, TOKEN_BYTES, socket};

const FRAME_BYTES: u64 = super::operation::OPERATION_BYTES + 1024;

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
        Some("tools/list") => Operation::tools(),
        Some("resources/list") => json!({"resources": []}),
        Some("resources/templates/list") => json!({"resourceTemplates": []}),
        Some("tools/call") => {
            let Some(operation) = Operation::from_call(&request["params"]) else {
                return Some(json!({"jsonrpc": "2.0", "id": id, "error": {
                    "code": -32602, "message": "Invalid scoped thread tool or arguments."
                }}));
            };
            if let Some(result) = broker_result(path, client, operation) {
                json!({
                    "isError": result.get("outcome").is_some_and(|value| value == "refused"),
                    "content": [{"type": "text", "text": result.to_string()}]
                })
            } else {
                json!({"isError": true, "content": [{"type": "text", "text": "The scoped runner reply is unavailable. If this was a start, reuse its request UUID."}]})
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

fn broker_result(path: &Path, client: &Runtime, operation: Operation) -> Option<Value> {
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
    let socket = socket(folder.parent()?);
    client.block_on(async {
        tokio::time::timeout(operation.deadline(), read_result(&socket, token, operation))
            .await
            .ok()
            .flatten()
    })
}

async fn read_result(
    socket: &Path,
    token: Zeroizing<[u8; TOKEN_BYTES]>,
    operation: Operation,
) -> Option<Value> {
    let mut stream = UnixStream::connect(socket).await.ok()?;
    let peer = stream.peer_cred().ok()?;
    if peer.uid() != rustix::process::geteuid().as_raw() {
        return None;
    }
    stream.write_all(token.as_slice()).await.ok()?;
    drop(token);
    if !matches!(operation, Operation::Children) {
        let bytes = serde_json::to_vec(&operation).ok()?;
        stream.write_all(&bytes).await.ok()?;
    }
    stream.shutdown().await.ok()?;
    let mut frame = Vec::new();
    stream.take(16 * 1024).read_to_end(&mut frame).await.ok()?;
    let reply: Value = serde_json::from_slice(&frame).ok()?;
    reply.is_object().then_some(reply)
}
