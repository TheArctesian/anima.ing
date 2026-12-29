use compose_rules::forms::{is_name, is_target};

use crate::{
    Code,
    entry::{Anima, Class, Entry, MachineTest, Mark, Optional, Reviewed},
};

pub(crate) const COMPOSE: &str = "compose.yaml";
/// It does not start with `.env`, so that no tool takes it for a file of secrets.
pub(crate) const ENVIRONMENT: &str = "environment.example";
/// The characters of a plain text beside letters, digits and spaces. None of them is markup.
const PUNCTUATION: [char; 10] = ['.', ',', ':', ';', '\'', '(', ')', '/', '-', '@'];

/// One line of 1 to `longest` characters: letters, digits, single spaces and plain punctuation,
/// so that a screen shows it as it is (a label, a note of an entry).
pub(crate) fn is_plain(text: &str, longest: usize) -> bool {
    (1..=longest).contains(&text.chars().count())
        && text.trim() == text
        && !text.contains("  ")
        && text
            .chars()
            .all(|found| found.is_alphanumeric() || found == ' ' || PUNCTUATION.contains(&found))
}

/// `os/architecture` or `os/architecture/variant`, each part of small letters and digits, as a
/// registry names the platform of an image (HOST-064).
fn is_platform(text: &str) -> bool {
    let parts: Vec<&str> = text.split('/').collect();
    (2..=3).contains(&parts.len())
        && parts.iter().all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        })
}

/// Each image gives its platforms, each one time and well formed (task H314).
fn platforms_described(anima: &Anima) -> bool {
    anima.images.iter().all(|image| {
        let mut distinct: Vec<&String> = image.platforms.iter().collect();
        distinct.sort_unstable();
        distinct.dedup();
        !image.platforms.is_empty()
            && distinct.len() == image.platforms.len()
            && image.platforms.iter().all(|platform| is_platform(platform))
    })
}

fn is_date(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    let number = |part: &str, length: usize| {
        (part.len() == length && part.bytes().all(|byte| byte.is_ascii_digit()))
            .then(|| part.parse::<u32>().ok())
            .flatten()
    };
    match parts.as_slice() {
        [year, month, day] => {
            number(year, 4).is_some()
                && number(month, 2).is_some_and(|month| (1..=12).contains(&month))
                && number(day, 2).is_some_and(|day| (1..=31).contains(&day))
        }
        _ => false,
    }
}

fn is_https(address: &str) -> bool {
    address
        .strip_prefix("https://")
        .is_some_and(|rest| !rest.is_empty() && !rest.contains(char::is_whitespace))
}

pub(crate) fn check(entry: &Entry, folder: &str) -> Vec<Code> {
    let mut codes = Vec::new();
    if !is_name(&entry.id) || entry.id != folder {
        codes.push(Code::IdNotPermitted);
    }
    let texts = [
        &entry.name,
        &entry.description,
        &entry.version,
        &entry.author,
    ];
    if texts.iter().any(|text| text.trim().is_empty())
        || entry.tags.is_empty()
        || entry.tags.iter().any(|tag| tag.trim().is_empty())
    {
        codes.push(Code::FieldEmpty);
    }
    let addresses = entry.compose_url == COMPOSE
        && entry.env_url == ENVIRONMENT
        && is_https(&entry.documentation_url)
        && entry.icon_url.as_deref().is_none_or(is_https);
    if !addresses {
        codes.push(Code::AddressNotPermitted);
    }
    let tested = match &entry.anima.last_test {
        MachineTest::NotTested => None,
        MachineTest::Passed { date, .. } | MachineTest::Failed { date } => Some(date.as_str()),
    };
    let read = entry
        .anima
        .origin
        .as_ref()
        .map(|origin| origin.read.as_str());
    let reviewed = match &entry.anima.reviewed {
        Some(Reviewed::Reviewed { on, .. }) => Some(on.as_str()),
        Some(Reviewed::NotReviewed) | None => None,
    };
    let licence = entry
        .anima
        .paid_hosting
        .as_ref()
        .map(|hosting| hosting.read.as_str());
    let dates = std::iter::once(entry.anima.pinned.as_str())
        .chain(read)
        .chain(reviewed)
        .chain(licence)
        .chain(
            entry
                .anima
                .images
                .iter()
                .map(|image| image.resolved.as_str()),
        )
        .chain(tested);
    if !dates.into_iter().all(is_date) {
        codes.push(Code::DateNotPermitted);
    }
    codes.extend(parts(&entry.anima));
    codes
}

const NOT_A_PERSON: [&str; 7] = [
    "agent",
    "claude",
    "automated",
    "session",
    "orchestrator",
    "subagent",
    "local_",
];
/// The shortest run of hexadecimal digits that is taken for the identifier of an agent.
const LONGEST_HEX: usize = 12;

/// A reviewer is a person, not an agent, a session or a program (SF-255).
fn is_person(by: &str) -> bool {
    let lower = by.to_lowercase();
    let mut run = 0;
    let longest_hex = lower.chars().fold(0, |longest, character| {
        run = if character.is_ascii_hexdigit() {
            run + 1
        } else {
            0
        };
        longest.max(run)
    });
    let bot = lower
        .split(|character: char| !character.is_alphanumeric())
        .any(|word| word == "bot" || word == "bots");
    !lower.trim().is_empty()
        && !NOT_A_PERSON.iter().any(|word| lower.contains(word))
        && !bot
        && longest_hex < LONGEST_HEX
}

fn parts(anima: &Anima) -> Vec<Code> {
    let mut codes = Vec::new();
    match &anima.reviewed {
        None if anima.origin.is_some() => codes.push(Code::NotReviewed),
        Some(Reviewed::Reviewed { by, .. }) if !is_person(by) => {
            codes.push(Code::ReviewerNotPermitted);
        }
        _ => {}
    }
    let devices = anima.optional.iter().all(|part| match part {
        Optional::Device { path } => path.starts_with("/dev/") && is_target(path),
    });
    if !devices {
        codes.push(Code::OptionalNotPermitted);
    }
    let on_network = anima
        .marks
        .iter()
        .any(|mark| matches!(mark, Mark::NetworkPort { .. }));
    if anima.class == Class::Shell && (anima.generated.is_empty() || on_network) {
        codes.push(Code::ShellNotContained);
    }
    if !placement_described(anima) {
        codes.push(Code::PlacementNotDescribed);
    }
    if !platforms_described(anima) {
        codes.push(Code::PlatformsNotDescribed);
    }
    codes
}

/// Only a person reads the needs and the licence, so a generated entry gives neither
/// (HOST-058, HOST-059).
fn placement_described(anima: &Anima) -> bool {
    let generated = anima.origin.is_some();
    let needs = anima
        .needs
        .as_ref()
        .is_none_or(|needs| !generated && needs.is_described());
    let hosting = anima
        .paid_hosting
        .as_ref()
        .is_none_or(|hosting| !generated && hosting.is_described());
    needs && hosting
}
