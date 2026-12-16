use std::time::Duration;

use crate::model::{sockets, tree};
use daemon_core::model_work::{loopback, names::Probe, router::probe};
use reqwest::{Client, Method, StatusCode};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;
use zeroize::Zeroizing;

use super::{
    Error, Result, Setup,
    budget::{Device, Plan, one_device},
};

pub(super) struct Api {
    port: u16,
    key: Zeroizing<String>,
    owner: tree::Identity,
    http: Client,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Instance {
    id: String,
    model_id: String,
    lifecycle: Lifecycle,
}

#[derive(Deserialize)]
#[serde(tag = "_tag")]
enum Lifecycle {
    Loading,
    Ready {
        device: Device,
        #[serde(default)]
        devices: Vec<Device>,
        allocation: Allocation,
    },
    #[serde(other)]
    Failed,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Allocation {
    context_window_tokens: u32,
}

fn identifier(id: &str) -> Result<&str> {
    if id.is_empty()
        || id.len() > 512
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b":_-.".contains(&b))
        || matches!(id, "." | "..")
    {
        return Err(Error::Protocol);
    }
    Ok(id)
}

fn response_error(path: &str, status: StatusCode, bytes: &[u8]) -> Error {
    let fallback = Error::Status(status.as_u16());
    let preview = path.ends_with("/load-plan");
    if !(preview || path == "/api/v1/instances") || !status.is_client_error() {
        return fallback;
    }
    let Ok(body) = serde_json::from_slice::<Value>(bytes) else {
        return fallback;
    };
    match body["error"]["code"].as_str() {
        Some("prices_pending") if preview && status == StatusCode::CONFLICT => Error::Pending,
        Some("unsupported_model") if matches!(status.as_u16(), 400 | 409 | 422) => {
            Error::Unsupported
        }
        _ => fallback,
    }
}

const PAUSE: Duration = Duration::from_secs(2);

impl Api {
    pub fn new(port: u16, key: Zeroizing<String>, owner: tree::Identity) -> Result<Self> {
        let http = Client::builder()
            .pool_max_idle_per_host(0)
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(3))
            .timeout(Duration::from_mins(18))
            .build()
            .map_err(|_| Error::Transport)?;
        Ok(Self {
            port,
            key,
            owner,
            http,
        })
    }

    async fn verify(&self) -> Result<()> {
        let sockets = sockets::table(std::slice::from_ref(&self.owner)).await?;
        if tree::identity(self.owner.pid).as_ref() != Some(&self.owner)
            || loopback::verdict(&sockets) != loopback::Verdict::Loopback
            || !loopback::listens(&sockets, self.port)
        {
            return Err(Error::Listener);
        }
        Ok(())
    }

    async fn request(&self, method: Method, path: &str, body: Option<Value>) -> Result<Value> {
        self.verify().await?;
        let mut request = self
            .http
            .request(method, format!("http://127.0.0.1:{}{path}", self.port))
            .bearer_auth(self.key.as_str());
        // ICN can wait for the entire cold compilation before it returns an instance.
        if path != "/api/v1/instances" {
            request = request.timeout(Duration::from_mins(3));
        }
        if let Some(body) = body {
            request = request
                .header("content-type", "application/json")
                .body(body.to_string());
        }
        let mut response = request.send().await.map_err(|e| {
            if e.is_timeout() {
                Error::Deadline
            } else {
                Error::Transport
            }
        })?;
        let status = response.status();
        if path.ends_with("/stop") && status != StatusCode::NO_CONTENT {
            return Err(Error::Status(status.as_u16()));
        }
        if status == StatusCode::NO_CONTENT {
            return Ok(Value::Null);
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|_| Error::Transport)? {
            if (bytes.len() + chunk.len()) as u64 > probe::MAX_ANSWER_BYTES {
                return Err(Error::Protocol);
            }
            bytes.extend_from_slice(&chunk);
        }
        if status != StatusCode::OK {
            return Err(response_error(path, status, &bytes));
        }
        serde_json::from_slice(&bytes).map_err(|_| Error::Protocol)
    }

    async fn discover(&self) -> Result<String> {
        loop {
            let inventory = self
                .request(Method::GET, "/api/v1/local-models", None)
                .await?;
            if inventory["reconciliationComplete"]
                .as_bool()
                .ok_or(Error::Protocol)?
            {
                let models = inventory["models"].as_array().ok_or(Error::Protocol)?;
                let [only] = models.as_slice() else {
                    return Err(Error::Inventory);
                };
                let id = only["modelId"]
                    .as_str()
                    .filter(|id| id.starts_with("local:"))
                    .ok_or(Error::Inventory)?;
                return Ok(identifier(id)?.to_owned());
            }
            tokio::time::sleep(PAUSE).await;
        }
    }

    async fn preview(&self, model: &str) -> Result<Plan> {
        let path = format!("/api/v1/models/{model}/load-plan");
        loop {
            match self.request(Method::POST, &path, None).await {
                Err(Error::Pending) => tokio::time::sleep(PAUSE).await,
                response => return serde_json::from_value(response?).map_err(|_| Error::Protocol),
            }
        }
    }

    async fn probe(&self, model: &str) -> Result<()> {
        let mut body = probe::request(Probe::TextShort, Uuid::nil()).ok_or(Error::Probe)?;
        body["model"] = json!(model);
        let answer = self
            .request(Method::POST, "/v1/chat/completions", Some(body))
            .await?;
        if answer["choices"][0]["message"]["content"]
            .as_str()
            .is_none()
        {
            return Err(Error::Protocol);
        }
        if !probe::answer_correct(answer.to_string().as_bytes()) {
            return Err(Error::Probe);
        }
        Ok(())
    }

    async fn validate(&self, mut value: Value, model: &str, plan: &Plan) -> Result<()> {
        let id = identifier(value["id"].as_str().ok_or(Error::Protocol)?)?.to_owned();
        let route = format!("/api/v1/instances/{id}");
        loop {
            let instance: Instance = serde_json::from_value(value).map_err(|_| Error::Protocol)?;
            if instance.model_id != model || instance.id != id {
                return Err(Error::Load);
            }
            match instance.lifecycle {
                Lifecycle::Loading => tokio::time::sleep(PAUSE).await,
                Lifecycle::Ready {
                    device,
                    devices,
                    allocation,
                } => {
                    if device != plan.device
                        || !one_device(&device, &devices)
                        || allocation.context_window_tokens != plan.context_window_tokens
                    {
                        return Err(Error::Budget);
                    }
                    return self.probe(model).await;
                }
                Lifecycle::Failed => return Err(Error::Load),
            }
            value = self.request(Method::GET, &route, None).await?;
        }
    }

    async fn completion(&self, model: &str, prompt: &str) -> Result<String> {
        let body = json!({
            "model":model, "messages":[{"role":"user","content":prompt}],
            "stream":false, "temperature":0, "max_tokens":512,
            "chat_template_kwargs":{"enable_thinking":false}
        });
        let response = self
            .request(Method::POST, "/v1/chat/completions", Some(body))
            .await?;
        response["choices"][0]["message"]["content"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .map(str::to_owned)
            .ok_or(Error::Completion)
    }

    async fn create(&self, setup: &Setup) -> Result<(String, Plan, Value)> {
        let model = self.discover().await?;
        let plan = self.preview(&model).await?;
        setup.budget.admit(&plan)?;
        let value = self
            .request(
                Method::POST,
                "/api/v1/instances",
                Some(json!({"modelId":model})),
            )
            .await?;
        Ok((model, plan, value))
    }

    pub(super) async fn load(&self, setup: &Setup) -> Result<String> {
        let (model, plan, value) = self.create(setup).await?;
        self.validate(value, &model, &plan).await?;
        Ok(model)
    }

    pub async fn check(&self, setup: &Setup) -> Result<Value> {
        let (model, plan, value) = self.create(setup).await?;
        let id = identifier(value["id"].as_str().ok_or(Error::Protocol)?)?;
        let route = format!("/api/v1/instances/{id}");
        let result = async {
            self.validate(value, &model, &plan).await?;
            eprintln!("Model passed the text probe");
            match &setup.prompt {
                Some(text) => self.completion(&model, text).await.map(Some),
                None => Ok(None),
            }
        }
        .await;
        eprintln!("Stopping model instance");
        let stop = self
            .request(Method::POST, &format!("{route}/stop"), None)
            .await;
        let answer = result?;
        stop?;
        Ok(
            json!({"backend":"cuda","startupBytes":plan.required_memory_bytes,
            "contextTokens":plan.context_window_tokens,"probe":"passed","stopped":true,"answer":answer}),
        )
    }
}

#[cfg(test)]
mod tests;
