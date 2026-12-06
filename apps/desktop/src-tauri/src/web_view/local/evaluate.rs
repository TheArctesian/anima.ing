use std::{cell::RefCell, time::Duration};

use block2::RcBlock;
use objc2::{MainThreadMarker, runtime::AnyObject};
use objc2_foundation::{NSError, NSString};
use objc2_web_kit::WKContentWorld;
use serde::de::DeserializeOwned;
use tauri::Webview;

use crate::web_view::{WebViewError, macos_trust::web_view};

#[expect(
    unsafe_code,
    reason = "TH68: WebKit evaluation and its borrowed reply are on the main thread"
)]
pub(super) async fn evaluate<T: DeserializeOwned + Send + 'static>(
    view: &Webview,
    source: String,
) -> Result<T, WebViewError> {
    let (send, receive) = tokio::sync::oneshot::channel();
    view.with_webview(move |platform| {
        let (Ok(view), Some(main)) = (web_view(&platform), MainThreadMarker::new()) else {
            return;
        };
        let pending = RefCell::new(Some(send));
        let finish = RcBlock::new(move |raw: *mut AnyObject, _error: *mut NSError| {
            // WebKit keeps the result object alive for this call.
            let value = unsafe { raw.as_ref() }
                .and_then(AnyObject::downcast_ref::<NSString>)
                .map(ToString::to_string)
                .filter(|text| text.len() <= 120)
                .and_then(|text| serde_json::from_str::<T>(&text).ok());
            if let Some(reply) = pending.borrow_mut().take() {
                let _ = reply.send(value);
            }
        });
        // The fixed script runs in the isolated client world of the top frame.
        unsafe {
            let world = WKContentWorld::defaultClientWorld(main);
            view.evaluateJavaScript_inFrame_inContentWorld_completionHandler(
                &NSString::from_str(&source),
                None,
                &world,
                Some(&finish),
            );
        }
    })
    .map_err(|_| WebViewError::Native)?;
    tokio::time::timeout(Duration::from_secs(3), receive)
        .await
        .ok()
        .and_then(Result::ok)
        .flatten()
        .ok_or(WebViewError::Native)
}
