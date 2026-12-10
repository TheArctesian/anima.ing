//! The asset and query targets of K-E1 Section 1a (R-NEW-socialpreview).

use proptest::prelude::*;
use serde_json::json;

use crate::{Method, Request, RequestError, Target};

const HOSTS: &[&str] = &["repository-images.githubusercontent.com"];
const IMAGE: &str = "https://repository-images.githubusercontent.com/612345678/0b5c-4d7e";

#[test]
fn r_socialpreview_an_asset_is_an_https_address_on_a_declared_host() {
    let request = Request::asset(IMAGE, HOSTS).unwrap();
    let Method::Get = request.method;
    assert_eq!(
        request.target,
        Target::Asset {
            url: IMAGE.to_owned()
        }
    );
    assert!(request.path.is_empty() && request.query.is_empty());
    let upper = "HTTPS://Repository-Images.GithubUserContent.com/1/a?token=x";
    assert!(
        Request::asset(upper, HOSTS).is_ok(),
        "the host is compared in lower case"
    );
}

#[test]
fn r_socialpreview_an_asset_address_that_could_go_elsewhere_is_refused() {
    for (url, error) in [
        (
            "http://repository-images.githubusercontent.com/1/a",
            RequestError::NotHttps,
        ),
        (
            "repository-images.githubusercontent.com/1/a",
            RequestError::NotHttps,
        ),
        (
            "ftp://repository-images.githubusercontent.com/1/a",
            RequestError::NotHttps,
        ),
        (
            "https://user@repository-images.githubusercontent.com/1/a",
            RequestError::HoldsCredentials,
        ),
        (
            "https://u:p@repository-images.githubusercontent.com/1/a",
            RequestError::HoldsCredentials,
        ),
        (
            "https://evil.example/repository-images.githubusercontent.com",
            RequestError::HostNotDeclared,
        ),
        (
            "https://repository-images.githubusercontent.com.evil.example/1",
            RequestError::HostNotDeclared,
        ),
        (
            "https://repository-images.githubusercontent.com:8443/1/a",
            RequestError::HostNotDeclared,
        ),
        (
            "https://repository-images.githubusercontent.com./1/a",
            RequestError::HostNotDeclared,
        ),
        ("https://127.0.0.1/1/a", RequestError::HostNotDeclared),
        ("https:///1/a", RequestError::HostNotDeclared),
        (
            "https://repository-images.githubusercontent.com\\@evil.example/",
            RequestError::Unreadable,
        ),
        (
            "https://repository-images.githubusercontent.com/1/a b",
            RequestError::Unreadable,
        ),
        (
            "https://repository-images.githubusercontent.com/1/\u{e9}",
            RequestError::Unreadable,
        ),
    ] {
        assert_eq!(Request::asset(url, HOSTS), Err(error), "{url}");
    }
    let long = format!("{IMAGE}?t={}", "a".repeat(2048));
    assert_eq!(Request::asset(&long, HOSTS), Err(RequestError::Unreadable));
    assert_eq!(
        Request::asset(IMAGE, &[]),
        Err(RequestError::HostNotDeclared)
    );
}

#[test]
fn log_007_the_debug_text_of_an_asset_request_never_holds_its_address() {
    let secret = "https://repository-images.githubusercontent.com/1/a?token=SECRETVALUE";
    let shown = format!("{:?}", Request::asset(secret, HOSTS).unwrap());
    assert!(
        !shown.contains("SECRETVALUE") && !shown.contains("githubusercontent"),
        "{shown}"
    );
}

#[test]
fn prj_017_a_query_names_its_document_and_goes_to_the_graphql_path() {
    const DOCUMENT: &str = "query Q { viewer { login } }";
    let request = Request::graphql(DOCUMENT, json!({ "ids": ["R_1"] }));
    assert_eq!(request.path, "/graphql");
    assert_eq!(
        request.target,
        Target::Query {
            document: DOCUMENT,
            variables: json!({ "ids": ["R_1"] })
        }
    );
}

proptest! {
    /// Whatever text it is given, an accepted address starts with `https://` and a declared
    /// host, followed by the end, a path, a query or a fragment.
    #[test]
    fn r_socialpreview_an_accepted_asset_address_names_only_a_declared_host(
        url in "[hHtTpPsS:/@.a-z0-9?#%\\\\-]{0,60}",
        tail in "[/?#][ -~]{0,20}",
    ) {
        for text in [url.clone(), format!("https://repository-images.githubusercontent.com{tail}"), format!("https://{url}")] {
            if Request::asset(&text, HOSTS).is_ok() {
                let rest = &text[8..];
                let host = HOSTS[0];
                prop_assert!(text[..8].eq_ignore_ascii_case("https://"));
                prop_assert!(rest.len() >= host.len() && rest[..host.len()].eq_ignore_ascii_case(host));
                let after = &rest[host.len()..];
                prop_assert!(after.is_empty() || after.starts_with(['/', '?', '#']));
                prop_assert!(!rest.split(['/', '?', '#']).next().unwrap_or_default().contains('@'));
            }
        }
    }
}

#[test]
fn k_e1_1a_the_stored_slice_holds_no_volatile_key_and_keeps_the_rest() {
    let slice = json!({ "phase": "previews", "volatile": { "1": "https://x/?token=t" } });

    assert_eq!(crate::stored_slice(&slice), json!({ "phase": "previews" }));
    assert_eq!(crate::stored_slice(&json!([1])), json!([1]));
    assert_eq!(crate::VOLATILE, "volatile");
}
