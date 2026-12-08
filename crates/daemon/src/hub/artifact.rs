use super::{Answer, Body, Cause, HubClient, answer, body, cause};
use daemon_core::{
    artifact::{self, Offer, Receipt},
    source_jobs::Request,
    wire::DaemonToken,
};
use futures_util::TryStreamExt as _;
use http_body_util::StreamBody;
use hyper::{
    body::Frame,
    header::{AUTHORIZATION, CONTENT_LENGTH, CONTENT_TYPE, HOST, HeaderMap, HeaderValue},
};
use std::time::Duration;

impl HubClient {
    pub(crate) async fn upload_artifact(
        &self,
        token: &DaemonToken,
        request: &Request,
        offer: &Offer,
    ) -> Answer<Receipt> {
        let allowed = self.local.as_ref().map_or_else(
            || self.base.scheme() == "https",
            super::unix::Local::is_bound,
        );
        if !allowed {
            return Answer::Failed(Cause::Unreadable);
        }
        tokio::time::timeout(
            Duration::from_mins(30),
            self.upload_source(token, request, offer),
        )
        .await
        .unwrap_or(Answer::Failed(Cause::Timeout))
    }

    async fn upload_source(
        &self,
        token: &DaemonToken,
        request: &Request,
        offer: &Offer,
    ) -> Answer<Receipt> {
        let Some(headers) = headers(offer) else {
            return Answer::Failed(Cause::Unreadable);
        };
        let Ok(stream) = crate::source_artifact::export(request, offer).await else {
            return Answer::Failed(Cause::Unreadable);
        };
        if let Some(local) = &self.local {
            let upload = hyper::Request::post(artifact::ROUTE)
                .header(HOST, "127.0.0.1")
                .header(AUTHORIZATION, format!("Bearer {}", token.expose()))
                .body(StreamBody::new(stream.map_ok(Frame::data)));
            let Ok(mut upload) = upload else {
                return Answer::Failed(Cause::Unreadable);
            };
            upload.headers_mut().extend(headers);
            return local
                .send(upload, (&[200], body::LIMIT - 1), |_, bytes| {
                    receipt(bytes, request, offer)
                })
                .await;
        }
        let Ok(url) = self.base.join(artifact::ROUTE) else {
            return Answer::Failed(Cause::Unreadable);
        };
        let sent = self
            .http
            .post(url)
            .timeout(Duration::from_mins(30))
            .bearer_auth(token.expose())
            .headers(headers)
            .body(reqwest::Body::wrap_stream(stream))
            .send()
            .await;
        match sent {
            Ok(response) => read(response, request, offer).await,
            Err(error) => Answer::Failed(cause(&error)),
        }
    }
}

fn headers(offer: &Offer) -> Option<HeaderMap> {
    let mut headers = HeaderMap::new();
    headers.insert(
        CONTENT_TYPE,
        HeaderValue::from_static("application/octet-stream"),
    );
    headers.insert(CONTENT_LENGTH, HeaderValue::from(offer.bytes));
    headers.insert(artifact::JOB, offer.job.to_string().parse().ok()?);
    headers.insert(artifact::ATTEMPT, HeaderValue::from(offer.attempt));
    headers.insert(artifact::BYTES, HeaderValue::from(offer.bytes));
    headers.insert(artifact::ARCHIVE, offer.archive_digest.parse().ok()?);
    headers.insert(artifact::MANIFEST, offer.manifest_digest.parse().ok()?);
    Some(headers)
}

async fn read(
    mut response: reqwest::Response,
    request: &Request,
    offer: &Offer,
) -> Answer<Receipt> {
    let status = response.status().as_u16();
    let mut body = Body::new();
    loop {
        match response.chunk().await {
            Ok(None) => break,
            Ok(Some(chunk)) => {
                body.add(&chunk);
                if body.is_full() {
                    return Answer::Failed(Cause::Unreadable);
                }
            }
            Err(error) => return Answer::Failed(cause(&error)),
        }
    }
    answer(status, body.bytes(), 200, |body| {
        receipt(body, request, offer)
    })
}

fn receipt(body: &[u8], request: &Request, offer: &Offer) -> Option<Receipt> {
    let receipt: Receipt = serde_json::from_slice(body).ok()?;
    (receipt.valid() && receipt.device == request.device && receipt.artifact == *offer)
        .then_some(receipt)
}

#[cfg(test)]
mod tests;
