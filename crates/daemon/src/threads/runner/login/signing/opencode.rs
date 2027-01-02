//! The sign-in of `OpenCode`, measured with version 2.7.0 (TH263): its own server on this computer
//! makes it and keeps the login. Only the calls of one sign-in go to that server. It also has a call
//! that gives each login in clear text, and nothing here may make that call.

use std::time::Duration;

use agent_threads::control::{OneTime, SignInPhase, SignInWith, device_page};
use reqwest::Method;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt as _, AsyncReadExt as _, BufReader};
use tokio::task::JoinSet;
use zeroize::Zeroizing;

use super::program::Running;
use super::{End, Stand, Start};

const ARGUMENTS: [&str; 5] = ["serve", "--hostname", "127.0.0.1", "--port", "0"];
/// What the server prints before its port.
const LISTENS: &str = "listening on http://127.0.0.1:";
/// The server knows its providers about a second after it listens.
const READY: Duration = Duration::from_secs(20);
const LOOK_AGAIN: Duration = Duration::from_millis(500);
/// The longest wait for one answer: the start asks the vendor for a code.
const ANSWER: Duration = Duration::from_secs(30);
const LARGEST_ANSWER: usize = 64 * 1024;

#[derive(serde::Serialize)]
struct Key<'a> {
    key: &'a str,
}

/// A server of `OpenCode` that ends with this value.
struct Server {
    running: Running,
    /// Reads what the server prints, so that it never waits for a reader.
    _drains: JoinSet<()>,
    client: reqwest::Client,
    address: String,
    password: Zeroizing<String>,
}

pub(super) async fn sign_in(start: &mut Start, stand: &Stand) -> Option<End> {
    let mut server = Server::start(start).await?;
    let (place, asked) = asked(start.with);
    if !server.locked(&place).await {
        return None;
    }
    tokio::time::timeout(READY, server.ready(&place))
        .await
        .ok()?;
    if let Some(key) = start.key.take() {
        return if stand.checks() {
            server.keep(&place, key).await
        } else {
            None
        };
    }
    let begun = server
        .call(
            Method::POST,
            &format!("{place}/connect/oauth"),
            Some(&asked),
        )
        .await?;
    let begun = &begun["data"];
    let attempt = begun["attemptID"].as_str().filter(|id| plain(id))?;
    let (page, code) = device_page(
        start.with,
        begun["url"].as_str()?,
        begun["instructions"].as_str().unwrap_or_default(),
    )?;
    stand.is(SignInPhase::Waiting { page, code });
    let attempt = format!("{place}/connect/oauth/{attempt}");
    loop {
        tokio::time::sleep(LOOK_AGAIN).await;
        let now = server.call(Method::GET, &attempt, None).await?;
        match now["data"]["status"].as_str()? {
            "pending" => {}
            "complete" => {
                stand.checks();
                server.running.end().await;
                return Some(End::Done);
            }
            "expired" => return Some(End::Expired),
            _ => return Some(why(now["data"]["message"].as_str().unwrap_or_default())),
        }
    }
}

/// The place of the provider on the server and the sign-in that is asked of it.
fn asked(with: SignInWith) -> (String, Value) {
    let (provider, answer) = match with {
        SignInWith::GithubCopilot => ("github-copilot", json!({"deploymentType": "github.com"})),
        SignInWith::OpencodeAccount => {
            ("opencode", json!({"server": "https://opencode.ai/console"}))
        }
        SignInWith::AnthropicKey => ("anthropic", Value::Null),
        SignInWith::GeminiKey => ("google", Value::Null),
        SignInWith::OpenrouterKey => ("openrouter", Value::Null),
    };
    (
        format!("/api/integration/{provider}"),
        json!({"methodID": "device", "answer": answer}),
    )
}

/// The words of the device flow (RFC 8628) at the end of a failed sign-in.
fn why(message: &str) -> End {
    if message.ends_with("access_denied") {
        End::Refused
    } else if message.ends_with("expired_token") {
        End::Expired
    } else {
        End::Failed
    }
}

/// Whether the server gave an ID that can stand in an address as it is.
fn plain(id: &str) -> bool {
    (1..=128).contains(&id.len())
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

impl Server {
    async fn start(start: &Start) -> Option<Self> {
        let password = password()?;
        let lock = [("OPENCODE_SERVER_PASSWORD", password.as_str())];
        let mut running = Running::spawn(start, &ARGUMENTS, &lock)?;
        let mut output = BufReader::new(running.child.stdout.take()?);
        let mut errors = running.child.stderr.take()?;
        let mut drains = JoinSet::new();
        drains.spawn(async move {
            let _ = tokio::io::copy(&mut errors, &mut tokio::io::sink()).await;
        });
        let port = tokio::time::timeout(READY, port(&mut output))
            .await
            .ok()??;
        drains.spawn(async move {
            let _ = tokio::io::copy(&mut output, &mut tokio::io::sink()).await;
        });
        let client = reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(ANSWER)
            .build()
            .ok()?;
        Some(Self {
            running,
            _drains: drains,
            client,
            address: format!("http://127.0.0.1:{port}"),
            password,
        })
    }

    /// Whether the server refuses a call without its password. A version that does not know the
    /// password would give each login to every user of this computer.
    async fn locked(&self, place: &str) -> bool {
        let asked = self.client.get(format!("{}{place}", self.address));
        let answer = asked.send().await;
        answer.is_ok_and(|answer| answer.status() == reqwest::StatusCode::UNAUTHORIZED)
    }

    /// Gives the key of the person to the server, which puts it in the store of `OpenCode`.
    async fn keep(&mut self, place: &str, key: OneTime) -> Option<End> {
        // A different program could take the port of a server that ended.
        if !matches!(self.running.child.try_wait(), Ok(None)) {
            return None;
        }
        let body = serde_json::to_vec(&Key { key: key.shown() }).ok()?;
        drop(key);
        let asked = self
            .request(Method::POST, &format!("{place}/connect/key"))
            .header("content-type", "application/json")
            .body(body);
        let answer = asked.send().await.ok()?;
        if !answer.status().is_success() {
            return None;
        }
        self.running.end().await;
        Some(End::Done)
    }

    fn request(&self, method: Method, path: &str) -> reqwest::RequestBuilder {
        self.client
            .request(method, format!("{}{path}", self.address))
            .basic_auth("opencode", Some(self.password.as_str()))
    }

    async fn ready(&self, place: &str) {
        while self.call(Method::GET, place, None).await.is_none() {
            tokio::time::sleep(LOOK_AGAIN).await;
        }
    }

    /// The answer of the server, when it took the call.
    async fn call(&self, method: Method, path: &str, body: Option<&Value>) -> Option<Value> {
        let mut asked = self.request(method, path);
        if let Some(body) = body {
            asked = asked
                .header("content-type", "application/json")
                .body(body.to_string());
        }
        let mut answer = asked.send().await.ok()?;
        if !answer.status().is_success() {
            return None;
        }
        let mut held = Zeroizing::new(Vec::new());
        while let Some(part) = answer.chunk().await.ok()? {
            if held.len() + part.len() > LARGEST_ANSWER {
                return None;
            }
            held.extend_from_slice(&part);
        }
        serde_json::from_slice(&held).ok()
    }
}

/// The port on which the server says that it listens.
async fn port(output: &mut (impl tokio::io::AsyncBufRead + Unpin)) -> Option<u16> {
    for _ in 0..50 {
        let mut line = String::new();
        let mut one = (&mut *output).take(4096);
        if one.read_line(&mut line).await.ok()? == 0 {
            return None;
        }
        if let Some((_, port)) = line.split_once(LISTENS) {
            return port.trim().parse().ok().filter(|port| *port > 0);
        }
    }
    None
}

/// A password that only the server and this sign-in know.
fn password() -> Option<Zeroizing<String>> {
    use std::fmt::Write as _;
    let mut bytes = Zeroizing::new([0_u8; 32]);
    getrandom::fill(&mut *bytes).ok()?;
    let mut text = Zeroizing::new(String::with_capacity(64));
    for byte in bytes.iter() {
        let _ = write!(*text, "{byte:02x}");
    }
    Some(text)
}
