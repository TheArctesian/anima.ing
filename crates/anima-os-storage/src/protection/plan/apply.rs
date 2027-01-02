//! Show a plan, and start the job when a person confirmed it.
use std::io::Read as _;

use anima_os_maintenance::Admission;
use chrono::{TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{
    super::{
        entries,
        job::{self, status},
        new_drive::{Layout, Target},
        record::{self, Change, Kind, Operation},
        refusal::{Error, Refusal, Result},
    },
    Draft, Holds, draft, survey,
    token::{self, Waiting},
};
use crate::clock;

const MAX_REQUEST: u64 = 16 * 1024;
const BAD_REQUEST: Error = Error::Usage(
    r#"Send {"plan":"...","confirmed":[{"model":"...","serial":"..."}]} on standard input."#,
);
const AT_WORK: Error = Error::Busy("A drive job is already at work. Wait for it to end.");
const MAINTENANCE: Error =
    Error::Busy("The server is in maintenance or is being updated. Try again later.");
const EXPIRED: Refusal = Refusal::new(
    "plan-expired",
    "This plan was used, is older than 10 minutes or is for something else. Make a new one.",
);
const CHANGED: Refusal = Refusal::new(
    "plan-changed",
    "The drives changed after the plan was made. Nothing was erased. Make a new plan.",
);
const NOT_CONFIRMED: Refusal = Refusal::new(
    "not-confirmed",
    "The confirmed model and serial number are not those of the drive to erase. Nothing was erased. Make a new plan.",
);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Shown {
    schema: u8,
    plan: String,
    expires_at: String,
    erase: [Erased; 1],
    usable_after: u64,
    unused: u64,
    warnings: Vec<&'static str>,
}

#[derive(Serialize)]
struct Erased {
    model: Option<String>,
    serial: String,
    bytes: u64,
    holds: Holds,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    plan: String,
    confirmed: Vec<Confirmed>,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Confirmed {
    model: Option<String>,
    serial: String,
}

pub fn show(kind: Kind, id: &str) -> Result<()> {
    crate::require_root("Planning a change of the drives needs local root authority.")?;
    let _only = job::lock()?.ok_or(AT_WORK)?;
    not_at_work()?;
    if kind == Kind::Protect && entries::update_is_open()? {
        return Err(entries::UPDATE.into());
    }
    let Draft {
        basis,
        system_mib,
        room,
        holds,
        warnings,
    } = draft(kind, id, &survey::read(id)?)?;
    let erase = Erased {
        model: basis.target.model.clone(),
        serial: basis.target.serial.clone(),
        bytes: basis.target.bytes,
        holds,
    };
    let lasts = TimeDelta::seconds(token::SECONDS.cast_signed());
    let shown = Shown {
        schema: 1,
        expires_at: clock::text(Utc::now() + lasts),
        plan: token::keep(&Waiting::new(kind, token::uptime()?, basis, system_mib))?,
        erase: [erase],
        usable_after: room.usable,
        unused: room.unused,
        warnings,
    };
    println!("{}", serde_json::to_string(&shown)?);
    Ok(())
}

pub fn apply(kind: Kind) -> Result<()> {
    crate::require_root("Changing the drives needs local root authority.")?;
    let request = Request::read(std::io::stdin().lock())?;
    // In this order everywhere: first maintenance, then the drives.
    let _maintenance = Admission::configuration().map_err(|_| MAINTENANCE)?;
    let _only = job::lock()?.ok_or(AT_WORK)?;
    not_at_work()?;
    let waiting = token::take(&request.plan)?.ok_or(Error::Stale(EXPIRED))?;
    if !waiting.valid(kind, token::uptime()?) {
        return Err(Error::Stale(EXPIRED));
    }
    if !request.confirms(&waiting.basis.target) {
        return Err(NOT_CONFIRMED.into());
    }
    if kind == Kind::Protect && entries::update_is_open()? {
        return Err(entries::UPDATE.into());
    }
    let id = survey::id_of(&waiting.basis.target)?.ok_or(Error::Stale(CHANGED))?;
    let now = draft(kind, &id, &survey::read(&id)?)?;
    if now.basis != waiting.basis || now.system_mib != waiting.system_mib {
        return Err(Error::Stale(CHANGED));
    }
    let mut operation = planned(waiting);
    operation.save()?;
    if let Err(error) = job::begin() {
        // A confirmed erase must not wait for a later start of the server.
        operation.end(Some(job::failure::NOT_STARTED.record()))?;
        return Err(error.into());
    }
    status::print(Some(&operation))?;
    Ok(())
}

fn not_at_work() -> Result<()> {
    match record::operation()? {
        Some(operation) if operation.active() => Err(AT_WORK),
        _ => Ok(()),
    }
}

fn planned(waiting: Waiting) -> Operation {
    let Waiting {
        kind,
        basis,
        system_mib,
        ..
    } = waiting;
    Operation::new(
        kind,
        basis.filesystem,
        Some(Change {
            target: basis.target,
            layout: Layout {
                table: Uuid::now_v7(),
                boot: Uuid::now_v7(),
                system: Uuid::now_v7(),
                system_mib,
            },
            boot_label: basis.boot_label,
            replaces: basis.replaces,
        }),
    )
}

impl Request {
    fn read(input: impl std::io::Read) -> Result<Self> {
        let mut bytes = Vec::new();
        input.take(MAX_REQUEST + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_REQUEST {
            return Err(BAD_REQUEST);
        }
        serde_json::from_slice(&bytes).map_err(|_| BAD_REQUEST)
    }

    /// Exactly the one drive, with its exact model and serial number.
    fn confirms(&self, target: &Target) -> bool {
        self.confirmed
            == [Confirmed {
                model: target.model.clone(),
                serial: target.serial.clone(),
            }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn target() -> Target {
        let disk = json!({"path":"/dev/vdb","type":"disk","size":9,"model":"M","serial":"S"});
        Target::of(&serde_json::from_value(disk).expect("a disk")).expect("a target")
    }

    fn confirms(confirmed: &serde_json::Value) -> bool {
        let text = json!({"plan":"x","confirmed":confirmed}).to_string();
        Request::read(text.as_bytes())
            .expect("a request")
            .confirms(&target())
    }

    #[test]
    fn only_the_exact_model_and_serial_of_the_one_drive_confirm_an_erase() {
        assert!(confirms(&json!([{"model":"M","serial":"S"}])));
        for other in [
            json!([]),
            json!([{"model":"M","serial":"s"}]),
            json!([{"model":"M","serial":"S "}]),
            json!([{"model":null,"serial":"S"}]),
            json!([{"model":"N","serial":"S"}]),
            json!([{"model":"M","serial":"S"},{"model":"M","serial":"T"}]),
        ] {
            assert!(!confirms(&other), "{other}");
        }
    }

    #[test]
    fn a_request_with_anything_else_in_it_is_not_read() {
        for text in [
            "",
            r#"{"plan":"x"}"#,
            r#"{"plan":"x","confirmed":[{"model":"M"}]}"#,
            r#"{"plan":"x","confirmed":[],"force":true}"#,
        ] {
            assert!(matches!(
                Request::read(text.as_bytes()),
                Err(Error::Usage(_))
            ));
        }
    }
}
