//! The "Check this machine" report (AOS-048, OS3-R30). `anima-osd check` reads and judges;
//! this passes on only a report whose form the console knows.
use super::{Error, Result, json_reply};
use serde::{Deserialize, Serialize};
use serde_json::Value;

const SCHEMA: u8 = 1;
/// The checks run together; the longest one asks Docker two questions of ten seconds each.
const SECONDS: u64 = 30;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Report {
    schema: u8,
    checks: Vec<Check>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Check {
    id: String,
    title: String,
    state: State,
    reason: String,
    help: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
enum State {
    Ok,
    Problem,
    CouldNotCheck,
}

pub(in crate::linux) async fn read() -> Result<Value> {
    let program = std::env::var("ANIMA_OS_CONTROL")
        .map_err(|_| Error::Refused("This system does not include the machine check."))?;
    accept(json_reply(&program, &["check"], SECONDS).await?)
}

fn accept(reply: Value) -> Result<Value> {
    let report: Report = serde_json::from_value(reply)?;
    if report.schema != SCHEMA || report.checks.is_empty() {
        return Err(Error::Refused(
            "The machine check returned an incompatible report.",
        ));
    }
    Ok(serde_json::to_value(report)?)
}

#[cfg(test)]
mod tests {
    use super::accept;
    use serde_json::json;

    #[test]
    fn only_a_complete_report_of_known_states_reaches_the_console() {
        let report = |schema: u8, state: &str| {
            json!({"schema": schema, "checks": [{
                "id": "os.docker", "title": "Docker", "state": state,
                "reason": "Docker is not running.", "help": "https://www.anima.ing/support#os-docker",
            }]})
        };
        assert_eq!(
            accept(report(1, "could-not-check")).unwrap(),
            report(1, "could-not-check")
        );
        assert!(accept(report(1, "fine")).is_err());
        assert!(accept(report(2, "ok")).is_err());
        assert!(accept(json!({"schema": 1, "checks": []})).is_err());
    }
}
