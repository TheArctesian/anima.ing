//! H68. Readiness uses independent observations from existing Hub reads.

#[path = "readiness/setup.rs"]
mod setup;
#[path = "readiness/version.rs"]
mod version;

use graphql_parser::query::{Definition, OperationDefinition, Selection, Value as GraphqlValue};
use serde_json::{Value, json};

use crate::kit::Anima;
use crate::kit::fake_hub::{FakeHub, data, refusal};
use crate::mcp::session::{API_KEY, Desk, assert_protocol_only, hub};

const TOOL: &str = "anima_hosting_readiness";

fn fixture() -> Value {
    serde_json::from_str(include_str!("readiness.json")).expect("the synthetic readiness scenario")
}

fn text<'a>(row: &'a Value, key: &str) -> &'a str {
    row[key].as_str().expect("a fixture string")
}

fn device_id(machine: &Value) -> &str {
    text(&machine["device"], "id")
}

fn answer_docker(hub: &FakeHub, machine: &Value) {
    let docker = &machine["docker"];
    let operation = "HostingReadinessDocker";
    match text(docker, "state") {
        "observed" => {
            let count = docker["value"].as_u64().expect("a count");
            let rows: Vec<Value> = (0..count)
                .map(|n| json!({"id": format!("{n:064x}"), "actionsAvailable": false, "managedApplicationId": null, "composeAdopted": false}))
                .collect();
            hub.answer(operation, data(json!({"containers": rows})));
        }
        "unavailable" => {
            hub.answer(
                operation,
                refusal(text(docker, "code"), text(docker, "reason")),
            );
        }
        "not_checked" => {}
        other => panic!("unexpected Docker state {other}"),
    }
}

fn seed(hub: &FakeHub, fixture: &Value, machine: &Value, reject_secondary: bool) {
    hub.answer(
        "HostingReadinessDevice",
        data(json!({"device": machine["device"]})),
    );
    let version = if reject_secondary {
        refusal("FORBIDDEN", "Synthetic version refusal.")
    } else {
        data(json!({"device": machine["device"]}))
    };
    hub.answer("HostingDaemonVersion", version);
    answer_docker(hub, machine);
    if reject_secondary {
        hub.answer(
            "ApplicationApplyTargets",
            refusal("FORBIDDEN", "Synthetic target listing refused."),
        );
        hub.answer(
            "HostingReadinessTools",
            refusal("UNAVAILABLE", "Synthetic tool inventory unavailable."),
        );
        return;
    }
    let candidates = fixture["machines"].as_array().expect("fixture machines");
    let targets: Vec<Value> = candidates
        .iter()
        .filter(|machine| machine["composeAdvertisement"] == true)
        .map(|machine| json!({"id": device_id(machine), "name": machine["device"]["name"]}))
        .collect();
    let tools: Vec<Value> = candidates.iter().filter(|machine| machine["tools"].is_array()).map(|machine| {
        json!({"device":{"id":device_id(machine)},"foundAt":fixture["receivedAt"],"os":machine["inventoryOs"],"tools":machine["tools"]})
    }).collect();
    hub.answer(
        "ApplicationApplyTargets",
        data(json!({"applicationApplyTargets":targets})),
    );
    // A machine whose `tools` is "refused" stands for a tool inventory that the Hub refuses.
    let inventory = if machine["tools"] == "refused" {
        refusal("UNAVAILABLE", "Synthetic tool inventory unavailable.")
    } else {
        data(json!({"capabilities":tools}))
    };
    hub.answer("HostingReadinessTools", inventory);
}

fn assert_root(query: &str, field_name: &str, variable: Option<&str>) {
    let doc = graphql_parser::parse_query::<String>(query).expect("a GraphQL document");
    let [Definition::Operation(OperationDefinition::Query(query))] = doc.definitions.as_slice()
    else {
        panic!("each readiness request is a single query")
    };
    let [Selection::Field(root)] = query.selection_set.items.as_slice() else {
        panic!("exactly one root")
    };
    assert_eq!(root.name, field_name);
    let expected: Vec<_> = variable
        .into_iter()
        .map(|name| (name.to_owned(), GraphqlValue::Variable(name.to_owned())))
        .collect();
    assert_eq!(root.arguments, expected);
    if field_name == "containers" {
        let fields: Vec<&str> = root
            .selection_set
            .items
            .iter()
            .map(|selection| {
                let Selection::Field(field) = selection else {
                    panic!("one direct field selection")
                };
                field.name.as_str()
            })
            .collect();
        assert_eq!(
            fields,
            [
                "id",
                "actionsAvailable",
                "managedApplicationId",
                "composeAdopted"
            ]
        );
    }
}

fn assert_reads(hub: &FakeHub, machine: &Value, mcp: bool) {
    let mut names = vec![
        "ApplicationApplyTargets",
        "HostingDaemonVersion",
        "HostingReadinessDevice",
        "HostingReadinessTools",
    ];
    if machine["docker"]["state"] != "not_checked" {
        names.push("HostingReadinessDocker");
    }
    if mcp {
        names.extend(["Me", "KeyPermissions"]);
    }
    names.sort_unstable();
    let requests = hub.seen();
    let mut actual: Vec<&str> = requests
        .iter()
        .map(|read| read.operation.as_str())
        .collect();
    actual.sort_unstable();
    assert_eq!(actual, names);
    for read in &requests {
        let (root, arg) = match read.operation.as_str() {
            "HostingDaemonVersion" | "HostingReadinessDevice" => ("device", Some("id")),
            "HostingReadinessDocker" => ("containers", Some("deviceId")),
            "HostingReadinessTools" => ("capabilities", None),
            "ApplicationApplyTargets" => ("applicationApplyTargets", None),
            "Me" => ("me", None),
            "KeyPermissions" => ("keyPermissions", None),
            other => panic!("unexpected operation {other}"),
        };
        assert_root(&read.query, root, arg);
        if let Some(arg) = arg {
            assert_eq!(read.variables, json!({(arg): device_id(machine)}));
        }
    }
}

/// The JSON of `anima hosting COMMAND` for `machine`, which must succeed.
async fn cli(hub: &FakeHub, command: &str, machine: &Value) -> Value {
    let result = Anima::new()
        .with("ANIMA_TOKEN", API_KEY)
        .run(&[
            "hosting",
            command,
            device_id(machine),
            "--json",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(result.code, 0, "{result:?}");
    result.json()
}

#[tokio::test]
async fn h68_cli_treats_empty_docker_inventory_as_readable_despite_unknown_target_and_probe() {
    let fixture = fixture();
    let mut atlas = fixture["machines"][0].clone();
    atlas["device"]["status"] = json!("DOWN");
    let hub = FakeHub::start().await;
    seed(&hub, &fixture, &atlas, true);
    let answer = cli(&hub, "readiness", &atlas).await;
    assert_eq!(answer["deviceStatus"], "DOWN");
    assert_eq!(answer["daemonVersion"]["code"], "FORBIDDEN");
    assert_eq!(answer["deviceId"], atlas["device"]["id"]);
    assert_eq!(answer["docker"], atlas["docker"]);
    assert_eq!(
        answer["composeAdvertisement"],
        json!({"state":"unavailable","code":"FORBIDDEN","reason":"Synthetic target listing refused."})
    );
    assert_eq!(answer["daemonTools"]["state"], "unavailable");
    assert_reads(&hub, &atlas, false);
}

#[tokio::test]
async fn h68_mcp_retains_a_docker_refusal_separately_from_a_compose_advertisement_and_hold() {
    let fixture = fixture();
    let elm = &fixture["machines"][4];
    let hub = hub().await;
    seed(&hub, &fixture, elm, false);
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let called = session.call(TOOL, json!({"device": device_id(elm)})).await;
    assert_eq!(called["isError"], false, "{called}");
    let answer = &called["structuredContent"]["readiness"];
    assert_eq!(answer["deviceId"], elm["device"]["id"]);
    assert_eq!(
        answer["daemonVersion"],
        json!({"state":"observed","value":"1.2.3-rc.1"})
    );
    assert_eq!(answer["work"], elm["device"]["work"]);
    assert_eq!(answer["docker"], elm["docker"]);
    assert_eq!(
        answer["composeAdvertisement"],
        json!({"state":"observed","value":true})
    );
    assert_eq!(answer["daemonTools"]["value"]["tools"], elm["tools"]);
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
    assert_reads(&hub, elm, true);
}

#[tokio::test]
async fn h68_cli_reports_missing_ssh_setup_without_a_docker_probe() {
    let fixture = fixture();
    let cedar = &fixture["machines"][2];
    let hub = FakeHub::start().await;
    seed(&hub, &fixture, cedar, false);
    let answer = cli(&hub, "readiness", cedar).await;
    assert_eq!(answer["docker"], cedar["docker"]);
    assert_eq!(answer["daemonVersion"]["code"], "NON_DAEMON_SOURCE");
    assert_eq!(
        answer["composeAdvertisement"],
        json!({"state":"observed","value":false})
    );
    assert_eq!(answer["daemonTools"], json!({"state":"not_reported"}));
    assert_reads(&hub, cedar, false);
}

/// H226, T8 of H176: SSH is on and a credential is stored, but the Hub has accepted no host key.
/// That flag alone blocks the Docker read, and the daemon's Compose advertisement stays separate.
#[tokio::test]
async fn h226_an_unaccepted_host_key_alone_blocks_the_docker_read() {
    let fixture = fixture();
    let gum = &fixture["machines"][6];
    let hub = FakeHub::start().await;
    seed(&hub, &fixture, gum, false);
    let answer = cli(&hub, "readiness", gum).await;
    assert_eq!(
        answer["ssh"],
        json!({"enabled": true, "credentialStored": true, "acceptedHostKey": false})
    );
    assert_eq!(
        answer["docker"],
        json!({"state": "not_checked", "reason": "Anima has no accepted SSH host key for this device."})
    );
    assert_eq!(
        answer["composeAdvertisement"],
        json!({"state":"observed","value":true})
    );
    assert_reads(&hub, gum, false);
}

#[tokio::test]
async fn m6_android_runtime_is_visible_without_docker_admission() {
    let mut fixture = fixture();
    fixture["machines"][3]["tools"] = json!([{
        "name": "proot", "usable": true, "version": "5.1.107.95", "reason": null
    }]);
    let phone = &fixture["machines"][3];
    let terminal = FakeHub::start().await;
    seed(&terminal, &fixture, phone, false);
    let answer = cli(&terminal, "readiness", phone).await;
    assert_eq!(answer["daemonTools"]["value"]["tools"], phone["tools"]);
    assert_eq!(answer["docker"], phone["docker"]);
    assert_reads(&terminal, phone, false);

    let service = hub().await;
    seed(&service, &fixture, phone, false);
    let desk = Desk::new();
    let (mut session, _) = desk.start(&service, API_KEY, &[]).await;
    let called = session
        .call(TOOL, json!({"device": device_id(phone)}))
        .await;
    assert_eq!(called["structuredContent"]["readiness"], answer);
}
