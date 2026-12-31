//! The program of the shared folders while the home network does not agree to a change: its list
//! then shows an earlier name.
use anima_os_backup::work::{FoldersProgram, Point, Shared as _};
use uuid::Uuid;

use crate::fake::Fake;

const FOLDER: Uuid = Uuid::from_u128(1);

/// `more` is shell text for the other requests.
fn program(more: &str) -> (Fake, FoldersProgram) {
    let behaviour = r#"
folder() { printf '{"id":"%s","name":"%s","path":"/x/data","limitBytes":9,"usedBytes":0,"removed":null,"access":[]}' "$id" "$1"; }
told() { printf '{"version":1,"ok":true,"data":%s}' "$1"; }
refused() { printf '{"version":1,"ok":false,"error":{"code":"%s","message":"x"}}' "$1"; }
case "$1" in
  list) told '{"folders":[]}' ;;
  show) told "$(folder New)" ;;
"#;
    let fake = Fake::new(&format!("id={FOLDER}\n{behaviour}{more}\nesac"));
    let program = FoldersProgram(fake.path("restic"));
    (fake, program)
}

#[test]
fn a_new_folder_is_known_before_a_list_shows_it() {
    let (_fake, program) = program(r#"create) told "{\"id\":\"$id\"}" ;;"#);
    let made = program.create("New", 9).unwrap();
    assert_eq!((made.id, &*made.name), (FOLDER, "New"));
}

#[test]
fn a_point_goes_by_the_name_that_the_folder_has_now() {
    let (fake, program) = program("restore-point) told '{}' ;;");
    let point = Point {
        folder: FOLDER,
        point: Uuid::from_u128(2),
    };
    program.remove_point(&point).unwrap();
    let asked = fake.arguments().replace('\n', " ");
    let words = format!(
        "restore-point remove {FOLDER} {} --confirm New",
        point.point
    );
    assert!(asked.contains(&words), "{asked}");
}

#[test]
fn a_folder_of_a_restore_is_erased_also_when_the_network_does_not_agree() {
    let (fake, program) = program("remove | purge) refused still_shared ;;");
    program.erase(FOLDER).unwrap();
    let asked = fake.arguments().replace('\n', " ");
    let words = format!("purge {FOLDER} --confirm New");
    assert!(asked.contains(&words), "{asked}");

    let (_fake, failing) = self::program("remove) refused failed ;;");
    failing.erase(FOLDER).unwrap_err();
}
