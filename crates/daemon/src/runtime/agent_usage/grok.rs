//! The plan limit of the Grok account of this user (AU-21, R-NEW-groklimits, AIS-022). Once in
//! each read of the accounts (every 15 minutes) the daemon reads the token of the grok.com
//! sign-in in `<grok>/auth.json` and asks the one billing address of Grok with it, as T3 Code asks
//! it. The token stays in memory for that one request and is wiped after it: it goes over HTTPS to
//! that host only, with no proxy and no redirect, and never to the hub, a log line, an error or a
//! file. The key made from the identifier of the account, and its address, leave the machine as
//! for the other programs.

use std::io::{self, Read as _};
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
use std::path::Path;
use std::time::Duration;

use agent_threads::drive::{AccountFacts, Limit, Private};
use chrono::{DateTime, Utc};
use daemon_core::agent_usage::Source;
use daemon_core::agent_usage::grok_billing::{
    BILLING_HOST, BILLING_URL, MAX_BILLING_BYTES, plan_limit,
};
use daemon_core::agent_usage::grok_sign_in::{
    GrokSignIn, GrokToken, MAX_SIGN_IN_BYTES, SIGN_IN_FILE, SignInError,
};
use reqwest::header::{ACCEPT, AUTHORIZATION, HeaderValue, USER_AGENT};
use reqwest::{Client, ClientBuilder, Request, redirect};
use zeroize::Zeroizing;

use crate::config::private_file::{exposed, running_user};
use crate::readers::agent_sessions::open_no_link;
use crate::report;
use crate::sampling::agent_usage::ProgramAccount;

/// The longest wait for the request, the connection and the whole answer.
const ASK_WITHIN: Duration = Duration::from_secs(15);

/// The version of Grok that the request names, as Grok names itself in these headers (measured
/// with Grok 1.0.106 on 2026-12-17; T3 Code sends 1.0.77).
const GROK_VERSION: &str = "1.0.106";

/// Why a read gives no limit. No variant holds a byte of the file, of the token or of the answer.
#[derive(Debug, thiserror::Error)]
pub(super) enum GrokLimitError {
    #[error("Grok is not signed in on this computer")]
    NoSignInFile,
    #[error(
        "the Grok sign-in file is a link, not a regular file of mode 0600 of this user, or too large"
    )]
    Refused,
    #[error(transparent)]
    SignIn(#[from] SignInError),
    #[error("the billing address of Grok did not answer")]
    NoAnswer,
    #[error("the billing address of Grok answered HTTP {0}")]
    Status(u16),
    #[error("the billing answer of Grok is larger than {MAX_BILLING_BYTES} bytes")]
    TooLarge,
    #[error("the billing answer of Grok gives no limit")]
    NoLimit,
}

/// The client of the billing address: HTTPS only, the Mozilla web roots built into the daemon, no proxy, no redirect.
pub(super) fn client_builder() -> ClientBuilder {
    Client::builder()
        .https_only(true)
        .no_proxy()
        .redirect(redirect::Policy::none())
        .timeout(ASK_WITHIN)
}

/// The Grok account of the sign-in in the folder `grok`, with the limit of its plan when the
/// billing address gives it at `now`; `None` when Grok is not signed in with a usable token, so
/// no request is made.
pub(super) async fn account(
    client: &Client,
    grok: &Path,
    now: DateTime<Utc>,
) -> Option<ProgramAccount> {
    let sign_in = match read_sign_in(&grok.join(SIGN_IN_FILE), now) {
        Ok(sign_in) => sign_in,
        // A computer with no Grok sign-in is the usual case, not a failure.
        Err(GrokLimitError::NoSignInFile) => return None,
        Err(error) => {
            report::grok_limit_unread(&error);
            return None;
        }
    };
    let limits = match ask(client, sign_in.token()).await {
        Ok(limit) => vec![limit],
        Err(error) => {
            report::grok_limit_unread(&error);
            Vec::new()
        }
    };
    Some(ProgramAccount {
        source: Source::Grok,
        facts: AccountFacts {
            id: Private::new(sign_in.identifier()),
            name: sign_in
                .address()
                .and_then(|address| Private::new(address.reveal())),
            plan: None,
            limits,
            signed_out: false,
        },
        profile: None,
    })
}

/// The sign-in of the file at `path`: opened with no link followed, and only a regular file of
/// mode 0600 of this user of at most [`MAX_SIGN_IN_BYTES`]. The bytes are wiped after the parse.
pub(super) fn read_sign_in(path: &Path, now: DateTime<Utc>) -> Result<GrokSignIn, GrokLimitError> {
    let file = open_no_link(path).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => GrokLimitError::NoSignInFile,
        _ => GrokLimitError::Refused,
    })?;
    let metadata = file.metadata().map_err(|_| GrokLimitError::Refused)?;
    let mine = running_user()
        .is_ok_and(|user| !exposed(metadata.permissions().mode(), metadata.uid(), user));
    if !mine || metadata.len() > MAX_SIGN_IN_BYTES {
        return Err(GrokLimitError::Refused);
    }
    // One allocation of the whole cap, so that no copy of the bytes is left behind unwiped.
    let cap = usize::try_from(MAX_SIGN_IN_BYTES).unwrap_or(usize::MAX);
    let mut bytes = Zeroizing::new(Vec::with_capacity(cap + 1));
    file.take(MAX_SIGN_IN_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| GrokLimitError::Refused)?;
    if bytes.len() > cap {
        return Err(GrokLimitError::Refused);
    }
    Ok(GrokSignIn::parse(&bytes, now)?)
}

/// The request to [`BILLING_URL`] with the headers of Grok; the token is marked sensitive, so the
/// HTTP stack does not show it.
pub(super) fn billing_request(
    client: &Client,
    token: &GrokToken,
) -> Result<Request, GrokLimitError> {
    let bearer = Zeroizing::new(format!("Bearer {}", token.reveal()));
    let mut authorization = HeaderValue::from_str(&bearer).map_err(|_| GrokLimitError::NoAnswer)?;
    authorization.set_sensitive(true);
    let request = client
        .get(BILLING_URL)
        .header(AUTHORIZATION, authorization)
        .header("x-xai-token-auth", "xai-grok-cli")
        .header("x-grok-client-version", GROK_VERSION)
        .header(USER_AGENT, format!("grok-cli/{GROK_VERSION}"))
        .header(ACCEPT, "application/json")
        .build()
        .map_err(|_| GrokLimitError::NoAnswer)?;
    let fixed = request.url().scheme() == "https" && request.url().host_str() == Some(BILLING_HOST);
    fixed.then_some(request).ok_or(GrokLimitError::NoAnswer)
}

/// The limit of the plan from the billing address. An answer that is not a success, is larger
/// than [`MAX_BILLING_BYTES`] or does not read gives an error with no text of it.
pub(super) async fn ask(client: &Client, token: &GrokToken) -> Result<Limit, GrokLimitError> {
    let request = billing_request(client, token)?;
    let mut answer = client
        .execute(request)
        .await
        .map_err(|_| GrokLimitError::NoAnswer)?;
    if !answer.status().is_success() {
        return Err(GrokLimitError::Status(answer.status().as_u16()));
    }
    let mut body = Vec::new();
    while let Some(chunk) = answer.chunk().await.map_err(|_| GrokLimitError::NoAnswer)? {
        if body.len() + chunk.len() > MAX_BILLING_BYTES {
            return Err(GrokLimitError::TooLarge);
        }
        body.extend_from_slice(&chunk);
    }
    let limit = plan_limit(&body).ok_or(GrokLimitError::NoLimit)?;
    Ok(Limit {
        window: limit.window,
        used_percent: limit.used_percent,
        resets_at: limit.resets_at.map(|at| at.timestamp()),
        reached: limit.reached,
    })
}
