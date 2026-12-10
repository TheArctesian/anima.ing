//! The download of an install script (K12 Section 6; TH198 finding 7): `https` only, no redirect
//! followed or requested, a time limit and a size limit.

use std::time::Duration;

use super::{Cause, LARGEST_SCRIPT};

/// The longest download of a script, its body included.
pub const DOWNLOAD_LIMIT: Duration = Duration::from_secs(60);

/// The client of the downloads: `https` only, no redirect followed, and a time limit for the
/// whole download.
///
/// # Errors
/// The TLS backend cannot be set up.
pub fn client() -> reqwest::Result<reqwest::Client> {
    client_builder().https_only(true).build()
}

/// The settings of [`client`] without the rule of `https`: no redirect followed, and the time
/// limits. The tests of the install use it on the loopback.
pub fn client_builder() -> reqwest::ClientBuilder {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(DOWNLOAD_LIMIT)
        .connect_timeout(Duration::from_secs(10))
}

/// The body at `source`, at most [`LARGEST_SCRIPT`] bytes. An answer of `3xx`, or one from an
/// address that is not `source`, is refused before a byte of its body is read.
pub(super) async fn download(http: &reqwest::Client, source: &str) -> Result<Vec<u8>, Cause> {
    let response = http.get(source).send().await.map_err(|_| Cause::Download)?;
    if response.status().is_redirection() || response.url().as_str() != source {
        return Err(Cause::Download);
    }
    let mut response = response.error_for_status().map_err(|_| Cause::Download)?;
    if response
        .content_length()
        .is_some_and(|length| length > LARGEST_SCRIPT as u64)
    {
        return Err(Cause::TooLarge);
    }
    let mut script = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| Cause::Download)? {
        if script.len() + chunk.len() > LARGEST_SCRIPT {
            return Err(Cause::TooLarge);
        }
        script.extend_from_slice(&chunk);
    }
    Ok(script)
}
