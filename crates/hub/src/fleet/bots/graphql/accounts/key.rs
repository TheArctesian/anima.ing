//! `addHubAgentAccountKey` (THR-344, task TH257): the person gives the hub an API key of an agent
//! program. The key is sealed at once; no answer, error, log or audit entry holds a byte of it
//! (MCP-004, LOG-007), and no MCP tool takes one.

use anima_runner_channel::secret::{API_KEY_LARGEST, is_api_key};
use async_graphql::{Context, ID, Result};
use zeroize::Zeroizing;

use super::{AGENT, account_id, person, program_named, refused, to_graphql};
use crate::{
    api_errors::{begin, commit, internal, schema_dependency},
    fleet::{
        bots::{
            accounts::{self, Kind, Target, Used},
            definition::Refusal,
            runner::SignIn,
        },
        credentials::Vault,
        events::Trail,
    },
};

const _: () = assert!(API_KEY_LARGEST == 4096, "the text of the refusal says it");

fn bad_key() -> async_graphql::Error {
    refused(&[Refusal {
        field: "key",
        message: "Give the key alone: 1 to 4,096 printable characters, with no line end.",
    }])
}

/// Keeps `key` as an account of `program`: a new one, or the one that `account` names. Returns it.
pub(super) async fn add(
    ctx: &Context<'_>,
    (program, key): (&str, Zeroizing<String>),
    (account, label): (Option<ID>, Option<String>),
) -> Result<Used> {
    person::asks(ctx, AGENT)?;
    let program = program_named(program)?;
    let account = account.map(|id| account_id(&id, "account")).transpose()?;
    let target = Target::from_input(account, label.as_deref()).map_err(to_graphql)?;
    if !is_api_key(key.as_bytes()) {
        return Err(bad_key());
    }
    let value = SignIn::new(key.as_bytes().to_vec()).map_err(|_| bad_key())?;
    drop(key);
    let trail = Trail::from_context(ctx)?;
    let vault = schema_dependency::<Vault>(ctx)?;
    let mut tx = begin(ctx).await?;
    let to = accounts::key_destination(&mut tx, program, target)
        .await
        .map_err(to_graphql)?;
    let (_, entry) = accounts::keep(
        &mut tx,
        (vault, &value),
        (&to, (Kind::ApiKey, None)),
        trail.now,
    )
    .await
    .map_err(to_graphql)?;
    drop(value);
    let used = accounts::used(&mut tx, to.id).await.map_err(to_graphql)?;
    trail.write(&mut tx, entry).await.map_err(internal)?;
    commit(tx).await?;
    Ok(used)
}
