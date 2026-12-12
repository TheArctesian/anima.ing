use serde::{Deserialize, Deserializer, Serialize, de};
use uuid::Uuid;

pub const OFFER_AGE_SECONDS: i64 = 30;
pub const ADMISSION_QUEUE_SECONDS: u64 = 20;
pub const ADMISSION_WORK_SECONDS: u64 = 8;
pub const ADMISSION_REPORT_SECONDS: u64 = 12;
pub const ADMISSION_HUB_SECONDS: i64 = 45;
pub const ADMISSION_LOCAL_SECONDS: u64 = 60;
pub const OVERRIDE_APPLY_SECONDS: u64 = 1800;
pub const ADMISSION_PARAMETER_BYTES: usize = 2048;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AdmissionPort {
    pub service: String,
    pub target_port: u16,
    pub published_port: u16,
}

/// K10 admission input. The only version 1 tuple is TCP/127.0.0.1.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ApplicationAdmission {
    pub version: u8,
    #[serde(deserialize_with = "canonical_id")]
    pub request_id: Uuid,
    pub request_revision: i32,
    pub plan_digest: String,
    #[serde(deserialize_with = "canonical_id")]
    pub application: Uuid,
    pub ports: Vec<AdmissionPort>,
}

/// The output returned only in the current device's final passing admission report.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ApplicationAdmissionPassed {
    pub version: u8,
    #[serde(deserialize_with = "canonical_id")]
    pub request_id: Uuid,
    pub request_revision: i32,
    pub plan_digest: String,
    #[serde(deserialize_with = "canonical_id")]
    pub application: Uuid,
    #[serde(deserialize_with = "canonical_id")]
    pub admission_id: Uuid,
}

/// A separate work type. It never falls back to a default Catalogue or managed apply.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CatalogueOverrideApply {
    pub version: u8,
    #[serde(deserialize_with = "canonical_id")]
    pub request_id: Uuid,
    pub request_revision: i32,
    pub plan_digest: String,
    #[serde(deserialize_with = "canonical_id")]
    pub application: Uuid,
    #[serde(deserialize_with = "canonical_id")]
    pub admission_id: Uuid,
    pub file_sha256: String,
    pub environment_sha256: Option<String>,
    pub pull: bool,
    pub keep: u8,
}

impl ApplicationAdmission {
    #[must_use]
    pub fn sound(&self) -> bool {
        binding(self.version, self.request_revision, &self.plan_digest)
            && !self.request_id.is_nil()
            && !self.application.is_nil()
            && self.ports.len() <= 16
            && self.ports.iter().all(AdmissionPort::sound)
            && self
                .ports
                .windows(2)
                .all(|pair| pair[0].key() < pair[1].key())
            && self.ports.iter().enumerate().all(|(index, port)| {
                self.ports[..index]
                    .iter()
                    .all(|other| other.published_port != port.published_port)
            })
    }
}

impl ApplicationAdmissionPassed {
    #[must_use]
    pub fn matches(&self, input: &ApplicationAdmission) -> bool {
        self.version == input.version
            && self.request_id == input.request_id
            && self.request_revision == input.request_revision
            && self.plan_digest == input.plan_digest
            && self.application == input.application
            && self.admission_id.get_version() == Some(uuid::Version::Random)
    }
}

impl CatalogueOverrideApply {
    #[must_use]
    pub fn sound(&self) -> bool {
        binding(self.version, self.request_revision, &self.plan_digest)
            && !self.request_id.is_nil()
            && !self.application.is_nil()
            && self.admission_id.get_version() == Some(uuid::Version::Random)
            && digest(&self.file_sha256)
            && self.environment_sha256.as_deref().is_none_or(digest)
            && self.keep <= 1
    }

    #[must_use]
    pub fn matches(&self, proof: &ApplicationAdmissionPassed) -> bool {
        self.version == proof.version
            && self.request_id == proof.request_id
            && self.request_revision == proof.request_revision
            && self.plan_digest == proof.plan_digest
            && self.application == proof.application
            && self.admission_id == proof.admission_id
    }
}

impl AdmissionPort {
    fn key(&self) -> (&str, u16) {
        (&self.service, self.target_port)
    }

    fn sound(&self) -> bool {
        const RESERVED: [u16; 4] = [4822, 8443, 41641, 3478];
        self.target_port != 0
            && self.published_port >= 1024
            && !RESERVED.contains(&self.published_port)
            && self.service.len() <= 63
            && self.service.bytes().next().is_some_and(lowercase_or_digit)
            && self
                .service
                .bytes()
                .all(|byte| lowercase_or_digit(byte) || b"-_".contains(&byte))
    }
}

const fn lowercase_or_digit(byte: u8) -> bool {
    byte.is_ascii_lowercase() || byte.is_ascii_digit()
}

fn binding(version: u8, revision: i32, plan: &str) -> bool {
    version == 1 && revision > 0 && digest(plan)
}

fn digest(digest: &str) -> bool {
    crate::model_work::names::is_lower_hex(digest, 64)
}

fn canonical_id<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Uuid, D::Error> {
    let value = String::deserialize(deserializer)?;
    Uuid::parse_str(&value)
        .ok()
        .filter(|id| id.as_hyphenated().to_string() == value)
        .ok_or_else(|| de::Error::custom("a canonical UUID is required"))
}
