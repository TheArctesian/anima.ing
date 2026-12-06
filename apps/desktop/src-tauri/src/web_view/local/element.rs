//! Read only the visible bounds of the element selected in the local preview.

use std::{cell::RefCell, time::Duration};

use block2::RcBlock;
use objc2::{MainThreadMarker, runtime::AnyObject};
use objc2_foundation::{NSError, NSString};
use objc2_web_kit::WKContentWorld;
use serde::{Deserialize, Serialize};
use tauri::{Manager, Webview};

use super::capture::address_for_draft;
use crate::web_view::{
    Tabs, WebViewError, address::may_navigate, caller, macos_trust::web_view, tabs::TabId,
};

const BASIS: u16 = 10_000;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Point {
    x: u16,
    y: u16,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Element {
    left: u16,
    top: u16,
    right: u16,
    bottom: u16,
}

impl Element {
    fn contains(&self, point: &Point) -> bool {
        self.left <= point.x
            && point.x < self.right
            && self.top <= point.y
            && point.y < self.bottom
            && self.right <= BASIS
            && self.bottom <= BASIS
    }
}

#[tauri::command]
pub async fn web_view_local_element(
    webview: Webview,
    tab_id: &str,
    snapshot_url: &str,
    point: Point,
) -> Result<Option<Element>, WebViewError> {
    caller(webview.label())?;
    if point.x >= BASIS || point.y >= BASIS {
        return Err(WebViewError::Bounds);
    }
    let app = webview.app_handle();
    let id = TabId::parse(tab_id)?;
    let tabs = app.state::<Tabs>();
    let held = tabs.get(&id)?;
    if !held.local_preview || held.popped_out {
        return Err(WebViewError::Arguments);
    }
    let view = app
        .get_webview(&id.view_label())
        .ok_or(WebViewError::UnknownTab)?;
    let url = view.url().map_err(|_| WebViewError::Native)?;
    let size = view.size().map_err(|_| WebViewError::Native)?;
    if address_for_draft(url.clone()) != snapshot_url
        || !may_navigate(&url, false, Some(&held.url.as_url().origin()))
    {
        return Err(WebViewError::Arguments);
    }
    let element = inspect(&view, &point).await?;
    if tabs.get(&id)? != held
        || view.url().map_err(|_| WebViewError::Native)? != url
        || view.size().map_err(|_| WebViewError::Native)? != size
    {
        return Err(WebViewError::UnknownTab);
    }
    Ok(element.filter(|nearby| nearby.contains(&point)))
}

fn script(point: &Point) -> String {
    format!(
        r"(() => {{
          const w = innerWidth, h = innerHeight;
          const x = {x} * w / {basis}, y = {y} * h / {basis};
          const element = document.elementFromPoint(x, y);
          if (!element || element === document.body || element === document.documentElement) return 'null';
          const r = element.getBoundingClientRect();
          return JSON.stringify({{
            left: Math.max(0, Math.floor(r.left * {basis} / w)),
            top: Math.max(0, Math.floor(r.top * {basis} / h)),
            right: Math.min({basis}, Math.ceil(r.right * {basis} / w)),
            bottom: Math.min({basis}, Math.ceil(r.bottom * {basis} / h)),
          }});
        }})()",
        x = point.x,
        y = point.y,
        basis = BASIS,
    )
}

#[expect(
    unsafe_code,
    reason = "TH68: WebKit evaluation and its borrowed reply are on the main thread"
)]
async fn inspect(view: &Webview, point: &Point) -> Result<Option<Element>, WebViewError> {
    let source = script(point);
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
                .and_then(|text| serde_json::from_str::<Option<Element>>(&text).ok());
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
