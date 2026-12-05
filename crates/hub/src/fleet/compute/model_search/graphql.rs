//! The GraphQL roots of the search of Hugging Face (K1; R-NEW-modelbrowse, Section 4.1.1).
//! `setModelHubCommunitySearch` writes its change, audit entry and event in one transaction.

use std::sync::{LazyLock, Mutex};

use async_graphql::{Context, Error as GraphQlError, Object, Result, SimpleObject};
use chrono::{DateTime, Utc};
use serde_json::json;

use super::{Error, FEATURED, HuggingFaceSearch, Listed, Memory, Request, Scope, Search, Sort};
use crate::{
    api_errors::{ErrorCode, begin, coded, commit, internal, invalid, pool, schema_dependency},
    fleet::{
        access::Authenticated,
        compute::library::{self, Format, graphql::person_only},
        events::{AuditAction, AuditTarget, Operator, Severity, Source, Trail, TrailEntry},
    },
};

/// The kept answers and the counts of the searches of this hub process.
static MEMORY: LazyLock<Mutex<Memory>> = LazyLock::new(Mutex::default);
/// One HTTP client for the process, built at the first search, so a refused or kept search builds none.
static SOURCE: LazyLock<Result<HuggingFaceSearch, super::SourceError>> =
    LazyLock::new(HuggingFaceSearch::new);

#[derive(SimpleObject)]
#[graphql(name = "ModelHubRepository")]
struct RepositoryView {
    repository: String,
    organisation: String,
    approved: bool,
    featured: bool,
    formats: Vec<Format>,
    downloads: i32,
    likes: i32,
    task: Option<String>,
    base_model: Option<String>,
    licence: Option<String>,
    created_at: Option<DateTime<Utc>>,
}

impl From<Listed> for RepositoryView {
    fn from(listed: Listed) -> Self {
        let found = listed.found;
        Self {
            repository: found.repository,
            organisation: found.organisation,
            approved: listed.approved,
            featured: listed.featured,
            formats: found.formats,
            downloads: found.downloads,
            likes: found.likes,
            task: found.task,
            base_model: found.base_model,
            licence: found.licence,
            created_at: found.created_at,
        }
    }
}

#[derive(SimpleObject)]
#[graphql(name = "ModelHubSearch")]
struct SearchView {
    repositories: Vec<RepositoryView>,
    read_at: DateTime<Utc>,
    organisations_left_out: i32,
}

impl From<Search> for SearchView {
    fn from(search: Search) -> Self {
        Self {
            repositories: search.repositories.into_iter().map(Into::into).collect(),
            read_at: search.read_at,
            organisations_left_out: i32::try_from(search.organisations_left_out)
                .unwrap_or(i32::MAX),
        }
    }
}

/// The error with its `extensions.code`; the message holds no search text (LOG-007).
fn to_graphql(error: Error) -> GraphQlError {
    match error {
        Error::Validation(field) => invalid(&[field]),
        Error::Source(_) => coded(
            "Hugging Face did not answer. Try again later.",
            ErrorCode::Unavailable,
        ),
        Error::Limited => coded(
            "The hub reached its limit of searches of Hugging Face. Try again in a minute.",
            ErrorCode::Unavailable,
        ),
        Error::Library(error) => library::graphql::to_graphql(error),
    }
}

/// One caller of the limit: the operator, with each of its tokens and keys together.
fn caller(ctx: &Context<'_>) -> Result<String> {
    Ok(schema_dependency::<Operator>(ctx)?.id.to_string())
}

#[derive(Default)]
pub struct Query;

#[Object(name = "ModelSearchQuery")]
impl Query {
    /// Searches the public models of Hugging Face (Section 4.1.1).
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "K1 fixes the argument list of Query.modelHubSearch"
    )]
    async fn model_hub_search(
        &self,
        ctx: &Context<'_>,
        #[graphql(default)] text: String,
        #[graphql(default_with = "Scope::Approved")] scope: Scope,
        #[graphql(default_with = "Sort::Downloads")] sort: Sort,
        #[graphql(default = 30)] first: i32,
    ) -> Result<SearchView> {
        let source = SOURCE
            .as_ref()
            .map_err(|_| to_graphql(super::SourceError::Unavailable.into()))?;
        let request = Request {
            text,
            scope,
            sort,
            first: usize::try_from(first).unwrap_or(0),
        };
        super::search(
            pool(ctx)?,
            source,
            &MEMORY,
            request,
            &caller(ctx)?,
            Utc::now(),
        )
        .await
        .map(Into::into)
        .map_err(to_graphql)
    }

    /// The featured list of Anima; no network.
    #[graphql(guard = "Authenticated")]
    async fn featured_model_repositories(&self) -> Vec<String> {
        FEATURED.iter().map(|each| (*each).to_owned()).collect()
    }

    /// Whether a search can look at each owner of Hugging Face; off by default.
    #[graphql(guard = "Authenticated")]
    async fn model_hub_community_search(&self, ctx: &Context<'_>) -> Result<bool> {
        library::community_search(pool(ctx)?)
            .await
            .map_err(library::graphql::to_graphql)
    }
}

#[derive(Default)]
pub struct Mutation;

#[Object(name = "ModelSearchMutation")]
impl Mutation {
    /// Turns the community search on or off; only a person (D-23).
    #[graphql(guard = "Authenticated")]
    async fn set_model_hub_community_search(&self, ctx: &Context<'_>, on: bool) -> Result<bool> {
        person_only(ctx)?;
        let trail = Trail::from_context(ctx)?;
        let mut tx = begin(ctx).await?;
        library::set_community_search(&mut tx, on)
            .await
            .map_err(library::graphql::to_graphql)?;
        let state = if on { "on" } else { "off" };
        let entry = TrailEntry {
            source: Source::Hub,
            severity: Severity::Info,
            device: None,
            message: format!("Community search of Hugging Face turned {state}."),
            action: AuditAction::Update,
            target: AuditTarget::Setting("compute.library"),
            change: json!({ "communitySearch": on }),
        };
        trail.write(&mut tx, entry).await.map_err(internal)?;
        commit(tx).await?;
        Ok(on)
    }
}
