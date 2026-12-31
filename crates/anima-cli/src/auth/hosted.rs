//! The approval of this computer at the account site, and what the command line does with it.
use super::{
    device,
    login::SignedIn,
    remote_link::{Joining, RemoteLink},
};
use crate::hub::scalars::DateTime;
use crate::{
    failure::Failure,
    hub::{
        Hub, HubError, Origin, Token,
        account::{self, Access, Polled, Purpose, Started},
    },
    invocation::Invocation,
    output::{Phrase, Tone},
};
use graphql_client::GraphQLQuery;
use std::time::Duration;
use tokio::time::Instant;
use zeroize::Zeroizing;

#[derive(GraphQLQuery)]
#[graphql(schema_path = "schema.graphql", query_path = "src/auth/hosted.graphql")]
struct ClaimCommandLineToken;

const PAGE: &str = "https://anima.ing/device";
const EXPIRED: &str = "The code expired. Run the same command again.";

/// Waits for the person to approve this computer for `purpose`. The claim in the answer is of that
/// kind only, and the link is ready to join their hub.
pub(crate) async fn approved(
    invocation: &Invocation,
    computer: &str,
    purpose: Purpose,
    show: impl FnOnce(&Started) -> Result<(), Failure>,
) -> Result<(RemoteLink, Access), Failure> {
    let link = RemoteLink::prepare(invocation.config_dir()?).await?;
    let mut started = account::start(computer, purpose).await?;
    let code = Zeroizing::new(std::mem::take(&mut started.device_code));
    if started.verification_uri != PAGE {
        return Err(HubError::Malformed { status: 200 }.into());
    }
    show(&started)?;
    let access = wait(started.interval, async || account::poll(&code).await).await?;
    Ok((link, access))
}

/// What this computer joins with after the approval.
pub(crate) fn joining(access: &Access, again: bool) -> Joining<'_> {
    Joining {
        invite: access.invite.as_deref(),
        hub: Some(&access.hub),
        again,
    }
}

/// Shows the QR code that a phone scans, with the page and the code for a person who cannot scan.
pub(crate) fn show_scan(
    invocation: &Invocation,
    computer: &str,
    started: &Started,
) -> Result<(), Failure> {
    let output = invocation.output;
    let code = started.user_code.as_str();
    let scanned = started.verification_uri_complete.as_deref();
    if scanned.is_some_and(|address| address != format!("{PAGE}?code={code}")) {
        return Err(HubError::Malformed { status: 200 }.into());
    }
    if scanned.is_some_and(|address| output.qr(address)) {
        output.message(
            Phrase::from("Scan this with your phone to add ")
                .with(computer, Tone::Strong)
                .plain(" to Anima."),
        );
    }
    output.message(
        Phrase::from("Open ")
            .with(PAGE, Tone::Link)
            .plain(" in any browser and enter ")
            .with(code, Tone::Selected)
            .plain(". The code expires in ten minutes."),
    );
    output.waiting("Waiting for your approval.");
    Ok(())
}

pub(super) async fn sign_in(
    invocation: &Invocation,
    web: bool,
    computer: &str,
) -> Result<(Origin, SignedIn), Failure> {
    let (link, access) = approved(invocation, computer, Purpose::CommandLine, |started| {
        device::show_code(
            invocation,
            web,
            &started.user_code,
            &started.verification_uri,
        )
    })
    .await?;
    let origin = link.connect(&joining(&access, false)).await?;
    let hub = Hub::new(origin.clone(), None)?;
    let mut request = ClaimCommandLineToken::build_query(claim_command_line_token::Variables {
        claim: access.claim.clone(),
    });
    let result = hub
        .send::<_, claim_command_line_token::ResponseData>(&request)
        .await;
    zeroize::Zeroize::zeroize(&mut request.variables.claim);
    let answer = result?.claim_command_line_token;
    let token =
        Token::new(Zeroizing::new(answer.token)).ok_or(HubError::Malformed { status: 200 })?;
    Ok((
        origin,
        SignedIn {
            token,
            username: answer.operator.username,
        },
    ))
}

/// Asks until the person answers or the code ends. A request that the network or the site fails is
/// asked again: the code still works.
async fn wait(
    initial: u64,
    mut poll: impl AsyncFnMut() -> Result<Polled, HubError>,
) -> Result<Access, Failure> {
    let deadline = Instant::now() + Duration::from_secs(600);
    let mut interval = initial;
    loop {
        if !(5..=600).contains(&interval)
            || Instant::now() + Duration::from_secs(interval) >= deadline
        {
            return Err(device::ended(EXPIRED));
        }
        tokio::time::sleep(Duration::from_secs(interval)).await;
        let answer = match poll().await {
            Err(error) if error.may_pass() => continue,
            answer => answer?,
        };
        interval = interval.max(answer.interval);
        match answer.status.as_str() {
            "WAITING" | "SLOW_DOWN" => {}
            "DENIED" => return Err(device::ended("The approval was denied.")),
            "EXPIRED" => return Err(device::ended(EXPIRED)),
            "APPROVED" => {
                return answer
                    .access
                    .ok_or_else(|| HubError::Malformed { status: 200 }.into());
            }
            _ => return Err(HubError::Malformed { status: 200 }.into()),
        }
    }
}

#[cfg(test)]
mod tests;
