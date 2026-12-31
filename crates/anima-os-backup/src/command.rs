//! The words of the command line, and the one JSON answer to each of them.
use std::{
    fs::File,
    io::{self, Read},
    str::FromStr,
};

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use uuid::Uuid;

use crate::{
    answer::reply,
    failure::{Failure, Reason},
    thing::{CopyId, Thing},
    work::{AdoptAsk, Backup, PeopleAsk, RestoreAsk, RunAsk},
};

/// No request that a person makes is longer.
const INPUT_LIMIT: u64 = 16 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Status,
    Plan(Option<Thing>),
    PlaceList,
    PlaceAdd {
        input: u32,
    },
    PlaceCheck(Uuid),
    PlaceForget(Uuid),
    TakeOver(Uuid),
    KeyCreate(Uuid),
    KeyCheck {
        place: Uuid,
        input: u32,
    },
    RunDue,
    Run(RunAsk),
    RunAll {
        place: Uuid,
        job: Option<Uuid>,
    },
    Cancel(Uuid),
    Copies {
        thing: Option<Thing>,
        newest: bool,
    },
    Files(CopyId, String, usize),
    Restore(RestoreAsk),
    People(CopyId),
    RestorePeople(PeopleAsk),
    Adopt {
        input: u32,
    },
    TestDue,
    Test {
        place: Uuid,
        job: Option<Uuid>,
    },
    Cleanup {
        place: Uuid,
        agree: bool,
        job: Option<Uuid>,
    },
    Recover,
}

/// The options of one command. What nobody takes is an error.
struct Options<'a>(Vec<&'a str>);

impl<'a> Options<'a> {
    fn flag(&mut self, name: &str) -> bool {
        let at = self.0.iter().position(|word| *word == name);
        at.map(|at| self.0.remove(at)).is_some()
    }

    fn value(&mut self, name: &str) -> Result<Option<&'a str>, Failure> {
        let Some(at) = self.0.iter().position(|word| *word == name) else {
            return Ok(None);
        };
        self.0.remove(at);
        if at < self.0.len() {
            Ok(Some(self.0.remove(at)))
        } else {
            Err(WORDS)
        }
    }

    fn parsed<T: FromStr>(&mut self, name: &str) -> Result<Option<T>, Failure> {
        self.value(name)?.map(parsed).transpose()
    }

    fn needed<T: FromStr>(&mut self, name: &str) -> Result<T, Failure> {
        self.parsed(name)?.ok_or(WORDS)
    }

    fn done(self, command: Command) -> Result<Command, Failure> {
        if self.0.is_empty() {
            Ok(command)
        } else {
            Err(WORDS)
        }
    }
}

const WORDS: Failure = Failure::refused("The command is not valid.");

fn parsed<T: FromStr>(word: &str) -> Result<T, Failure> {
    word.parse().map_err(|_| WORDS)
}

/// # Errors
/// The words are not a command.
pub fn parse(words: &[String]) -> Result<Command, Failure> {
    // The answer is JSON always.
    let words: Vec<&str> = words
        .iter()
        .map(String::as_str)
        .filter(|word| *word != "--json")
        .collect();
    let (command, mut options) = match words[..] {
        ["status"] => return Ok(Command::Status),
        ["recover"] => return Ok(Command::Recover),
        ["run", "--due"] => return Ok(Command::RunDue),
        ["test", "--due"] => return Ok(Command::TestDue),
        ["place", "list"] => return Ok(Command::PlaceList),
        ["plan"] => return Ok(Command::Plan(None)),
        ["plan", thing] => return Ok(Command::Plan(Some(parsed(thing)?))),
        ["place", "check", id] => return Ok(Command::PlaceCheck(parsed(id)?)),
        ["place", "forget", id] => return Ok(Command::PlaceForget(parsed(id)?)),
        ["place", "take-over", id, "--old-server-off"] => {
            return Ok(Command::TakeOver(parsed(id)?));
        }
        ["recovery", "create", id] => return Ok(Command::KeyCreate(parsed(id)?)),
        ["people", copy] => return Ok(Command::People(parsed(copy)?)),
        ["cancel", job] => return Ok(Command::Cancel(parsed(job)?)),
        [verb, ref rest @ ..] => (verb, Options(rest.to_vec())),
        [] => return Err(WORDS),
    };
    with_options(command, &mut options).and_then(|command| options.done(command))
}

fn with_options(verb: &str, options: &mut Options<'_>) -> Result<Command, Failure> {
    let first = |options: &mut Options<'_>| -> Result<String, Failure> {
        match options.0.first() {
            Some(word) if !word.starts_with("--") => Ok(options.0.remove(0).to_owned()),
            _ => Err(WORDS),
        }
    };
    Ok(match verb {
        "run" if options.flag("--all") => Command::RunAll {
            place: options.needed("--place")?,
            job: options.parsed("--job")?,
        },
        "run" => Command::Run(RunAsk {
            thing: parsed(&first(options)?)?,
            place: options.needed("--place")?,
            job: options.parsed("--job")?,
        }),
        "restore" => Command::Restore(RestoreAsk {
            copy: parsed(&first(options)?)?,
            thing: parsed(&first(options)?)?,
            path: options.value("--path")?.map(str::to_owned),
            job: options.parsed("--job")?,
        }),
        "restore-people" => Command::RestorePeople(PeopleAsk {
            copy: parsed(&first(options)?)?,
            job: options.parsed("--job")?,
        }),
        "files" => Command::Files(
            parsed(&first(options)?)?,
            first(options)?,
            options.parsed("--first")?.unwrap_or(0),
        ),
        "copies" => {
            let newest = options.flag("--newest");
            let thing = options.0.pop().map(parsed).transpose()?;
            Command::Copies { thing, newest }
        }
        "test" => Command::Test {
            place: options.needed("--place")?,
            job: options.parsed("--job")?,
        },
        "cleanup" => Command::Cleanup {
            place: options.needed("--place")?,
            agree: options.flag("--agree"),
            job: options.parsed("--job")?,
        },
        "adopt" => Command::Adopt {
            input: options.needed("--input-fd")?,
        },
        "place" if first(options)? == "add" => Command::PlaceAdd {
            input: options.needed("--input-fd")?,
        },
        "recovery" if first(options)? == "check" => Command::KeyCheck {
            place: parsed(&first(options)?)?,
            input: options.needed("--key-fd")?,
        },
        _ => return Err(WORDS),
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewPlace {
    file_system: String,
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct OldPlace {
    file_system: String,
    name: Option<String>,
    recovery_key: String,
}

/// Does the command. The text is the answer for standard output, with the reason of a failure.
#[must_use]
pub fn answer(backup: &Backup<'_>, command: Command) -> (String, Option<Reason>) {
    match command {
        Command::Status => written(&backup.status()),
        Command::Plan(thing) => written(&backup.plan(thing.as_ref())),
        Command::PlaceList => written(&backup.places()),
        Command::PlaceAdd { input } => written(
            &request::<NewPlace>(input)
                .and_then(|new| backup.add_place(&new.file_system, &new.name)),
        ),
        Command::PlaceCheck(id) => written(&backup.check_place(id)),
        Command::PlaceForget(id) => written(&backup.forget_place(id)),
        Command::TakeOver(id) => written(&backup.take_over(id)),
        Command::KeyCreate(id) => written(&backup.create_key(id)),
        Command::KeyCheck { place, input } => {
            written(&text(input).and_then(|key| backup.check_key(place, &key)))
        }
        Command::RunDue => written(&backup.run_due()),
        Command::Run(ask) => written(&backup.run(&ask)),
        Command::RunAll { place, job } => written(&backup.run_all(place, job)),
        Command::Cancel(job) => written(&backup.cancel(job)),
        Command::Copies { thing, newest } => written(&backup.copies(thing.as_ref(), newest)),
        Command::Files(copy, path, first) => written(&backup.files((&copy, &path), first)),
        Command::Restore(ask) => written(&backup.restore(&ask)),
        Command::People(copy) => written(&backup.people(&copy)),
        Command::RestorePeople(ask) => written(&backup.restore_people(&ask)),
        Command::Adopt { input } => written(&request::<OldPlace>(input).and_then(|old| {
            backup.adopt(&AdoptAsk {
                file_system: old.file_system,
                name: old.name,
                recovery_key: old.recovery_key,
            })
        })),
        Command::TestDue => written(&backup.test_due()),
        Command::Test { place, job } => written(&backup.test(place, job)),
        Command::Cleanup {
            place,
            agree: true,
            job,
        } => written(&backup.agree(place, job)),
        Command::Cleanup { place, job, .. } => written(&backup.clean(place, job)),
        Command::Recover => written(&backup.recover()),
    }
}

/// The answer when the words are not a command.
#[must_use]
pub fn refusal(failure: Failure) -> (String, Option<Reason>) {
    written::<()>(&Err(failure))
}

fn written<T: Serialize>(result: &Result<T, Failure>) -> (String, Option<Reason>) {
    let reason = result.as_ref().err().map(|failure| failure.reason);
    reply(result).map_or_else(
        |_| (String::new(), Some(Reason::Internal)),
        |text| (text, reason),
    )
}

fn request<T: DeserializeOwned>(descriptor: u32) -> Result<T, Failure> {
    serde_json::from_str(&text(descriptor)?)
        .map_err(|_| Failure::refused("The request is not valid."))
}

/// Reads an open descriptor of this program. 0 is the standard input.
fn text(descriptor: u32) -> Result<String, Failure> {
    const UNREAD: Failure = Failure::refused("The request could not be read.");
    let mut bytes = Vec::new();
    let read = if descriptor == 0 {
        io::stdin().lock().take(INPUT_LIMIT).read_to_end(&mut bytes)
    } else {
        File::open(format!("/dev/fd/{descriptor}"))
            .and_then(|file| file.take(INPUT_LIMIT).read_to_end(&mut bytes))
    };
    read.map_err(|_| UNREAD)?;
    String::from_utf8(bytes).map_err(|_| UNREAD)
}

#[cfg(test)]
mod tests;
