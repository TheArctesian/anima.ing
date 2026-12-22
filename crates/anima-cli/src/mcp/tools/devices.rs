mod agent_sessions;
mod agent_usage;
mod application_apply;
mod applications;
mod capabilities;
mod change;
mod compose_file;
mod compute_policy;
mod container_summary;
mod containers;
mod daemon;
#[path = "devices/group/edit.rs"]
mod group;
mod metrics;
pub mod model;
mod os_update;
mod read;
pub mod thresholds;
/// Its own tool set, kept with the other application tools of a device (H21).
pub use applications::routes;

use applications::{
    catalogue_entries, catalogue_updates, configuration, history, inventory, removal, repositories,
};

use rmcp::model::JsonObject;
use serde_json::Value;

use crate::hub::Hub;
use crate::mcp::definition::Definition;
use crate::mcp::outcome::ToolError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceTool {
    Group,
    OsUpdate,
    OsUpdateList,
    OsUpdateHistory,
    FleetOverview,
    Search,
    Get,
    Metrics,
    CapabilityList,
    ComputePolicyList,
    ComputePolicySet,
    AgentUsage,
    AgentSessions,
    ContainerList,
    ContainerInspect,
    ContainerStorage,
    ContainerVolume,
    ContainerPrunePlan,
    ContainerNetworks,
    ContainerUpdates,
    ContainerAction,
    ContainerActionStatus,
    ContainerUpdateSkip,
    ContainerUpdateUnskip,
    ContainerUpdateSkips,
    ApplicationList,
    ApplicationGet,
    ApplicationHistory,
    ApplicationConfiguration,
    ApplicationDiff,
    ApplicationRemovePlan,
    ApplicationApplyStatus,
    ApplicationApplyTargets,
    ApplicationApplies,
    ApplicationRemoveStatus,
    ApplicationSource,
    ApplicationRepositories,
    ApplicationBack,
    ApplicationBackStatus,
    AdoptedApplyStatus,
    ComposeCheck,
    ComposeFromRun,
    CatalogueList,
    CatalogueShow,
    CatalogueInstall,
    CatalogueProfiles,
    CataloguePlan,
    CatalogueApply,
    CatalogueOverrideStatus,
    CatalogueUpdates,
    CatalogueDiff,
    Create,
    SiteCreate,
    Wake,
    Update,
    Delete,
    DaemonNeedSet,
    ScreenSharingGet,
    ScreenSharingSetUp,
}

impl DeviceTool {
    pub const ALL: [Self; 59] = [
        Self::Group,
        Self::OsUpdate,
        Self::FleetOverview,
        Self::Search,
        Self::Get,
        Self::OsUpdateList,
        Self::OsUpdateHistory,
        Self::Metrics,
        Self::CapabilityList,
        Self::ComputePolicyList,
        Self::AgentUsage,
        Self::AgentSessions,
        Self::ContainerList,
        Self::ContainerInspect,
        Self::ContainerStorage,
        Self::ContainerVolume,
        Self::ContainerPrunePlan,
        Self::ContainerNetworks,
        Self::ContainerUpdates,
        Self::ContainerAction,
        Self::ContainerActionStatus,
        Self::ContainerUpdateSkip,
        Self::ContainerUpdateUnskip,
        Self::ContainerUpdateSkips,
        Self::ApplicationList,
        Self::ApplicationGet,
        Self::ApplicationHistory,
        Self::ApplicationConfiguration,
        Self::ApplicationDiff,
        Self::ApplicationRemovePlan,
        Self::ApplicationApplyStatus,
        Self::ApplicationApplyTargets,
        Self::ApplicationApplies,
        Self::ApplicationRemoveStatus,
        Self::ApplicationSource,
        Self::ApplicationRepositories,
        Self::ApplicationBack,
        Self::ApplicationBackStatus,
        Self::AdoptedApplyStatus,
        Self::ComposeCheck,
        Self::ComposeFromRun,
        Self::CatalogueList,
        Self::CatalogueShow,
        Self::CatalogueInstall,
        Self::CatalogueProfiles,
        Self::CataloguePlan,
        Self::CatalogueApply,
        Self::CatalogueOverrideStatus,
        Self::CatalogueUpdates,
        Self::CatalogueDiff,
        Self::Create,
        Self::SiteCreate,
        Self::Wake,
        Self::Update,
        Self::Delete,
        Self::ComputePolicySet,
        Self::DaemonNeedSet,
        Self::ScreenSharingGet,
        Self::ScreenSharingSetUp,
    ];

    #[must_use]
    pub fn definition(self) -> Definition {
        match self {
            Self::Group => group::definition(),
            Self::OsUpdate | Self::OsUpdateList | Self::OsUpdateHistory => {
                os_update::definition_of(self)
            }
            Self::ContainerInspect => container_summary::definition(),
            Self::Metrics => metrics::definition(),
            Self::CapabilityList => capabilities::definition(),
            Self::ComputePolicyList | Self::ComputePolicySet => compute_policy::definition_of(self),
            Self::DaemonNeedSet => daemon::need::definition(),
            Self::ScreenSharingGet | Self::ScreenSharingSetUp => {
                daemon::screen_sharing::definition(self)
            }
            Self::AgentUsage => agent_usage::definition(),
            Self::AgentSessions => agent_sessions::definition(),
            Self::ContainerList
            | Self::ContainerStorage
            | Self::ContainerVolume
            | Self::ContainerPrunePlan
            | Self::ContainerNetworks
            | Self::ContainerUpdates
            | Self::ContainerAction
            | Self::ContainerActionStatus
            | Self::ContainerUpdateSkip
            | Self::ContainerUpdateUnskip
            | Self::ContainerUpdateSkips => containers::definition_of(self),
            Self::ApplicationList => inventory::list_definition(),
            Self::ApplicationGet => inventory::get_definition(),
            Self::ApplicationHistory => history::definition(),
            Self::ApplicationConfiguration => configuration::definition(),
            Self::ApplicationDiff => configuration::diff_definition(),
            Self::ApplicationRepositories => repositories::definition(),
            Self::ApplicationRemovePlan => removal::definition(),
            Self::ApplicationApplyStatus
            | Self::ApplicationApplyTargets
            | Self::ApplicationApplies
            | Self::ApplicationRemoveStatus
            | Self::ApplicationSource
            | Self::ApplicationBack
            | Self::ApplicationBackStatus
            | Self::AdoptedApplyStatus => application_apply::definition_of(self),
            Self::ComposeCheck | Self::ComposeFromRun => compose_file::definition_of(self),
            Self::CatalogueList
            | Self::CatalogueShow
            | Self::CatalogueInstall
            | Self::CatalogueProfiles
            | Self::CataloguePlan
            | Self::CatalogueApply
            | Self::CatalogueOverrideStatus => catalogue_entries::definition_of(self),
            Self::CatalogueUpdates | Self::CatalogueDiff => catalogue_updates::definition_of(self),
            Self::FleetOverview | Self::Search | Self::Get => read::definition(self),
            other => change::definition(other),
        }
    }

    /// # Errors
    /// [`ToolError`] for wrong arguments or the hub's refusal.
    pub async fn call(self, hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
        match self {
            Self::ContainerInspect => container_summary::read(hub, arguments).await,
            Self::Group => group::call(hub, arguments).await,
            Self::OsUpdate | Self::OsUpdateList | Self::OsUpdateHistory => {
                os_update::call_of(self, hub, arguments).await
            }
            Self::FleetOverview => read::overview(hub).await,
            Self::Search => read::search(hub, arguments).await,
            Self::Get => read::get(hub, arguments).await,
            Self::Metrics => metrics::metrics(hub, arguments).await,
            Self::CapabilityList => capabilities::list(hub, arguments).await,
            Self::ComputePolicyList | Self::ComputePolicySet => {
                compute_policy::call(self, hub, arguments).await
            }
            Self::DaemonNeedSet => daemon::need::set(hub, arguments).await,
            Self::ScreenSharingGet | Self::ScreenSharingSetUp => {
                daemon::screen_sharing::call(self, hub, arguments).await
            }
            Self::AgentUsage | Self::AgentSessions => self.agents(hub, arguments).await,
            other => other.hosting_or_change(hub, arguments).await,
        }
    }

    async fn hosting_or_change(
        self,
        hub: &Hub,
        arguments: Option<JsonObject>,
    ) -> Result<Value, ToolError> {
        match self {
            Self::ContainerList
            | Self::ContainerStorage
            | Self::ContainerVolume
            | Self::ContainerPrunePlan
            | Self::ContainerNetworks
            | Self::ContainerUpdates
            | Self::ContainerAction
            | Self::ContainerActionStatus
            | Self::ContainerUpdateSkip
            | Self::ContainerUpdateUnskip
            | Self::ContainerUpdateSkips => containers::call(self, hub, arguments).await,
            Self::ApplicationList => inventory::list(hub, arguments).await,
            Self::ApplicationGet => inventory::get(hub, arguments).await,
            Self::ApplicationHistory => history::call(hub, arguments).await,
            Self::ApplicationConfiguration => configuration::call(hub, arguments).await,
            Self::ApplicationDiff => configuration::diff(hub, arguments).await,
            Self::ApplicationRepositories => repositories::call(hub, arguments).await,
            Self::ApplicationRemovePlan => removal::call(hub, arguments).await,
            Self::ApplicationApplyStatus
            | Self::ApplicationApplyTargets
            | Self::ApplicationApplies
            | Self::ApplicationRemoveStatus
            | Self::ApplicationSource
            | Self::ApplicationBack
            | Self::ApplicationBackStatus
            | Self::AdoptedApplyStatus => application_apply::call(self, hub, arguments).await,
            Self::ComposeCheck | Self::ComposeFromRun => {
                compose_file::call(self, hub, arguments).await
            }
            Self::CatalogueList
            | Self::CatalogueShow
            | Self::CatalogueInstall
            | Self::CatalogueProfiles
            | Self::CataloguePlan
            | Self::CatalogueApply
            | Self::CatalogueOverrideStatus => catalogue_entries::call(self, hub, arguments).await,
            Self::CatalogueUpdates | Self::CatalogueDiff => {
                catalogue_updates::call(self, hub, arguments).await
            }
            other => change::call(other, hub, arguments).await,
        }
    }

    async fn agents(self, hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
        if matches!(self, Self::AgentSessions) {
            agent_sessions::sessions(hub, arguments).await
        } else {
            agent_usage::usage(hub, arguments).await
        }
    }
}
