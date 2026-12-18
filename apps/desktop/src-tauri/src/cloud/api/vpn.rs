//! Main-window-only transport. No caller-provided URLs, provider options, or tokens.
use super::super::{CLOUD_URL, Cloud, CloudError, api, from_main};
use serde::Deserialize;
use serde_json::{Value, json};
use tauri::{State, Webview};

#[derive(Deserialize)]
#[serde(deny_unknown_fields, tag = "action", rename_all = "lowercase")]
pub enum Operation {
    Provision {
        request: String,
        offer: String,
        revision: String,
    },
    Status {
        request: String,
    },
    Terminate {
        request: String,
    },
}

impl Operation {
    fn body(self) -> Result<String, CloudError> {
        let request = match &self {
            Self::Provision { request, .. }
            | Self::Status { request }
            | Self::Terminate { request } => request,
        };
        if request.len() != 32
            || !request
                .bytes()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        {
            return Err(CloudError::Refused);
        }
        let result = match self {
            Self::Provision {
                request,
                offer,
                revision,
            } => {
                if [&offer, &revision].iter().any(|s| {
                    s.is_empty()
                        || s.len() > 64
                        || !s.bytes().all(|c| {
                            c.is_ascii_lowercase() || c.is_ascii_digit() || b"._-".contains(&c)
                        })
                }) {
                    return Err(CloudError::Refused);
                }
                json!({"action":"provision","selection":{"workload":"vpn","request":request,"offer":offer,"revision":revision}})
            }
            Self::Status { request } => json!({"action":"status","request":request}),
            Self::Terminate { request } => json!({"action":"terminate","request":request}),
        };
        Ok(result.to_string())
    }
}

#[tauri::command]
pub async fn cloud_vpn_operation(
    webview: Webview,
    cloud: State<'_, Cloud>,
    operation: Operation,
) -> Result<Value, CloudError> {
    from_main(&webview)?;
    let body = operation.body()?;
    cloud
        .with_access(&webview, |token| {
            let request = cloud
                .http
                .post(format!("{CLOUD_URL}/v1/hub/resources/operations"))
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(body.clone());
            async move { api::account_read(request, &token).await }
        })
        .await
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vpn_orders_fix_workload_and_reject_extra_authority() {
        let request = "a".repeat(32);
        let cmd = json!({"action":"provision","offer":"small","revision":"r1","request":request});
        let body = serde_json::from_value::<Operation>(cmd.clone())
            .unwrap()
            .body()
            .unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&body).unwrap()["selection"]["workload"],
            "vpn"
        );
        let mut forged = cmd;
        forged["hub"] = json!("other");
        assert!(serde_json::from_value::<Operation>(forged).is_err());
        assert!(
            Operation::Terminate {
                request: "../test".into()
            }
            .body()
            .is_err()
        );
    }
}
