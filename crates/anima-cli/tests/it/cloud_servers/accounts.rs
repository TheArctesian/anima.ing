use serde_json::json;

use super::{ACCOUNT, TOKEN, account, answers};
use crate::kit::Anima;
use crate::kit::fake_hub::{FakeHub, data};
use crate::kit::terminal::Terminal;

const SECRET: &str = "fake-token-of-a-test-account";

#[tokio::test]
async fn cvm_030_connect_sends_the_credentials_from_standard_input_and_prints_none() {
    let hub = FakeHub::start().await;
    hub.answer(
        "CloudProviders",
        data(
            json!({ "cloudProviders": [{ "key": "hetzner", "name": "Hetzner Cloud",
            "sizedByHand": false, "fields": [] }] }),
        ),
    );
    hub.answer(
        "CloudConnect",
        data(json!({ "connectCloudAccount": account() })),
    );
    let input = json!({ "token": SECRET }).to_string();
    let line = "cloud account connect hetzner --label Work --credentials -";
    let run = hub.operator(TOKEN).run_with_input(line, &input).await;
    run.succeeds();
    assert!(!run.stdout.contains(SECRET) && !run.stderr.contains(SECRET));
    let sent = hub.sent("CloudConnect");
    assert_eq!(
        sent["input"]["credentials"],
        json!([{ "key": "token", "value": SECRET }])
    );

    let broken = format!("{{ \"token\": \"{SECRET}\", 7 }}");
    let run = hub.operator(TOKEN).run_with_input(line, &broken).await;
    assert_eq!(run.code, 2, "{}", run.stderr);
    assert!(!run.stderr.contains(SECRET), "{}", run.stderr);
}

#[tokio::test]
async fn cvm_030_connect_asks_for_the_path_of_a_key_file_and_shows_none_of_it() {
    let hub = FakeHub::start().await;
    hub.answer(
        "CloudProviders",
        data(
            json!({ "cloudProviders": [{ "key": "google", "name": "Google Cloud",
            "sizedByHand": false, "fields": [{ "key": "key", "label": "Service account key",
            "secret": true, "file": true, "required": true, "help": "A JSON key.", "link": null,
            "choices": [] }] }] }),
        ),
    );
    hub.answer(
        "CloudConnect",
        data(json!({ "connectCloudAccount": account() })),
    );
    let folder = tempfile::tempdir().expect("a folder");
    let path = folder.path().join("key.json");
    let text = format!("{{\n  \"private_key\": \"{SECRET}\"\n}}\n");
    std::fs::write(&path, &text).expect("a key file");
    let anima = Anima::new().with("ANIMA_TOKEN", TOKEN);
    let line = [
        "cloud",
        "account",
        "connect",
        "google",
        "--hub",
        &hub.origin,
    ];
    let mut terminal = Terminal::start(&anima, &line);
    terminal
        .expect("Service account key, path of the file")
        .await;
    terminal.type_line(path.to_str().expect("a path")).await;
    let (code, screen) = terminal.finish().await;
    assert_eq!(code, 0, "{screen}");
    assert!(!screen.contains(SECRET), "{screen}");
    let sent = hub.sent("CloudConnect");
    assert_eq!(
        sent["input"]["credentials"],
        json!([{ "key": "key", "value": text }])
    );
}

#[tokio::test]
async fn cvm_030_connect_to_an_unknown_provider_names_the_known_ones() {
    let hub = FakeHub::start().await;
    hub.answer(
        "CloudProviders",
        data(
            json!({ "cloudProviders": [{ "key": "hetzner", "name": "Hetzner Cloud",
            "sizedByHand": false, "fields": [] }] }),
        ),
    );
    let run = hub
        .operator(TOKEN)
        .run("cloud account connect nimbus --no-input")
        .await;
    assert_eq!(run.code, 2, "{}", run.stderr);
    assert!(run.stderr.contains("hetzner"), "{}", run.stderr);
}

#[tokio::test]
async fn cvm_030_options_lists_places_and_then_the_types_of_one() {
    let hub = FakeHub::start().await;
    answers(&hub);
    let run = hub.operator(TOKEN).run("cloud account options").await;
    run.succeeds();
    assert!(run.stdout.contains("Falkenstein") && !run.stdout.contains("cx23"));
    let run = (hub.operator(TOKEN))
        .run("cloud account options Work --location fsn1")
        .await;
    run.succeeds();
    assert!(run.stdout.contains("0.0066 EUR an hour"), "{}", run.stdout);
    let run = (hub.operator(TOKEN))
        .run("cloud account options --location moon")
        .await;
    assert_eq!(run.code, 3, "{}", run.stderr);
}

#[tokio::test]
async fn cvm_030_disconnect_needs_a_yes() {
    let hub = FakeHub::start().await;
    answers(&hub);
    hub.answer(
        "CloudDisconnect",
        data(json!({ "disconnectCloudAccount": ACCOUNT })),
    );
    let run = (hub.operator(TOKEN))
        .run("cloud account disconnect Work")
        .await;
    assert_eq!(run.code, 2, "{}", run.stderr);
    assert!(!hub.operations().contains(&"CloudDisconnect".to_owned()));
    let run = (hub.operator(TOKEN))
        .run("cloud account disconnect Work --yes")
        .await;
    run.succeeds();
    assert_eq!(hub.sent("CloudDisconnect")["id"], ACCOUNT);
}

#[tokio::test]
async fn cvm_031_limit_changes_the_given_limit_and_keeps_the_other() {
    let hub = FakeHub::start().await;
    answers(&hub);
    hub.answer(
        "CloudAccountLimit",
        data(json!({ "setCloudAccountLimits": account() })),
    );
    let run = (hub.operator(TOKEN)).run("cloud account limit Work").await;
    assert_eq!(run.code, 2, "{}", run.stderr);
    let run = (hub.operator(TOKEN))
        .run("cloud account limit Work --servers 3")
        .await;
    run.succeeds();
    assert!(run.stdout.contains("4.00 of 20.00 EUR"), "{}", run.stdout);
    let sent = hub.sent("CloudAccountLimit");
    assert_eq!(sent["input"], json!({ "monthly": 20.0, "servers": 3 }));
}

#[tokio::test]
async fn cvm_031_limit_removes_one_limit() {
    let hub = FakeHub::start().await;
    answers(&hub);
    hub.answer(
        "CloudAccountLimit",
        data(json!({ "setCloudAccountLimits": account() })),
    );
    let run = (hub.operator(TOKEN))
        .run("cloud account limit Work --no-monthly")
        .await;
    run.succeeds();
    let sent = hub.sent("CloudAccountLimit");
    assert_eq!(sent["input"], json!({ "monthly": null, "servers": 10 }));
}

#[tokio::test]
async fn cvm_036_a_pasted_text_goes_to_the_hub_as_it_is_with_the_values_beside_it() {
    let hub = FakeHub::start().await;
    let field = |key: &str, secret: bool| {
        json!({ "key": key, "label": key, "secret": secret, "file": false, "required": true,
                "help": "", "link": null, "choices": [] })
    };
    hub.answer(
        "CloudProviders",
        data(
            json!({ "cloudProviders": [{ "key": "aws", "name": "AWS", "sizedByHand": false,
            "fields": [field("secret_access_key", true), field("region", false)] }] }),
        ),
    );
    hub.answer(
        "CloudSetups",
        data(json!({ "cloudProviders": [{ "key": "aws", "setups": [],
            "fields": [{ "key": "secret_access_key", "pasted": true },
                       { "key": "region", "pasted": false }] }] })),
    );
    hub.answer(
        "CloudConnect",
        data(json!({ "connectCloudAccount": account() })),
    );
    let text = format!("AKIAEXAMPLE\t{SECRET}\n");
    let line = "cloud account connect aws --pasted -";
    let run = (hub.operator(TOKEN))
        .run_with_input(&format!("{line} --set region=eu-central-1"), &text)
        .await;
    run.succeeds();
    assert!(!run.stdout.contains(SECRET) && !run.stderr.contains(SECRET));
    let input = &hub.sent("CloudConnect")["input"];
    assert_eq!(input["pasted"], text);
    assert_eq!(
        input["credentials"],
        json!([{ "key": "region", "value": "eu-central-1" }])
    );
    let secret = format!("{line} --set secret_access_key={SECRET}");
    let run = hub.operator(TOKEN).run_with_input(&secret, &text).await;
    assert_eq!(run.code, 2, "{}", run.stderr);
    assert!(!run.stderr.contains(SECRET), "{}", run.stderr);
}
