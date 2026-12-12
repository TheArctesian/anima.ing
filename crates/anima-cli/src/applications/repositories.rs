//! Ordinary metadata for composing a repository deployment. No source files are read.

use std::collections::BTreeMap;

use graphql_client::GraphQLQuery;
use serde::Serialize;
use uuid::Uuid;

use crate::{
    failure::Failure,
    hub::{Hub, scalars::DateTime},
    invocation::Invocation,
    output::Table,
};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/applications/repositories.graphql",
    response_derives = "Debug, Serialize"
)]
pub struct HostingRepositoryChoices;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/applications/repositories.graphql",
    response_derives = "Debug, Serialize"
)]
pub struct HostingRepositoryBranches;

#[derive(Debug, clap::Args)]
pub struct Repositories {
    /// List branches of this exact repository instead of listing choices.
    #[arg(long)]
    repository: Option<Uuid>,
    /// Cursor returned as nextCursor by the same operation.
    #[arg(long)]
    after: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Choice {
    id: String,
    full_name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Choices {
    repositories: Vec<Choice>,
    next_cursor: Option<String>,
}

type Branch = hosting_repository_branches::HostingRepositoryBranchesBranchesEdgesNode;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BranchPage {
    repository_id: String,
    branches: Vec<Branch>,
    read: hosting_repository_branches::HostingRepositoryBranchesBranchesRead,
    next_cursor: Option<String>,
}

pub(crate) async fn choices(hub: &Hub, after: Option<String>) -> Result<Choices, Failure> {
    let page = hub
        .run::<HostingRepositoryChoices>(hosting_repository_choices::Variables { after })
        .await?
        .projects;
    let mut unique = BTreeMap::new();
    for repository in page
        .edges
        .into_iter()
        .flat_map(|edge| edge.node.repositories)
    {
        if !repository.gone
            && !repository.left_out
            && matches!(
                repository.access,
                hosting_repository_choices::RepositoryAccess::READY
            )
        {
            unique.entry(repository.id).or_insert(repository.full_name);
        }
    }
    let mut repositories: Vec<_> = unique
        .into_iter()
        .map(|(id, full_name)| Choice { id, full_name })
        .collect();
    repositories
        .sort_by(|one, other| (&one.full_name, &one.id).cmp(&(&other.full_name, &other.id)));
    Ok(Choices {
        repositories,
        next_cursor: page
            .page_info
            .has_next_page
            .then_some(page.page_info.end_cursor)
            .flatten(),
    })
}

pub(crate) async fn branches(
    hub: &Hub,
    repository: Uuid,
    after: Option<String>,
) -> Result<BranchPage, Failure> {
    let repository_id = repository.to_string();
    let page = hub
        .run::<HostingRepositoryBranches>(hosting_repository_branches::Variables {
            repository: repository_id.clone(),
            after,
        })
        .await?
        .branches;
    Ok(BranchPage {
        repository_id,
        branches: page.edges.into_iter().map(|edge| edge.node).collect(),
        next_cursor: page
            .page_info
            .has_next_page
            .then_some(page.page_info.end_cursor)
            .flatten(),
        read: page.read,
    })
}

impl Repositories {
    /// List eligible repositories or read one authorized branch page.
    /// # Errors
    /// The Hub refused the read or its output could not be written.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        if let Some(id) = self.repository {
            let page = branches(&hub, id, self.after).await?;
            return invocation.output.data(&page, |page| {
                let mut table = Table::record();
                table.pair("Repository ID", page.repository_id.as_str());
                table.pair("Observed", page.read.at.as_str());
                if page.read.stale {
                    table.pair(
                        "Freshness",
                        "The latest read failed. These are saved observations.",
                    );
                }
                for branch in &page.branches {
                    table.pair(&branch.name, branch.sha.as_str());
                }
                if let Some(cursor) = &page.next_cursor {
                    table.pair("Next cursor", cursor.as_str());
                }
                table
            });
        }
        let page = choices(&hub, self.after).await?;
        invocation.output.data(&page, |page| {
            let mut table = Table::record();
            for repository in &page.repositories {
                table.pair(&repository.full_name, repository.id.as_str());
            }
            if let Some(cursor) = &page.next_cursor {
                table.pair("Next cursor", cursor.as_str());
            }
            table
        })
    }
}
