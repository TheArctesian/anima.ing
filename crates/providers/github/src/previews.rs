//! The custom social preview of each listed repository (PRO-074; K-E1 Section 1a,
//! R-NEW-socialpreview): one read-only query for at most 100 repositories, then one image
//! fetch for each custom preview whose address is new.

pub(crate) mod image;

use serde::Deserialize;
use serde_json::{Value, json};
use source_exchange::{Body, Normalised, Problem, Request, Response};

use crate::problem::problem;
use crate::record::Record;
use crate::state::{Fetch, Node, Slice};

/// The one document the GitHub provider sends; the declaration lists it (PRJ-017).
pub(crate) const QUERY: &str = "query Previews($ids: [ID!]!) { nodes(ids: $ids) { ... on Repository { id usesCustomOpenGraphImage openGraphImageUrl } } }";
/// The one host of a custom social preview.
pub(crate) const ASSET_HOSTS: &[&str] = &["repository-images.githubusercontent.com"];
/// GitHub answers `nodes` for at most 100 ids.
const BATCH: usize = 100;
const SUBJECT: &str = "repositories";

/// The fetch of a custom preview first, then the next batch of the query.
pub(crate) fn request(slice: &Slice) -> Option<Request> {
    if let Some(fetch) = slice.fetches.first() {
        let url = slice.volatile.get(&fetch.id)?;
        return Request::asset(url, ASSET_HOSTS).ok();
    }
    let ids: Vec<&str> = slice
        .nodes
        .iter()
        .take(BATCH)
        .map(|node| node.graphql_id.as_str())
        .collect();
    (!ids.is_empty()).then(|| Request::graphql(QUERY, json!({ "ids": ids })))
}

pub(crate) fn normalise(response: &Response<'_>, slice: &Slice) -> Normalised<Record> {
    if slice.fetches.is_empty() {
        answer(response, slice)
    } else {
        image::normalise(response, slice)
    }
}

#[derive(Deserialize)]
struct Reply {
    data: Option<Nodes>,
    #[serde(default)]
    errors: Option<Value>,
}

#[derive(Deserialize)]
/// GitHub's `data`: the asked nodes, in any order.
struct Nodes {
    nodes: Vec<Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Preview {
    id: String,
    uses_custom_open_graph_image: bool,
    open_graph_image_url: Option<String>,
}

/// The address without its query, which can hold a token: the same image keeps the same path.
pub(crate) fn copy_key(url: &str) -> &str {
    url.split(['?', '#']).next().unwrap_or_default()
}

/// A reply about previews never fails the run: the batch leaves the slice with a problem.
fn answer(response: &Response<'_>, slice: &Slice) -> Normalised<Record> {
    let mut next = slice.clone();
    let batch: Vec<Node> = next.nodes.drain(..slice.nodes.len().min(BATCH)).collect();
    let reply = match (response.status, response.body) {
        (200, Body::Read(body)) => serde_json::from_slice::<Reply>(body).ok(),
        _ => None,
    };
    let Some((nodes, errors)) = reply.and_then(|r| Some((r.data?.nodes, r.errors))) else {
        next.settle();
        return Normalised {
            records: Vec::new(),
            state: next.to_value(),
            problems: vec![problem(
                "previews_unavailable",
                SUBJECT,
                "GitHub did not give the social previews of the repositories",
            )],
        };
    };
    let mut problems = Vec::new();
    if errors.is_some_and(|errors| errors.as_array().is_none_or(|list| !list.is_empty())) {
        problems.push(problem(
            "previews_incomplete",
            SUBJECT,
            "GitHub's answer about social previews named errors; some previews were not read",
        ));
    }
    let mut records = Vec::new();
    for preview in nodes
        .into_iter()
        .filter_map(|node| Preview::deserialize(node).ok())
    {
        let Some(asked) = batch.iter().find(|node| node.graphql_id == preview.id) else {
            continue;
        };
        match take(&mut next, asked, preview) {
            Ok(Some(record)) => records.push(record),
            Ok(None) => {}
            Err(refused) => problems.push(refused),
        }
    }
    next.settle();
    Normalised {
        records,
        state: next.to_value(),
        problems,
    }
}

/// A preview that GitHub makes clears the copy; a custom one with a new address is queued.
fn take(next: &mut Slice, asked: &Node, preview: Preview) -> Result<Option<Record>, Problem> {
    if !preview.uses_custom_open_graph_image {
        next.copies.remove(&asked.id);
        return Ok(Some(Record::Preview {
            external_id: asked.id.clone(),
            image: None,
        }));
    }
    let url = preview
        .open_graph_image_url
        .filter(|url| Request::asset(url, ASSET_HOSTS).is_ok())
        .ok_or_else(|| {
            problem(
                "preview_address_refused",
                &asked.name,
                "GitHub gave an address for the social preview that the hub does not read",
            )
        })?;
    let queued = next.fetches.iter().any(|fetch| fetch.id == asked.id);
    if !queued && next.copies.get(&asked.id).map(String::as_str) != Some(copy_key(&url)) {
        next.fetches.push(Fetch {
            id: asked.id.clone(),
            graphql_id: asked.graphql_id.clone(),
            name: asked.name.clone(),
        });
        next.volatile.insert(asked.id.clone(), url);
    }
    Ok(None)
}
