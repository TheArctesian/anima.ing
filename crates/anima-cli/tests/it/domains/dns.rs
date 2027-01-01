//! `anima domain list`, `records`, `account` and `change`, and their tools (HOST-076).

use serde_json::{Value, json};

use crate::{
    kit::{
        Anima,
        fake_hub::{FakeHub, data},
        terminal::Terminal,
    },
    mcp::session::{API_KEY, Desk, hub_holding},
};

const TOKEN: &str = "login-token-for-dns-tests";
const SECRET: &str = "cfut_fake-token-of-a-test-account";
const ACCOUNT: &str = "0190a000-0000-7000-8021-000000000001";
const CHANGE: &str = "0190a000-0000-7000-8022-000000000001";
const DIGEST: &str = "5f1d7a84db00d2fce00b31a7fc73224f5f1d7a84db00d2fce00b31a7fc73224f";

fn account() -> Value {
    json!({ "id": ACCOUNT, "label": "Home", "fault": null, "connectedAt": "2026-12-31T09:00:00Z",
            "provider": { "key": "cloudflare", "name": "Cloudflare" } })
}

fn domain() -> Value {
    json!({ "id": "zone-1", "name": "example.com", "state": "ACTIVE", "owner": "Home account" })
}

fn content() -> Value {
    json!({ "kind": "A", "name": "paperless.example.com", "value": "203.0.113.20",
            "ttl": null, "proxied": false })
}

fn change(state: &str) -> Value {
    json!({ "id": CHANGE, "account": ACCOUNT, "domain": "zone-1", "domainName": "example.com",
            "action": "CREATE", "before": null, "after": content(), "digest": DIGEST,
            "state": state, "fault": null, "byPerson": false, "expiresAt": "2026-12-31T09:30:00Z" })
}

fn answers(hub: &FakeHub) {
    let provider = json!({ "key": "cloudflare", "name": "Cloudflare",
                           "tokenLink": "https://dash.cloudflare.com/profile/api-tokens" });
    let record = json!({ "id": "record-1", "madeByAnima": true, "content": content() });
    for (operation, field, answer) in [
        ("DnsProviders", "dnsProviders", json!([provider])),
        ("DnsAccounts", "dnsAccounts", json!([account()])),
        ("DnsDomains", "dnsDomains", json!([domain()])),
        ("DnsRecords", "dnsRecords", json!([record])),
        ("DnsConnect", "connectDnsAccount", account()),
        ("DnsChangePrepare", "prepareDnsChange", change("WAITING")),
        ("DnsChanges", "dnsChanges", json!([change("WAITING")])),
        ("DnsChange", "dnsChange", change("WAITING")),
        ("DnsChangeApprove", "approveDnsChange", change("DONE")),
    ] {
        hub.answer(operation, data(json!({ field: answer })));
    }
}

#[tokio::test]
async fn host_076_connect_reads_the_token_from_standard_input_and_prints_none() {
    let hub = FakeHub::start().await;
    answers(&hub);
    let line = "domain account connect --token-file -";
    let run = (hub.operator(TOKEN))
        .run_with_input(line, &format!("{SECRET}\n"))
        .await;
    run.succeeds();
    assert!(!run.stdout.contains(SECRET) && !run.stderr.contains(SECRET));
    let sent = hub.sent("DnsConnect");
    assert_eq!(sent["input"]["token"], SECRET);
    assert_eq!(sent["input"]["provider"], "cloudflare");
}

#[tokio::test]
async fn host_076_connect_asks_for_the_token_and_does_not_show_it() {
    let hub = FakeHub::start().await;
    answers(&hub);
    let anima = Anima::new().with("ANIMA_TOKEN", TOKEN);
    let line = ["domain", "account", "connect", "--hub", &hub.origin];
    let mut terminal = Terminal::start(&anima, &line);
    terminal.expect("dash.cloudflare.com").await;
    terminal.expect("Token").await;
    terminal.type_line(SECRET).await;
    let (code, screen) = terminal.finish().await;
    assert_eq!(code, 0, "{screen}");
    assert!(!screen.contains(SECRET), "{screen}");
    assert_eq!(hub.sent("DnsConnect")["input"]["token"], SECRET);
}

#[tokio::test]
async fn host_076_a_domain_is_named_by_its_name_and_its_change_is_only_prepared() {
    let hub = FakeHub::start().await;
    answers(&hub);
    let operator = hub.operator(TOKEN);
    let listed = operator.run("domain list").await;
    listed.succeeds();
    assert!(listed.stdout.contains("example.com"), "{}", listed.stdout);
    let records = operator.run("domain records Example.com.").await;
    records.succeeds();
    assert!(records.stdout.contains("203.0.113.20"));
    assert_eq!(hub.sent("DnsRecords")["domain"], "zone-1");

    let line = "domain change create example.com a paperless.example.com 203.0.113.20";
    let prepared = operator.run(line).await;
    prepared.succeeds();
    let sent = &hub.sent("DnsChangePrepare")["input"];
    assert_eq!(sent["action"], "CREATE");
    assert_eq!(sent["kind"], "A");
    assert_eq!(sent["account"], ACCOUNT);
    assert_eq!(sent["domain"], "zone-1");
    let said = &prepared.stderr;
    assert!(
        said.contains(&format!("anima domain change approve {CHANGE}")),
        "{said}"
    );
    let waiting = operator.run("domain change list").await;
    waiting.succeeds();
    for part in ["203.0.113.20", "nothing is replaced", "a program", CHANGE] {
        assert!(waiting.stdout.contains(part), "{}", waiting.stdout);
    }
    let missing = operator.run("domain records example.org").await;
    assert_ne!(missing.code, 0);
    assert!(!hub.operations().contains(&"DnsChangeApprove".to_owned()));
}

#[tokio::test]
async fn host_076_only_an_answer_at_a_terminal_approves_a_change() {
    let hub = FakeHub::start().await;
    answers(&hub);
    let line = format!("domain change approve {CHANGE} --yes");
    let refused = hub.operator(TOKEN).run(&line).await;
    assert_eq!(refused.code, 2, "{}", refused.stderr);
    let anima = Anima::new().with("ANIMA_TOKEN", TOKEN);
    let line = [
        "domain",
        "change",
        "approve",
        CHANGE,
        "--yes",
        "--hub",
        &hub.origin,
    ];
    let mut terminal = Terminal::start(&anima, &line);
    (terminal.expect("example.com (ACTIVE, owner Home account) in the account Home")).await;
    terminal.expect("paperless.example.com").await;
    terminal.expect("asked by a program").await;
    terminal.expect("[y/N]").await;
    terminal.type_line("n").await;
    let (code, screen) = terminal.finish().await;
    assert_ne!(code, 0, "{screen}");
    assert!(!hub.operations().contains(&"DnsChangeApprove".to_owned()));

    let mut terminal = Terminal::start(&anima, &line);
    terminal.expect("[y/N]").await;
    terminal.type_line("y").await;
    let (code, screen) = terminal.finish().await;
    assert_eq!(code, 0, "{screen}");
    assert!(screen.contains("visitors see this value"), "{screen}");
    let sent = hub.sent("DnsChangeApprove");
    assert_eq!(
        sent["input"],
        json!({ "id": CHANGE, "digest": DIGEST, "totpCode": null })
    );
}

#[tokio::test]
async fn host_076_the_command_asks_for_a_code_only_when_the_hub_does() {
    let hub = FakeHub::start().await;
    hub.answer("DnsAccounts", data(json!({ "dnsAccounts": [account()] })));
    hub.answer("DnsDomains", data(json!({ "dnsDomains": [domain()] })));
    let mut replaced = change("WAITING");
    replaced["action"] = json!("REPLACE");
    replaced["before"] = content();
    replaced["after"]["value"] = json!("203.0.113.21");
    replaced["after"]["ttl"] = json!(300);
    replaced["after"]["proxied"] = json!(true);
    hub.answer("DnsChange", data(json!({ "dnsChange": replaced })));
    let field = json!([{ "field": "totpCode", "message": "Give a new code." }]);
    let asks = json!({ "errors": [{ "message": "Give a new code.",
                       "extensions": { "code": "VALIDATION", "fields": field } }] });
    hub.answer("DnsChangeApprove", asks);
    hub.answer(
        "DnsChangeApprove",
        data(json!({ "approveDnsChange": change("DONE") })),
    );
    let anima = Anima::new().with("ANIMA_TOKEN", TOKEN);
    let line = ["domain", "change", "approve", CHANGE, "--hub", &hub.origin];
    let mut terminal = Terminal::start(&anima, &line);
    terminal.expect("[y/N]").await;
    terminal.type_line("y").await;
    terminal.expect("authenticator").await;
    terminal.type_line("123456").await;
    let (code, screen) = terminal.finish().await;
    assert_eq!(code, 0, "{screen}");
    assert!(!screen.contains("123456"), "{screen}");
    for part in [
        "203.0.113.20 (automatic TTL, visitors see this value)",
        "203.0.113.21 (TTL 300 s, through the provider)",
    ] {
        assert!(screen.contains(part), "{screen}");
    }
    let sent = hub.seen().pop().expect("a request").variables;
    assert_eq!(sent["input"]["totpCode"], "123456");
}

#[tokio::test]
async fn host_076_an_agent_reads_and_prepares_and_has_no_tool_to_connect_or_approve() {
    let hub = hub_holding(json!(["DNS"])).await;
    answers(&hub);
    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "allow" }));
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let mut names = session.tool_names().await;
    names.retain(|name| name.starts_with("anima_dns_"));
    names.sort();
    let wanted = [
        "anima_dns_accounts",
        "anima_dns_change",
        "anima_dns_change_prepare",
        "anima_dns_changes",
        "anima_dns_domains",
        "anima_dns_records",
    ];
    assert_eq!(names, wanted);
    let listed = session.call("anima_dns_domains", json!({})).await;
    let domain = &listed["structuredContent"]["domains"][0];
    assert_eq!(domain["name"], "example.com", "{listed}");
    assert_eq!(domain["accountLabel"], "Home", "{listed}");
    let asked = json!({ "domain": "example.com", "action": "CREATE", "kind": "A",
                        "name": "paperless.example.com", "value": "203.0.113.20" });
    let made = session.call("anima_dns_change_prepare", asked).await;
    let state = &made["structuredContent"]["change"]["state"];
    assert_eq!(state, "WAITING", "{made}");
    session.finish().await;

    let without = hub_holding(json!([])).await;
    let (mut session, _) = desk.start(&without, API_KEY, &[]).await;
    let names = session.tool_names().await;
    assert!(
        !names.iter().any(|name| name.starts_with("anima_dns_")),
        "{names:?}"
    );
    session.finish().await;
}
