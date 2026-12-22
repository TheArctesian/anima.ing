//! Text output for Catalogue plans. JSON retains the individual observation states.

use super::{
    InstallForm, Observation, Plan, PortOverlap, catalogue_plan_recipe::CatalogueInstallRefusal,
    setup_has_a_step,
};
use crate::output::Table;

impl<T> Observation<T> {
    pub(super) fn show(&self, value: impl FnOnce(&T) -> String) -> String {
        match self {
            Self::Observed {
                read_at,
                value: data,
            } => format!("{} · {read_at}", value(data)),
            Self::Unknown { read_at, code } => explanation("Unknown", code, read_at.as_deref()),
            Self::Refused { read_at, code } => explanation("Refused", code, Some(read_at)),
        }
    }
}

fn explanation(state: &str, code: &str, read_at: Option<&str>) -> String {
    read_at.map_or_else(
        || format!("{state} · {code}"),
        |at| format!("{state} · {code} · {at}"),
    )
}

pub(super) fn port_summary(observed: &PortOverlap) -> String {
    let overlaps = observed
        .overlaps
        .iter()
        .map(|item| format!("{} ({})", item.port, item.container));
    let mut summary = overlaps.collect::<Vec<_>>().join(", ");
    if !observed.complete {
        if !summary.is_empty() {
            summary.push_str(" · ");
        }
        summary.push_str("One or more Docker bindings could not be read");
    } else if summary.is_empty() {
        summary = "No matching Docker-published port was reported".into();
    }
    summary
}

/// H224: the H69 setup command of the same machine, when it gives guidance for these observations.
pub(super) fn setup_pointer(
    table: &mut Table,
    machine_id: &str,
    ports: &Observation<PortOverlap>,
    advertised: &Observation<bool>,
) {
    if setup_has_a_step(ports, advertised) {
        table.pair("Setup", format!("anima hosting setup {machine_id}"));
    }
}

pub(super) fn table(report: &Plan) -> Table {
    let mut table = Table::record();
    table.pair(
        "Catalogue recipe",
        format!("{} ({})", report.entry_name, report.entry_id),
    );
    table.pair("Recipe revision", report.recipe_revision.as_str());
    table.pair("Catalogue read at", report.recipe_read_at.as_str());
    table.pair("Image digests", names(&report.image_digests));
    table.pair(
        "Machine",
        format!("{} ({})", report.machine_name, report.machine_id),
    );
    table.pair("Monitored state", report.monitored_status.as_str());
    table.pair(
        "Hub device record read at",
        report.machine_record_read_at.as_str(),
    );
    table.pair(
        "Compose advertisement",
        report.compose_advertisement.show(|listed| {
            if *listed {
                "Recently advertised".into()
            } else {
                "No recent advertisement in the Hub".into()
            }
        }),
    );
    table.pair("Compose file", report.install_form.show(form_summary));
    table.pair(
        "Processor",
        report.platform_fit.show(super::platform::summary),
    );
    declared_requirements(&mut table, report);
    table.pair(
        "Docker published-port overlap",
        report.published_port_overlap.show(port_summary),
    );
    setup_pointer(
        &mut table,
        &report.machine_id,
        &report.published_port_overlap,
        &report.compose_advertisement,
    );
    table.pair(
        "Open to the network",
        if report.default_install.needs_open_to_network {
            "Required · machine setting unchecked"
        } else {
            "No requirement listed by the recipe"
        },
    );
    table.pair("Default request", default_request(report));
    table.pair("Scope", report.scope);
    table
}

/// The reason of `compose.yaml` starts with its name; a GPU form gets its file in front.
fn form_summary(form: &InstallForm) -> String {
    if form.backend.is_some() {
        format!("{} · {}", form.file, form.reason)
    } else {
        form.reason.clone()
    }
}

fn default_request(report: &Plan) -> &str {
    match &report.default_install.refusal {
        Some(CatalogueInstallRefusal::GENERATED_NEEDS_DIGEST) => {
            "Requires an exact listed image digest"
        }
        Some(_) => report
            .default_install
            .reason
            .as_deref()
            .unwrap_or("Refused"),
        None => "No recipe-level refusal reported",
    }
}

fn declared_requirements(table: &mut Table, report: &Plan) {
    if let Some(requirements) = &report.requirements {
        let ports: Vec<_> = requirements
            .published_ports
            .iter()
            .map(ToString::to_string)
            .collect();
        table.pair("Declared published ports", names(&ports));
        table.pair("Declared volumes", names(&requirements.volumes));
        table.pair(
            "Declared bind mounts",
            requirements.bind_mount_count.to_string(),
        );
    } else {
        table.pair("Recipe requirements", "Unknown · RECIPE_SHAPE");
    }
    table.pair("Environment binding names", names(&report.binding_names));
}

fn names(values: &[String]) -> String {
    if values.is_empty() {
        "None listed".into()
    } else {
        values.join(", ")
    }
}
