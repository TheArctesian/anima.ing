use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) enum Value {
    PublishedPort(u16),
    EnvironmentBoolean(bool),
    EnvironmentInteger(i32),
    EnvironmentChoice(String),
}

#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Change {
    pub slot: String,
    pub value: Value,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Proposal {
    pub entry_id: String,
    pub recipe_revision: String,
    pub device_id: Uuid,
    pub changes: Vec<Change>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Plan {
    pub digest: String,
    pub entry_id: String,
    pub entry_name: String,
    pub entry_version: String,
    pub recipe_revision: String,
    pub device_id: Uuid,
    pub device_name: String,
    pub image_digests: Vec<String>,
    pub effective: Vec<Setting>,
    pub needs_open_to_network: bool,
}

#[derive(Deserialize, Serialize)]
pub(crate) struct Setting {
    pub slot: String,
    pub label: String,
    pub default: Effective,
    pub effective: Effective,
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "__typename", rename_all_fields = "camelCase")]
pub(crate) enum Effective {
    #[serde(rename = "CatalogueOverridePortValue")]
    Port {
        service: String,
        published_port: u16,
        container_port: u16,
        protocol: String,
        bind_scope: String,
    },
    #[serde(rename = "CatalogueOverrideBooleanValue")]
    Boolean { enabled: bool },
    #[serde(rename = "CatalogueOverrideIntegerValue")]
    Integer { number: i32 },
    #[serde(rename = "CatalogueOverrideChoiceValue")]
    Choice { choice: String },
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Request {
    pub id: Uuid,
    pub revision: i32,
    pub expires_at: String,
    pub state: String,
    pub blocker: Option<String>,
    pub review_path: String,
    pub application_id: Uuid,
    pub plan: Plan,
    pub admission: Admission,
    pub job_id: Option<Uuid>,
    pub job_state: Option<String>,
    pub outcome: Option<String>,
    pub health: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Admission {
    pub state: String,
    pub read_at: Option<String>,
    pub expires_at: Option<String>,
}
