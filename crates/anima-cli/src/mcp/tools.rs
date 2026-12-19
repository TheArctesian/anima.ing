//! A tool calls its noun's typed documents through [`Hub`], never the `anima` program
//! (MCP-001, CMD-003).

pub mod agents;
pub mod billing;
pub mod bots;
pub mod checks;
pub mod devices;
pub mod domains;
pub mod events;
pub mod extensions;
pub mod hosting;
use crate::library::tools as library;
pub mod link;
pub mod maintenance;
pub use devices::model;
pub mod notifications;
pub mod projects;
pub use projects::jobs;
pub mod releases;
pub mod repositories;
pub mod retention;
pub mod secrets;
pub mod sessions;
pub mod shared_records;
pub mod sources;
pub mod vpn;
pub mod web;

use rmcp::model::JsonObject;
use serde_json::Value;

use super::catalogue::{Kind, ToolSet};
use super::definition::Definition;
use super::outcome::ToolError;
use crate::billing::account::Account;
use crate::hub::Hub;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Devices(devices::DeviceTool),
    Thresholds(devices::thresholds::ThresholdTool),
    Hosting(hosting::HostingTool),
    Checks(checks::CheckTool),
    Maintenance(maintenance::MaintenanceTool),
    Events(events::EventTool),
    Sessions(sessions::SessionTool),
    Notifications(notifications::NotificationTool),
    Web(web::WebTool),
    Routes(devices::routes::RouteTool),
    Domains(domains::DomainTool),
    Models(model::ModelTool),
    Releases(releases::ReleaseTool),
    Vpn(vpn::VpnTool),
    Retention(retention::RetentionTool),
    Link(link::LinkTool),
    Library(library::LibraryTool),
    Extensions(extensions::ExtensionTool),
    Sources(sources::SourceTool),
    Projects(projects::ProjectTool),
    Jobs(jobs::JobTool),
    Repositories(repositories::RepositoryTool),
    Timeline(shared_records::timeline::TimelineTool),
    Records(shared_records::links::RecordTool),
    Files(shared_records::files::FileTool),
    Extractions(shared_records::extractions::ExtractionTool),
    Places(shared_records::places::PlaceTool),
    Locations(shared_records::locations::LocationTool),
    Reminders(shared_records::reminders::ReminderTool),
    Agents(agents::AgentTool),
    Bots(bots::BotTool),
    Secrets(secrets::SecretTool),
    Billing(billing::BillingTool),
    Cloud(crate::cloud::CloudTool),
}

impl Tool {
    #[must_use]
    pub fn all() -> Vec<Self> {
        let mut tools: Vec<Self> = Vec::new();
        tools.extend(devices::DeviceTool::ALL.map(Self::Devices));
        tools.extend(devices::thresholds::ThresholdTool::ALL.map(Self::Thresholds));
        tools.extend(hosting::HostingTool::ALL.map(Self::Hosting));
        tools.extend(checks::CheckTool::ALL.map(Self::Checks));
        tools.extend(maintenance::MaintenanceTool::ALL.map(Self::Maintenance));
        tools.extend(events::EventTool::ALL.map(Self::Events));
        tools.extend(sessions::SessionTool::ALL.map(Self::Sessions));
        tools.extend(notifications::NotificationTool::ALL.map(Self::Notifications));
        tools.extend(web::WebTool::ALL.map(Self::Web));
        tools.extend(devices::routes::RouteTool::ALL.map(Self::Routes));
        tools.extend(domains::DomainTool::ALL.map(Self::Domains));
        tools.extend(model::ModelTool::ALL.map(Self::Models));
        tools.extend(releases::ReleaseTool::ALL.map(Self::Releases));
        tools.extend(vpn::VpnTool::ALL.map(Self::Vpn));
        tools.extend(retention::RetentionTool::ALL.map(Self::Retention));
        tools.extend(link::LinkTool::ALL.map(Self::Link));
        tools.extend(library::LibraryTool::ALL.map(Self::Library));
        tools.extend(extensions::ExtensionTool::ALL.map(Self::Extensions));
        tools.extend(sources::SourceTool::ALL.map(Self::Sources));
        tools.extend(projects::ProjectTool::ALL.map(Self::Projects));
        tools.extend(jobs::JobTool::ALL.map(Self::Jobs));
        tools.extend(repositories::RepositoryTool::ALL.map(Self::Repositories));
        tools.extend(shared_records::timeline::TimelineTool::ALL.map(Self::Timeline));
        tools.extend(shared_records::links::RecordTool::ALL.map(Self::Records));
        tools.extend(shared_records::files::FileTool::ALL.map(Self::Files));
        tools.extend(shared_records::extractions::ExtractionTool::ALL.map(Self::Extractions));
        tools.extend(shared_records::places::PlaceTool::ALL.map(Self::Places));
        tools.extend(shared_records::locations::LocationTool::ALL.map(Self::Locations));
        tools.extend(shared_records::reminders::ReminderTool::ALL.map(Self::Reminders));
        tools.extend(agents::AgentTool::ALL.map(Self::Agents));
        tools.extend(bots::BotTool::ALL.map(Self::Bots));
        tools.extend(secrets::SecretTool::ALL.map(Self::Secrets));
        tools.extend(billing::BillingTool::ALL.map(Self::Billing));
        tools.extend(crate::cloud::CloudTool::ALL.map(Self::Cloud));
        tools
    }

    #[must_use]
    pub const fn set(self) -> ToolSet {
        match self {
            Self::Devices(_) | Self::Secrets(_) | Self::Hosting(_) | Self::Thresholds(_) => {
                ToolSet::Devices
            }
            Self::Checks(_) => ToolSet::Checks,
            Self::Maintenance(_) => ToolSet::Maintenance,
            Self::Events(_) => ToolSet::Events,
            Self::Sessions(_) => ToolSet::Sessions,
            Self::Notifications(_) => ToolSet::Notifications,
            Self::Web(_) | Self::Routes(_) | Self::Domains(_) => ToolSet::Web,
            Self::Models(_) => ToolSet::Models,
            Self::Releases(_) => ToolSet::Releases,
            Self::Vpn(_) => ToolSet::Vpn,
            Self::Retention(_) => ToolSet::Retention,
            Self::Link(_) => ToolSet::Link,
            Self::Library(_) | Self::Extensions(_) => ToolSet::Extensions,
            Self::Sources(_) => ToolSet::Sources,
            Self::Projects(_) | Self::Jobs(_) => ToolSet::Projects,
            Self::Repositories(_) => ToolSet::Repositories,
            Self::Timeline(_) => ToolSet::Timeline,
            Self::Records(_)
            | Self::Files(_)
            | Self::Extractions(_)
            | Self::Places(_)
            | Self::Locations(_)
            | Self::Reminders(_) => ToolSet::Records,
            Self::Agents(_) => ToolSet::Agents,
            Self::Bots(_) => ToolSet::Bots,
            Self::Billing(_) => ToolSet::Billing,
            Self::Cloud(_) => ToolSet::Cloud,
        }
    }

    #[must_use]
    pub fn definition(self) -> Definition {
        match self {
            Self::Devices(tool) => tool.definition(),
            Self::Thresholds(tool) => tool.definition(),
            Self::Hosting(tool) => tool.definition(),
            Self::Checks(tool) => tool.definition(),
            Self::Maintenance(tool) => tool.definition(),
            Self::Events(tool) => tool.definition(),
            Self::Sessions(tool) => tool.definition(),
            Self::Notifications(tool) => tool.definition(),
            Self::Web(tool) => tool.definition(),
            Self::Routes(tool) => tool.definition(),
            Self::Domains(tool) => tool.definition(),
            Self::Models(tool) => tool.definition(),
            Self::Releases(tool) => tool.definition(),
            Self::Vpn(tool) => tool.definition(),
            Self::Retention(tool) => tool.definition(),
            Self::Link(tool) => tool.definition(),
            Self::Library(tool) => tool.definition(),
            Self::Extensions(tool) => tool.definition(),
            Self::Sources(tool) => tool.definition(),
            Self::Projects(tool) => tool.definition(),
            Self::Jobs(tool) => tool.definition(),
            Self::Repositories(tool) => tool.definition(),
            Self::Timeline(tool) => tool.definition(),
            Self::Records(tool) => tool.definition(),
            Self::Files(tool) => tool.definition(),
            Self::Extractions(tool) => tool.definition(),
            Self::Places(tool) => tool.definition(),
            Self::Locations(tool) => tool.definition(),
            Self::Reminders(tool) => tool.definition(),
            Self::Agents(tool) => tool.definition(),
            Self::Bots(tool) => tool.definition(),
            Self::Secrets(tool) => tool.definition(),
            Self::Billing(tool) => tool.definition(),
            Self::Cloud(tool) => tool.definition(),
        }
    }

    /// The billing tool reads the Anima.ing account with `account`, never `hub` (HM-T68).
    ///
    /// # Errors
    /// [`ToolError`] for wrong arguments, a refusal before the hub, or the hub's refusal.
    #[expect(
        clippy::cognitive_complexity,
        reason = "a flat dispatch with one arm for each tool set"
    )]
    pub async fn call(
        self,
        hub: &Hub,
        account: Option<&Account>,
        arguments: Option<JsonObject>,
    ) -> Result<Value, ToolError> {
        match self {
            Self::Devices(tool) => tool.call(hub, arguments).await,
            Self::Thresholds(tool) => tool.call(hub, arguments).await,
            Self::Hosting(tool) => tool.call(hub, arguments).await,
            Self::Checks(tool) => tool.call(hub, arguments).await,
            Self::Maintenance(tool) => tool.call(hub, arguments).await,
            Self::Events(tool) => tool.call(hub, arguments).await,
            Self::Sessions(tool) => tool.call(hub, arguments).await,
            Self::Notifications(tool) => tool.call(hub, arguments).await,
            Self::Web(tool) => tool.call(hub, arguments).await,
            Self::Routes(tool) => tool.call(hub, arguments).await,
            Self::Domains(tool) => tool.call(hub, arguments).await,
            Self::Models(tool) => tool.call(hub, arguments).await,
            Self::Releases(tool) => tool.call(hub, arguments).await,
            Self::Vpn(tool) => tool.call(hub, arguments).await,
            Self::Retention(tool) => tool.call(hub, arguments).await,
            Self::Link(tool) => tool.call(hub, arguments).await,
            Self::Library(tool) => tool.call(hub, arguments).await,
            Self::Extensions(tool) => tool.call(hub, arguments).await,
            Self::Sources(tool) => tool.call(hub, arguments).await,
            Self::Projects(tool) => tool.call(hub, arguments).await,
            Self::Jobs(tool) => tool.call(hub, arguments).await,
            Self::Repositories(tool) => tool.call(hub, arguments).await,
            Self::Timeline(tool) => tool.call(hub, arguments).await,
            Self::Records(tool) => tool.call(hub, arguments).await,
            Self::Files(tool) => tool.call(hub, arguments).await,
            Self::Extractions(tool) => tool.call(hub, arguments).await,
            Self::Places(tool) => tool.call(hub, arguments).await,
            Self::Locations(tool) => tool.call(hub, arguments).await,
            Self::Reminders(tool) => tool.call(hub, arguments).await,
            Self::Agents(tool) => tool.call(hub, arguments).await,
            Self::Bots(tool) => tool.call(hub, arguments).await,
            Self::Secrets(tool) => tool.call(hub, arguments).await,
            Self::Billing(tool) => tool.call(account, arguments).await,
            Self::Cloud(tool) => tool.call(account, arguments).await,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub tool: Tool,
    pub set: ToolSet,
    pub name: &'static str,
    pub definition: Definition,
}

impl Entry {
    #[must_use]
    pub const fn kind(&self) -> Kind {
        self.definition.access.kind()
    }
}

#[must_use]
pub fn catalogue() -> Vec<Entry> {
    Tool::all()
        .into_iter()
        .map(|tool| {
            let definition = tool.definition();
            Entry {
                tool,
                set: tool.set(),
                name: definition.name,
                definition,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn mcp_011_every_name_is_anima_noun_verb_and_unique() {
        let mut seen = HashSet::new();
        for tool in Tool::all() {
            let name = tool.definition().name;
            assert!(
                name.starts_with("anima_") && name.matches('_').count() >= 2,
                "{name}"
            );
            assert!(seen.insert(name), "{name} twice");
        }
    }

    #[test]
    fn job_lookup_schema_allows_a_missing_job() {
        let tool = Tool::Jobs(jobs::JobTool::Get).definition().tool();
        let schema = tool.output_schema.expect("job lookup has an output schema");
        assert_eq!(
            schema["properties"]["job"]["type"],
            serde_json::json!(["object", "null"])
        );
    }

    /// A meaning whose first sentence, outside brackets, says that the field itself can be null.
    /// A null inside brackets or in a later sentence is about a member of the field.
    fn says_null(meaning: &str) -> bool {
        let mut depth = 0_u32;
        let outside: String = meaning
            .chars()
            .filter(|letter| match letter {
                '(' => {
                    depth += 1;
                    false
                }
                ')' => {
                    depth = depth.saturating_sub(1);
                    false
                }
                _ => depth == 0,
            })
            .collect();
        let first = outside.to_lowercase();
        let first = first.split(". ").next().unwrap_or_default();
        let first = first.trim_end_matches('.');
        first.starts_with("null")
            || first.ends_with("or null")
            || first.contains("; null")
            || first.contains(", or null")
    }

    #[test]
    fn trl_001_a_field_that_can_be_null_allows_null() {
        let mut wrong = Vec::new();
        for tool in Tool::all() {
            let definition = tool.definition();
            let Some(Value::Object(fields)) = definition.output.get("properties") else {
                continue;
            };
            for (field, schema) in fields {
                let meaning = schema["description"].as_str().unwrap_or_default();
                let nullable = schema["type"]
                    .as_array()
                    .is_some_and(|kinds| kinds.iter().any(|kind| kind == "null"));
                if says_null(meaning) && !nullable {
                    wrong.push(format!("{}.{field}: {meaning}", definition.name));
                }
            }
        }
        assert!(wrong.is_empty(), "these fields can be null: {wrong:?}");
    }

    #[test]
    fn trl_001_the_link_relay_and_the_vpn_picture_can_be_null() {
        let relay = Tool::Link(link::LinkTool::Relay).definition().tool();
        let relay = relay.output_schema.expect("an output schema");
        let vpn = Tool::Vpn(vpn::VpnTool::Status).definition().tool();
        let vpn = vpn.output_schema.expect("an output schema");
        let both = serde_json::json!(["object", "null"]);
        assert_eq!(relay["properties"]["next"]["type"], both);
        assert_eq!(
            relay["properties"]["moveStartedAt"]["type"],
            serde_json::json!(["string", "null"])
        );
        assert_eq!(vpn["properties"]["vpn"]["type"], both);
    }

    #[test]
    fn mcp_009_every_tool_has_a_description_and_an_object_output_schema() {
        for tool in Tool::all() {
            let definition = tool.definition();
            assert!(definition.description.len() > 40, "{}", definition.name);
            assert_eq!(
                definition.output.get("type").and_then(Value::as_str),
                Some("object"),
                "{}",
                definition.name
            );
        }
    }
}
