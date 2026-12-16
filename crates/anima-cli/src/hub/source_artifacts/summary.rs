//! Operator-only A2s read. Validate the narrow response before handing it to any formatter.
use super::{Hub, MAX_ARCHIVE_BYTES, valid_digest};
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct Summary {
    pub status: String,
    pub source: String,
    pub target: String,
    pub selected_digest: String,
    pub archive_bytes: String,
}

impl Summary {
    fn matches(&self, target: &str) -> bool {
        self.status == "retained-bytes-verified"
            && self.source == "unproven"
            && self.target == target
            && valid_digest(&self.selected_digest)
            && self.archive_bytes.parse::<u64>().is_ok_and(|length| {
                (1..=MAX_ARCHIVE_BYTES).contains(&length)
                    && length.to_string() == self.archive_bytes
            })
    }
}

impl Hub {
    pub(crate) async fn retained_summary(
        &self,
        input: &serde_json::Value,
        target: &str,
    ) -> Option<Summary> {
        let url = self.transfer_url("/builds/v1/retained-summary");
        let response = self
            .transfer_request(self.http.post(url))
            .ok()?
            .timeout(Duration::from_secs(35))
            .header("Content-Type", "application/json")
            .body(serde_json::to_vec(input).ok()?)
            .send()
            .await
            .ok()?;
        if response.status() != reqwest::StatusCode::OK
            || response.headers().get("cache-control")? != "private, no-store"
            || response.headers().get("content-type")? != "application/json"
        {
            return None;
        }
        let result: Summary = self.image_answer(response).await.ok()?;
        result.matches(target).then_some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[tokio::test]
    async fn a2s_caps_even_well_formed_padded_answers() {
        let hub = Hub::new(
            crate::hub::Origin::parse("http://127.0.0.1:8080").unwrap(),
            None,
        )
        .unwrap();
        let read = |limit| {
            let mut body =
                json!({"status":"retained-bytes-verified","source":"unproven","archiveBytes":"7",
                "selectedDigest":format!("sha256:{}","ab".repeat(32)),"target":"linux/amd64"})
                .to_string()
                .into_bytes();
            body.resize(limit, b' ');
            hub.image_answer::<Summary>(reqwest::Response::from(hyper::Response::new(body)))
        };
        assert!(read(64 * 1024).await.unwrap().matches("linux/amd64"));
        assert!(read(64 * 1024 + 1).await.is_err());
    }

    #[test]
    fn a2s_rejects_untrusted_or_expanded_metadata() {
        let value = json!({"status":"retained-bytes-verified","source":"unproven","archiveBytes":"8589934592",
            "selectedDigest":format!("sha256:{}","ab".repeat(32)),"target":"linux/amd64"});
        let check =
            |v| serde_json::from_value::<Summary>(v).is_ok_and(|s| s.matches("linux/amd64"));
        assert!(check(value.clone()));
        for (field, wrong) in [
            ("source", "verified"),
            ("status", "ready"),
            ("archiveBytes", "8589934593"),
            ("archiveBytes", "0"),
            ("archiveBytes", "0005"),
            ("target", "linux/arm64"),
            ("selectedDigest", "sha256:short"),
            ("url", "unknown"),
        ] {
            let mut changed = value.clone();
            changed[field] = json!(wrong);
            assert!(!check(changed));
        }
    }
}
