//! Keep the signing key with the reporting credential in the account's secure store.
//! Older credentials have no key and continue to send ordinary metrics.
use base64::{Engine as _, engine::general_purpose::STANDARD};
use chrono::{DateTime, Utc};
use daemon_core::{
    device_key::{FileKey, HEADER, Header, Proof, Request, Subject},
    wire::{Enrolled, EnrolmentCode, KeyAlgorithm, KeyKind, KeyOffer},
};
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize as _, Zeroizing};

#[derive(Serialize, Deserialize)]
pub(super) struct Credential {
    #[serde(flatten)]
    pub enrolled: Enrolled,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    key: Option<String>,
}

impl Drop for Credential {
    fn drop(&mut self) {
        self.key.zeroize();
    }
}

impl Credential {
    pub(super) fn new(enrolled: Enrolled, key: &FileKey) -> Self {
        let key = enrolled.hub.map(|_| STANDARD.encode(key.pkcs8()));
        Self { enrolled, key }
    }

    pub(super) fn push(
        &self,
        mut request: reqwest::RequestBuilder,
        body: Vec<u8>,
        time: DateTime<Utc>,
    ) -> Option<reqwest::RequestBuilder> {
        if let Some(encoded) = &self.key {
            let bytes = Zeroizing::new(STANDARD.decode(encoded).ok()?);
            let key = FileKey::from_pkcs8(&bytes)?;
            let mut nonce = [0; 16];
            getrandom::fill(&mut nonce).ok()?;
            let message = Request {
                hub: self.enrolled.hub?,
                method: "POST",
                path: "/daemon/v1/push",
                device: self.enrolled.device,
                time,
                nonce: &Header::nonce_text(nonce),
                subject: Subject::Body(&body),
            };
            let signed = key.sign(&message.text())?;
            let header = Header::new(key.public().id(), time, nonce, signed);
            request = request
                .header(HEADER, header.render())
                .header("x-anima-location-network", "1");
        }
        Some(
            request
                .header("content-type", "application/json")
                .body(body),
        )
    }
}

impl std::ops::Deref for Credential {
    type Target = Enrolled;
    fn deref(&self) -> &Self::Target {
        &self.enrolled
    }
}

pub(super) fn offer(key: &FileKey, code: &EnrolmentCode) -> Option<KeyOffer> {
    let text = Zeroizing::new(
        Proof::Enrol {
            code: code.expose(),
        }
        .text(),
    );
    Some(KeyOffer {
        algorithm: KeyAlgorithm::Es256,
        kind: KeyKind::File,
        public: key.public(),
        proof: key.sign(&text)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use daemon_core::wire::DaemonToken;
    use uuid::Uuid;

    #[test]
    fn mobile_map_signatures_bind_the_exact_batch_and_keep_old_credentials_readable() {
        let now = Utc::now();
        let hub = Uuid::from_u128(42);
        let enrolled = Enrolled {
            device: Uuid::from_u128(17),
            device_name: "fixture".to_owned(),
            token: DaemonToken::from_random([4; 32]),
            expires_at: now,
            hub: Some(hub),
        };
        let old = serde_json::to_vec(&enrolled).unwrap();
        assert!(
            serde_json::from_slice::<Credential>(&old)
                .unwrap()
                .key
                .is_none()
        );
        let key = FileKey::generate().unwrap();
        let code = EnrolmentCode::from_random([6; 16]);
        assert!(offer(&key, &code).unwrap().proves(&Proof::Enrol {
            code: code.expose()
        }));
        let encoded = serde_json::to_vec(&Credential::new(enrolled, &key)).unwrap();
        let saved: Credential = serde_json::from_slice(&encoded).unwrap();
        let request = reqwest::Client::new().post("http://localhost/daemon/v1/push");
        let sent = saved
            .push(request, b"{}".to_vec(), now)
            .unwrap()
            .build()
            .unwrap();
        let header = Header::parse(sent.headers()[HEADER].to_str().unwrap()).unwrap();
        let signed = Request {
            hub,
            method: "POST",
            path: "/daemon/v1/push",
            device: saved.device,
            time: header.time,
            nonce: &header.nonce,
            subject: Subject::Body(b"{}"),
        };
        assert!(key.public().verifies(&signed.text(), &header.signature));
        let changed = Request {
            hub: Uuid::nil(),
            ..signed
        };
        assert!(!key.public().verifies(&changed.text(), &header.signature));
    }
}
