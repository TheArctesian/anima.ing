use super::parse;
use crate::{
    Error, Request,
    record::{Right, Who},
};
use uuid::Uuid;

#[test]
fn the_words_become_requests() {
    let folder = Uuid::now_v7();
    let id = folder.to_string();
    let create = parse(&["create", "--name", "Films", "--limit", "5"]).unwrap();
    let (name, limit_bytes) = ("Films".to_owned(), 5);
    assert_eq!(create, Request::Create { name, limit_bytes });

    let temporary = parse(&["restore-point", "add", &id, "--temporary", &id]).unwrap();
    let new = Request::AddTemporaryPoint {
        id: folder,
        point: folder,
    };
    assert_eq!(temporary, new);

    let access = |right| parse(&["access", "set", &id, "app:jellyfin", right]).unwrap();
    let expected = |right| Request::SetAccess {
        id: folder,
        who: Who::App("jellyfin".into()),
        right,
    };
    assert_eq!(access("write"), expected(Some(Right::Write)));
    assert_eq!(access("none"), expected(None));
}

#[test]
fn erasing_without_the_typed_name_is_not_a_command() {
    let id = Uuid::now_v7().to_string();
    let commands: [&[&str]; 3] = [
        &["remove", &id],
        &["purge", &id],
        &["restore-point", "remove", &id, &id],
    ];
    for words in commands {
        assert!(
            matches!(parse(words), Err(Error::BadRequest(_))),
            "{words:?}"
        );
    }
}

#[test]
fn a_path_is_not_an_identifier() {
    assert!(matches!(
        parse(&["show", "../../etc"]),
        Err(Error::NotFound)
    ));
}
