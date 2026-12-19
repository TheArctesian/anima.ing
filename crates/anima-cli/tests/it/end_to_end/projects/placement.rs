//! A2v exercises the CLI and MCP against scripted Hub responses. No worker runs.
use super::{Anima, Desk, json, words};
use crate::kit::fake_hub::{FakeHub, data};
use crate::mcp::session::{API_KEY, LOGIN_TOKEN, hub};

#[tokio::test]
async fn a2v_placement_and_pin_use_the_reported_targets_and_preserve_json() {
    let hub = FakeHub::start().await;
    let cli = Anima::new()
        .with("ANIMA_HUB", &hub.origin)
        .with("ANIMA_TOKEN", LOGIN_TOKEN);
    let pin = json!({"id":"a", "name":"A", "target":"LINUX_AARCH64", "privateCheckout":true});
    let other = json!({"id":"b", "name":"B", "target":"LINUX_X86_64", "privateCheckout":false});
    let nodes = json!({"pinned":pin,"candidates":[pin,other]});
    hub.answer(
        "ProjectBuildPlacementGet",
        data(json!({"projectBuildPlacement":nodes})),
    )
    .answer(
        "ProjectBuildPinSet",
        data(json!({"setProjectBuildPin":nodes})),
    );
    for command in ["placement demo", "pin demo a"] {
        let line = format!("project build {command}");
        let result = cli.run(&words(&line)).await;
        assert_eq!(result.code, 0, "{result:?}");
        assert_eq!(
            result
                .stdout
                .matches("linux-aarch64 · private checkout")
                .count(),
            2
        );
        assert!(result.stdout.contains("B (b) · linux-x86_64"));
        let raw = cli.run(&words(&format!("{line} --json"))).await;
        assert_eq!(raw.json(), nodes);
    }
}

#[tokio::test]
async fn a2v_an_unknown_pin_is_distinct_from_automatic_placement() {
    let hub = FakeHub::start().await;
    let cli = Anima::new()
        .with("ANIMA_HUB", &hub.origin)
        .with("ANIMA_TOKEN", LOGIN_TOKEN);
    for target in [json!(null), json!("FUTURE_TARGET")] {
        let node = json!({"id":"z","name":"Z","target":target,"privateCheckout":false});
        hub.answer(
            "ProjectBuildPlacementGet",
            data(json!({"projectBuildPlacement":{"pinned":node,"candidates":[]}})),
        );
    }
    for _ in 0..2 {
        let result = cli.run(&words("project build placement demo")).await;
        assert!(
            result.stdout.contains("Z (z) · target unknown"),
            "{result:?}"
        );
        assert!(
            result
                .stdout
                .contains("No source build candidates reported")
        );
        assert!(!result.stdout.contains("Automatic"));
    }
    hub.answer(
        "ProjectBuildPinSet",
        data(json!({"setProjectBuildPin":{"pinned":null,"candidates":[]}})),
    );
    let result = cli.run(&words("project build unpin demo")).await;
    assert!(result.stdout.contains("Automatic"), "{result:?}");
    assert!(
        result
            .stdout
            .contains("No source build candidates reported")
    );
}

#[tokio::test]
async fn a2v_build_guidance_keeps_placement_out_of_agent_discovery() {
    let cli = Anima::new();
    let queue = cli.run(&words("project build queue --help")).await;
    assert!(queue.stdout.contains("Dockerfile") && queue.stdout.contains("Railpack"));
    let list = cli.run(&words("project build list --help")).await;
    assert!(list.stdout.contains("build.strategy"));
    let hub = hub().await;
    let (mut session, _) = Desk::new()
        .start(&hub, API_KEY, &["--read-only", "--toolsets", "projects"])
        .await;
    let listed = session.request("tools/list", json!({})).await;
    let tools = listed["tools"].as_array().unwrap();
    let builds = tools
        .iter()
        .find(|tool| tool["name"] == "anima_project_build_list")
        .unwrap();
    let help = builds["description"].as_str().unwrap();
    assert!(help.contains("requested strategy") && help.contains("Railpack"));
    assert!(
        !tools
            .iter()
            .any(|tool| tool["name"] == "anima_project_build_placement")
    );
    session.finish().await;
}

#[tokio::test]
async fn a2p_fit_counts_only_known_targets_and_never_substitutes_for_a_pin() {
    let pin = json!({"id":"a","name":"A","target":"LINUX_AARCH64","privateCheckout":false});
    let other = json!({"id":"b","name":"B","target":"LINUX_AARCH64","privateCheckout":true});
    let future = json!({"id":"c","name":"C","target":"FUTURE_TARGET","privateCheckout":false});
    for (saved, nodes, expected) in [
        (
            json!(null),
            json!([pin, other, future]),
            "2 matching nodes reported",
        ),
        (pin.clone(), json!([other]), "Cannot confirm the pin"),
        (
            pin.clone(),
            json!([pin, other]),
            "Use --target linux-aarch64",
        ),
    ] {
        let hub = FakeHub::start().await;
        let cli = Anima::new()
            .with("ANIMA_HUB", &hub.origin)
            .with("ANIMA_TOKEN", LOGIN_TOKEN);
        hub.answer(
            "ProjectBuildPlacementGet",
            data(json!({"projectBuildPlacement":{"pinned":saved,"candidates":nodes}})),
        );
        let result = cli.run(&words("project build placement demo")).await;
        assert_eq!(result.code, 0, "{result:?}");
        assert!(result.stdout.contains(expected), "{result:?}");
        if saved.is_null() {
            assert!(result.stdout.contains("No matching nodes reported"));
            assert!(result.stdout.contains("Pin a node"));
        } else {
            assert!(!result.stdout.contains("matching nodes reported"));
        }
    }
}

#[tokio::test]
async fn a2ac_null_commit_never_contacts_the_hub_or_saves_a_request() {
    let hub = FakeHub::start().await;
    let cli = Anima::new()
        .with("ANIMA_HUB", &hub.origin)
        .with("ANIMA_TOKEN", LOGIN_TOKEN);
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("request.json");
    let null = "0".repeat(40);
    let mut args = vec![
        "project",
        "build",
        "queue",
        "0190a000-0000-7000-8002-000000000002",
        &null,
        "--target",
        "linux-x86_64",
        "--json",
    ];
    for save in [false, true] {
        if save {
            args.extend(["--save-request", file.to_str().unwrap()]);
        }
        let result = cli.run(&args).await;
        assert_ne!(result.code, 0);
        assert!(result.stderr.contains("all-zero Git ID"), "{result:?}");
        assert!(hub.seen().is_empty());
        assert!(!file.exists());
    }
}
