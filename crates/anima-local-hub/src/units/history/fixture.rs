//! Simulate the bundled Hub's command only. No network or running services.
use crate::{Carried, Folders};
use anima_database::{Role, owner_only};
use std::io::Write as _;

pub(crate) fn ready(folders: &Folders) {
    let database = folders.database();
    for path in [
        database.root(),
        &database.urls_folder(),
        &database.cluster(),
    ] {
        owner_only::folder(path).unwrap();
    }
    let file = database.url_file(Role::Owner);
    let endpoint = super::probe::endpoint(folders).unwrap();
    let mut output = owner_only::new_file(&file).unwrap();
    write!(
        output,
        "postgres://anima_owner:{}@{endpoint}",
        "ab".repeat(24)
    )
    .unwrap();
}

pub(crate) fn program(mark: &str) -> String {
    format!(
        r#"#!/bin/sh
# {mark}
[ "$#" = 3 ] && [ "$1" = migrate ] && [ "$2" = --check-history ] || exit 2
[ "$3" -ef "$PWD/database/cluster" ] && [ -d "$3" ] || exit 3
[ "$ANIMA_DATABASE_URL_FILE" -ef "$PWD/database/urls/owner.url" ] || exit 4
/usr/bin/cmp -s - "$ANIMA_DATABASE_URL_FILE" || exit 5
printf 'history-1134-ready\n'
"#
    )
}

pub(crate) fn write(source: &Carried, mark: &str) {
    std::fs::write(source.program("anima-hub"), program(mark)).unwrap();
}
