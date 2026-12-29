//! H73 using the shipped CLI and MCP against a synthetic K1 endpoint.

use graphql_parser::query::{Definition, Field, OperationDefinition, Selection, Value as Input};
use serde_json::{Value, json};

use super::anima;
use crate::kit::fake_hub::{FakeHub, data, refusal};
use crate::mcp::session::{API_KEY, Desk, assert_protocol_only, hub};

const TOOL: &str = "anima_catalogue_plan";

fn fixture() -> Value {
    serde_json::from_str(include_str!("plan.json")).expect("the shared synthetic fixture")
}

fn id(machine: &Value) -> &str {
    machine["id"]
        .as_str()
        .expect("the exact fixture machine ID")
}

fn seed(hub: &FakeHub, scenario: &Value, machine: &Value) {
    hub.answer(
        "CataloguePlanRecipe",
        data(json!({"catalogueEntry": scenario["recipe"]})),
    );
    hub.answer("HostingReadinessDevice", data(json!({"device": machine})));
    hub.answer(
        "ApplicationApplyTargets",
        data(json!({"applicationApplyTargets": [{
            "id": scenario["machine"]["id"],
            "name": scenario["machine"]["name"]
        }]})),
    );
    hub.answer(
        "CataloguePlanForm",
        data(json!({"catalogueEntry": {"installForm": scenario["form"]}})),
    );
}

fn assert_reads(hub: &FakeHub, machine: &Value, mcp: bool, probed: bool) {
    let mut expected = vec![
        "ApplicationApplyTargets",
        "CataloguePlanForm",
        "CataloguePlanRecipe",
        "HostingReadinessDevice",
    ];
    if mcp {
        expected.extend(["Me", "KeyPermissions"]);
    }
    if probed {
        expected.push("CataloguePlanInventory");
    }
    let all = hub.seen();
    let mut actual: Vec<_> = all.iter().map(|read| read.operation.as_str()).collect();
    expected.sort_unstable();
    actual.sort_unstable();
    assert_eq!(actual, expected);
    for read in all {
        let document =
            graphql_parser::parse_query::<String>(&read.query).expect("a GraphQL document");
        let [Definition::Operation(OperationDefinition::Query(operation))] =
            document.definitions.as_slice()
        else {
            panic!("Plan only sends queries");
        };
        let [Selection::Field(root)] = operation.selection_set.items.as_slice() else {
            panic!("Plan reads one named observation per request");
        };
        if read.operation == "CataloguePlanForm" {
            assert_form_read(root, &read.variables, machine);
            continue;
        }
        let (name, argument) = match read.operation.as_str() {
            "CataloguePlanRecipe" => ("catalogueEntry", Some(("id", "relay"))),
            "HostingReadinessDevice" => ("device", Some(("id", id(machine)))),
            "CataloguePlanInventory" => {
                assert_inventory_fields(root);
                ("containers", Some(("deviceId", id(machine))))
            }
            "ApplicationApplyTargets" => ("applicationApplyTargets", None),
            "Me" => ("me", None),
            "KeyPermissions" => ("keyPermissions", None),
            other => panic!("Unexpected query {other}"),
        };
        assert_eq!(root.name, name);
        if let Some((key, value)) = argument {
            assert_eq!(
                root.arguments,
                [(key.to_owned(), Input::Variable(key.to_owned()))]
            );
            assert_eq!(read.variables, json!({(key):value}));
        } else {
            assert_eq!(root.arguments, Vec::<(String, Input<'_, String>)>::new());
        }
    }
}

/// H281: the form is read for the exact entry and machine, apart from the recipe.
fn assert_form_read(root: &Field<'_, String>, variables: &Value, machine: &Value) {
    assert_eq!(root.name, "catalogueEntry");
    assert_eq!(
        root.arguments,
        [("id".to_owned(), Input::Variable("id".to_owned()))]
    );
    assert_eq!(variables, &json!({"id": "relay", "deviceId": id(machine)}));
    let [Selection::Field(form)] = root.selection_set.items.as_slice() else {
        panic!("the form only");
    };
    assert_eq!(form.name, "installForm");
    assert_eq!(
        form.arguments,
        [(
            "deviceId".to_owned(),
            Input::Variable("deviceId".to_owned())
        )]
    );
}

fn assert_inventory_fields(root: &Field<'_, String>) {
    let fields: Vec<_> = root
        .selection_set
        .items
        .iter()
        .map(|field| {
            let Selection::Field(field) = field else {
                panic!("an explicit inventory field")
            };
            field.name.as_str()
        })
        .collect();
    assert_eq!(fields, ["name", "ports"]);
}

fn without_read_times(mut plan: Value) -> Value {
    let fields = plan.as_object_mut().expect("a plan object");
    assert_timestamp(&fields.remove("recipeReadAt").expect("the recipe read time"));
    assert_timestamp(
        &fields
            .remove("machineRecordReadAt")
            .expect("the device record read time"),
    );
    for observation in [
        "publishedPortOverlap",
        "composeAdvertisement",
        "installForm",
    ] {
        let record = fields
            .get_mut(observation)
            .and_then(Value::as_object_mut)
            .expect("an observation");
        assert_timestamp(&record.remove("readAt").expect("the observation read time"));
    }
    plan
}

fn assert_timestamp(value: &Value) {
    let date = value.as_str().expect("an observation time");
    assert!(chrono::DateTime::parse_from_rfc3339(date).is_ok(), "{date}");
}

#[tokio::test]
async fn h73_catalogue_plan_reads_only_the_selected_machine_and_matches_cli_and_mcp() {
    let scenario = fixture();
    let machine = &scenario["machine"];
    let cli = hub().await;
    seed(&cli, &scenario, machine);
    cli.answer(
        "CataloguePlanInventory",
        data(json!({"containers": scenario["containers"]})),
    );
    let result = anima(&cli, &["catalogue", "plan", "relay", id(machine), "--json"]).await;
    assert_eq!(result.code, 0, "{result:?}");
    let observed = without_read_times(result.json());
    assert_eq!(observed["machineId"], id(machine));
    assert_eq!(observed["monitoredStatus"], "DOWN");
    assert_eq!(
        observed["recipeRevision"],
        scenario["recipe"]["hostingRevision"]
    );
    assert_eq!(observed["imageDigests"], scenario["recipe"]["digests"]);
    assert_eq!(observed["bindingNames"], json!(["TZ"]));
    assert_eq!(observed["requirements"]["volumes"], json!(["data"]));
    assert_eq!(observed["requirements"]["bindMountCount"], 1);
    assert_eq!(observed["defaultInstall"], scenario["recipe"]["install"]);
    assert_eq!(
        observed["composeAdvertisement"],
        json!({"state":"observed","value":true})
    );
    assert_eq!(
        observed["publishedPortOverlap"],
        json!({"state":"observed","value":{
            "overlaps":[{"port":8081,"protocol":"tcp","container":"reader"}], "complete":true
        }})
    );
    assert_eq!(
        observed["installForm"],
        json!({"state": "observed", "value": scenario["form"]}),
        "H281: the plan says which Compose file the install takes and why"
    );
    assert!(!observed.to_string().contains("synthetic-bind-canary"));
    assert_reads(&cli, machine, false, true);

    let mcp = hub().await;
    seed(&mcp, &scenario, machine);
    mcp.answer(
        "CataloguePlanInventory",
        data(json!({"containers": scenario["containers"]})),
    );
    let desk = Desk::new();
    let (mut session, _) = desk.start(&mcp, API_KEY, &["--toolsets", "devices"]).await;
    let response = session
        .call(TOOL, json!({"entry":"relay","device":id(machine)}))
        .await;
    assert_eq!(response["isError"], false, "{response}");
    assert_eq!(
        without_read_times(response["structuredContent"]["plan"].clone()),
        observed
    );
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
    assert_reads(&mcp, machine, true, true);
}

#[tokio::test]
async fn h73_refused_and_unknown_inventory_do_not_report_zero_overlap() {
    let scenario = fixture();
    let mut machine = scenario["refused"].clone();
    let refused = hub().await;
    seed(&refused, &scenario, &machine);
    refused.answer(
        "CataloguePlanInventory",
        refusal("FORBIDDEN", "Synthetic inventory refused."),
    );
    let result = anima(
        &refused,
        &["catalogue", "plan", "relay", id(&machine), "--json"],
    )
    .await;
    assert_eq!(result.code, 0, "{result:?}");
    let observed = without_read_times(result.json());
    assert_eq!(
        observed["publishedPortOverlap"],
        json!({"state":"refused","code":"FORBIDDEN"})
    );
    assert_eq!(
        observed["composeAdvertisement"],
        json!({"state":"observed","value":false})
    );
    assert_reads(&refused, &machine, false, true);

    let unknown = hub().await;
    machine["ssh"]["credentialStored"] = json!(false);
    seed(&unknown, &scenario, &machine);
    let result = anima(
        &unknown,
        &["catalogue", "plan", "relay", id(&machine), "--json"],
    )
    .await;
    assert_eq!(result.code, 0, "{result:?}");
    assert_eq!(
        result.json()["publishedPortOverlap"],
        json!({"state":"unknown","code":"SSH_CREDENTIAL_MISSING","readAt":null})
    );
    assert_reads(&unknown, &machine, false, false);
}

#[tokio::test]
async fn h281_the_text_plan_names_the_compose_file_and_why_and_an_older_hub_is_unknown() {
    let scenario = fixture();
    let machine = &scenario["machine"];
    let cli = hub().await;
    seed(&cli, &scenario, machine);
    cli.answer("CataloguePlanInventory", data(json!({"containers": []})));
    let result = anima(&cli, &["catalogue", "plan", "relay", id(machine)]).await;
    assert_eq!(result.code, 0, "{result:?}");
    assert!(
        result.stdout.contains(
            "compose.cuda.yaml · the GPU form for CUDA: the machine gives a graphics processor of NVIDIA"
        ),
        "{}",
        result.stdout
    );

    let older = hub().await;
    seed(&older, &scenario, machine);
    older.answer("CataloguePlanInventory", data(json!({"containers": []})));
    older.answer_device(
        "CataloguePlanForm",
        id(machine),
        refusal(
            "GRAPHQL_VALIDATION_FAILED",
            "Unknown field \"installForm\".",
        ),
    );
    let result = anima(
        &older,
        &["catalogue", "plan", "relay", id(machine), "--json"],
    )
    .await;
    assert_eq!(result.code, 0, "{result:?}");
    let plan = result.json();
    assert_eq!(plan["installForm"]["state"], "unknown");
    assert_eq!(plan["composeAdvertisement"]["state"], "observed");
}

mod comparison;
mod setup;
