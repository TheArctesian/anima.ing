//! `anima model search`, `featured` and `community`: the search of Hugging Face that the hub
//! makes (R-746; compute plan Section 4.1.1; LIBM-004). Each text of a result comes
//! from Hugging Face (MCP-008).

pub mod documents;

use documents::{
    ModelCommunity, ModelFeatured, ModelHubSearch, ModelSetCommunity, model_community,
    model_featured, model_hub_search, model_set_community,
};

use crate::failure::Failure;
use crate::hub::{Hub, HubError};
use crate::invocation::Invocation;
use crate::output::Table;
use crate::output::text::enum_name;

#[derive(Clone, Copy, Debug, Default, clap::ValueEnum)]
pub enum Sort {
    #[default]
    Downloads,
    Likes,
    Trending,
    Newest,
}

impl From<Sort> for model_hub_search::ModelHubSort {
    fn from(sort: Sort) -> Self {
        match sort {
            Sort::Downloads => Self::DOWNLOADS,
            Sort::Likes => Self::LIKES,
            Sort::Trending => Self::TRENDING,
            Sort::Newest => Self::NEWEST,
        }
    }
}

#[derive(Debug, clap::Args)]
pub struct SearchArgs {
    /// The words to find; none lists the most popular.
    #[arg(default_value = "")]
    text: String,
    /// The order, largest or newest first.
    #[arg(long, value_enum, default_value_t)]
    sort: Sort,
    /// Search all public owners when the hub's community setting is on.
    /// This filter never changes the setting; read it with anima model community.
    #[arg(long)]
    community: bool,
    /// At most this many repositories, 1 to 50.
    #[arg(long, default_value_t = 30)]
    first: i64,
}

/// The search of `args`, as the command and the MCP tool ask it.
///
/// # Errors
/// The hub's refusal.
#[expect(
    clippy::too_many_arguments,
    reason = "the arguments of Query.modelHubSearch, shared by the command and the MCP tool"
)]
pub async fn fetch(
    hub: &Hub,
    text: String,
    sort: Sort,
    community: bool,
    first: i64,
) -> Result<model_hub_search::ModelHubSearchModelHubSearch, HubError> {
    let scope = if community {
        model_hub_search::ModelHubScope::COMMUNITY
    } else {
        model_hub_search::ModelHubScope::APPROVED
    };
    Ok(hub
        .run::<ModelHubSearch>(model_hub_search::Variables {
            text,
            scope,
            sort: sort.into(),
            first,
        })
        .await?
        .model_hub_search)
}

impl SearchArgs {
    /// Prints one row for each repository, or with `--json` the answer.
    ///
    /// # Errors
    /// The hub's refusal; a missing token.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let search = fetch(&hub, self.text, self.sort, self.community, self.first).await?;
        invocation.output.data(&search, |search| {
            let mut table = Table::new(vec![
                "REPOSITORY",
                "FORMATS",
                "DOWNLOADS",
                "LIKES",
                "TASK",
                "APPROVED",
            ]);
            for each in &search.repositories {
                let formats: Vec<String> = each.formats.iter().map(enum_name).collect();
                table.row(vec![
                    each.repository.as_str().into(),
                    formats.join(", ").into(),
                    each.downloads.to_string().into(),
                    each.likes.to_string().into(),
                    each.task.as_deref().unwrap_or("").into(),
                    if each.approved { "yes" } else { "no" }.into(),
                ]);
            }
            table
        })?;
        if search.organisations_left_out > 0 {
            invocation.output.note(&format!(
                "{} approved organisations were not searched: only 8 are.",
                search.organisations_left_out
            ));
        }
        invocation
            .output
            .note("Add one with anima model add <organisation/name>.");
        Ok(())
    }
}

#[derive(Debug, clap::Args)]
pub struct FeaturedArgs {}

/// Reads the curated repository names without fetching from the provider.
///
/// # Errors
/// The hub's refusal.
pub async fn featured(hub: &Hub) -> Result<Vec<String>, HubError> {
    Ok(hub
        .run::<ModelFeatured>(model_featured::Variables)
        .await?
        .featured_model_repositories)
}

/// Reads whether a search may use the community scope.
///
/// # Errors
/// The hub's refusal.
pub async fn community_enabled(hub: &Hub) -> Result<bool, HubError> {
    Ok(hub
        .run::<ModelCommunity>(model_community::Variables)
        .await?
        .model_hub_community_search)
}

impl FeaturedArgs {
    /// Prints the featured list of Anima.
    ///
    /// # Errors
    /// The hub's refusal; a missing token.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let featured = featured(&invocation.hub()?).await?;
        invocation.output.data(&featured, |featured| {
            let mut table = Table::new(vec!["REPOSITORY"]);
            for each in featured {
                table.row(vec![each.as_str().into()]);
            }
            table
        })
    }
}

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum Switch {
    On,
    Off,
}

#[derive(Debug, clap::Args)]
pub struct CommunityArgs {
    /// Read the global setting, or sign in as an operator to turn it on or off.
    state: Option<Switch>,
}

impl CommunityArgs {
    /// Shows or sets the community search.
    ///
    /// # Errors
    /// The hub's refusal (FORBIDDEN for an API key or an agent); a missing token.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let on = match self.state {
            None => community_enabled(&hub).await?,
            Some(state) => {
                hub.run::<ModelSetCommunity>(model_set_community::Variables {
                    on: matches!(state, Switch::On),
                })
                .await?
                .set_model_hub_community_search
            }
        };
        invocation.output.data(&on, |on| {
            let mut table = Table::record();
            table.pair("Community search", if *on { "on" } else { "off" });
            table
        })
    }
}
