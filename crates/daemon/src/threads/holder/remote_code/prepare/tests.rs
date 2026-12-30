//! Which starts get a server: a lead in Claude Code, and no other start of the hub.

use std::os::unix::fs::DirBuilderExt as _;

use agent_threads::drive::Mode;

use super::super::super::holder_state;
use super::*;
use crate::config::origin::Origin;
use crate::remote_code::{launch::launch_fixture, wire::ThreadTools};

/// The arguments of the program of a start with `tools` and the configuration file `config`.
async fn arguments(tools: Option<ThreadTools>, config: Option<&str>) -> Option<Vec<String>> {
    let (dir, home, mut claim, device) = launch_fixture();
    claim.parameters.program = Program::ClaudeCode;
    claim.parameters.tools = tools;
    let store = Store::at(&home);
    let saved = store.reserve((device, &Origin::default_hub()), &claim);
    let threads = home.dir().join("threads");
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&threads)
        .unwrap();
    let order = Order {
        request: *saved.ok()?.request(),
        program: "/bin/true".to_owned(),
        env: vec![("HOME".to_owned(), dir.path().to_str()?.to_owned())],
        mode: Mode::Ask,
        candidates: Vec::new(),
        mcp_config: config.map(PathBuf::from),
    };
    let shared = holder_state(&threads, 0, Vec::new());
    let (command, ..) = prepare(&shared, &store, &order).await?;
    let given = command.as_std().get_args();
    Some(
        given
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect(),
    )
}

#[tokio::test]
async fn wks_015_only_a_lead_starts_with_a_server_and_never_without_one() {
    let lead = Some(ThreadTools::Workstream);
    let given = arguments(lead, Some("/run/lead")).await.expect("a lead");
    let at = given.iter().position(|arg| arg == "--mcp-config");
    assert_eq!(at.map(|at| given[at + 1].as_str()), Some("/run/lead"));
    let ordinary = arguments(None, None).await.expect("a start of today");
    assert!(!ordinary.iter().any(|arg| arg == "--mcp-config"));
    assert!(arguments(lead, None).await.is_none());
    assert!(arguments(None, Some("/run/lead")).await.is_none());
}
