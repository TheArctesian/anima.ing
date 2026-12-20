//! The generated values that a person types, shown one time in the answer to the install
//! (OD-HOST-127, task H288): only to a person who signed in with a login, a browser or a
//! command-line token, never to an API key, a builder token or an AI agent. Showing a value adds
//! no copy and no place that keeps it: it stays only where the install puts it already, the
//! sealed environment file of the apply (`jobs.application_files`, kept until its job is
//! deleted), and no log line, event, audit entry or job record names it (LOG-007).

use async_graphql::{Context, Object};
use zeroize::Zeroizing;

use crate::fleet::{
    access::{Identity, TokenKind},
    events::ActorKind,
};

/// One generated value that the entry names, with its label (K1 `CatalogueShownValue`). It has
/// no `Debug` and no `Clone`, so it reaches no log and leaves no stray copy.
pub struct Shown {
    variable: String,
    label: String,
    value: Zeroizing<String>,
}

impl Shown {
    pub(super) fn new(variable: &str, label: &str, value: &str) -> Self {
        Self {
            variable: variable.to_owned(),
            label: label.to_owned(),
            value: Zeroizing::new(value.to_owned()),
        }
    }
}

#[Object(name = "CatalogueShownValue")]
impl Shown {
    /// The name of the variable in the environment file.
    async fn variable(&self) -> &str {
        &self.variable
    }

    /// What the value is for, in the words of the entry.
    async fn label(&self) -> &str {
        &self.label
    }

    /// The value. The hub shows it this one time.
    async fn value(&self) -> &str {
        &self.value
    }
}

/// True for a person who signed in: a login, a browser or a command-line token whose request
/// declares no AI agent. Never an API key or a builder token, whatever their actor.
pub(super) const fn may_see(token: TokenKind, actor: ActorKind) -> bool {
    matches!(
        token,
        TokenKind::Login | TokenKind::Browser | TokenKind::CommandLine
    ) && matches!(actor, ActorKind::User)
}

fn from_person(ctx: &Context<'_>) -> bool {
    ctx.data_opt::<Identity>().is_some_and(|identity| {
        identity
            .operator()
            .is_some_and(|operator| may_see(identity.kind(), operator.actor.kind()))
    })
}

/// `shown` for a person who signed in, with the answer marked `no-store`; none for any other
/// request, whose values are dropped and zeroed here.
pub(super) fn for_request(ctx: &Context<'_>, shown: Vec<Shown>) -> Vec<Shown> {
    if shown.is_empty() || !from_person(ctx) {
        return Vec::new();
    }
    ctx.insert_http_header("cache-control", "no-store");
    shown
}
