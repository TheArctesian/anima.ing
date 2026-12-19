//! H224: a plan observation that an H69 setup step can correct points to the setup of the same
//! machine, in the CLI table and in the MCP tool list.
use super::{API_KEY, Desk, TOOL, anima, data, fixture, hub, refusal};
use serde_json::{Value, json};

/// The text plan of Birch, with its SSH setup, its Docker answer and whether the Hub lists it.
async fn plan(ssh: Value, inventory: Option<Value>, advertised: bool) -> String {
    let scenario = fixture();
    let mut machine = scenario["refused"].clone();
    machine["ssh"] = ssh;
    let id = machine["id"]
        .as_str()
        .expect("the exact fixture machine ID");
    let h = hub().await;
    h.answer(
        "CataloguePlanRecipe",
        data(json!({"catalogueEntry": scenario["recipe"]})),
    );
    h.answer("HostingReadinessDevice", data(json!({"device": machine})));
    let targets = if advertised {
        json!([{"id": id, "name": "Birch"}])
    } else {
        json!([])
    };
    h.answer(
        "ApplicationApplyTargets",
        data(json!({"applicationApplyTargets": targets})),
    );
    if let Some(answer) = inventory {
        h.answer("CataloguePlanInventory", answer);
    }
    let result = anima(&h, &["catalogue", "plan", "relay", id]).await;
    assert_eq!(result.code, 0, "{result:?}");
    result.stdout
}

fn pointers(table: &str) -> Vec<&str> {
    table
        .lines()
        .filter(|line| line.split_whitespace().next() == Some("Setup"))
        .map(|line| line.trim_start_matches("Setup").trim())
        .collect()
}

#[tokio::test]
async fn h224_each_plan_refusal_that_setup_corrects_names_the_setup_of_the_same_machine() {
    let id = fixture()["refused"]["id"].clone();
    let command = format!("anima hosting setup {}", id.as_str().unwrap_or_default());
    let complete =
        json!({"enabled": true, "credentialStored": true, "hostKey": {"algorithm": "ssh-ed25519"}});
    let no_credential = json!({"enabled": true, "credentialStored": false, "hostKey": null});
    let containers = || Some(data(json!({"containers": fixture()["containers"]})));
    let cases = [
        ("SSH block", no_credential, None, true, true),
        (
            "Docker CONFLICT",
            complete.clone(),
            Some(refusal("CONFLICT", "No docker command.")),
            true,
            true,
        ),
        (
            "Docker UNAVAILABLE",
            complete.clone(),
            Some(refusal("UNAVAILABLE", "Unreachable.")),
            true,
            true,
        ),
        (
            "refused credential",
            complete.clone(),
            Some(refusal("FORBIDDEN", "Refused.")),
            true,
            false,
        ),
        (
            "Hub fault",
            complete.clone(),
            Some(refusal("INTERNAL", "Store failure.")),
            true,
            false,
        ),
        ("ports in use", complete.clone(), containers(), true, false),
        ("no advertisement", complete, containers(), false, true),
    ];
    for (case, ssh, inventory, advertised, pointed) in cases {
        let table = plan(ssh, inventory, advertised).await;
        let expected = if pointed {
            vec![command.as_str()]
        } else {
            vec![]
        };
        assert_eq!(pointers(&table), expected, "{case}:\n{table}");
    }
}

#[tokio::test]
async fn h224_the_mcp_plan_names_the_setup_tool_that_the_same_tool_set_lists() {
    let h = hub().await;
    let desk = Desk::new();
    let (mut session, _) = desk.start(&h, API_KEY, &["--toolsets", "devices"]).await;
    let listed = session.request("tools/list", json!({})).await;
    let tools = listed["tools"].as_array().expect("tools");
    let plan = tools.iter().find(|tool| tool["name"] == TOOL).expect(TOOL);
    let words = plan["description"].as_str().unwrap_or_default();
    for code in [
        "SSH",
        "UNAVAILABLE",
        "CONFLICT",
        "no recent Compose advertisement",
    ] {
        assert!(words.contains(code), "{code}: {words}");
    }
    assert!(words.contains("anima_hosting_setup_request"), "{words}");
    assert!(
        tools
            .iter()
            .any(|tool| tool["name"] == "anima_hosting_setup_request"),
        "the pointer names a listed tool"
    );
    let _ = session.finish().await;
}
