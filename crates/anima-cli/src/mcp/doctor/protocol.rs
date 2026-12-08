use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt as _, AsyncReadExt as _, AsyncWriteExt as _, BufReader};
use tokio::process::Child;

use super::Report;

const LIMIT: u64 = 1024 * 1024;

pub(super) async fn exchange(child: &mut Child) -> Report {
    let Some(mut input) = child.stdin.take() else {
        return Report::Failed;
    };
    let Some(output) = child.stdout.take() else {
        return Report::Failed;
    };
    let mut output = BufReader::new(output.take(LIMIT));
    let initialize = json!({
        "jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": {"protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": {"name": "anima-doctor", "version": env!("CARGO_PKG_VERSION")}}
    });
    if input
        .write_all(format!("{initialize}\n").as_bytes())
        .await
        .is_err()
    {
        return ended(child).await;
    }
    let mut line = String::new();
    if output.read_line(&mut line).await.is_err() {
        return Report::InvalidProtocol;
    }
    if line.is_empty() {
        return ended(child).await;
    }
    let Ok(response) = serde_json::from_str::<Value>(&line) else {
        return Report::InvalidProtocol;
    };
    if response["jsonrpc"] != "2.0"
        || response["id"] != 1
        || response["result"]["protocolVersion"] != "2025-06-18"
        || response["result"]["serverInfo"]["name"] != "anima"
        || !response["result"]["capabilities"]["tools"].is_object()
    {
        return Report::InvalidProtocol;
    }
    if input
        .write_all(
            concat!(
                "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n",
                "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\",\"params\":{}}\n"
            )
            .as_bytes(),
        )
        .await
        .is_err()
    {
        return ended(child).await;
    }
    line.clear();
    if output.read_line(&mut line).await.is_err() {
        return Report::InvalidProtocol;
    }
    listed(&line)
}

fn listed(line: &str) -> Report {
    let Ok(response) = serde_json::from_str::<Value>(line) else {
        return Report::InvalidProtocol;
    };
    match response["result"]["tools"].as_array() {
        Some(tools) if response["jsonrpc"] == "2.0" && response["id"] == 2 => {
            Report::Ready { tools: tools.len() }
        }
        _ => Report::InvalidProtocol,
    }
}

async fn ended(child: &mut Child) -> Report {
    match child.wait().await.ok().and_then(|status| status.code()) {
        Some(4) => Report::SignedOut,
        Some(7) => Report::Unavailable,
        _ => Report::Failed,
    }
}
