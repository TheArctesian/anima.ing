use super::{parse, read, request};
use crate::{
    Error, Request,
    record::{Right, Who},
    request::Kind,
};
use uuid::Uuid;

#[test]
fn the_words_become_requests() {
    let folder = Uuid::now_v7();
    let id = folder.to_string();
    let create = parse(&["create", "--name", "Films", "--limit", "5"]).unwrap();
    let (name, limit_bytes) = ("Films".to_owned(), 5);
    assert_eq!(
        create,
        Request::Create {
            name,
            limit_bytes,
            request_id: None
        }
    );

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

#[test]
fn a_request_on_standard_input_keeps_each_name_as_it_is() {
    let id = Uuid::now_v7();
    let sent = serde_json::json!({ "action": "remove-file", "id": id, "path": "--a\n'b", "kind": "file", "confirm": "$(c)" });
    let expected = Request::RemoveFile {
        id,
        path: "--a\n'b".into(),
        kind: Kind::File,
        confirm: "$(c)".into(),
    };
    assert_eq!(read(sent.to_string().as_bytes()).unwrap(), expected);

    let mut long = br#"{"action":"list"}"#.to_vec();
    assert_eq!(read(&long[..]).unwrap(), Request::List {});
    long.resize(64 << 10, b' ');
    let extra =
        br#"{"action":"list-files","id":"00000000-0000-0000-0000-000000000000","path":"","all":1}"#;
    for refused in [&long[..], extra, b"", b"{}"] {
        assert!(read(refused).is_err());
    }
}

#[test]
fn a_request_with_the_two_longest_paths_fits() {
    let longest = "\u{1}".repeat(4096);
    let sent = serde_json::json!({ "action": "move-file", "id": Uuid::now_v7(), "from": longest, "to": longest });
    let sent = sent.to_string();
    assert!(sent.len() > 48 << 10);
    assert!(matches!(
        read(sent.as_bytes()),
        Ok(Request::MoveFile { .. })
    ));
}

#[test]
fn a_request_always_gets_an_answer_as_json() {
    let list = &br#"{"action":"list"}"#[..];
    let long = vec![b' '; 64 << 10];
    let never = |_: &Request| panic!("this is not a request");
    for sent in [&long[..], b"{", br#"{"action":"list","all":1}"#] {
        let answer = request(sent, never);
        assert_eq!(answer["error"]["code"], "bad_request");
        assert_eq!(
            (&answer["version"], &answer["ok"]),
            (&1.into(), &false.into())
        );
    }
    let away = request(list, |_| Err(Error::NotRunning));
    assert_eq!(away["error"]["code"], "not_running");
    assert_eq!(request(list, |_| Ok("answer".into())), "answer");
}
