use crate::web_view::{Tabs, WebUrl, tabs::TabId};

use super::{Bounds, Evidence, PhysicalPosition, PhysicalSize, Tab, Url, WebViewError};

fn local_page() -> (Tabs, TabId, Evidence) {
    let tabs = Tabs::default();
    let id = TabId::parse("local-code-preview").unwrap();
    let url = Url::parse("http://127.0.0.1:3000/results?fixture=1").unwrap();
    tabs.reserve(
        id.clone(),
        Tab {
            url: WebUrl::parse(url.as_str()).unwrap(),
            origin: None,
            pin: None,
            preview_endpoint: None,
            local_preview: true,
            popped_out: false,
        },
    )
    .unwrap();
    let evidence = Evidence {
        reservation: tabs.reservation(&id).unwrap(),
        url,
        bounds: Bounds {
            position: PhysicalPosition::new(20, 40),
            size: PhysicalSize::new(800, 600),
            scale_bits: 2.0_f64.to_bits(),
        },
    };
    (tabs, id, evidence)
}

#[test]
fn native_evidence_refuses_a_replaced_tab_even_when_its_id_and_descriptor_match() {
    let (tabs, id, evidence) = local_page();
    let original = tabs.reservation(&id).unwrap();
    assert_eq!(
        evidence.check(&original, &evidence.url, evidence.bounds),
        Ok(())
    );
    let tab = tabs.remove(&id).unwrap();
    tabs.reserve(id.clone(), tab).unwrap();
    let replacement = tabs.reservation(&id).unwrap();
    assert_eq!(original.1, replacement.1);
    assert_eq!(
        evidence.check(&replacement, &evidence.url, evidence.bounds),
        Err(WebViewError::UnknownTab),
    );
}

#[test]
fn native_evidence_refuses_changes_in_viewport_and_full_url() {
    let (tabs, id, evidence) = local_page();
    let reservation = tabs.reservation(&id).unwrap();
    let original = evidence.bounds;
    for bounds in [
        Bounds {
            position: PhysicalPosition::new(21, 40),
            ..original
        },
        Bounds {
            size: PhysicalSize::new(799, 600),
            ..original
        },
        Bounds {
            scale_bits: 1.0_f64.to_bits(),
            ..original
        },
    ] {
        assert_eq!(
            evidence.check(&reservation, &evidence.url, bounds),
            Err(WebViewError::UnknownTab)
        );
    }
    let mut moved = evidence.url.clone();
    moved.set_query(Some("fixture=2"));
    assert_eq!(
        evidence.check(&reservation, &moved, original),
        Err(WebViewError::UnknownTab)
    );
}
