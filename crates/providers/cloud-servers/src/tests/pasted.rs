//! What is found in a pasted text (CVM-036). Each value here is made up.

use crate::{Credentials, Provider};

fn values(provider: Provider, text: &str) -> Vec<(String, String)> {
    let found = Credentials::pasted(provider, text);
    (found.iter())
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect()
}

fn has(found: &[(String, String)], wanted: &[(&str, &str)]) {
    let found: Vec<(&str, &str)> = found
        .iter()
        .map(|(key, value)| (&**key, &**value))
        .collect();
    assert_eq!(found, wanted);
}

#[test]
fn cvm_036_one_token_is_found_beside_the_words_of_the_page() {
    let token = "a1".repeat(32);
    let found = values(Provider::Hetzner, &format!("API token\n {token} \nCopied"));
    has(&found, &[("token", &token)]);
    has(&values(Provider::DigitalOcean, "Generate New Token"), &[]);
}

#[test]
fn cvm_036_the_output_of_the_command_and_the_file_of_aws_both_work() {
    let id = "AKIAEXAMPLE000000001";
    let secret = "Example/Example+Example0Example0Example0";
    let wanted = [("access_key_id", id), ("secret_access_key", secret)];
    has(
        &values(Provider::Aws, &format!("{id}\t{secret}\n")),
        &wanted,
    );
    let file = format!("Access key ID,Secret access key\r\n{id},{secret}\r\n");
    has(&values(Provider::Aws, &file), &wanted);
}

#[test]
fn cvm_036_an_aws_key_with_no_digit_is_found() {
    let secret = "Example/Example+ExampleExampleExampleAbc";
    let found = values(Provider::Aws, &format!("AKIAEXAMPLEEXAMPLEAB {secret}"));
    assert_eq!(found[0].1, "AKIAEXAMPLEEXAMPLEAB");
}

#[test]
fn cvm_036_the_three_keys_of_ovhcloud_are_taken_in_the_order_of_the_page() {
    let (key, secret, consumer) = ("k1".repeat(8), "s1".repeat(16), "c1".repeat(16));
    let page = format!(
        "Application name\nAnima\nApplication key\n{key}\nApplication secret\n{secret}\nConsumer Key\n{consumer}"
    );
    let wanted = [
        ("application_key", &*key),
        ("application_secret", &secret),
        ("consumer_key", &consumer),
    ];
    has(&values(Provider::Ovhcloud, &page), &wanted);
}

#[test]
fn cvm_036_the_json_of_a_shell_is_found_after_its_other_lines() {
    let azure = r#"WARNING: The output includes credentials.
        {"appId":"app-1","password":"p~1","subscription":"sub-1","tenant":"ten-1"}"#;
    let wanted = [
        ("client_id", "app-1"),
        ("client_secret", "p~1"),
        ("subscription_id", "sub-1"),
        ("tenant_id", "ten-1"),
    ];
    has(&values(Provider::Azure, azure), &wanted);
    let file = r#"{"type":"service_account","project_id":"p"}"#;
    let google = values(Provider::Google, &format!("created key [1]\n{file}\n$ "));
    has(&google, &[("key", file)]);
}

#[test]
fn cvm_036_proxmox_gives_one_token_its_address_and_the_fingerprint_of_its_certificate() {
    let print = ["AB"; 32].join(":");
    let shell = format!(
        "{{\"full-tokenid\":\"anima1@pve!hub\",\"info\":{{\"privsep\":\"0\"}},\"value\":\"u-1\"}}\nhttps://192.0.2.7:8006\nsha256 Fingerprint={print}\n"
    );
    let wanted = [
        ("fingerprint", &*print),
        ("token", "anima1@pve!hub=u-1"),
        ("url", "https://192.0.2.7:8006"),
    ];
    has(&values(Provider::Proxmox, &shell), &wanted);
    let typed = values(Provider::Proxmox, "anima@pve!hub=u-2");
    has(&typed, &[("token", "anima@pve!hub=u-2")]);
}

#[test]
fn cvm_036_a_command_asks_for_the_rights_that_the_page_names_and_a_region_has_one_way() {
    for provider in Provider::ALL {
        let choices: Vec<_> = (provider.setups().iter()).map(|one| one.choice).collect();
        let regions = (provider.fields().iter())
            .find(|field| choices.contains(&field.choices.first().map(|one| one.value)));
        match regions.filter(|field| !field.choices.is_empty()) {
            Some(field) => {
                let all: Vec<_> = field.choices.iter().map(|one| Some(one.value)).collect();
                assert_eq!(choices, all);
            }
            None => assert_eq!(choices, [None]),
        }
    }
    let command = Provider::Aws.setups()[0].command.unwrap_or_default();
    for right in Provider::Aws.setups()[0].rights {
        assert!(command.contains(right), "{right}");
    }
}
