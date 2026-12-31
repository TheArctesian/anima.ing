//! The values of a form in the text that a provider showed (CVM-036). A person pastes the text as
//! it is: a token, a table of keys, or the output of the command of [`super::setup`].

use serde_json::{Map, Value};
use zeroize::Zeroizing;

use super::Credentials;
use crate::Provider;

/// The shortest token of a provider with one secret; a shorter word is a label of the page.
const TOKEN: usize = 20;

type Found<'a> = Vec<(&'static str, Option<&'a str>)>;

/// The values that are in the text. The check of the form names a value that is not.
pub fn read(provider: Provider, text: &str) -> Credentials {
    match provider {
        Provider::Hetzner | Provider::DigitalOcean => kept(vec![("token", longest(text))]),
        Provider::Vultr => kept(vec![("api_key", longest(text))]),
        Provider::Aws => kept(aws(text)),
        Provider::Ovhcloud => kept(ovhcloud(text)),
        Provider::Google => kept(vec![("key", object(text).map(|(whole, _)| whole))]),
        Provider::Azure => azure(text),
        Provider::Proxmox => proxmox(text),
    }
}

fn kept(found: Found<'_>) -> Credentials {
    let present = found
        .into_iter()
        .filter_map(|(key, value)| Some((key.to_owned(), Zeroizing::new(value?.to_owned()))));
    Credentials::new(present)
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|sign: char| sign.is_whitespace() || matches!(sign, ',' | '"' | '\''))
        .filter(|word| !word.is_empty())
}

fn longest(text: &str) -> Option<&str> {
    words(text)
        .filter(|word| word.len() >= TOKEN)
        .max_by_key(|word| word.len())
}

/// A key can have no digit. A word of the page has none, and no capital after its first letter.
fn is_key(word: &str, length: usize) -> bool {
    let is_mixed = |byte: u8| byte.is_ascii_digit() || byte.is_ascii_uppercase();
    word.len() == length
        && word.bytes().all(|byte| byte.is_ascii_alphanumeric())
        && word.bytes().skip(1).any(is_mixed)
}

/// The command prints two words. The file of the console has a line of titles and a line of keys.
fn aws(text: &str) -> Found<'_> {
    let secret = |word: &&str| {
        let fits = |byte: u8| byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b'+');
        word.len() == 40 && word.bytes().all(fits)
    };
    let id = |word: &&str| is_key(word, 20) && word.starts_with("AKIA");
    vec![
        ("access_key_id", words(text).find(id)),
        ("secret_access_key", words(text).find(secret)),
    ]
}

/// The page shows the application key, its secret and the consumer key in this order.
fn ovhcloud(text: &str) -> Found<'_> {
    let mut long = words(text).filter(|word| is_key(word, 32));
    vec![
        ("application_key", words(text).find(|word| is_key(word, 16))),
        ("application_secret", long.next()),
        ("consumer_key", long.next()),
    ]
}

/// The JSON object in the text, as text and as values. A shell can print lines before it.
fn object(text: &str) -> Option<(&str, Map<String, Value>)> {
    let whole = text.get(text.find('{')?..=text.rfind('}')?)?;
    Some((whole, serde_json::from_str(whole).ok()?))
}

fn of_object(text: &str, names: &[(&str, &str)]) -> Vec<(String, Zeroizing<String>)> {
    let values = object(text).map_or_default(|(_, values)| values);
    let value = |(key, name): &(&str, &str)| {
        let value = values.get(*name)?.as_str()?;
        Some(((*key).to_owned(), Zeroizing::new(value.to_owned())))
    };
    names.iter().filter_map(value).collect()
}

fn azure(text: &str) -> Credentials {
    Credentials::new(of_object(
        text,
        &[
            ("tenant_id", "tenant"),
            ("client_id", "appId"),
            ("client_secret", "password"),
            ("subscription_id", "subscription"),
        ],
    ))
}

/// The ID and the secret of the token are two values of the object; the form has them in one word.
fn proxmox(text: &str) -> Credentials {
    let parts = of_object(text, &[("id", "full-tokenid"), ("secret", "value")]);
    let of_form = words(text).find(|word| word.contains('!') && word.contains('='));
    let token = match &parts[..] {
        [(_, id), (_, secret)] => Some(format!("{}={}", id.as_str(), secret.as_str())),
        _ => of_form.map(str::to_owned),
    };
    let print = words(text)
        .map(|word| word.rsplit('=').next().unwrap_or(word))
        .find(|word| word.len() == 95 && word.split(':').count() == 32);
    let address = words(text).find(|word| word.starts_with("https://"));
    let mut found = kept(vec![("url", address), ("fingerprint", print)]);
    if let Some(token) = token {
        found.set("token", token);
    }
    found
}
