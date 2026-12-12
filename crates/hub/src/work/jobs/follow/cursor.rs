use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use hmac::{Hmac, KeyInit as _, Mac as _};
use sha2::Sha256;
use uuid::Uuid;
use zeroize::Zeroizing;

use super::{Holder, Owner, Receipt};

const VERSION: u8 = 1;
const PROOF_BYTES: usize = 41;
const TEXT_BYTES: usize = 55;

pub(super) struct Cursors(Zeroizing<[u8; 32]>);

pub(super) struct Binding<'a> {
    pub(super) receipt: &'a Receipt,
    pub(super) owner: Owner,
    pub(super) generation: Uuid,
    pub(super) holder: &'a Holder,
}

impl Default for Cursors {
    fn default() -> Self {
        Self(Zeroizing::new(rand::random()))
    }
}

impl Cursors {
    pub(super) fn make(&self, binding: &Binding<'_>, next: u64) -> String {
        let mut bytes = [0; PROOF_BYTES];
        bytes[0] = VERSION;
        bytes[1..9].copy_from_slice(&next.to_be_bytes());
        let mut mac = self.auth(binding);
        mac.update(&bytes[..9]);
        bytes[9..].copy_from_slice(&mac.finalize().into_bytes());
        URL_SAFE_NO_PAD.encode(bytes)
    }

    pub(super) fn open(&self, binding: &Binding<'_>, cursor: &str) -> Option<u64> {
        if cursor.len() != TEXT_BYTES {
            return None;
        }
        let mut bytes = [0; PROOF_BYTES + 1];
        if URL_SAFE_NO_PAD.decode_slice(cursor, &mut bytes).ok()? != PROOF_BYTES
            || bytes[0] != VERSION
        {
            return None;
        }
        let mut mac = self.auth(binding);
        mac.update(&bytes[..9]);
        mac.verify_slice(&bytes[9..PROOF_BYTES]).ok()?;
        Some(u64::from_be_bytes(bytes[1..9].try_into().ok()?))
    }

    fn auth(&self, binding: &Binding<'_>) -> Hmac<Sha256> {
        let mut mac = Hmac::<Sha256>::new_from_slice(self.0.as_slice()).expect("HMAC key");
        mac.update(b"anima:hosting:container-follow:v1\0");
        let receipt = binding.receipt;
        mac.update(receipt.id.as_bytes());
        mac.update(binding.generation.as_bytes());
        mac.update(Uuid::from(receipt.device).as_bytes());
        mac.update(receipt.container.as_bytes());
        mac.update(Uuid::from(binding.owner.operator).as_bytes());
        mac.update(Uuid::from(binding.owner.token).as_bytes());
        mac.update(
            Uuid::from(binding.owner.parent.unwrap_or_else(|| Uuid::nil().into())).as_bytes(),
        );
        mac.update(&receipt.expires.timestamp_millis().to_be_bytes());
        mac.update(&binding.holder.attempt.to_be_bytes());
        mac.update(binding.holder.enrollment.authenticator());
        mac.update(binding.holder.signer.as_str().as_bytes());
        mac
    }
}
