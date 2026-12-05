//! The messages of the key of a device (K8 Section 12; K10 Section 15). The rules of the key
//! itself are in [`crate::device_key`].

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _};
use uuid::Uuid;

use crate::device_key::{Proof, PublicKey, Signature};

/// The one algorithm of a device key (K10 Section 15.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeyAlgorithm {
    #[serde(rename = "ES256")]
    Es256,
}

/// Where the machine says it keeps the key; the hub cannot prove it (K10 Section 15.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KeyKind {
    Hardware,
    File,
}

impl KeyKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Hardware => "hardware",
            Self::File => "file",
        }
    }
}

/// The member `key` of the enrolment, the renewal and `POST /daemon/v1/device-key`: the public
/// part and the proof that the sender holds the private part.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyOffer {
    pub algorithm: KeyAlgorithm,
    #[serde(serialize_with = "write_public", deserialize_with = "read_public")]
    pub public: PublicKey,
    pub kind: KeyKind,
    #[serde(
        serialize_with = "write_signature",
        deserialize_with = "read_signature"
    )]
    pub proof: Signature,
}

impl KeyOffer {
    /// Whether `proof` is the text that the key signed.
    #[must_use]
    pub fn proves(&self, proof: &Proof<'_>) -> bool {
        self.public.verifies(&proof.text(), &self.proof)
    }
}

/// `POST /daemon/v1/device-key` (K8 Section 12).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceKeyRequest {
    pub device: Uuid,
    pub key: KeyOffer,
}

/// The state of a key that the hub gives back to the daemon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KeyState {
    Waiting,
    Confirmed,
}

/// The answer to `POST /daemon/v1/device-key`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceKeyState {
    pub hub: Uuid,
    pub state: KeyState,
}

fn write_public<S: Serializer>(key: &PublicKey, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&key.encode())
}

fn read_public<'de, D: Deserializer<'de>>(deserializer: D) -> Result<PublicKey, D::Error> {
    let text = String::deserialize(deserializer)?;
    PublicKey::decode(&text).ok_or_else(|| D::Error::custom("not a P-256 public key"))
}

fn write_signature<S: Serializer>(sig: &Signature, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&sig.encode())
}

fn read_signature<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Signature, D::Error> {
    let text = String::deserialize(deserializer)?;
    Signature::decode(&text).ok_or_else(|| D::Error::custom("not an ES256 signature"))
}
