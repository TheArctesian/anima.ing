//! The way back of a hub update (ROL-070, R-NEW-u30): which rows of the migration ledger that this
//! release does not hold may stay, and which of its own migrations a release names for the
//! releases before it. Pure: `store::compatible_of` reads the rows and `store::migrate` writes them.

use sqlx::migrate::Migration;

/// The migrations that do not obey ROL-034: the hub before one of them cannot use the database
/// after it, so the way back is the copy made before the update (ROL-036). A release names each of
/// its other migrations as compatible, and the gate `versions` (check `rol-034`) refuses a
/// candidate whose database the previous hub cannot use. 1134 is the transition of the rollback
/// history (H128), which the release procedure treats as incompatible with the previous hub.
pub const NOT_COMPATIBLE: [i64; 1] = [1134];

/// One row of the ledger `public._sqlx_migrations`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Applied {
    pub version: i64,
    pub success: bool,
    pub checksum: Vec<u8>,
}

/// One row of `public.anima_compatible_migrations`: a migration that obeys ROL-034, named by a
/// release that holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Compatible {
    pub version: i64,
    pub checksum: Vec<u8>,
}

/// Why the `migrate` of an older release refuses a ledger row that it does not hold. Each names
/// the version of the row, never its SQL (LOG-007).
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    #[error("migration {0} is of a newer release and did not succeed (ROL-070)")]
    Failed(i64),
    #[error(
        "migration {0} is of a newer release, and the database names no compatible migration (ROL-070)"
    )]
    NoCompatibleTable(i64),
    #[error("migration {0} is of a newer release that does not name it as compatible (ROL-070)")]
    NotNamed(i64),
    #[error(
        "migration {0} is of a newer release, and its checksum is not the one named as compatible (ROL-070)"
    )]
    OtherChecksum(i64),
}

/// The rows that a release names as compatible: each migration of `own`, with its checksum,
/// except those of [`NOT_COMPATIBLE`].
pub(crate) fn compatible<'a>(own: impl IntoIterator<Item = &'a Migration>) -> Vec<Compatible> {
    own.into_iter()
        .filter(|one| {
            !one.migration_type.is_down_migration() && !NOT_COMPATIBLE.contains(&one.version)
        })
        .map(|one| Compatible {
            version: one.version,
            checksum: one.checksum.to_vec(),
        })
        .collect()
}

/// The versions of `unknown`, the ledger rows that this release does not hold, when each may
/// stay: it succeeded, and `named` names it with the same checksum. `named` is `None` when the
/// database has no table of compatible migrations. Else the refusal of the first row of `unknown`
/// that may not stay.
///
/// # Errors
///
/// The [`Refusal`] of that row.
pub fn staying(unknown: &[Applied], named: Option<&[Compatible]>) -> Result<Vec<i64>, Refusal> {
    unknown
        .iter()
        .map(|row| {
            if !row.success {
                return Err(Refusal::Failed(row.version));
            }
            let named = named.ok_or(Refusal::NoCompatibleTable(row.version))?;
            match named.iter().find(|one| one.version == row.version) {
                None => Err(Refusal::NotNamed(row.version)),
                Some(one) if one.checksum != row.checksum => {
                    Err(Refusal::OtherChecksum(row.version))
                }
                Some(_) => Ok(row.version),
            }
        })
        .collect()
}
