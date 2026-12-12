//! Bounds threshold operations independently of the Hub's broader query limits.

use std::sync::{Arc, OnceLock};

use async_graphql::{
    Context, Response, ServerError, ServerResult, Variables,
    extensions::{Extension, ExtensionContext, ExtensionFactory, NextParseQuery, NextRequest},
    parser::types::{ExecutableDocument, Selection, SelectionSet},
};
use tokio::sync::{Semaphore, SemaphorePermit};

use crate::api_errors::{ErrorCode, coded, schema_dependency};

const ROOTS: [&str; 5] = [
    "deviceThresholdAlerts",
    "prepareDeviceThresholdChange",
    "deviceThresholdChange",
    "deviceThresholdReview",
    "approveDeviceThresholdChange",
];
const MAX_FIELDS: usize = 48;
const MAX_ALIAS_LENGTH: usize = 32;
const MAX_RESPONSE_BYTES: usize = 16 * 1024;
const PROJECTIONS_PER_HUB: usize = 4;

pub(crate) struct Limits;

impl ExtensionFactory for Limits {
    fn create(&self) -> Arc<dyn Extension> {
        Arc::new(Operation::default())
    }
}

#[derive(Default)]
struct Operation {
    threshold: OnceLock<()>,
}

#[async_graphql::async_trait::async_trait]
impl Extension for Operation {
    async fn request(&self, ctx: &ExtensionContext<'_>, next: NextRequest<'_>) -> Response {
        let response = next.run(ctx).await;
        if self.threshold.get().is_some()
            && serde_json::to_vec(&response).map_or(true, |body| body.len() > MAX_RESPONSE_BYTES)
        {
            let mut refused = Response::from_errors(vec![invalid(
                "This threshold operation exceeds the response limit.",
            )]);
            refused.http_headers = response.http_headers;
            return refused;
        }
        response
    }

    async fn parse_query(
        &self,
        ctx: &ExtensionContext<'_>,
        query: &str,
        variables: &Variables,
        next: NextParseQuery<'_>,
    ) -> ServerResult<ExecutableDocument> {
        let document = next.run(ctx, query, variables).await?;
        if contains_threshold(&document) {
            let _ = self.threshold.set(());
            if !dedicated_and_bounded(&document) {
                return Err(invalid(
                    "Use one bounded threshold field and no fragments in this operation.",
                ));
            }
        }
        Ok(document)
    }
}

fn invalid(message: &'static str) -> ServerError {
    coded(message, ErrorCode::Validation).into_server_error(async_graphql::Pos::default())
}

fn contains_threshold(document: &ExecutableDocument) -> bool {
    let roots = document
        .operations
        .iter()
        .map(|(_, operation)| &operation.node.selection_set.node);
    let fragments = document
        .fragments
        .values()
        .map(|fragment| &fragment.node.selection_set.node);
    let mut pending: Vec<_> = roots.chain(fragments).collect();
    while let Some(set) = pending.pop() {
        for selection in &set.items {
            match &selection.node {
                Selection::Field(field) => {
                    if ROOTS.contains(&field.node.name.node.as_str()) {
                        return true;
                    }
                    pending.push(&field.node.selection_set.node);
                }
                Selection::InlineFragment(fragment) => {
                    pending.push(&fragment.node.selection_set.node);
                }
                Selection::FragmentSpread(_) => {}
            }
        }
    }
    false
}

fn dedicated_and_bounded(document: &ExecutableDocument) -> bool {
    if !document.fragments.is_empty() {
        return false;
    }
    let mut operations = document.operations.iter();
    let Some((_, operation)) = operations.next() else {
        return false;
    };
    if operations.next().is_some() {
        return false;
    }
    let [item] = operation.node.selection_set.node.items.as_slice() else {
        return false;
    };
    match &item.node {
        Selection::Field(field) if ROOTS.contains(&field.node.name.node.as_str()) => {
            bounded_fields(&operation.node.selection_set.node)
        }
        _ => false,
    }
}

fn bounded_fields(set: &SelectionSet) -> bool {
    let mut pending = vec![set];
    let mut fields = 0;
    while let Some(set) = pending.pop() {
        for selection in &set.items {
            let Selection::Field(field) = &selection.node else {
                return false;
            };
            fields += 1;
            if fields > MAX_FIELDS
                || field
                    .node
                    .alias
                    .as_ref()
                    .is_some_and(|alias| alias.node.as_str().len() > MAX_ALIAS_LENGTH)
            {
                return false;
            }
            pending.push(&field.node.selection_set.node);
        }
    }
    true
}

pub(crate) struct ProjectionBudget(Semaphore);

impl ProjectionBudget {
    pub(crate) fn new() -> Self {
        Self(Semaphore::new(PROJECTIONS_PER_HUB))
    }
}

pub(super) fn projection<'a>(ctx: &Context<'a>) -> async_graphql::Result<SemaphorePermit<'a>> {
    schema_dependency::<ProjectionBudget>(ctx)?
        .0
        .try_acquire()
        .map_err(|_| {
            coded(
                "Too many threshold operations are in progress.",
                ErrorCode::Conflict,
            )
        })
}

#[cfg(test)]
mod tests;
