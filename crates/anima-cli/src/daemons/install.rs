//! Enrol this computer without exposing either enrolment credential.
use crate::{
    auth::{
        hosted,
        remote_link::{self, Joining, RemoteLink},
    },
    environment::INSTALL_CODE,
    failure::Failure,
    hub::{Hub, HubError, Origin, account::Purpose},
    invocation::Invocation,
    link::install::opened,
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
    #[command(flatten)]
    consent: Consent,
}

/// What the person allows beyond adding the computer.
#[derive(Debug, clap::Args)]
struct Consent {
    /// Do not let Anima start Claude Code and Codex sessions on this computer.
    #[arg(long)]
    no_remote_code: bool,
    /// Move this computer here from the hub that it reports to now, or add it again after it was
    /// removed in Anima.
    #[arg(long = "move")]
    moves: bool,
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
        let (hub, claim) = self.admitted(invocation).await?;
        enrol(&hub, claim, os, !self.consent.no_remote_code).await?;
        invocation
            .output
            .done("This computer is enrolled. Its daemon is installed as a user service.");
        if !self.no_hosting && std::io::stdin().is_terminal() {
            set_up_hosting(invocation).await;
        }
        Ok(())
    }

    /// The hub, and its claim for this computer: with the install code of the environment, with an
    /// approval on another device, or with the session of the command line.
    async fn admitted(&self, invocation: &Invocation) -> Result<(Hub, Zeroizing<String>), Failure> {
        let moves = self.consent.moves;
        let code = invocation.install_code();
        if code.is_none() && !self.hosted {
            let hub = invocation.hub()?;
            may_enrol(hub.origin(), enrolled_at().await?.as_deref(), moves)?;
            return by_session(hub, self.name()).await;
        }
        let here = remote_link::origin(invocation.config_dir()?)?;
        may_enrol(&here, enrolled_at().await?.as_deref(), moves)?;
        if let Some(code) = code {
            if self.computer.is_some() {
                return Err(failed(
                    "The install code has the name of the computer already. Leave out --computer.",
                ));
            }
            if !self.consent.no_remote_code {
                invocation.output.message(REMOTE_CODE);
            }
            return by_code(invocation, code, moves).await;
        }
        if !self.consent.no_remote_code {
            invocation.output.message(REMOTE_CODE);
            invocation.output.message(NO_REMOTE_CODE);
        }
        by_scan(invocation, &self.name(), moves).await
    }

    fn name(&self) -> String {
        self.computer
            .clone()
            .unwrap_or_else(|| whoami::hostname().unwrap_or_else(|_| "This computer".to_owned()))
    }
}

/// What the daemon turns on at a first enrolment, said before the person approves it (THR-129).
const REMOTE_CODE: &str = "Anima will also be able to start supervised Claude Code and Codex sessions on this computer, in a private folder of their own.";
const NO_REMOTE_CODE: &str =
    "To leave that out, stop now and run the same command with --no-remote-code.";

/// An enrolment replaces the one before it, so a computer of another hub is moved only when the
/// person says so.
fn may_enrol(here: &Origin, enrolled_at: Option<&str>, moves: bool) -> Result<(), Failure> {
    match enrolled_at {
        Some(hub) if !moves && hub != here.as_text() => Err(failed(&format!(
            "This computer reports to {hub} already, so nothing was changed. To move it from there, run the same command with --move."
        ))),
        _ => Ok(()),
    }
}

/// The hub that the daemon of this computer reports to now.
async fn enrolled_at() -> Result<Option<String>, Failure> {
    let answer = Command::new(program()?)
        .arg("hub")
        .env_remove(INSTALL_CODE)
        .stdin(Stdio::null())
        .output()
        .await
        .ok()
        .filter(|answer| answer.status.success())
        .and_then(|answer| String::from_utf8(answer.stdout).ok())
        .ok_or_else(|| failed("The enrolment of this computer could not be read."))?;
    Ok(Some(answer.trim().to_owned()).filter(|hub| !hub.is_empty()))
}

/// A person who is signed in made the code in Anima, so nobody signs in or approves here (HM-T70).
async fn by_code(
    invocation: &Invocation,
    code: &str,
    again: bool,
) -> Result<(Hub, Zeroizing<String>), Failure> {
    let (claim, invite) = opened(code).ok_or_else(|| {
        failed("ANIMA_INSTALL_CODE is not an install code. Copy the whole command from Anima.")
    })?;
    let link = RemoteLink::prepare(invocation.config_dir()?).await?;
    let origin = link
        .connect(&Joining {
            invite,
            hub: None,
            again,
        })
        .await?;
    Ok((Hub::new(origin, None)?, Zeroizing::new(claim.to_owned())))
}

/// The person approves on another device; the claim adds this computer and does no more (HM-T70).
async fn by_scan(
    invocation: &Invocation,
    name: &str,
    moves: bool,
) -> Result<(Hub, Zeroizing<String>), Failure> {
    let (link, access) = hosted::approved(invocation, name, Purpose::Computer, |started| {
        hosted::show_scan(invocation, name, started)
    })
    .await?;
    let origin = link.connect(&hosted::joining(&access, moves)).await?;
    Ok((
        Hub::new(origin, None)?,
        Zeroizing::new(access.claim.clone()),
    ))
}

/// The session of the command line on this computer makes the claim.
async fn by_session(hub: Hub, name: String) -> Result<(Hub, Zeroizing<String>), Failure> {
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
    remote_code: bool,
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
    let mut args = vec!["enrol", "--hub", &origin, "-"];
    if !remote_code {
        args.push("--no-remote-code");
    }
    run_daemon(&args, Some(&code)).await?;
    run_daemon(&["install", "--no-hosting"], None).await
}

/// The daemon asks its question in this terminal. The computer is a device already, so a refusal or
/// a failure here is not one of the enrolment.
async fn set_up_hosting(invocation: &Invocation) {
    let set_up = match program() {
        Ok(program) => Command::new(program)
            .args(["applications", "setup"])
            .env_remove(INSTALL_CODE)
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
        .env_remove(INSTALL_CODE)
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

#[cfg(test)]
mod tests {
    use super::{Origin, may_enrol};

    #[test]
    fn hm_t70_a_computer_of_another_hub_moves_only_when_the_person_says_so() {
        let here = Origin::parse("unix:/home/ada/.config/anima/hosted/link.sock").unwrap();
        let own = here.as_text();
        for enrolled_at in [None, Some(own.as_str())] {
            assert!(may_enrol(&here, enrolled_at, false).is_ok());
        }
        let elsewhere = Some("https://hub.example");
        let refused = may_enrol(&here, elsewhere, false).unwrap_err().to_string();
        assert!(
            refused.contains("https://hub.example") && refused.contains("--move"),
            "{refused}"
        );
        assert!(may_enrol(&here, elsewhere, true).is_ok());
    }
}
