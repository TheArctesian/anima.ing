//! Capture the operator's active local Code preview through `WebKit`, without reading the desktop.

use std::{cell::RefCell, time::Duration};

use base64::Engine;
use block2::RcBlock;
use objc2::{AnyThread, MainThreadMarker};
use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSImage};
use objc2_foundation::{NSDictionary, NSError, NSNumber};
use serde::Serialize;
use tauri::{Url, Webview};
use uuid::Uuid;

use super::{evidence::Evidence, pick_stamp};
use crate::web_view::{WebViewError, caller, macos_trust::web_view, tabs::TabId};

const MAX_SIDE: u32 = 4_096;
const MAX_BYTES: usize = 5 * 1024 * 1024;
const PATIENCE: Duration = Duration::from_secs(8);

#[derive(Serialize)]
pub struct Capture {
    png: String,
    url: String,
    width: u32,
    height: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pick_ticket: Option<Uuid>,
}

#[tauri::command]
pub async fn web_view_local_capture(
    webview: Webview,
    tab_id: &str,
) -> Result<Capture, WebViewError> {
    caller(webview.label())?;
    let id = TabId::parse(tab_id)?;
    let (view, evidence) = Evidence::begin(&webview, &id)?;
    let viewport = evidence.viewport(MAX_SIDE)?;
    let ticket = Uuid::now_v7();
    let marked = pick_stamp::mark(&view, ticket).await;
    let bytes = snapshot(&view, viewport.width.min(1_200)).await?;
    let png = base64::engine::general_purpose::STANDARD.encode(bytes);
    let pick_ticket = if marked && pick_stamp::present(&view, ticket).await {
        Some(ticket)
    } else {
        None
    };
    evidence.current(&view, &id)?;
    Ok(Capture {
        png,
        url: address_for_draft(evidence.url().clone()),
        width: viewport.width,
        height: viewport.height,
        pick_ticket,
    })
}

pub(super) fn address_for_draft(mut url: Url) -> String {
    url.set_query(None);
    url.set_fragment(None);
    url.to_string()
}

#[expect(
    unsafe_code,
    reason = "TH68: WKWebView captures require Objective-C on the main thread"
)]
async fn snapshot(view: &Webview, width: u32) -> Result<Vec<u8>, WebViewError> {
    let (send, received) = tokio::sync::oneshot::channel();
    view.with_webview(move |platform| {
        let Ok(view) = web_view(&platform) else {
            return;
        };
        let Some(main) = MainThreadMarker::new() else {
            return;
        };
        // The marker proves WebKit's main-thread requirement.
        let config = unsafe { objc2_web_kit::WKSnapshotConfiguration::new(main) };
        let pending = RefCell::new(Some(send));
        let finished = RcBlock::new(move |image: *mut NSImage, _error: *mut NSError| {
            if let Some(reply) = pending.borrow_mut().take() {
                // WebKit owns the image for the duration of this callback on the main thread.
                let image = unsafe { image.as_ref() };
                let _ = reply.send(image.and_then(as_png));
            }
        });
        // Main-thread WebKit copies the block and owns its arguments until it calls back.
        unsafe {
            config.setSnapshotWidth(Some(&NSNumber::new_u32(width)));
            view.takeSnapshotWithConfiguration_completionHandler(Some(&config), &finished);
        }
    })
    .map_err(|_| WebViewError::Native)?;
    tokio::time::timeout(PATIENCE, received)
        .await
        .ok()
        .and_then(Result::ok)
        .flatten()
        .ok_or(WebViewError::Native)
}

#[expect(
    unsafe_code,
    reason = "TH68: AppKit encodes the captured image and owns its PNG buffer"
)]
fn as_png(image: &NSImage) -> Option<Vec<u8>> {
    let tiff = image.TIFFRepresentation()?;
    let bitmap = NSBitmapImageRep::initWithData(NSBitmapImageRep::alloc(), &tiff)?;
    // An empty dictionary has no values that can violate the format-specific property types.
    let png = unsafe {
        bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
    }?;
    (png.len() <= MAX_BYTES).then(|| {
        // The returned immutable NSData owns the buffer throughout this copy.
        unsafe { png.as_bytes_unchecked().to_vec() }
    })
}

#[cfg(test)]
#[test]
fn capture_provenance_keeps_the_page_path_without_query_or_fragment() {
    let url = Url::parse("http://127.0.0.1:4321/results?fixture=example#section").unwrap();
    assert_eq!(address_for_draft(url), "http://127.0.0.1:4321/results");
}
