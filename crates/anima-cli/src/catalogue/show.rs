//! `anima catalogue show` (task H38): environment variables by name, never a value.

use super::documents::{CatalogueShow, catalogue_show};
use super::list::{NOT_TESTED, words};
use crate::failure::Failure;
use crate::hub::Hub;
use crate::invocation::Invocation;
use crate::output::Table;

pub type Entry = catalogue_show::CatalogueShowCatalogueEntry;

#[derive(Debug, clap::Args)]
pub struct ShowArgs {
    /// The identifier of the entry, as `anima catalogue list` shows it.
    id: String,
}

/// The listed entry `id`.
///
/// # Errors
/// [`Failure::NotFound`] when the hub lists no such entry; the hub's refusal.
pub async fn fetch(hub: &Hub, id: &str) -> Result<Entry, Failure> {
    let variables = catalogue_show::Variables { id: id.to_owned() };
    hub.run::<CatalogueShow>(variables)
        .await?
        .catalogue_entry
        .ok_or_else(|| Failure::NotFound {
            message: format!("The catalogue lists no entry {id}."),
            hint: None,
        })
}

impl ShowArgs {
    /// Prints the fields of the entry, then its Compose file; with `--json`, the K1
    /// `CatalogueEntry`.
    ///
    /// # Errors
    /// [`Failure::NotFound`] for an entry that is not listed; the hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let entry = fetch(&invocation.hub()?, &self.id).await?;
        invocation.output.data(&entry, table)?;
        if !invocation.output.json() {
            invocation.output.line("")?;
            invocation.output.file(&entry.compose_file)?;
        }
        Ok(())
    }
}

fn or_dash(list: &[String]) -> String {
    if list.is_empty() {
        "-".to_owned()
    } else {
        list.join(", ")
    }
}

/// The tier in words, with the publisher and the day of its data for a generated entry.
fn tier(entry: &Entry) -> String {
    match &entry.origin {
        Some(origin) => format!(
            "{} from {} (data of {}); not tested by Anima",
            words(&entry.tier),
            origin.publisher,
            origin.read
        ),
        None => format!("{} by Anima", words(&entry.tier)),
    }
}

/// Who read a generated entry and when (SF-255); `-` for a tested entry.
fn reviewed(entry: &Entry) -> String {
    match (&entry.origin, &entry.reviewed_by, &entry.reviewed_on) {
        (_, Some(by), Some(on)) => format!("by {by} on {on}"),
        (Some(_), _, _) => "not reviewed".to_owned(),
        (None, _, _) => "-".to_owned(),
    }
}

/// The class in words, with the reason for a shell (OD-HOST-54).
fn class(entry: &Entry) -> String {
    if matches!(entry.class, catalogue_show::CatalogueEntryClass::SHELL) {
        "shell: needs a password made on the machine; no public route; only a person in the \
         Anima app in a web browser installs it"
            .to_owned()
    } else {
        words(&entry.class)
    }
}

/// What the application needs of a machine (HOST-058); unknown when nobody read it.
fn needs(entry: &Entry) -> String {
    let Some(needs) = &entry.needs else {
        return "not read: the fit checks no memory, disk or GPU".to_owned();
    };
    let mut parts = vec![format!("{} MiB memory", needs.memory_mib)];
    if let Some(disk) = needs.disk_gib {
        parts.push(format!("{disk} GiB free disk"));
    }
    let video =
        (needs.gpu_memory_mib).map_or_else(String::new, |mib| format!(" ({mib} MiB video memory)"));
    match needs.gpu {
        catalogue_show::CatalogueGpu::NONE => parts.push("no GPU".to_owned()),
        _ => parts.push(format!("GPU {}{video}", words(&needs.gpu))),
    }
    parts.join(", ")
}

/// Whether the licence of the upstream project allows Anima Cloud (HOST-059).
fn paid_hosting(entry: &Entry) -> String {
    let Some(hosting) = &entry.paid_hosting else {
        return "licence not read: never on Anima Cloud".to_owned();
    };
    let state = if hosting.allowed {
        "allowed on Anima Cloud"
    } else {
        "not allowed: never on Anima Cloud"
    };
    let note = (hosting.note.as_deref()).map_or_else(String::new, |note| format!(". {note}"));
    format!("{state} ({}, read {}){note}", hosting.license, hosting.read)
}

/// How a person first signs in (HOST-072), with the variable that Hosting shows one time or the
/// service whose log holds the value; `-` for a generated entry that nobody read.
fn sign_in(entry: &Entry) -> String {
    let Some(sign_in) = &entry.sign_in else {
        return "-".to_owned();
    };
    match (&sign_in.variable, &sign_in.service) {
        (Some(variable), _) => format!(
            "{} ({variable}, shown once after the install)",
            sign_in.note
        ),
        (None, Some(service)) => format!("{} (log of {service})", sign_in.note),
        (None, None) => sign_in.note.clone(),
    }
}

/// Why the entry is not installed again, and the entry that replaces it (HOST-065).
fn deprecation(deprecated: &catalogue_show::CatalogueShowCatalogueEntryDeprecated) -> String {
    match &deprecated.replacement {
        Some(replacement) => format!("{} Use {} instead.", deprecated.note, replacement.id),
        None => deprecated.note.clone(),
    }
}

fn table(entry: &Entry) -> Table {
    let mut table = Table::record();
    table.pair("ID", entry.id.as_str());
    table.pair("Name", entry.name.as_str());
    table.pair("Description", entry.description.as_str());
    table.pair("Kind", words(&entry.kind));
    table.pair("Version", entry.version.as_str());
    table.pair("Revision", entry.revision.to_string());
    if let Some(deprecated) = &entry.deprecated {
        table.pair("Deprecated", deprecation(deprecated));
    }
    table.pair("Author", entry.author.as_str());
    table.pair("Tags", or_dash(&entry.tags));
    table.pair("Documentation", entry.documentation_url.as_str());
    let marks: Vec<String> = entry.marks.iter().map(words).collect();
    table.pair("Marks", or_dash(&marks));
    let ports: Vec<String> = (entry.network_ports.iter())
        .map(|open| format!("{} ({})", open.port, open.protocols.join(", ")))
        .collect();
    table.pair("Ports on the network", or_dash(&ports));
    table.pair("Tier", tier(entry));
    table.pair("Reviewed", reviewed(entry));
    table.pair("Class", class(entry));
    let streams: Vec<String> = (entry.streams.iter())
        .map(|stream| format!("{} ({})", stream.port, stream.protocols.join(", ")))
        .collect();
    table.pair("Streams", or_dash(&streams));
    let optional: Vec<String> = (entry.optional_parts.iter())
        .map(|part| {
            let state = if part.on { "on" } else { "off" };
            let setting = if part.needs_machine_setting {
                ", needs a machine setting"
            } else {
                ""
            };
            format!("{} {} ({state}{setting})", words(&part.kind), part.path)
        })
        .collect();
    table.pair("Optional parts", or_dash(&optional));
    table.pair("Digests", or_dash(&entry.digests));
    let tested = entry.last_machine_test.as_deref().unwrap_or(NOT_TESTED);
    table.pair("Machine test", tested);
    table.pair("Pinned", entry.pinned.as_str());
    let install = entry.install.reason.as_deref().unwrap_or("possible");
    table.pair("Install", install);
    if entry.install.needs_open_to_network {
        table.pair("Machine setting", "Open to the network");
    }
    table.pair("Variables", or_dash(&entry.environment_variables));
    table.pair("Needs", needs(entry));
    table.pair("Paid hosting", paid_hosting(entry));
    table.pair("Sign-in", sign_in(entry));
    table.pair("GPU forms", or_dash(&entry.gpu_forms));
    table
}
