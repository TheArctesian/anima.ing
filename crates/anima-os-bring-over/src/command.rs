//! The words of the command line, and the one JSON answer.
use std::io::Read;

use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    Error, Result, request,
    work::{Setting, browse, desk, dismiss, recover::recover, run::run, status},
};

const USAGE: Error = Error::BadRequest(
    "anima-os-bring-over sources | probe | browse | start | status | approve | pause | resume | cancel | dismiss",
);

/// # Errors
/// The words are not a command, or the command refuses.
pub fn act(setting: &Setting<'_>, words: &[&str], input: impl Read) -> Result<Value> {
    let done = |()| json!({});
    match words {
        ["sources"] => Ok(json!({ "drives": setting.host.drives()? })),
        ["probe"] => {
            let asked: request::Probe = request::read(input)?;
            let found = browse::probe(setting.host, &asked.address)?;
            Ok(json!({ "address": asked.address, "services": found }))
        }
        ["browse"] => {
            let page = browse::browse(setting.host, &request::read(input)?)?;
            serde_json::to_value(page).map_err(Error::at_records)
        }
        ["start"] => {
            let job = desk::start(setting, request::read(input)?)?;
            Ok(json!({ "job": job }))
        }
        ["status"] => status(setting),
        ["approve"] => desk::approve(setting, job(input)?).map(done),
        ["pause"] => desk::pause(setting, job(input)?).map(done),
        ["resume"] => desk::resume(setting, job(input)?).map(done),
        ["cancel"] => desk::cancel(setting, job(input)?).map(done),
        ["dismiss"] => dismiss::dismiss(setting, job(input)?).map(done),
        // Only for the units of this program.
        ["recover"] => recover(setting).map(done),
        ["run", job] => {
            let job = Uuid::parse_str(job).map_err(|_| USAGE)?;
            run(setting, job).map(done)
        }
        _ => Err(USAGE),
    }
}

fn job(input: impl Read) -> Result<Uuid> {
    request::read::<request::Named>(input).map(|named| named.job)
}

#[must_use]
pub fn reply(result: &Result<Value>) -> Value {
    match result {
        Ok(data) => json!({ "version": 1, "ok": true, "data": data }),
        Err(error) => json!({
            "version": 1,
            "ok": false,
            "error": { "code": error.code(), "message": error.to_string() },
        }),
    }
}
