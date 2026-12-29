//! The operational keys between a daemon and its hub (K-E5 Section 2.1, R-147).
//! [`KeyValue`] is the one type that holds a value: it implements neither `Debug`, `Display`,
//! `Clone` nor `PartialEq`, and wipes on drop (LOG-007). It leaves only through
//! [`KeyValue::expose`], and through the `value` member of [`FetchedKey`] as base64.

use std::collections::BTreeSet;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _};
use uuid::Uuid;

use super::UpdateInstruction;
use zeroize::Zeroizing;

/// The most bytes a value has (K-E5 Section 2).
pub const MAX_VALUE_BYTES: usize = 16 * 1024;

/// The most keys one daemon reports or is told of in one body.
pub const MAX_KEYS: usize = 256;

const MAX_NAME_BYTES: usize = 80;

/// Whether `text` is the name of an operational key (K-E5 Section 2).
#[must_use]
pub fn is_key_name(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() <= MAX_NAME_BYTES
        && bytes.first().is_some_and(u8::is_ascii_lowercase)
        && bytes
            .iter()
            .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.' | b'-'))
}

/// It names a value; it never holds one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct KeyVersion {
    pub name: String,
    pub version: u32,
}

/// The `keys` member of a `Batch`: the versions in the daemon's cache.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchKeys {
    pub held: Vec<KeyVersion>,
}

/// The `keys` member of the hub's `Accepted` answer: each key this device may get now, with its
/// active version. A key that is not in the list is not for this device now.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeysCurrent {
    pub current: Vec<KeyVersion>,
}

/// The hub's `200` answer to a push (K8 Section 8.2, `Accepted`). Each member is optional, and a
/// member the daemon does not know is ignored.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PushAccepted {
    #[serde(
        default,
        rename = "browseFolders",
        skip_serializing_if = "Option::is_none"
    )]
    pub browse_folders: Option<super::directory::Request>,
    #[serde(
        default,
        rename = "storageFolders",
        skip_serializing_if = "Option::is_none"
    )]
    pub storage_folders: Option<super::FolderPolicy>,
    #[serde(
        default,
        rename = "requestEstimate",
        skip_serializing_if = "Option::is_none"
    )]
    pub request_estimate: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keys: Option<KeysCurrent>,
    /// The version the machine is to have (K8 Section 8.2, R-139).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update: Option<UpdateInstruction>,
    /// The account salt of the hub, 32 bytes in standard base64, in each answer to a batch with
    /// `agentUsage.accounts` (K8 Section 8.2; AIS-022, R-313).
    #[serde(
        default,
        rename = "accountSalt",
        skip_serializing_if = "Option::is_none"
    )]
    pub account_salt: Option<String>,
    /// `true` beside `accountSalt` from a hub that takes more than one account of one source
    /// (K8 Section 8.2, R-784); absent means false.
    #[serde(
        default,
        rename = "accountProfiles",
        skip_serializing_if = "Option::is_none"
    )]
    pub account_profiles: Option<bool>,
    /// `true` beside `accountSalt` from a hub that keeps the `profile` of an account (K8 Section
    /// 8.2, OD-E37); absent means false.
    #[serde(
        default,
        rename = "profileHandles",
        skip_serializing_if = "Option::is_none"
    )]
    pub profile_handles: Option<bool>,
    #[serde(
        rename = "agentThreads",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub agent_threads: Option<super::ThreadSummariesReceipt>,
    /// The programs whose threads this hub keeps, beside `agentThreads`; absent means Claude Code
    /// and Codex (K8 Section 8.2).
    #[serde(
        rename = "threadPrograms",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub thread_programs: Option<Vec<String>>,
    /// The marks that the device does not hold yet, in each answer until its summary carries them
    /// (K8 Section 8.2).
    #[serde(
        rename = "threadMarks",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub thread_marks: Option<Vec<super::AskedMarks>>,
    /// The revision of the session references the hub holds (K8 Section 13.1, TH200).
    #[serde(
        rename = "sessionReferences",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub session_references: Option<super::SessionReferencesReceipt>,
    /// The revision of the sign-in report the hub holds (K8 Section 14.2, TH205).
    #[serde(rename = "signIns", default, skip_serializing_if = "Option::is_none")]
    pub sign_ins: Option<super::SignInsReceipt>,
    /// The open screen-sharing setup of the device (K8 Section 11, R-476).
    #[serde(
        rename = "screenSharing",
        default,
        deserialize_with = "super::screen_sharing::read_ask",
        skip_serializing_if = "Option::is_none"
    )]
    pub screen_sharing: Option<super::ScreenSharingAsk>,
    /// When the daemon is to keep its computer awake (K8 Section 15).
    #[serde(
        rename = "keepAwake",
        default,
        deserialize_with = "super::keep_awake::read_or_none",
        skip_serializing_if = "Option::is_none"
    )]
    pub keep_awake: Option<super::KeepAwakeMode>,
    /// The operator asked for a rotation of the device key: the daemon renews at once with a new
    /// key (K8 Section 12).
    #[serde(
        rename = "rotateKey",
        default,
        skip_serializing_if = "std::ops::Not::not"
    )]
    pub rotate_key: bool,
    /// The identity of the hub, for a device with no `confirmed` key: a daemon that enrolled
    /// before task W7 keeps it and then gives its key (K8 Section 12, R-812).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hub: Option<Uuid>,
}

/// `POST /daemon/v1/keys/fetch`: the device of the bearer token and the name of one key.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyFetch {
    pub device: Uuid,
    pub name: String,
}

/// The answer to a fetch: the active version of the key and its value.
#[derive(Serialize, Deserialize)]
pub struct FetchedKey {
    pub name: String,
    pub version: u32,
    #[serde(serialize_with = "write_value", deserialize_with = "read_value")]
    pub value: KeyValue,
}

pub struct KeyValue(Zeroizing<Vec<u8>>);

impl KeyValue {
    #[must_use]
    pub fn new(bytes: Zeroizing<Vec<u8>>) -> Option<Self> {
        (1..=MAX_VALUE_BYTES)
            .contains(&bytes.len())
            .then_some(Self(bytes))
    }

    /// For the cache or the standard output of `anima-daemon key read` only; never logged
    /// (LOG-007).
    #[must_use]
    pub fn expose(&self) -> &[u8] {
        &self.0
    }

    #[must_use]
    pub fn to_base64(&self) -> Zeroizing<String> {
        let mut text = Zeroizing::new(String::with_capacity(
            base64::encoded_len(self.0.len(), true).unwrap_or_default(),
        ));
        STANDARD.encode_string(&*self.0, &mut text);
        text
    }

    /// The value that the standard base64 `text` spells; `None` for text that is not base64 or
    /// a value of a length a key cannot have. Nothing of the text is kept on a failure.
    #[must_use]
    pub fn from_base64(text: &str) -> Option<Self> {
        if text.len() > base64::encoded_len(MAX_VALUE_BYTES, true)? {
            return None;
        }
        let mut bytes = Zeroizing::new(Vec::with_capacity(text.len() / 4 * 3 + 3));
        STANDARD.decode_vec(text, &mut bytes).ok()?;
        Self::new(bytes)
    }
}

fn write_value<S: Serializer>(value: &KeyValue, out: S) -> Result<S::Ok, S::Error> {
    out.serialize_str(&value.to_base64())
}

/// The error never holds the text.
fn read_value<'de, D: Deserializer<'de>>(input: D) -> Result<KeyValue, D::Error> {
    let text = Zeroizing::new(String::deserialize(input)?);
    KeyValue::from_base64(&text).ok_or_else(|| D::Error::custom("not a key value"))
}

#[must_use]
pub fn versions_fit(list: &[KeyVersion]) -> bool {
    let names: BTreeSet<&str> = list.iter().map(|one| one.name.as_str()).collect();
    list.len() <= MAX_KEYS
        && names.len() == list.len()
        && list
            .iter()
            .all(|one| is_key_name(&one.name) && one.version >= 1)
}
