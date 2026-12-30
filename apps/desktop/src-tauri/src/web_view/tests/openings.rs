//! WEB-004, D-6: arguments are checked before any web view exists; only the main web view may call.

use serde_json::{Value, json};

use crate::web_view::{
    PinnedOrigin, WebViewError, address::may_navigate, caller, opening::Opening,
};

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
    for pinning in [false, true] {
        let new = Opening::read(&arguments("http://192.0.2.7/", None))
            .unwrap()
            .check(pinning)
            .unwrap();
        assert_eq!(new.id.view_label(), "web-tab-1");
        assert_eq!(new.device.folder_name(), DEVICE);
        assert_eq!(new.tab.url.as_str(), "http://192.0.2.7/");
        assert_eq!((new.tab.origin, new.tab.pin), (None, None));
        assert!(!new.tab.popped_out);
    }
}

#[test]
fn d_6_an_https_opening_is_refused_while_no_platform_pins() {
    let fingerprint = "ab".repeat(32);
    let url = "https://router.lan:8443/admin";
    let pinned = arguments(url, Some(&fingerprint));
    let unpinned = arguments(url, None);
    for body in [&pinned, &unpinned] {
        assert_eq!(checked(body, false), Err(WebViewError::PinningUnavailable));
    }

    let origin = PinnedOrigin::parse("https://router.lan:8443/").unwrap();
    let tab = Opening::read(&pinned).unwrap().check(true).unwrap().tab;
    let pin = tab.pin.unwrap();
    assert_eq!(pin.fingerprint.to_string(), fingerprint);
    assert_eq!(pin.origin, origin);
    assert_eq!(tab.origin.as_ref(), Some(&origin));

    let tab = Opening::read(&unpinned).unwrap().check(true).unwrap().tab;
    assert_eq!((tab.origin, tab.pin), (Some(origin), None));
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
