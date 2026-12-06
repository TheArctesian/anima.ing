//! Read only the visible bounds of the element selected in the local preview.

use serde::{Deserialize, Serialize};
use tauri::Webview;
use uuid::Uuid;

use super::{capture::address_for_draft, evaluate::evaluate, evidence::Evidence, pick_stamp};
use crate::web_view::{WebViewError, caller, tabs::TabId};

const BASIS: u16 = 10_000;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Point {
    x: u16,
    y: u16,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct PickRequest {
    snapshot_url: String,
    ticket: Uuid,
    point: Point,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Element {
    left: u16,
    top: u16,
    right: u16,
    bottom: u16,
}

#[derive(Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
enum Pick {
    Current { element: Option<Element> },
    Changed,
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
    input: PickRequest,
) -> Result<Option<Element>, WebViewError> {
    caller(webview.label())?;
    let PickRequest {
        snapshot_url,
        ticket,
        point,
    } = input;
    if point.x >= BASIS || point.y >= BASIS {
        return Err(WebViewError::Bounds);
    }
    let id = TabId::parse(tab_id)?;
    let (view, evidence) = Evidence::begin(&webview, &id)?;
    if address_for_draft(evidence.url().clone()) != snapshot_url {
        return Err(WebViewError::Arguments);
    }
    let pick = evaluate(&view, script(&point, ticket)).await?;
    evidence.current(&view, &id)?;
    match pick {
        Pick::Current { element } => Ok(element.filter(|nearby| nearby.contains(&point))),
        Pick::Changed => Err(WebViewError::UnknownTab),
    }
}

fn script(point: &Point, ticket: Uuid) -> String {
    format!(
        r"(() => {{
          if (!{check}) return JSON.stringify({{ status: 'changed' }});
          const current = (element) => JSON.stringify({{ status: 'current', element }});
          const w = innerWidth, h = innerHeight;
          const x = {x} * w / {basis}, y = {y} * h / {basis};
          const element = document.elementFromPoint(x, y);
          if (!element || element === document.body || element === document.documentElement) return current(null);
          const r = element.getBoundingClientRect();
          return current({{
            left: Math.max(0, Math.floor(r.left * {basis} / w)),
            top: Math.max(0, Math.floor(r.top * {basis} / h)),
            right: Math.min({basis}, Math.ceil(r.right * {basis} / w)),
            bottom: Math.min({basis}, Math.ceil(r.bottom * {basis} / h)),
          }});
        }})()",
        x = point.x,
        y = point.y,
        basis = BASIS,
        check = pick_stamp::predicate(ticket),
    )
}
