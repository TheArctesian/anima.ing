//! The environment file of an install: the example file of the entry, with a new value for each
//! variable that the entry generates (Section 13.6 of the stage 2 proposal, task H60).

pub(super) use catalogue::environment_file;
use catalogue::gpu::Backend;

use super::{Listed, shown::Shown};

/// The Compose file and environment file of an install of this exact recipe: the GPU form of
/// `backend`, or `compose.yaml` for `None` (task H281). Each form takes the same variables.
pub(crate) fn files_of(
    listed: &Listed,
    backend: Option<Backend>,
) -> Result<(String, String), getrandom::Error> {
    files_with_shown(listed, backend).map(|(files, _)| files)
}

/// As [`files_of`], with each generated value that the entry names for a person to type, in
/// the order of the environment file (task H288).
pub(super) fn files_with_shown(
    listed: &Listed,
    backend: Option<Backend>,
) -> Result<((String, String), Vec<Shown>), getrandom::Error> {
    let (environment, shown) = filled(&listed.environment, &listed.entry.anima)?;
    Ok(((listed.compose_of(backend).to_owned(), environment), shown))
}

pub(in crate::work) fn filled_environment(
    example: &str,
    anima: &catalogue::entry::Anima,
) -> Result<String, getrandom::Error> {
    filled(example, anima).map(|(environment, _)| environment)
}

/// The environment file with a new value for each generated variable, and the values of those
/// that `shown_once` names.
fn filled(
    example: &str,
    anima: &catalogue::entry::Anima,
) -> Result<(String, Vec<Shown>), getrandom::Error> {
    let mut failed = None;
    let mut shown = Vec::new();
    let environment = environment_file(example, &anima.generated, |name| {
        let bytes = anima.generated_bytes.get(name).copied().unwrap_or(32);
        let value = generated_value(bytes.into()).unwrap_or_else(|error| {
            failed = Some(error);
            String::new()
        });
        if let Some(label) = anima.shown_once.get(name) {
            shown.push(Shown::new(name, label, &value));
        }
        value
    });
    if let Some(error) = failed {
        return Err(error);
    }
    Ok((environment, shown))
}

/// A new random value of `count` bytes for a generated variable, in hexadecimal.
fn generated_value(count: usize) -> Result<String, getrandom::Error> {
    use std::fmt::Write as _;
    let mut bytes = vec![0_u8; count];
    getrandom::fill(&mut bytes)?;
    let mut text = String::with_capacity(count * 2);
    for byte in bytes {
        let _ = write!(text, "{byte:02x}");
    }
    Ok(text)
}
