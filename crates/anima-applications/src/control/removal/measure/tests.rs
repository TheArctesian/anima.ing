use std::{
    collections::BTreeSet,
    io::{BufRead as _, BufReader, Write as _},
    os::unix::net::UnixStream,
    thread,
    time::{Duration, Instant},
};

use serde_json::json;

use super::{absent_count, http::Connection, name_filter, names};

#[test]
fn h253_the_count_is_the_prior_names_that_the_read_after_the_removal_does_not_find() {
    let set = |list: &[&str]| -> BTreeSet<String> {
        list.iter().map(|name| (*name).to_owned()).collect()
    };
    let before = set(&["anima-photos-cache", "anima-photos-db", "shared"]);
    for (after, count) in [
        (set(&[]), Some(3)),
        (set(&["shared"]), Some(2)),
        (before.clone(), Some(0)),
        (set(&["shared", "unknown"]), None),
    ] {
        assert_eq!(absent_count(&before, &after), count, "{after:?}");
    }
}

#[test]
fn h107_retained_connection_reads_the_same_prior_names_across_two_snapshots() {
    let (client, server) = UnixStream::pair().unwrap();
    let engine = thread::spawn(|| {
        let mut server = BufReader::new(server);
        read_request(
            &mut server,
            "label",
            "com.docker.compose.project%3Danima-photos",
        );
        let before = br#"{"Volumes":[{"Name":"anima-photos.live","Labels":{"com.docker.compose.project":"anima-photos"}},{"Name":"anima-photos-old","Labels":{"com.docker.compose.project":"anima-photos"}}]}"#;
        fixed(&mut server, before);
        read_request(&mut server, "name", "anima-photos%5C%5C.live");
        let after = br#"{"Volumes":[{"Name":"anima-photos.live","Labels":{"com.docker.compose.project":"foreign"}}]}"#;
        let stream = server.get_mut();
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nServer: Docker/29.1.3 (linux)\r\nApi-Version: 1.52\r\nTransfer-Encoding: chunked\r\n\r\n{:x}\r\n",
            after.len()
        )
        .unwrap();
        stream.write_all(after).unwrap();
        stream.write_all(b"\r\n0\r\n\r\n").unwrap();
    });
    let mut connection = Connection::new(client, Instant::now() + Duration::from_secs(3));
    let before = connection
        .volumes(&json!({"label":["com.docker.compose.project=anima-photos"]}))
        .and_then(|body| names(&body, Some("anima-photos")))
        .unwrap();
    let after = connection
        .volumes(&name_filter(&before))
        .and_then(|body| names(&body, None))
        .unwrap();
    assert_eq!(
        before
            .difference(&after)
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["anima-photos-old"]
    );
    assert_eq!(absent_count(&before, &after), Some(1));
    engine.join().unwrap();
    assert!(connection.volumes(&name_filter(&before)).is_none());
}

#[test]
fn h107_missing_or_unbounded_docker_inventory_yields_no_evidence() {
    for body in [
        json!({}),
        json!({"Volumes": [{"Name":"same"},{"Name":"same"}]}),
        json!({"Volumes": [{"Name":"bad/name"}]}),
        json!({"Volumes": [],"Warnings":["partial"]}),
        json!({"Volumes": vec![json!({"Name":"name"}); 257]}),
    ] {
        assert!(names(body.to_string().as_bytes(), None).is_none(), "{body}");
    }
    let foreign =
        json!({"Volumes":[{"Name":"held","Labels":{"com.docker.compose.project":"foreign"}}]});
    assert!(names(foreign.to_string().as_bytes(), Some("selected")).is_none());
    assert_eq!(names(br#"{"Volumes":[]}"#, None), Some(BTreeSet::new()));

    let (client, peer) = UnixStream::pair().unwrap();
    let engine = thread::spawn(move || {
        let mut peer = BufReader::new(peer);
        read_request(&mut peer, "name", "held");
        peer.get_mut().write_all(
            b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nServer: Docker/29.1.3 (linux)\r\nApi-Version: 1.52\r\nContent-Length: 999999\r\n\r\n",
        )
        .unwrap();
    });
    let mut connection = Connection::new(client, Instant::now() + Duration::from_secs(1));
    assert!(connection.volumes(&json!({"name":["^held$"]})).is_none());
    engine.join().unwrap();
}

fn read_request(server: &mut BufReader<UnixStream>, selector: &str, query: &str) {
    let mut line = String::new();
    server.read_line(&mut line).unwrap();
    assert!(line.starts_with("GET /volumes?filters="), "{line}");
    assert!(line.contains(selector) && line.contains(query), "{line}");
    loop {
        line.clear();
        assert_ne!(server.read_line(&mut line).unwrap(), 0);
        if line == "\r\n" {
            return;
        }
    }
}

fn fixed(server: &mut BufReader<UnixStream>, body: &[u8]) {
    let stream = server.get_mut();
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nServer: Docker/29.1.3 (linux)\r\nApi-Version: 1.52\r\nContent-Length: {}\r\n\r\n",
        body.len()
    )
    .unwrap();
    stream.write_all(body).unwrap();
}
