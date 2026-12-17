//! H78 and CMD-030: the same safe inventory under the real CLI and MCP entry points.

mod configuration;
mod history;
mod removal_plan;
mod repositories;

use serde_json::{Value, json};

use crate::kit::fake_hub::{FakeHub, data, refusal};
use crate::mcp::session::{API_KEY, Desk, hub};

const LIST: &str = "anima_application_list";
const GET: &str = "anima_application_get";
const REFUSAL: &str = "Docker was not read: this machine has no SSH credential.";

fn fixture() -> Value {
    serde_json::from_str(include_str!("applications.json"))
        .expect("a synthetic application fixture")
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().expect("a fixture string")
}

fn seed(hub: &FakeHub, case: &Value) {
    let node = |field: &str, ssh: bool| {
        json!({ "node": {
        "id": case[field]["id"], "name": case[field]["name"], "ssh": { "enabled": ssh }
    } })
    };
    hub.answer(
        "ApplicationMachines",
        data(json!({ "devices": {
            "edges": [node("readable", true), node("denied", true), node("excluded", false)],
            "pageInfo": { "hasNextPage": false, "endCursor": null }
        }})),
    );
    hub.answer_device(
        "ApplicationInventory",
        text(&case["readable"], "id"),
        data(json!({"containers": case["containers"]})),
    );
    hub.answer_device(
        "ApplicationInventory",
        text(&case["denied"], "id"),
        refusal("CONFLICT", REFUSAL),
    );
}

#[tokio::test]
async fn h78_managed_identity_membership_and_partial_refusal_agree_on_both_surfaces() {
    let case = fixture();
    let hub = hub().await;
    seed(&hub, &case);
    let cli = hub.operator(API_KEY).run("application list --json").await;
    let inventory = cli.succeeds().json();
    assert_eq!(inventory["complete"], false);
    assert_eq!(inventory["count"], 4);
    assert_eq!(
        inventory["errors"],
        json!([{
            "deviceId": case["denied"]["id"], "machine": "birch", "code": "CONFLICT", "reason": REFUSAL
        }])
    );
    assert_groups(inventory["applications"].as_array().expect("rows"), &case);
    let mut session = Desk::new().open(&hub, API_KEY, &[]).await;
    let names = session.tool_names().await;
    assert!(names.iter().any(|name| name == LIST));
    assert!(names.iter().any(|name| name == GET));
    assert_eq!(session.tool(LIST, json!({})).await, inventory);
    session.end(API_KEY).await;
    let calls = hub.seen();
    for request in calls
        .iter()
        .filter(|request| request.operation == "ApplicationInventory")
    {
        assert_ne!(request.variables["deviceId"], case["excluded"]["id"]);
        for unsafe_field in [
            "composeWorkingDir",
            "composeFiles",
            "containerLog",
            "containerDetail",
            "command",
        ] {
            assert!(
                !request.query.contains(unsafe_field),
                "selected {unsafe_field}"
            );
        }
    }
}

fn assert_groups(rows: &[Value], case: &Value) {
    let selection = |id: &Value| {
        rows.iter()
            .find(|row| row["selectionId"] == *id)
            .expect("a separate row")
    };
    let application = selection(&case["managed"]);
    assert_eq!(application["managedApplicationId"], case["managed"]);
    assert_eq!(application["state"], "PARTLY_RUNNING");
    assert_eq!(application["runningCount"], 1);
    assert_eq!(application["containerCount"], 2);
    assert_eq!(
        application["members"]
            .as_array()
            .expect("members")
            .iter()
            .map(|row| row["id"].clone())
            .collect::<Vec<_>>(),
        [
            case["containers"][1]["id"].clone(),
            case["containers"][0]["id"].clone()
        ]
    );
    assert_eq!(selection(&case["other"])["state"], "FAILING");
    let project = selection(&json!("project:mosaic"));
    assert_eq!(project["state"], "PAUSED");
    assert!(project["managedApplicationId"].is_null());
    let standalone = json!(format!("container:{}", text(&case["containers"][3], "id")));
    assert_eq!(selection(&standalone)["kind"], "container");
    assert_eq!(selection(&standalone)["state"], "CREATED");
}

#[tokio::test]
async fn h78_search_uses_members_and_show_requires_the_exact_selection_on_one_device() {
    let case = fixture();
    let hub = hub().await;
    seed(&hub, &case);
    let device = text(&case["readable"], "id");
    let id = text(&case, "managed");
    let operator = hub.operator(API_KEY);
    let search = operator
        .run(&format!(
            "application list --device {device} --search DB --kind managed --json"
        ))
        .await;
    search.succeeds();
    assert_eq!(search.json()["applications"][0]["selectionId"], id);
    assert_eq!(search.json()["count"], 1);
    let first = operator
        .run(&format!(
            "application list --device {device} --limit 1 --json"
        ))
        .await;
    assert_eq!(first.succeeds().json()["nextCursor"], "1");
    let shown = operator
        .run(&format!("application show {id} --device {device} --json"))
        .await;
    assert_eq!(shown.succeeds().json()["application"]["deviceId"], device);
    let absent = operator
        .run(&format!("application show mosaic --device {device} --json"))
        .await;
    assert_ne!(absent.code, 0, "{absent:?}");
    assert_eq!(absent.error()["code"], "NOT_FOUND");
    let mut session = Desk::new().open(&hub, API_KEY, &[]).await;
    let result = session
        .tool(GET, json!({ "device": device, "selectionId": id }))
        .await;
    assert_eq!(result, shown.json());
    let denied = session
        .refused(
            GET,
            json!({ "device": case["denied"]["id"], "selectionId": id }),
        )
        .await;
    assert!(denied["structuredContent"].is_null());
    session.end(API_KEY).await;
}

fn adoption_inventory() -> Value {
    let mut case = fixture();
    let member = case["containers"][0].clone();
    let managed = case["managed"].clone();
    let observed_rows = [
        ("orchard", Some(true), Value::Null),
        ("orchard", Some(true), Value::Null),
        ("garden", Some(false), Value::Null),
        ("shed", Some(true), Value::Null),
        ("shed", None, Value::Null),
        ("shadow", Some(true), Value::Null),
        ("shadow", Some(true), managed),
    ];
    case["containers"] = Value::Array(
        observed_rows
            .into_iter()
            .enumerate()
            .map(|(index, (project, flag, managed))| {
                let mut row = member.clone();
                row["id"] = json!(format!("{index:064x}"));
                row["composeProject"] = json!(project);
                row["composeAdopted"] = json!(flag);
                row["managedApplicationId"] = managed;
                row
            })
            .collect(),
    );
    case
}

#[tokio::test]
async fn h90_adoption_is_reported_only_for_the_whole_unmanaged_project() {
    let case = adoption_inventory();
    let machine = text(&case["readable"], "id").to_owned();
    let hub = hub().await;
    seed(&hub, &case);
    let cli = hub
        .operator(API_KEY)
        .run(&format!("application list --device {machine} --json"))
        .await;
    let answer = cli.succeeds().json();
    let rows = answer["applications"].as_array().expect("application rows");
    for (project, adopted) in [
        ("orchard", Some(true)),
        ("garden", Some(false)),
        ("shed", None),
        ("shadow", None),
    ] {
        let selection = format!("project:{project}");
        let row = rows
            .iter()
            .find(|row| row["selectionId"] == selection)
            .expect("the exact unmanaged group");
        assert_eq!(row["adopted"], json!(adopted), "{selection}");
        assert_eq!(row["deviceId"], machine);
    }
    let mut session = Desk::new().open(&hub, API_KEY, &[]).await;
    assert_eq!(session.tool(LIST, json!({"device": machine})).await, answer);
    session.end(API_KEY).await;
    for request in hub
        .seen()
        .iter()
        .filter(|request| request.operation == "ApplicationInventory")
    {
        assert!(request.query.contains("composeAdopted"));
        assert!(!request.query.contains("composeAdoptedWorkingDir"));
        assert!(!request.query.contains("composeAdoptedFiles"));
    }
}
