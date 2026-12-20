//! The environment file of an install: the example file of the entry, with a new value for each
//! variable that the entry generates (Section 13.6 of the stage 2 proposal, task H60).

use catalogue::gpu::Backend;

use super::Listed;

/// The Compose file and environment file of an install of this exact recipe: the GPU form of
/// `backend`, or `compose.yaml` for `None` (task H281). Each form takes the same variables.
pub(crate) fn files_of(
    listed: &Listed,
    backend: Option<Backend>,
) -> Result<(String, String), getrandom::Error> {
    let environment = filled_environment(&listed.environment, &listed.entry.anima)?;
    Ok((listed.compose_of(backend).to_owned(), environment))
}

pub(in crate::work) fn filled_environment(
    example: &str,
    anima: &catalogue::entry::Anima,
) -> Result<String, getrandom::Error> {
    let mut failed = None;
    let environment = environment_file(example, &anima.generated, |name| {
        let bytes = anima.generated_bytes.get(name).copied().unwrap_or(32);
        generated_value(bytes.into()).unwrap_or_else(|error| {
            failed = Some(error);
            String::new()
        })
    });
    if let Some(error) = failed {
        return Err(error);
    }
    Ok(environment)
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

/// The example environment file `example`, with each variable of `generated` set to the value
/// that `value` gives for its name. A generated variable that the example does not name is added
/// at the end.
#[must_use]
pub fn environment_file(
    example: &str,
    generated: &[String],
    mut value: impl FnMut(&str) -> String,
) -> String {
    let mut written: Vec<&str> = Vec::new();
    let mut file: Vec<String> = example
        .lines()
        .map(|line| match generated_name(line, generated) {
            Some(name) => {
                written.push(name);
                format!("{name}={}", value(name))
            }
            None => line.to_owned(),
        })
        .collect();
    for name in generated {
        if !written.contains(&name.as_str()) {
            file.push(format!("{name}={}", value(name)));
        }
    }
    let mut text = file.join("\n");
    text.push('\n');
    text
}

/// The name of the variable that `line` sets, when it is one of `generated`.
fn generated_name<'a>(line: &str, generated: &'a [String]) -> Option<&'a str> {
    if line.trim_start().starts_with('#') {
        return None;
    }
    let (name, _) = line.split_once('=')?;
    generated
        .iter()
        .find(|own| own.as_str() == name.trim())
        .map(String::as_str)
}
