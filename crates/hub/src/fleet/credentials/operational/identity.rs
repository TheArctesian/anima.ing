//! The hub-managed model key has an identity that a legacy key with the same name cannot take.

use sqlx::PgConnection;
use uuid::Uuid;

use super::{Error, MODEL_KEY_NAME, Problem, store};
use crate::ids::OperationalKeyId;

// One operator and one model key per hub database. Operator-managed keys get UUIDv7 IDs.
const MODEL_KEY_ID: Uuid = Uuid::from_u128(0xb496_edc0_f0dd_8575_981b_d890_0e19_4576);

pub(super) fn model_id() -> OperationalKeyId {
    MODEL_KEY_ID.into()
}

#[derive(Clone, Copy)]
pub(super) enum KeyName<'a> {
    Entered(&'a str),
    Model,
}

impl<'a> KeyName<'a> {
    pub(super) fn text(self) -> &'a str {
        match self {
            Self::Entered(name) => name,
            Self::Model => MODEL_KEY_NAME,
        }
    }

    pub(super) async fn lock(self, conn: &mut PgConnection) -> Result<OperationalKeyId, Error> {
        let row = store::lock_key(conn, self.text()).await?;
        match (self, row) {
            (Self::Model, Some((id, None))) if id == model_id() => Ok(id),
            (Self::Model, Some(_)) => Err(Error::ModelKeyNameTaken),
            (Self::Entered(_), Some((id, None))) if id != model_id() => Ok(id),
            (Self::Entered(MODEL_KEY_NAME), _) => Err(reserved_name()),
            _ => Err(Error::UnknownKey),
        }
    }
}

pub(super) fn reserved_name() -> Error {
    Error::Invalid(vec![Problem {
        field: "name",
        message: "Use `anima model key` for the hub-managed model key.",
    }])
}
