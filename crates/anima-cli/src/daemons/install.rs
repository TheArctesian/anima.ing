//! Enrol this computer without exposing either enrolment credential.
use crate::{
    auth::hosted,
    failure::Failure,
    hub::{Hub, HubError, account::Purpose},
    invocation::Invocation,
};
use graphql_client::GraphQLQuery;
use std::{io::IsTerminal as _, path::PathBuf, process::Stdio, time::Duration};
use tokio::{io::AsyncWriteExt as _, process::Command};
use zeroize::Zeroizing;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/daemons/install.graphql"
)]
struct LocalComputerInstall;
#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/daemons/install.graphql"
)]
struct LocalComputerEnrolment;

#[derive(Debug, clap::Args)]
pub struct InstallArgs {
    /// Add this computer with a QR code that you scan and approve on your phone. It does not sign
    /// the command line in.
    #[arg(long, conflicts_with_all = ["hub", "context"])]
    hosted: bool,
    /// The name of this computer: the one used for browser approval, when it was approved before.
    #[arg(long)]
    computer: Option<String>,
    /// Do not set this computer up to host applications.
    #[arg(long)]
    no_hosting: bool,
}

impl InstallArgs {
    /// # Errors
    /// A missing private link, a refused enrolment, or a failed user service installation.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let os = match std::env::consts::OS {
            "linux" => local_computer_enrolment::OperatingSystem::LINUX,
            "macos" => local_computer_enrolment::OperatingSystem::MACOS,
            _ => return Err(failed("Standalone daemon setup supports Linux and macOS.")),
        };
        let name = self
            .computer
            .unwrap_or_else(|| whoami::hostname().unwrap_or_else(|_| "This computer".to_owned()));
        let (hub, claim) = if self.hosted {
            by_scan(invocation, &name).await?
        } else {
            by_session(invocation, name).await?
        };
        enrol(&hub, claim, os).await?;
        invocation
            .output
            .done("This computer is enrolled. Its daemon is installed as a user service.");
        if !self.no_hosting && std::io::stdin().is_terminal() {
            set_up_hosting(invocation).await;
        }
        Ok(())
    }
}

/// The person approves on another device; the claim adds this computer and does no more (HM-T70).
async fn by_scan(invocation: &Invocation, name: &str) -> Result<(Hub, Zeroizing<String>), Failure> {
    let (origin, access) = hosted::approved(invocation, name, Purpose::Computer, |started| {
        hosted::show_scan(invocation, name, started)
    })
    .await?;
    Ok((
        Hub::new(origin, None)?,
        Zeroizing::new(access.claim.clone()),
    ))
}

/// The session of the command line on this computer makes the claim.
async fn by_session(
    invocation: &Invocation,
    name: String,
) -> Result<(Hub, Zeroizing<String>), Failure> {
    let hub = invocation.hub()?;
    if hub.origin().socket_path().is_none() {
        return Err(failed(
            "Run anima daemon install --hosted to add this computer with your phone.",
        ));
    }
    let setup = hub
        .run::<LocalComputerInstall>(local_computer_install::Variables { name })
        .await?
        .create_computer_install;
    let claim = Zeroizing::new(setup.claim);
    if setup.invite.is_some() {
        return Err(failed(
            "That name is not this computer's existing private link. Use its original name.",
        ));
    }
    Ok((hub, claim))
}

async fn enrol(
    hub: &Hub,
    claim: Zeroizing<String>,
    os: local_computer_enrolment::OperatingSystem,
) -> Result<(), Failure> {
    let mut request = LocalComputerEnrolment::build_query(local_computer_enrolment::Variables {
        claim: claim.to_string(),
        os,
    });
    let answer = hub
        .send::<_, local_computer_enrolment::ResponseData>(&request)
        .await;
    zeroize::Zeroize::zeroize(&mut request.variables.claim);
    let code = Zeroizing::new(answer?.claim_computer_enrolment.code);
    let origin = hub.origin().as_text();
    run_daemon(&["enrol", "--hub", &origin, "-"], Some(&code)).await?;
    run_daemon(&["install", "--no-hosting"], None).await
}

/// The daemon asks its question in this terminal. The computer is a device already, so a refusal or
/// a failure here is not one of the enrolment.
async fn set_up_hosting(invocation: &Invocation) {
    let set_up = match program() {
        Ok(program) => Command::new(program)
            .args(["applications", "setup"])
            .status()
            .await
            .is_ok_and(|status| status.success()),
        Err(_) => false,
    };
    if !set_up {
        invocation.output.note(
            "This computer does not host applications yet. Run `anima-daemon applications on` to try again.",
        );
    }
}

/// The daemon program of the same release bundle.
pub(crate) fn program() -> Result<PathBuf, Failure> {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|parent| parent.join("anima-daemon")))
        .filter(|path| path.is_file())
        .ok_or_else(|| failed("Install the Anima release bundle on this computer first."))
}

async fn run_daemon(args: &[&str], input: Option<&str>) -> Result<(), Failure> {
    let mut child = Command::new(program()?)
        .args(args)
        .kill_on_drop(true)
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| failed("The daemon could not start."))?;
    if let Some(input) = input {
        let mut stdin = child.stdin.take().ok_or(HubError::Setup)?;
        stdin
            .write_all(input.as_bytes())
            .await
            .map_err(|_| failed("The daemon could not read the enrolment."))?;
        stdin
            .write_all(b"\n")
            .await
            .map_err(|_| failed("The daemon could not read the enrolment."))?;
    }
    let result = tokio::time::timeout(Duration::from_secs(45), child.wait())
        .await
        .map_err(|_| failed("The daemon setup timed out."))?
        .map_err(|_| failed("The daemon setup failed."))?;
    if !result.success() {
        return Err(failed(
            "The daemon refused setup. Check the user service manager and retry.",
        ));
    }
    Ok(())
}
fn failed(message: &str) -> Failure {
    Failure::Usage {
        message: message.to_owned(),
        hint: None,
    }
}
