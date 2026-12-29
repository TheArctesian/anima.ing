//! What the person confirms for `FULL_AUTO` (WKS-020): the projects, the branches and
//! each setting that widens what is done with no person.

use serde_json::Value;

use super::documents::{WorkstreamScope, workstream_scope};
use crate::failure::Failure;
use crate::hub::Hub;
use crate::invocation::Invocation;
use crate::output::text::clean;

/// Shows the projects, the branches and the wide settings of `input` (a K1 `WorkstreamInput`), then
/// asks. With `--yes` it shows them and does not ask.
///
/// # Errors
/// [`Failure::NotFound`] for an unknown project; [`Failure::Usage`] when it cannot ask and `--yes`
/// is not set; [`Failure::Declined`] for a no; the hub's refusal.
pub(super) async fn confirm(
    invocation: &Invocation,
    hub: &Hub,
    input: &Value,
) -> Result<(), Failure> {
    let mut repositories: Vec<(String, String)> = Vec::new();
    for id in input["projectIds"].as_array().into_iter().flatten() {
        let project = id.as_str().unwrap_or_default().to_owned();
        let variables = workstream_scope::Variables {
            project: project.clone(),
        };
        let answer = hub.run::<WorkstreamScope>(variables).await?;
        let found = answer.project.ok_or_else(|| Failure::NotFound {
            message: format!("No project has the ID {project}."),
            hint: None,
        })?;
        let line = format!("Project: {} ({})", clean(&found.name), found.id);
        invocation.output.note(&line);
        let own = (found.repositories.into_iter()).map(|one| (one.id, one.full_name));
        repositories.extend(own);
    }
    for merge in input["merges"].as_array().into_iter().flatten() {
        let id = merge["repositoryId"].as_str().unwrap_or_default();
        let name = (repositories.iter())
            .find(|(known, _)| known == id)
            .map_or(id, |(_, name)| name.as_str());
        let [branch, method] =
            ["branch", "method"].map(|key| clean(merge[key].as_str().unwrap_or_default()));
        let own = if merge["ownProcedure"] == true {
            ", own procedure: the project merges and the hub does not"
        } else {
            ""
        };
        let line = format!("Merges into: {} {branch} ({method}{own})", clean(name));
        invocation.output.note(&line);
    }
    for line in wide(input) {
        invocation.output.note(line);
    }
    invocation.prompter.confirm(
        "FULL_AUTO permits the hub to merge into these branches with no person, and a merge can \
         start builds and releases there. Is this what you want?",
    )
}

/// One line for each setting of `input` that takes a protection away.
fn wide(input: &Value) -> impl Iterator<Item = &'static str> {
    let settings = [
        (
            input["mergesOwnChecks"] == true,
            "Merges own checks: on. A change of the files that define its checks is merged too.",
        ),
        (
            input["readsEveryone"] == true,
            "Reads everyone: on. Agents get text of accounts that are not in \"Who may ask\".",
        ),
        (
            input["review"] == false,
            "Review: off. No second agent reviews before a merge.",
        ),
    ];
    (settings.into_iter()).filter_map(|(on, line)| on.then_some(line))
}
