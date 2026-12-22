//! The change of one entry to its proposed version (HOST-067): the version, the digest, the tag,
//! the day and the processor types of each image that moves, the day of the pin, the revision
//! plus one (HOST-065), a last test that is not for these digests, and the pin of `pins.json` for
//! an entry generated from LinuxServer.io (task H39). The notes of the version stay for the
//! person (HOST-057). Each other byte of the files stays, and the changed recipe passes the static
//! test, or nothing changes.

use std::ops::Range;

use serde_json::{Value, json};

use super::{Moved, Proposal, locate};
use crate::{Finding, Recipe, check, fields::COMPOSE, file::bare, gpu::GpuForm};

/// The texts of the changed recipe, and of `pins.json` when the entry has a pin there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Changed {
    pub recipe: Recipe,
    pub pins: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum ChangeError {
    #[error("the entry cannot be read")]
    NotReadable,
    #[error("{0} has a form that the tool does not change")]
    NotChanged(&'static str),
    #[error("pins.json has no pin of the entry")]
    NoPin,
    #[error("the static test refuses the changed recipe: {}", codes(.0))]
    Refused(Vec<Finding>),
}

fn codes(findings: &[Finding]) -> String {
    let codes: Vec<String> = findings.iter().map(ToString::to_string).collect();
    codes.join(", ")
}

struct Edit {
    span: Range<usize>,
    text: String,
}

fn apply(text: &str, mut edits: Vec<Edit>) -> String {
    edits.sort_by_key(|edit| edit.span.start);
    let mut changed = String::with_capacity(text.len());
    let mut at = 0;
    for edit in edits {
        changed.push_str(&text[at..edit.span.start]);
        changed.push_str(&edit.text);
        at = edit.span.end;
    }
    changed.push_str(&text[at..]);
    changed
}

fn quoted(text: &str) -> String {
    Value::from(text).to_string()
}

/// The space before each line inside `like` and before its last line, when it has several lines.
fn lines(like: &str) -> Option<(&str, &str)> {
    let (first, last) = (like.find('\n')?, like.rfind('\n')?);
    let inner = &like[first + 1..];
    let item = &inner[..inner.len() - inner.trim_start().len()];
    Some((item, &like[last + 1..like.len() - 1]))
}

/// `values` as an array in the layout of the array `like`.
fn list(values: &[String], like: &str) -> String {
    let items: Vec<String> = values.iter().map(|value| quoted(value)).collect();
    match lines(like) {
        Some((item, close)) => format!("[\n{item}{}\n{close}]", items.join(&format!(",\n{item}"))),
        None => format!("[{}]", items.join(", ")),
    }
}

/// The last test `not-tested` in the layout of the object `like`.
fn not_tested(like: &str) -> String {
    match lines(like) {
        Some((item, close)) => format!("{{\n{item}\"result\": \"not-tested\"\n{close}}}"),
        None => r#"{ "result": "not-tested" }"#.to_owned(),
    }
}

fn edit(text: &str, span: Option<Range<usize>>, new: impl FnOnce(&str) -> String) -> Option<Edit> {
    let span = span?;
    Some(Edit {
        text: new(&text[span.clone()]),
        span,
    })
}

fn image_edits(text: &str, object: &Range<usize>, moved: &Moved, today: &str) -> Option<Vec<Edit>> {
    let member = |key| locate::member(text, object, key);
    Some(vec![
        edit(text, member("image"), |_| quoted(&moved.image))?,
        edit(text, member("tag"), |_| quoted(&moved.tag))?,
        edit(text, member("resolved"), |_| quoted(today))?,
        edit(text, member("platforms"), |like| {
            list(&moved.platforms, like)
        })?,
    ])
}

fn entry_edits(text: &str, old: &Value, proposal: &Proposal, today: &str) -> Option<Vec<Edit>> {
    let revision = old.pointer("/anima/revision")?.as_u64()? + 1;
    let mut edits = vec![
        edit(text, locate::at(text, &["version"]), |_| {
            quoted(&proposal.to)
        })?,
        edit(text, locate::at(text, &["anima", "revision"]), |_| {
            revision.to_string()
        })?,
        edit(text, locate::at(text, &["anima", "pinned"]), |_| {
            quoted(today)
        })?,
    ];
    if old.pointer("/anima/last_test") != Some(&json!({ "result": "not-tested" })) {
        edits.push(edit(
            text,
            locate::at(text, &["anima", "last_test"]),
            not_tested,
        )?);
    }
    let objects = locate::elements(text, &locate::at(text, &["anima", "images"])?);
    for moved in &proposal.images {
        edits.extend(image_edits(text, objects.get(moved.index)?, moved, today)?);
    }
    Some(edits)
}

/// The entry as `serde_json` reads the changed text: the old entry with the changed values.
fn expected(old: &Value, proposal: &Proposal, today: &str) -> Option<Value> {
    let mut new = old.clone();
    let revision = old.pointer("/anima/revision")?.as_u64()? + 1;
    *new.get_mut("version")? = json!(proposal.to);
    let anima = new.get_mut("anima")?;
    *anima.get_mut("revision")? = json!(revision);
    *anima.get_mut("pinned")? = json!(today);
    *anima.get_mut("last_test")? = json!({ "result": "not-tested" });
    for moved in &proposal.images {
        let image = anima.get_mut("images")?.get_mut(moved.index)?;
        *image.get_mut("image")? = json!(moved.image);
        *image.get_mut("tag")? = json!(moved.tag);
        *image.get_mut("resolved")? = json!(today);
        *image.get_mut("platforms")? = json!(moved.platforms);
    }
    Some(new)
}

fn changed_entry(
    text: &str,
    old: &Value,
    proposal: &Proposal,
    today: &str,
) -> Result<String, ChangeError> {
    let edits =
        entry_edits(text, old, proposal, today).ok_or(ChangeError::NotChanged("entry.json"))?;
    let changed = apply(text, edits);
    let read: Option<Value> = serde_json::from_str(&changed).ok();
    if read.is_some() && read == expected(old, proposal, today) {
        Ok(changed)
    } else {
        Err(ChangeError::NotChanged("entry.json"))
    }
}

/// The pin of `id` in `pins.json` with the tag, the digest, the day and the processor types of
/// `moved`.
fn changed_pins(text: &str, id: &str, moved: &Moved, today: &str) -> Result<String, ChangeError> {
    let object = locate::at(text, &[id]).ok_or(ChangeError::NoPin)?;
    let digest = moved.image.split_once('@').map_or("", |(_, digest)| digest);
    let member = |key| locate::member(text, &object, key);
    let edits = [
        edit(text, member("tag"), |_| quoted(&moved.tag)),
        edit(text, member("digest"), |_| quoted(digest)),
        edit(text, member("resolved"), |_| quoted(today)),
        edit(text, member("platforms"), |like| {
            list(&moved.platforms, like)
        }),
    ];
    let edits: Option<Vec<Edit>> = edits.into_iter().collect();
    let changed = apply(text, edits.ok_or(ChangeError::NotChanged("pins.json"))?);
    let mut wanted: Value =
        serde_json::from_str(text).map_err(|_| ChangeError::NotChanged("pins.json"))?;
    let pin = json!({ "tag": moved.tag, "digest": digest, "resolved": today, "platforms": moved.platforms });
    *wanted.get_mut(id).ok_or(ChangeError::NoPin)? = pin;
    match serde_json::from_str::<Value>(&changed) {
        Ok(read) if read == wanted => Ok(changed),
        _ => Err(ChangeError::NotChanged("pins.json")),
    }
}

/// Each image text that moves, and the image text that takes its place.
fn references(old: &Value, proposal: &Proposal) -> Option<Vec<(String, String)>> {
    let images = old.pointer("/anima/images")?.as_array()?;
    (proposal.images.iter())
        .map(|moved| {
            let before = images.get(moved.index)?.get("image")?.as_str()?;
            Some((before.to_owned(), moved.image.clone()))
        })
        .collect()
}

fn rewrite(text: &str, references: &[(String, String)]) -> String {
    (references.iter()).fold(text.to_owned(), |text, (before, after)| {
        text.replace(before.as_str(), after)
    })
}

/// The recipe of `proposal`, and `pins` changed when the entry was generated from LinuxServer.io.
/// `today` is the day of the reads, `YYYY-MM-DD`.
///
/// # Errors
/// [`ChangeError`] when a file has a form that the tool does not change, the pin is not there, or
/// the static test refuses the changed recipe.
pub fn change(
    recipe: &Recipe,
    proposal: &Proposal,
    pins: &str,
    today: &str,
) -> Result<Changed, ChangeError> {
    let text = recipe.entry.as_deref().ok_or(ChangeError::NotReadable)?;
    let old: Value = serde_json::from_str(text).map_err(|_| ChangeError::NotReadable)?;
    let references = references(&old, proposal).ok_or(ChangeError::NotChanged("entry.json"))?;
    let made = Recipe {
        entry: Some(changed_entry(text, &old, proposal, today)?),
        compose: recipe
            .compose
            .as_deref()
            .map(|compose| rewrite(compose, &references)),
        gpu_forms: (recipe.gpu_forms.iter())
            .map(|form| GpuForm {
                backend: form.backend,
                compose: rewrite(&form.compose, &references),
            })
            .collect(),
        ..recipe.clone()
    };
    let findings = check(&made);
    if !findings.is_empty() {
        return Err(ChangeError::Refused(findings));
    }
    let generated = old.pointer("/anima/origin/from") == Some(&json!("linuxserver"));
    let pins = match (generated, proposal.images.first()) {
        (false, _) => None,
        (true, Some(moved)) => Some(changed_pins(pins, &recipe.folder, moved, today)?),
        (true, None) => return Err(ChangeError::NoPin),
    };
    Ok(Changed { recipe: made, pins })
}

/// Each comment line of the Compose files of `recipe` that names `version`, as `file:line`, for
/// the person who reads the new release.
#[must_use]
pub fn stale(recipe: &Recipe, version: &str) -> Vec<String> {
    let version = bare(version);
    let files = std::iter::once((COMPOSE, recipe.compose.as_deref().unwrap_or_default()))
        .chain((recipe.gpu_forms.iter()).map(|form| (form.backend.file(), form.compose.as_str())));
    files
        .flat_map(|(name, text)| {
            (text.lines().enumerate())
                .filter(|(_, line)| line.trim_start().starts_with('#') && line.contains(version))
                .map(move |(at, _)| format!("{name}:{}", at + 1))
        })
        .collect()
}
