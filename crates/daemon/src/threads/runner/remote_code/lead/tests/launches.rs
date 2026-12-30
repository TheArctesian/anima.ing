//! Which launches give the tools of a lead: the member `tools`, the reservation and the program.

use agent_threads::drive::Mode;

use super::*;
use crate::remote_code::{StoreError, launch::launch_fixture};
use crate::threads::runner::{codex::Codex, thread::Step, thread::Thread};

fn read(tools: Option<Value>) -> Option<ClaimedLaunch> {
    let (_dir, _home, claim, _) = launch_fixture();
    let mut claim = serde_json::to_value(claim).expect("JSON");
    if let Some(tools) = tools {
        claim["parameters"]["tools"] = tools;
    }
    serde_json::from_value(claim).ok()
}

#[test]
fn wks_015_tools_has_the_one_value_workstream_and_any_other_refuses_the_whole_claim() {
    let ordinary = read(None).expect("a claim of today reads");
    assert_eq!(ordinary.parameters.tools, None);
    let sent = serde_json::to_value(&ordinary).expect("JSON");
    assert!(sent["parameters"].get("tools").is_none());
    let lead = read(Some(json!("workstream"))).expect("a lead");
    assert_eq!(lead.parameters.tools, Some(ThreadTools::Workstream));
    for other in [json!("tree"), json!("Workstream"), json!(true), Value::Null] {
        assert!(read(Some(other.clone())).is_none(), "{other}");
    }
}

#[test]
fn wks_015_the_reservation_keeps_the_tools_for_a_launch_that_is_recovered() {
    let (_dir, home, mut claim, device) = launch_fixture();
    claim.parameters.tools = Some(ThreadTools::Workstream);
    let hub = crate::config::origin::Origin::default_hub();
    let saved = Store::at(&home).reserve((device, &hub), &claim);
    let saved = saved.expect("reserved");
    let again = Store::at(&home).reservation(saved.request());
    let again = again.expect("the record of a runner that started again");
    assert_eq!(again.parameters().tools, Some(ThreadTools::Workstream));
    claim.parameters.tools = None;
    assert!(matches!(
        Store::at(&home).reserve((device, &hub), &claim),
        Err(StoreError::Conflict)
    ));
}

#[test]
fn wks_015_a_program_that_is_not_proved_does_not_lead() {
    let refused = Err(Refusal::ProgramNotPermitted);
    assert_eq!(proved(Program::ClaudeCode, None), Ok(()));
    assert_eq!(proved(Program::Codex, Some("codex-cli 0.177.4")), Ok(()));
    for version in [None, Some("codex-cli 0.177.5"), Some("0.177.4"), Some("")] {
        assert_eq!(proved(Program::Codex, version), refused, "{version:?}");
    }
    assert_eq!(proved(Program::Grok, Some("codex-cli 0.177.4")), refused);
}

/// The steps of a Codex lead whose server names `version` in its handshake.
async fn handshake(version: &str) -> Vec<Step> {
    let mut bench = Bench::new().await;
    let server = bench
        .lead
        .codex_server(bench.thread, Path::new(bench::ADAPTER));
    let server = server.expect("a server");
    assert!(bench::credential_of(server.as_object().expect("one server")).exists());
    let codex = Codex::new("/w".into(), Mode::FullAccess, None, None);
    let row = crate::threads::runner::tests::row(Program::Codex);
    let mut thread = Thread::new(row, None, Some(codex));
    assert!(thread.take_lead_server(server));
    thread.begin_remote();
    let said = json!({"id": 1, "result": {"userAgent": format!("anima/{version} (fixture)")}});
    thread.line(&said.to_string(), &mut Uuid::now_v7)
}

fn thread_start(steps: &[Step]) -> Option<Value> {
    steps.iter().find_map(|step| match step {
        Step::Write(line) => serde_json::from_str::<Value>(line)
            .ok()
            .filter(|line| line["method"] == "thread/start"),
        _ => None,
    })
}

#[tokio::test]
async fn wks_015_codex_gets_the_server_of_a_lead_or_its_thread_does_not_start() {
    let start = thread_start(&handshake("0.177.4").await).expect("the thread starts");
    let servers = start["params"]["config"]["mcp_servers"].as_object();
    assert_eq!(servers.expect("the servers").len(), 1);
    let steps = handshake("0.177.5").await;
    assert!(thread_start(&steps).is_none());
    assert!(steps.contains(&Step::EndProgram));
}
