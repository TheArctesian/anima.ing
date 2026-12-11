//! Whether a commit is an ancestor of a branch: GitHub's comparison of the two (BLD-041).

use serde::Deserialize;
use source_exchange::{Problem, Request, Response};

use super::super::path::{encode, ref_value};
use super::super::{get, read};
use crate::problem::problem;

const SUBJECT: &str = "comparison";

/// Where `head` stands from `base`, as GitHub's `status` says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Comparison {
    Ahead,
    Behind,
    Identical,
    Diverged,
    /// A value that GitHub may add.
    Other,
}

impl Comparison {
    /// The head is the base or an ancestor of it.
    #[must_use]
    pub const fn head_is_ancestor(self) -> bool {
        matches!(self, Self::Behind | Self::Identical)
    }
}

#[derive(Deserialize)]
struct Raw {
    status: String,
}

/// `base...head`, where `base` is a branch name and `head` a full commit sha. It asks for page 2
/// of one commit a page: GitHub gives the list of files on the first page only, so the reply
/// holds the status and no diff.
///
/// # Errors
/// A [`Problem`] when the repository name, the branch or the sha cannot go into a request.
pub fn compare_request(repository: &str, base: &str, head: &str) -> Result<Request, Problem> {
    let unusable = || {
        problem(
            "ref_unusable",
            SUBJECT,
            "the ref cannot be used to read the repository",
        )
    };
    if head.len() != 40 || !head.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(unusable());
    }
    let base = encode(ref_value(base, SUBJECT)?).map_err(|_| unusable())?;
    get(
        repository,
        &format!("/compare/{base}...{head}"),
        &[("per_page", "1"), ("page", "2")],
        None,
    )
}

/// # Errors
/// A [`Problem`] when the status is not 200 or the body has no `status`.
pub fn compare_parse(response: &Response<'_>) -> Result<Comparison, Problem> {
    let raw: Raw = read(response, SUBJECT)?;
    Ok(match raw.status.as_str() {
        "ahead" => Comparison::Ahead,
        "behind" => Comparison::Behind,
        "identical" => Comparison::Identical,
        "diverged" => Comparison::Diverged,
        _ => Comparison::Other,
    })
}
