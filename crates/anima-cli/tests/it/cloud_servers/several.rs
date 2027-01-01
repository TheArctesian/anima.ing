//! Several servers in one order (CVM-034).

use serde_json::{Value, json};

use super::{ACCOUNT, TOKEN, account, answers, server};
use crate::kit::fake_hub::{FakeHub, data};
use crate::mcp::session::{API_KEY, Desk, hub_holding};

const ORDER: &str = "0190a000-0000-7000-8013-000000000001";
const CREATE: &str =
    "cloud server create web --location fsn1 --image ubuntu-24.04 --type cx23 --count 2";

fn plan(limit: Option<f64>, refusal: Option<&str>) -> Value {
    let mut account = account();
    account["monthlyLimit"] = json!(limit);
    data(json!({ "cloudServersPlan": {
        "order": ORDER, "names": ["web-1", "web-2"], "monthlyEach": 4.0, "monthly": 8.0,
        "refusal": refusal, "account": account } }))
}

fn line(name: &str, state: &str, fault: Option<&str>) -> Value {
    let made = (state == "ORDERED").then(|| server("JOINED", None));
    json!({ "name": name, "state": state, "fault": fault, "server": made })
}

fn order(lines: &[Value]) -> Value {
    data(json!({ "cloudServersOrder": {
        "id": ORDER, "monthly": 8.0, "account": account(), "lines": lines } }))
}

/// The hub plans two servers and makes them as `lines` says.
fn takes(hub: &FakeHub, lines: &[Value]) {
    answers(hub);
    hub.answer("CloudServersPlan", plan(None, None));
    hub.answer(
        "CloudServersCreate",
        data(json!({ "createCloudServers": { "id": ORDER } })),
    );
    hub.answer(
        "CloudServersRetry",
        data(json!({ "retryCloudServers": { "id": ORDER } })),
    );
    hub.answer("CloudServersOrder", order(lines));
}

fn did(hub: &FakeHub, operation: &str) -> bool {
    hub.operations().contains(&operation.to_owned())
}

#[tokio::test]
async fn cvm_034_create_says_names_each_price_and_total_and_sends_what_was_confirmed() {
    let hub = FakeHub::start().await;
    takes(
        &hub,
        &[
            line("web-1", "ORDERED", None),
            line("web-2", "ORDERED", None),
        ],
    );
    let run = hub.operator(TOKEN).run(&format!("{CREATE} --yes")).await;
    run.succeeds();
    for text in ["web-1, web-2", "4.00 EUR", "8.00 EUR", "no monthly limit"] {
        assert!(run.stderr.contains(text), "{text}: {}", run.stderr);
    }
    assert_eq!(hub.sent("CloudServersPlan")["input"]["count"], 2);
    let input = &hub.sent("CloudServersCreate")["input"];
    assert_eq!(input["order"], ORDER);
    assert_eq!(input["account"], ACCOUNT);
    assert_eq!(input["names"], json!(["web-1", "web-2"]));
    assert_eq!(input["monthly"], 8.0);
    assert!(!did(&hub, "CloudServerCreate"));
}

#[tokio::test]
async fn cvm_034_nothing_is_ordered_with_no_yes_or_past_a_limit() {
    let hub = FakeHub::start().await;
    takes(&hub, &[]);
    let unasked = hub.operator(TOKEN).run(CREATE).await;
    assert_eq!(unasked.code, 2, "{}", unasked.stderr);
    let refusal = "The limit of this account is 5.00 EUR a month.";
    let limited = FakeHub::start().await;
    answers(&limited);
    limited.answer("CloudServersPlan", plan(Some(5.0), Some(refusal)));
    let past = limited
        .operator(TOKEN)
        .run(&format!("{CREATE} --yes"))
        .await;
    assert_ne!(past.code, 0);
    assert!(past.stderr.contains(refusal), "{}", past.stderr);
    assert!(!did(&hub, "CloudServersCreate"));
    assert!(!did(&limited, "CloudServersCreate"));
}

#[tokio::test]
async fn cvm_034_a_refused_server_is_shown_with_its_reason_and_the_command_to_try_again() {
    let hub = FakeHub::start().await;
    takes(
        &hub,
        &[
            line("web-1", "ORDERED", None),
            line("web-2", "REFUSED", Some("The place is full.")),
        ],
    );
    let run = hub.operator(TOKEN).run(&format!("{CREATE} --yes")).await;
    assert_eq!(run.code, 1, "{}", run.stderr);
    assert!(run.stdout.contains("The place is full."), "{}", run.stdout);
    assert!(run.stdout.contains("device-1"), "{}", run.stdout);
    let again = format!("anima cloud server retry {ORDER}");
    assert!(run.stderr.contains(&again), "{}", run.stderr);
}

#[tokio::test]
async fn cvm_034_retry_names_only_the_refused_servers_and_does_nothing_when_none_is() {
    let hub = FakeHub::start().await;
    let made = line("web-1", "ORDERED", None);
    takes(
        &hub,
        &[made.clone(), line("web-2", "REFUSED", Some("Full."))],
    );
    let again = format!("cloud server retry {ORDER} --yes");
    let run = hub.operator(TOKEN).run(&again).await;
    assert!(run.stderr.contains("web-2 at Work"), "{}", run.stderr);
    assert_eq!(hub.sent("CloudServersRetry")["order"], ORDER);

    let done = FakeHub::start().await;
    takes(&done, &[made]);
    done.operator(TOKEN).run(&again).await.succeeds();
    assert!(!did(&done, "CloudServersRetry"));
}

#[tokio::test]
async fn cvm_034_an_agent_plans_orders_reads_and_retries() {
    let hub = hub_holding(json!(["CLOUD_SERVERS"])).await;
    takes(&hub, &[line("web-1", "REFUSED", Some("Full."))]);
    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "allow" }));
    let (mut session, _) = (desk.start(&hub, API_KEY, &["--toolsets", "cloud"])).await;
    let kind = json!({ "account": "Work", "name": "web", "count": 2, "location": "fsn1",
                       "type": "cx23" });
    let planned = session.call("anima_cloud_servers_plan", kind).await;
    let plan = &planned["structuredContent"]["plan"];
    assert_eq!(plan["monthly"], 8.0, "{planned}");
    assert!(!did(&hub, "CloudServersCreate"));
    let input = json!({ "account": "Work", "order": plan["order"], "names": plan["names"],
                        "monthly": plan["monthly"], "location": "fsn1", "type": "cx23",
                        "image": "ubuntu-24.04" });
    let made = session.call("anima_cloud_servers_create", input).await;
    let first = &made["structuredContent"]["order"]["lines"][0];
    assert_eq!(first["fault"], "Full.", "{made}");
    assert_eq!(hub.sent("CloudServersCreate")["input"]["monthly"], 8.0);
    for tool in ["anima_cloud_servers_order", "anima_cloud_servers_retry"] {
        let read = session.call(tool, json!({ "order": ORDER })).await;
        assert_eq!(read["structuredContent"]["order"]["id"], ORDER, "{read}");
    }
    assert!(did(&hub, "CloudServersRetry"));
    session.finish().await;
}
