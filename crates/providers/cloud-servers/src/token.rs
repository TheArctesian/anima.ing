//! An access token of an hour for the credentials of an account (OAuth 2.0): Azure and Google.

use serde::Deserialize;
use zeroize::Zeroizing;

use crate::{
    Call, Caller, Method, ProviderError,
    rest::{decoded, escaped},
};

#[derive(Deserialize)]
struct Granted {
    access_token: Zeroizing<String>,
}

/// Asks `url` with the `fields` of a form.
pub async fn granted(
    caller: &dyn Caller,
    url: String,
    fields: &[(&str, &str)],
) -> Result<Zeroizing<String>, ProviderError> {
    let form: Vec<String> = (fields.iter())
        .map(|(name, value)| format!("{name}={}", escaped(value)))
        .collect();
    let call = Call::new(Method::Post, url)
        .header("accept", "application/json")
        .body(
            "application/x-www-form-urlencoded",
            form.join("&").into_bytes(),
        );
    let answer = (caller.send(call).await).map_err(|_| ProviderError::Unavailable)?;
    match answer.status {
        200..300 => Ok(decoded::<Granted>(&answer)?.access_token),
        // A wrong secret, a deleted key and an unknown account are each a 400 or a 401.
        400 | 401 => Err(ProviderError::SignIn),
        status => Err(ProviderError::of(status, None)),
    }
}
