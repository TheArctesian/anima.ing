//! The probe process of `model_measure` (K11 Section 4): a child of the daemon with no token, no hub origin and no
//! proxy, which sends the fixed request to one server on loopback and gives back a fixed word.

use std::path::Path;
use std::time::Duration;

use daemon_core::model_work::cause::Cause;
use daemon_core::model_work::names::{Probe, Word as _};
use daemon_core::model_work::releases::fetch::{environment_empty, reply_in, verdict_in};
use daemon_core::model_work::router::probe::{
    MAX_ANSWER_BYTES, PROBE_CAUSES, ProbeOrder, answer_correct, request, speech,
};
use serde_json::Value;

use crate::model::fetch::child::{read_order, watch_parent, within};
use crate::model::fetch::spawn::run_child;

/// The first argument of the program in this mode.
pub const PROBE_MODE: &str = "__model-probe";

/// The longest wait for the answer: the limit of `start_failed` (Section 5).
const DEADLINE: Duration = Duration::from_secs(120);

#[derive(serde::Serialize, serde::Deserialize)]
struct Target {
    #[serde(flatten)]
    order: ProbeOrder,
    model_id: Option<String>,
}

/// Sends `order` to a probe process, and gives its verdict.
///
/// # Errors
/// `probe_failed` for a wrong answer, no answer, or a fault of the probe process.
pub async fn measure(program: &Path, order: &ProbeOrder) -> Result<(), Cause> {
    measure_target(program, order, None).await
}

pub(super) async fn measure_target(
    program: &Path,
    order: &ProbeOrder,
    model_id: Option<String>,
) -> Result<(), Cause> {
    let target = Target {
        order: order.clone(),
        model_id,
    };
    let text = serde_json::to_vec(&target).map_err(|_| Cause::ProbeFailed)?;
    let ended = run_child(program, PROBE_MODE, text, DEADLINE + Duration::from_secs(5)).await;
    match verdict_in(ended.ending(), &PROBE_CAUSES) {
        Err(Cause::FetchFailed) => Err(Cause::ProbeFailed),
        verdict => verdict,
    }
}

/// The probe process: exits 0 with a reply word, or another code at a fault.
pub fn run() -> ! {
    use std::io::Write as _;
    let word = reply_in(work(), &PROBE_CAUSES);
    let mut out = std::io::stdout().lock();
    let written = writeln!(out, "{word}").and_then(|()| out.flush());
    std::process::exit(i32::from(written.is_err()))
}

fn work() -> Result<(), Cause> {
    if !environment_empty(std::env::vars_os().map(|(name, _)| name)) {
        return Err(Cause::ProbeFailed);
    }
    let (Target { order, model_id }, input) = read_order::<Target>().ok_or(Cause::ProbeFailed)?;
    watch_parent(input, order.parent);
    let probe = Probe::parse(&order.probe).ok_or(Cause::ProbeFailed)?;
    let (question, correct) = question(probe, &order, model_id).ok_or(Cause::ProbeFailed)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| Cause::ProbeFailed)?;
    let answer = within(&runtime, DEADLINE, ask(&order, question)).flatten();
    answer
        .filter(|bytes| correct(bytes))
        .map(|_| ())
        .ok_or(Cause::ProbeFailed)
}

/// One fixed request: its path, the type of its body, and the body.
type Question = (&'static str, &'static str, Vec<u8>);
/// Whether an answer is correct.
type Check = fn(&[u8]) -> bool;

/// The request of a probe and the check of its answer.
fn question(
    probe: Probe,
    order: &ProbeOrder,
    model_id: Option<String>,
) -> Option<(Question, Check)> {
    if probe == Probe::SpeechShort {
        let question = (
            speech::PATH,
            "application/octet-stream",
            speech::RECORDING.to_vec(),
        );
        return Some((question, speech::answer_correct));
    }
    let mut body = request(probe, order.copy)?;
    if let Some(id) = model_id {
        body["model"] = Value::String(id);
    }
    let body = body.to_string().into_bytes();
    let question = ("/v1/chat/completions", "application/json", body);
    Some((question, answer_correct))
}

/// The answer of the server, or `None` when it does not come, is not a success, or is longer than the limit.
async fn ask(order: &ProbeOrder, (path, kind, body): Question) -> Option<Vec<u8>> {
    let client = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .ok()?;
    let mut answer = client
        .post(format!("http://127.0.0.1:{}{path}", order.port))
        .bearer_auth(&order.key)
        .header(reqwest::header::CONTENT_TYPE, kind)
        .body(body)
        .send()
        .await
        .ok()?;
    if !answer.status().is_success() {
        return None;
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = answer.chunk().await.ok()? {
        bytes.extend_from_slice(&chunk);
        if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_ANSWER_BYTES {
            return None;
        }
    }
    Some(bytes)
}
