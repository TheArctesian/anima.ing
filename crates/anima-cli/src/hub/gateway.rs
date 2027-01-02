//! The gateway routes of the hub, which carry a request for a cloud model (MGW-001). The answer
//! is a stream that the caller reads.

use std::time::Duration;

use bytes::Bytes;
use reqwest::header::{ACCEPT_ENCODING, CONTENT_TYPE, HeaderMap};

use super::{Hub, HubError};

/// Longer than the hub gives to one request. The caller has its own limits for silence.
const WHOLE: Duration = Duration::from_mins(90);

impl Hub {
    /// Sends `body`, or asks for the list of the cloud models with no body.
    ///
    /// # Errors
    /// [`HubError`] when no answer starts. A refusal is an answer.
    pub(crate) async fn gateway(
        &self,
        path: &str,
        headers: HeaderMap,
        body: Option<Bytes>,
    ) -> Result<reqwest::Response, HubError> {
        let url = self.transfer_url(&format!("/gateway{path}"));
        let request = match body {
            Some(body) => (self.http.post(url))
                .header(CONTENT_TYPE, "application/json")
                .body(body),
            None => self.http.get(url),
        };
        self.transfer_request(request)?
            .headers(headers)
            .header(ACCEPT_ENCODING, "identity")
            .timeout(WHOLE)
            .send()
            .await
            .map_err(|error| self.unreachable(&error))
    }
}
