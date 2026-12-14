//! The copy of an application's database, the way back and its test (Section 14.3), as
//! argument lists that the program runs in the server container.

use super::{
    names::{DatabaseName, NameError, Names},
    statements::{Statement, drop_database, new_database},
};

/// The superuser of the official image.
const SUPERUSER: &str = "--username=postgres";

// Check both identifiers before psql writes the row. A newline in a name could
// otherwise turn one table into two apparent matches. Never filter bad rows out.
const TABLES: &str = "SELECT CASE WHEN pg_catalog.octet_length(pg_catalog.translate(schemaname::text || tablename::text, \
     'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_', '')) = 0 \
     THEN 't:' || schemaname || '.' || tablename ELSE '!' END FROM pg_catalog.pg_tables \
     WHERE schemaname NOT IN ('pg_catalog', 'information_schema') ORDER BY 1";

/// The file of one copy in the server container: an absolute path with no `..` part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DumpFile(String);

impl DumpFile {
    #[must_use]
    pub fn new(path: &str) -> Option<Self> {
        let permitted = path.starts_with('/')
            && path.len() <= 4096
            && path
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"/._-".contains(&byte))
            && !path.split('/').any(|part| part == "..");
        permitted.then(|| Self(path.to_owned()))
    }

    #[must_use]
    pub fn path(&self) -> &str {
        &self.0
    }
}

#[must_use]
pub fn dump_command(names: &Names, copy: &DumpFile) -> Vec<String> {
    vec![
        "pg_dump".to_owned(),
        "--format=custom".to_owned(),
        "--no-password".to_owned(),
        SUPERUSER.to_owned(),
        format!("--dbname={}", names.database),
        format!("--file={}", copy.path()),
    ]
}

/// The restore of `copy` into the empty database `target`, owned by `owner`; all or nothing.
#[must_use]
pub fn restore_command(
    target: &DatabaseName,
    owner: &DatabaseName,
    copy: &DumpFile,
) -> Vec<String> {
    vec![
        "pg_restore".to_owned(),
        "--no-password".to_owned(),
        SUPERUSER.to_owned(),
        format!("--dbname={target}"),
        "--no-owner".to_owned(),
        format!("--role={owner}"),
        "--exit-on-error".to_owned(),
        "--single-transaction".to_owned(),
        copy.path().to_owned(),
    ]
}

/// The table of contents of `copy`, which [`super::compare_tables`] reads.
#[must_use]
pub fn list_command(copy: &DumpFile) -> Vec<String> {
    vec![
        "pg_restore".to_owned(),
        "--list".to_owned(),
        copy.path().to_owned(),
    ]
}

#[must_use]
pub const fn tables_query() -> &'static str {
    TABLES
}

/// The tables of the database `target`, one `t:schema.table` or refusal marker per line.
#[must_use]
pub fn check_command(target: &DatabaseName) -> Vec<String> {
    vec![
        "psql".to_owned(),
        "--no-psqlrc".to_owned(),
        "--no-password".to_owned(),
        SUPERUSER.to_owned(),
        "--tuples-only".to_owned(),
        "--no-align".to_owned(),
        format!("--dbname={target}"),
        format!("--command={TABLES}"),
    ]
}

/// The steps of the way back or of its test, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Restore {
    pub target: DatabaseName,
    pub create: Statement,
    pub list: Vec<String>,
    pub restore: Vec<String>,
    pub tables: Vec<String>,
    /// For the test only; the way back keeps its database.
    pub drop: Option<Statement>,
}

fn restore(names: &Names, copy: &DumpFile, target: DatabaseName, test: bool) -> Restore {
    Restore {
        create: new_database(&target, &names.user),
        list: list_command(copy),
        restore: restore_command(&target, &names.user, copy),
        tables: check_command(&target),
        drop: test.then(|| drop_database(&target)),
        target,
    }
}

/// The way back number `number`: `copy` restored into `<database>__back_<number>`.
///
/// # Errors
/// [`NameError::NotPermitted`] when that name is longer than 63 bytes.
pub fn way_back(names: &Names, copy: &DumpFile, number: u32) -> Result<Restore, NameError> {
    let target = super::statements::way_back_database(names, number)?;
    Ok(restore(names, copy, target, false))
}

/// The test of the way back: `copy` restored into `<database>__check`, each table of the copy
/// found there ([`super::compare_tables`]), and the database deleted.
///
/// # Errors
/// [`NameError::NotPermitted`] when that name is longer than 63 bytes.
pub fn way_back_test(names: &Names, copy: &DumpFile) -> Result<Restore, NameError> {
    let target = DatabaseName::new(&format!("{}__check", names.database))?;
    Ok(restore(names, copy, target, true))
}
