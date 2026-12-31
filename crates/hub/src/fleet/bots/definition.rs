//! The check of the definition of a bot (THR-263, THR-266, THR-267, THR-272; Section 6.15.1
//! of agent-threads.md, "Validation and errors"). Pure: the text is a parameter, and no refusal
//! holds a value of the input, so no error repeats the instructions (THR-280).

use std::collections::BTreeSet;

use chrono_tz::Tz;

use super::model::{Definition, EventKind, Place, Program, Schedule, Weekday, When};
use crate::ids::{DeviceId, ProjectId, RepositoryId};

/// The most characters of the instructions (THR-263).
pub const INSTRUCTIONS_MAX: usize = 20_000;
/// The most characters of a name (THR-263).
pub const NAME_MAX: usize = 32;
/// The most characters of a folder, as a start offer allows (K10 Section 6.5).
const FOLDER_MAX: usize = 4096;

/// One input field that is not valid, with a fixed sentence that holds no value of the input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub field: &'static str,
    pub message: &'static str,
}

const fn refusal(field: &'static str, message: &'static str) -> Refusal {
    Refusal { field, message }
}

/// The definition as a caller sent it, before the check.
#[derive(Clone, Debug)]
pub struct Draft {
    pub name: String,
    pub program: Program,
    pub local_model: Option<String>,
    pub project: String,
    pub repository: String,
    /// The device and the folder; `None` for the hub, or for any device.
    pub place: Option<(String, String)>,
    /// The account of the hub (THR-342); `None` for the default of the program.
    pub account: Option<String>,
    /// Any device (THR-291): the hub picks the machine of each run. With `place`, refused.
    pub any_device: bool,
    pub instructions: String,
    pub schedule: Option<DraftSchedule>,
    pub events: Vec<EventKind>,
    pub workers: i32,
}

/// A schedule as a caller sent it: time and days, or an interval.
#[derive(Clone, Debug, Default)]
pub struct DraftSchedule {
    pub time: Option<String>,
    pub days: Option<Vec<Weekday>>,
    pub every_hours: Option<i32>,
    pub time_zone: String,
}

/// Why the name breaks the rule of THR-263, if it does: 1 to 32 lower-case letters, digits and
/// hyphens, with a letter first.
#[must_use]
pub fn name_refusal(name: &str) -> Option<&'static str> {
    let mut chars = name.chars();
    let first_is_letter = chars.next().is_some_and(|c| c.is_ascii_lowercase());
    let rest_fits = chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    let fits = name.len() <= NAME_MAX && first_is_letter && rest_fits;
    (!fits).then_some("Use 1 to 32 lower-case letters, digits and hyphens, with a letter first.")
}

/// Why the instructions are refused, if they are: empty, longer than 20,000 characters, or with
/// a control character other than a line end or a tab.
#[must_use]
pub fn instructions_refusal(text: &str) -> Option<&'static str> {
    if text.trim().is_empty() {
        return Some("Write the instructions of the bot.");
    }
    if text.chars().count() > INSTRUCTIONS_MAX {
        return Some("Use at most 20,000 characters.");
    }
    let plain = text
        .chars()
        .all(|c| !c.is_control() || matches!(c, '\n' | '\r' | '\t'));
    (!plain).then_some("Use no control character other than a line end or a tab.")
}

/// Checks a whole definition and lists each refusal. An ID that is not a UUID is refused here;
/// whether it names a record is the caller's read.
///
/// # Errors
/// Each refusal, in the order of the fields.
pub fn check(draft: Draft) -> Result<Definition, Vec<Refusal>> {
    let mut refused = Vec::new();
    let mut note = |found: Option<Refusal>| refused.extend(found);
    note(name_refusal(&draft.name).map(|message| refusal("name", message)));
    let program = draft.program;
    let project = draft.project.parse::<ProjectId>().ok();
    note(
        project
            .is_none()
            .then_some(refusal("projectId", "Not a valid ID.")),
    );
    let repository = draft.repository.parse::<RepositoryId>().ok();
    note(
        repository
            .is_none()
            .then_some(refusal("repositoryId", "Not a valid ID.")),
    );
    let place = place(draft.place.as_ref(), draft.any_device);
    note(place.as_ref().err().copied());
    let account = draft.account.as_deref().map(str::parse).transpose();
    note((account.is_err()).then_some(refusal("account", "Not a valid ID.")));
    note(local_refusal(&draft));
    note(instructions_refusal(&draft.instructions).map(|m| refusal("instructions", m)));
    let schedule = draft.schedule.as_ref().map(schedule).transpose();
    note(schedule.as_ref().err().copied());
    let events: Vec<EventKind> = draft
        .events
        .iter()
        .copied()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let has_schedule = draft.schedule.is_some();
    note(
        (!has_schedule && events.is_empty())
            .then_some(refusal("events", "Give a schedule, an event or both.")),
    );
    note((draft.workers < 0).then_some(refusal("workers", "Use 0 or more.")));
    match (project, repository, place, schedule) {
        (Some(project), Some(repository), Ok(place), Ok(schedule)) if refused.is_empty() => {
            Ok(Definition {
                name: draft.name,
                program,
                local_model: draft.local_model,
                project,
                repository,
                place,
                account: account.unwrap_or_default(),
                instructions: draft.instructions,
                schedule,
                events,
                workers: draft.workers,
            })
        }
        _ => Err(refused),
    }
}

fn local_refusal(draft: &Draft) -> Option<Refusal> {
    let id = draft.local_model.as_deref()?;
    let pinned = draft.place.is_some() && !draft.any_device;
    let valid = crate::fleet::agent_threads::remote::valid_local_model(id);
    (!(pinned && valid)).then_some(refusal(
        "localModel",
        "Choose a specific node and use @ollama/model, @lmstudio/model or @local/port/model.",
    ))
}

fn place(place: Option<&(String, String)>, any_device: bool) -> Result<Place, Refusal> {
    let Some((device, folder)) = place else {
        return Ok(if any_device {
            Place::AnyDevice
        } else {
            Place::Hub
        });
    };
    if any_device {
        return Err(refusal(
            "anyDevice",
            "Choose any device or a node with its folder, not both.",
        ));
    }
    let device = device
        .parse::<DeviceId>()
        .map_err(|_| refusal("place.deviceId", "Not a valid ID."))?;
    let folder_fits = folder.starts_with('/')
        && folder.chars().count() <= FOLDER_MAX
        && !folder.chars().any(char::is_control);
    if !folder_fits {
        return Err(refusal(
            "place.folder",
            "Choose a folder that the node offered for this program and this project.",
        ));
    }
    Ok(Place::Node {
        device,
        folder: folder.clone(),
    })
}

fn schedule(draft: &DraftSchedule) -> Result<Schedule, Refusal> {
    let time_zone = draft.time_zone.parse::<Tz>().map_err(|_| {
        refusal(
            "schedule.timeZone",
            "Use an IANA time zone, such as Europe/Berlin.",
        )
    })?;
    let when = match (&draft.time, draft.every_hours) {
        (Some(_), Some(_)) | (None, None) => {
            return Err(refusal(
                "schedule",
                "Give a time and days, or a number of hours: not both.",
            ));
        }
        (Some(time), None) => at(time, draft.days.as_deref())?,
        (None, Some(hours)) => every(hours, draft.days.as_deref())?,
    };
    Ok(Schedule {
        when,
        time_zone: time_zone.name().to_owned(),
    })
}

fn at(time: &str, days: Option<&[Weekday]>) -> Result<When, Refusal> {
    if !is_time_of_day(time) {
        return Err(refusal("schedule.time", "Use HH:MM, 24 hours."));
    }
    let days: BTreeSet<Weekday> = days.unwrap_or_default().iter().copied().collect();
    if days.is_empty() {
        return Err(refusal("schedule.days", "Choose one day or more."));
    }
    Ok(When::At {
        time: time.to_owned(),
        days: days.into_iter().collect(),
    })
}

fn every(hours: i32, days: Option<&[Weekday]>) -> Result<When, Refusal> {
    if days.is_some_and(|days| !days.is_empty()) {
        return Err(refusal(
            "schedule.days",
            "Days go with a time of day, not with a number of hours.",
        ));
    }
    if !(1..=168).contains(&hours) {
        return Err(refusal("schedule.everyHours", "Use 1 to 168 hours."));
    }
    Ok(When::Every { hours })
}

/// `HH:MM` with 00 to 23 and 00 to 59.
fn is_time_of_day(time: &str) -> bool {
    let Some((hours, minutes)) = time.split_once(':') else {
        return false;
    };
    let two_digits = |part: &str| part.len() == 2 && part.bytes().all(|b| b.is_ascii_digit());
    two_digits(hours)
        && two_digits(minutes)
        && hours.parse::<u8>().is_ok_and(|h| h < 24)
        && minutes.parse::<u8>().is_ok_and(|m| m < 60)
}
