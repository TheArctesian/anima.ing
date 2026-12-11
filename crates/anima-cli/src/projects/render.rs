//! The documents select different parts of the K1 `Project`, so each is rendered from its JSON.

use serde::Serialize;
use serde_json::Value;

use crate::output::{Cell, Table, Tone};

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("-")
}

fn flag(value: &Value, key: &str) -> bool {
    value.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// A count, or "-" when the hub does not know it.
fn count(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_i64)
        .map_or_else(|| "-".to_owned(), |n| n.to_string())
}

fn many<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value
        .get(key)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn repository_line(repository: &Value) -> String {
    let marks: Vec<&str> = [
        ("leftOut", "left out"),
        ("gone", "gone"),
        ("archived", "archived"),
        ("fork", "fork"),
        ("private", "private"),
    ]
    .iter()
    .filter(|(key, _)| flag(repository, key))
    .map(|(_, mark)| *mark)
    .collect();
    if marks.is_empty() {
        text(repository, "fullName").to_owned()
    } else {
        format!("{} ({})", text(repository, "fullName"), marks.join(", "))
    }
}

/// The hub's copy of the custom social preview as its type and size; never its bytes (PRO-074).
fn preview_line(repository: &Value) -> String {
    let Some(preview) = repository.get("preview").filter(|value| value.is_object()) else {
        return "-".to_owned();
    };
    let kind = text(preview, "mediaType")
        .strip_prefix("image/")
        .unwrap_or("image")
        .to_uppercase();
    let bytes = preview.get("byteSize").and_then(Value::as_i64).unwrap_or(0);
    format!("custom image ({kind}, {} KiB)", (bytes + 1023) / 1024)
}

/// The facts that the hub stores from GitHub (PRO-071, PRO-074).
fn repository_facts(table: &mut Table, repository: &Value) {
    table.pair("Language", text(repository, "primaryLanguage"));
    table.pair("Last commit", text(repository, "lastCommitAt"));
    table.pair("Commits", count(repository, "commitCount"));
    table.pair("Stars", count(repository, "stars"));
    table.pair("Size KiB", count(repository, "sizeKib"));
    table.pair("Created", text(repository, "createdAt"));
    table.pair("Preview", preview_line(repository));
}

fn state(name: &str) -> Cell {
    let tone = if name == "CONFIRMED" {
        Tone::Good
    } else {
        Tone::Warning
    };
    Cell::toned(name, tone)
}

fn resource_line(resource: &Value) -> String {
    let evidence: Vec<String> = many(resource, "evidence")
        .iter()
        .map(|sign| match sign.get("path").and_then(Value::as_str) {
            Some(path) => format!("{} {path}", text(sign, "sign")),
            None => text(sign, "sign").to_owned(),
        })
        .collect();
    format!(
        "{} found {} ({})",
        text(resource, "kind"),
        text(resource, "foundAt"),
        evidence.join(", ")
    )
}

#[must_use]
pub fn list<T: Serialize>(projects: &T) -> Table {
    let projects = serde_json::to_value(projects).unwrap_or_default();
    let mut table = Table::new(vec![
        "SLUG",
        "NAME",
        "GROUP",
        "LANGUAGE",
        "LAST COMMIT",
        "REPOSITORIES",
        "RESOURCES",
        "SYNCED",
    ]);
    for edge in many(&projects, "edges") {
        let project = &edge["node"];
        // The hub sorts and filters by the first repository, so the list shows its facts.
        let first = &project["repositories"][0];
        table.row(vec![
            text(project, "slug").into(),
            text(project, "name").into(),
            text(&project["group"], "name").into(),
            text(first, "primaryLanguage").into(),
            text(first, "lastCommitAt").into(),
            many(project, "repositories").len().to_string().into(),
            many(project, "resources").len().to_string().into(),
            text(project, "syncedAt").into(),
        ]);
    }
    table
}

#[must_use]
pub fn record<T: Serialize>(project: &T) -> Table {
    let project = serde_json::to_value(project).unwrap_or_default();
    let mut table = Table::record();
    table.pair("Slug", text(&project, "slug"));
    table.pair("Name", text(&project, "name"));
    table.pair("ID", text(&project, "id"));
    table.pair("Group", text(&project["group"], "name"));
    table.pair("Synced", text(&project, "syncedAt"));
    for repository in many(&project, "repositories") {
        table.pair("Repository", repository_line(repository));
        repository_facts(&mut table, repository);
    }
    for resource in many(&project, "resources") {
        table.pair("Resource", resource_line(resource));
        table.pair("State", state(text(resource, "state")));
    }
    table
}

#[must_use]
pub fn resources<T: Serialize>(resources: &T) -> Table {
    let resources = serde_json::to_value(resources).unwrap_or_default();
    let mut table = Table::new(vec!["ID", "KIND", "STATE", "CONFIRMED"]);
    for resource in resources.as_array().map_or(&[][..], Vec::as_slice) {
        table.row(vec![
            text(resource, "id").into(),
            text(resource, "kind").into(),
            state(text(resource, "state")),
            text(resource, "confirmedAt").into(),
        ]);
    }
    table
}
