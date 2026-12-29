//! "Check this machine" (AOS-048, OS3-R30): one read-only pass that says what is wrong and what
//! to do. Each check first reads its facts and then judges them with a pure function. A fact that
//! cannot be read gives `could-not-check`, never `ok`. A reason holds fixed words and counts only:
//! no program output, name, address or credential.
mod clock;
mod disk;
mod docker;
mod finding;
mod memory;
mod network;
mod private_link;
mod sign_in;
mod updates;
mod watchdog;
mod workspace_image;

use super::{
    Error,
    probe::{self, Bounds, Failure, UnitState},
};
use finding::{Finding, State};
use serde::Serialize;
use std::{borrow::Cow, path::Path, time::Duration};

const SCHEMA: u8 = 1;
const HELP: &str = "https://www.anima.ing/support#";
const PROGRAMS: &str = "/run/current-system/sw/bin";

#[derive(Serialize)]
struct Report {
    schema: u8,
    checks: Vec<Check>,
}

/// What the image gives to the daemon for the hub (K8 `machineCheck`, AOS-048). It has no field
/// for a reason, so a new check cannot send one by mistake.
#[derive(Serialize)]
struct States {
    schema: u8,
    checks: Vec<CheckState>,
}

#[derive(Serialize)]
struct CheckState {
    id: &'static str,
    state: State,
}

impl From<Report> for States {
    fn from(report: Report) -> Self {
        Self {
            schema: report.schema,
            checks: report
                .checks
                .into_iter()
                .map(|check| CheckState {
                    id: check.id,
                    state: check.state,
                })
                .collect(),
        }
    }
}

#[derive(Serialize)]
struct Check {
    id: &'static str,
    title: &'static str,
    state: State,
    reason: Cow<'static, str>,
    help: String,
}

impl Check {
    fn new(id: &'static str, title: &'static str, finding: Finding) -> Self {
        Self {
            id,
            title,
            state: finding.state,
            reason: finding.reason,
            help: help(id),
        }
    }
}

fn help(id: &str) -> String {
    format!("{HELP}{}", id.replace('.', "-"))
}

pub async fn run(states: bool) -> Result<(), Error> {
    if !nix::unistd::Uid::effective().is_root() {
        return Err(Error::Policy(
            "check needs root to read the state of this machine; run: sudo anima-osd check",
        ));
    }
    let report = report().await;
    let text = if states {
        serde_json::to_string(&States::from(report))?
    } else {
        serde_json::to_string(&report)?
    };
    println!("{text}");
    Ok(())
}

async fn report() -> Report {
    let (docker, network, private_link, updates, workspace_image, clock, watchdog) = tokio::join!(
        docker::check(),
        network::check(),
        private_link::check(),
        updates::check(),
        workspace_image::check(),
        clock::check(),
        watchdog::check(),
    );
    Report {
        schema: SCHEMA,
        checks: vec![
            Check::new("os.docker", "Docker", docker),
            Check::new("os.disk", "Disk", disk::check()),
            Check::new("os.memory", "Memory", memory::check()),
            Check::new("os.network", "Network", network),
            Check::new("os.private-link", "Private link", private_link),
            Check::new("os.updates", "Updates", updates),
            Check::new("os.workspace-image", "Workspace image", workspace_image),
            Check::new("os.agent-sign-in", "Agent sign-in", sign_in::check()),
            Check::new("os.clock", "Clock", clock),
            Check::new("os.watchdog", "Watchdog", watchdog),
        ],
    }
}

async fn unit(name: &'static str) -> UnitState {
    probe::unit(&Path::new(PROGRAMS).join("systemctl"), name).await
}

async fn output(program: &str, arguments: &[&str]) -> Result<String, Failure> {
    let bounds = Bounds {
        bytes: 262_144,
        time: Duration::from_secs(10),
    };
    probe::capture(&Path::new(PROGRAMS).join(program), arguments, &bounds).await
}

/// The value of `key` in `key=value` lines, as `systemctl show` and `timedatectl show` write them.
fn property<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines()
        .find_map(|line| line.strip_prefix(key)?.strip_prefix('='))
}

#[cfg(test)]
mod tests {
    use super::{Check, Finding, Report, SCHEMA, States};
    use serde_json::json;

    #[test]
    fn aos_048_the_part_for_the_hub_has_identifiers_and_states_only() {
        let finding = Finding::problem("A reason stays on this machine.");
        let report = Report {
            schema: SCHEMA,
            checks: vec![Check::new("os.docker", "Docker", finding)],
        };
        assert_eq!(
            serde_json::to_value(States::from(report)).unwrap(),
            json!({ "schema": 1, "checks": [{ "id": "os.docker", "state": "problem" }] })
        );
    }

    #[test]
    fn a_result_carries_its_identifier_state_reason_and_the_help_link_of_that_identifier() {
        let finding = Finding::unchecked("The state could not be read.");
        let check = Check::new("os.private-link", "Private link", finding);
        assert_eq!(
            serde_json::to_value(check).unwrap(),
            json!({
                "id": "os.private-link",
                "title": "Private link",
                "state": "could-not-check",
                "reason": "The state could not be read.",
                "help": "https://www.anima.ing/support#os-private-link",
            })
        );
    }
}
