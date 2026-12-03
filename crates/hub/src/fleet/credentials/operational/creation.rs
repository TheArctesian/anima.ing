//! Create the first version of an operational key.

use sqlx::PgConnection;

use super::{
    Error, MODEL_KEY_NAME, Metadata, NAME_RULE, OperationalKey, Problem, Secret, Trail, Vault,
    add_version,
    identity::{model_id, reserved_name},
    read_back, rules, store, trail,
};
use crate::ids::OperationalKeyId;

/// No `Debug`: it holds the value.
pub struct NewKey {
    pub name: String,
    pub metadata: Metadata,
    pub value: Secret,
}

/// # Errors
/// `Invalid`, `NameTaken` (a removed key keeps its name), `Sealing`, `Database`, `Trail`.
pub async fn create(
    conn: &mut PgConnection,
    vault: &Vault,
    new: NewKey,
    trail: Trail<'_>,
) -> Result<OperationalKey, Error> {
    if new.name == MODEL_KEY_NAME {
        return Err(reserved_name());
    }
    create_key(conn, vault, (store::new_id(), new), trail).await
}

pub(crate) async fn create_model_key(
    conn: &mut PgConnection,
    vault: &Vault,
    (metadata, value): (Metadata, Secret),
    trail: Trail<'_>,
) -> Result<OperationalKey, Error> {
    let new = NewKey {
        name: MODEL_KEY_NAME.to_owned(),
        metadata,
        value,
    };
    create_key(conn, vault, (model_id(), new), trail).await
}

async fn create_key(
    conn: &mut PgConnection,
    vault: &Vault,
    (id, new): (OperationalKeyId, NewKey),
    trail: Trail<'_>,
) -> Result<OperationalKey, Error> {
    let mut problems = Vec::new();
    if !rules::is_name(&new.name) {
        problems.push(Problem {
            field: "name",
            message: NAME_RULE,
        });
    }
    problems.extend(rules::problems(&new.metadata));
    problems.extend(rules::value_problem(new.value.expose().len()));
    if !problems.is_empty() {
        return Err(Error::Invalid(problems));
    }
    let (now, by) = (trail.now, trail.operator().to_string());
    if !store::insert_key(conn, (id, &new.name), &new.metadata, (now, &by)).await? {
        return Err(Error::NameTaken);
    }
    add_version(conn, vault, (id, new.value, false), (now, &by)).await?;
    trail
        .write(conn, trail::created(id, &new.name, &new.metadata))
        .await?;
    read_back(conn, &new.name, now).await
}
