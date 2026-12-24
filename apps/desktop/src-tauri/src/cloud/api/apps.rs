//! The cloud places of a catalogue application (HOST-061): the offers of the workload `app`,
//! read with the sign-in of the account. Main window only; the page names the needs, never the
//! workload, an address or a token.

use super::super::{CLOUD_URL, Cloud, CloudError, api, from_main};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use tauri::{State, Webview};

/// The needs of the entry, as filters of account discovery.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppNeeds {
    min_memory_mib: Option<u32>,
    min_disk_gib: Option<u32>,
    #[serde(default)]
    gpu: bool,
}

impl AppNeeds {
    /// The workload is fixed here, so the page cannot read other inventory.
    fn body(&self) -> String {
        let mut body = Map::new();
        body.insert("workload".to_owned(), json!("app"));
        if let Some(mib) = self.min_memory_mib {
            body.insert("min_memory_mib".to_owned(), json!(mib));
        }
        if let Some(gib) = self.min_disk_gib {
            body.insert("min_disk_gib".to_owned(), json!(gib));
        }
        if self.gpu {
            body.insert("capability".to_owned(), json!("gpu"));
        }
        Value::Object(body).to_string()
    }
}

#[tauri::command]
pub async fn cloud_hub_apps(
    webview: Webview,
    cloud: State<'_, Cloud>,
    needs: AppNeeds,
) -> Result<Value, CloudError> {
    from_main(&webview)?;
    let body = needs.body();
    cloud
        .with_access(&webview, |token| {
            let request = cloud
                .http
                .post(format!("{CLOUD_URL}/v1/hub/resources"))
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(body.clone());
            async move { api::account_read(request, &token).await }
        })
        .await
}

#[cfg(test)]
mod tests {
    use super::AppNeeds;

    #[test]
    fn host_061_the_body_fixes_the_workload_and_adds_only_the_needs() {
        let plain: AppNeeds = serde_json::from_str("{}").unwrap();
        assert_eq!(plain.body(), r#"{"workload":"app"}"#);
        let gpu: AppNeeds =
            serde_json::from_str(r#"{"min_memory_mib":8192,"min_disk_gib":20,"gpu":true}"#)
                .unwrap();
        assert_eq!(
            gpu.body(),
            r#"{"capability":"gpu","min_disk_gib":20,"min_memory_mib":8192,"workload":"app"}"#
        );
        assert!(serde_json::from_str::<AppNeeds>(r#"{"workload":"vpn"}"#).is_err());
    }
}
