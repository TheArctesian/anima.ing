//! WEB-004, D-6: arguments are checked before any web view exists; only the main web view may call.

use serde_json::{Value, json};

use crate::web_view::{WebViewError, address::may_navigate, caller, opening::Opening};

const DEVICE: &str = "0192f3a4-5b6c-7d8e-9fa0-b1c2d3e4f5a6";

fn arguments(url: &str, pin: Option<&str>) -> Value {
    json!({
        "tabId": "tab-1",
        "deviceId": DEVICE,
        "url": url,
        "pin": pin,
        "bounds": { "x": 0, "y": 48, "width": 1024, "height": 700 },
    })
}

fn checked(body: &Value, pinning: bool) -> Result<(), WebViewError> {
    Opening::read(body)?.check(pinning).map(|_| ())
}

#[test]
fn web_004_an_http_opening_is_checked_into_a_new_tab() {
    let new = Opening::read(&arguments("http://192.0.2.7/", None))
        .unwrap()
        .check(false)
        .unwrap();
    assert_eq!(new.id.view_label(), "web-tab-1");
    assert_eq!(new.device.folder_name(), DEVICE);
    assert_eq!(new.tab.url.as_str(), "http://192.0.2.7/");
    assert_eq!((new.tab.origin, new.tab.pin), (None, None));
    assert!(!new.tab.popped_out);
}

#[test]
fn d_6_an_https_opening_is_refused_while_no_platform_pins() {
    let body = arguments("https://192.0.2.7/", Some(&"ab".repeat(32)));
    assert_eq!(checked(&body, false), Err(WebViewError::PinningUnavailable));
    let new = Opening::read(&body).unwrap().check(true).unwrap();
    assert_eq!(
        new.tab.pin.unwrap().fingerprint.to_string(),
        "ab".repeat(32)
    );
    assert!(new.tab.origin.is_some());
}

#[test]
fn web_004_each_field_is_checked() {
    let mut bad_tab = arguments("http://192.0.2.7/", None);
    bad_tab["tabId"] = json!("a/b");
    let mut bad_device = arguments("http://192.0.2.7/", None);
    bad_device["deviceId"] = json!("../x");
    let mut bad_bounds = arguments("http://192.0.2.7/", None);
    bad_bounds["bounds"]["width"] = json!(-1);
    let cases = [
        (bad_tab, WebViewError::TabId),
        (bad_device, WebViewError::DeviceId),
        (arguments("file:///etc/hosts", None), WebViewError::Scheme),
        (
            arguments("http://192.0.2.7/", Some("zz")),
            WebViewError::Fingerprint,
        ),
        (
            arguments("http://192.0.2.7/", Some(&"ab".repeat(32))),
            WebViewError::PinScheme,
        ),
        (bad_bounds, WebViewError::Bounds),
    ];
    for (body, error) in cases {
        assert_eq!(checked(&body, true), Err(error), "{body}");
    }
}

#[test]
fn log_007_a_wrong_shape_is_arguments_whatever_the_field() {
    let mut extra = arguments("http://192.0.2.7/", None);
    extra["window"] = json!("main");
    let mut missing = arguments("http://192.0.2.7/", None);
    missing.as_object_mut().unwrap().remove("bounds");
    let mut wrong_type = arguments("http://192.0.2.7/", None);
    wrong_type["url"] = json!(7);
    for body in [
        extra,
        missing,
        wrong_type,
        json!([]),
        json!("x"),
        Value::Null,
    ] {
        assert_eq!(
            Opening::read(&body).map(|_| ()),
            Err(WebViewError::Arguments),
            "{body}"
        );
    }
}

#[test]
fn web_007_only_the_main_web_view_may_drive_web_views() {
    assert_eq!(caller("main"), Ok(()));
    for other in ["web-tab-1", "pop-tab-1", "Main", "main ", ""] {
        assert_eq!(caller(other), Err(WebViewError::Caller), "{other:?}");
    }
}

#[test]
fn a_workspace_preview_only_loads_its_exact_https_endpoint() {
    let host = "0192f3a45b6c7d8e9fa0b1c2d3e4f5a6.preview.example";
    let mut body = arguments(&format!("https://{host}/.anima/connect"), None);
    body["previewEndpoint"] = json!(DEVICE);
    let tab = Opening::read(&body).unwrap().check(true).unwrap().tab;
    let origin = tab.url.as_url().origin();
    let loads = |url: &str| may_navigate(&tauri::Url::parse(url).unwrap(), true, Some(&origin));
    assert!(loads(&format!("https://{host}/api/status?q=1")));
    for url in [
        format!("http://{host}/"),
        format!("https://{host}:8443/"),
        "https://another.preview.example/".to_owned(),
        "http://127.0.0.1:3000/".to_owned(),
    ] {
        assert!(!loads(&url), "{url}");
    }
    for url in [
        format!("https://{host}/.anima/connect?next=other"),
        "https://another.preview.example/.anima/connect".to_owned(),
    ] {
        body["url"] = json!(url);
        assert_eq!(checked(&body, true), Err(WebViewError::Arguments));
    }
}

#[test]
fn a_local_preview_admits_only_the_explicit_loopback_origin() {
    let mut body = arguments("http://127.0.0.1:3000/", None);
    body["localPreview"] = json!(true);
    let opening = Opening::read(&body).unwrap().check(false).unwrap();
    assert!(opening.tab.local_preview);
    let origin = opening.tab.url.as_url().origin();
    assert!(may_navigate(
        &tauri::Url::parse("http://127.0.0.1:3000/settings").unwrap(),
        false,
        Some(&origin)
    ));
    for destination in [
        "http://127.0.0.1:3001/",
        "http://localhost:3000/",
        "http://preview.invalid/",
        "file:///tmp/example",
    ] {
        assert!(!may_navigate(
            &tauri::Url::parse(destination).unwrap(),
            false,
            Some(&origin)
        ));
    }
    for url in [
        "http://localhost:3000/",
        "http://127.0.0.1:3000/path",
        "http://127.0.0.1:0/",
        "http://preview.invalid:3000/",
        "https://127.0.0.1:3000/",
    ] {
        body["url"] = json!(url);
        assert_eq!(checked(&body, true), Err(WebViewError::Arguments));
    }
}
