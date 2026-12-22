//! The custom social preview (PRO-074; K-E1 Section 1a, R-794), with GitHub's
//! answers in GitHub's shapes.

mod volatile;

use proptest::prelude::*;

use super::*;
use crate::previews::{ASSET_HOSTS, QUERY};
use crate::record::Image;

const NODE: &str = "R_kgDOJBhGzg";
const IMAGE: &str = "https://repository-images.githubusercontent.com/612345678/0b5c-4d7e";
const PNG: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13];

fn answer(nodes: &Value) -> Vec<u8> {
    serde_json::to_vec(&json!({ "data": { "nodes": nodes } })).unwrap()
}

fn custom(url: &str) -> Vec<u8> {
    answer(&json!([{ "id": NODE, "usesCustomOpenGraphImage": true, "openGraphImageUrl": url }]))
}

fn generated() -> Vec<u8> {
    answer(&json!([{
        "id": NODE,
        "usesCustomOpenGraphImage": false,
        "openGraphImageUrl": "https://opengraph.githubassets.com/1/arctesian/anima",
    }]))
}

fn replies(previews: Vec<u8>, image: (u16, &[u8])) -> Replies {
    Replies {
        previews: (200, previews),
        image: (image.0, image.1.to_vec()),
        ..Replies::new(one_repository())
    }
}

fn previews_of(run: &Run) -> Vec<(String, Option<Image>)> {
    run.records
        .iter()
        .filter_map(|record| match record {
            Record::Preview { external_id, image } => Some((external_id.clone(), image.clone())),
            _ => None,
        })
        .collect()
}

fn assets(run: &Run) -> usize {
    run.requests
        .iter()
        .filter(|request| matches!(request.target, Target::Asset { .. }))
        .count()
}

fn codes(run: &Run) -> Vec<&'static str> {
    run.problems.iter().map(|problem| problem.code).collect()
}

#[test]
fn pro_074_a_custom_preview_gives_a_copy_of_its_image() {
    let run = run(&json!({}), &replies(custom(IMAGE), (200, PNG)));

    let image = Image {
        media_type: "image/png",
        bytes: PNG.to_vec(),
    };
    assert_eq!(previews_of(&run), [(ANIMA.to_owned(), Some(image))]);
    assert_eq!(run.state["phase"], "done");
    assert!(run.problems.is_empty(), "{:?}", run.problems);
    let query = run
        .requests
        .iter()
        .find(|request| matches!(request.target, Target::Query { .. }))
        .unwrap();
    assert_eq!(
        query.target,
        Target::Query {
            document: QUERY,
            variables: json!({ "ids": [NODE] })
        }
    );
    assert_eq!(
        run.state["fetches"],
        json!([]),
        "no address stays in the slice after the fetch"
    );
}

#[test]
fn pro_074_the_image_that_github_makes_clears_the_copy_and_is_not_fetched() {
    let run = run(&json!({}), &replies(generated(), (200, PNG)));

    assert_eq!(previews_of(&run), [(ANIMA.to_owned(), None)]);
    assert_eq!(assets(&run), 0);
}

#[test]
fn pro_074_the_same_address_is_not_fetched_again_even_with_a_new_token() {
    let first = run(&json!({}), &replies(custom(IMAGE), (200, PNG)));
    let again = run(
        &first.state,
        &replies(custom(&format!("{IMAGE}?token=NEWTOKEN")), (200, PNG)),
    );

    assert_eq!(assets(&first), 1);
    assert_eq!(assets(&again), 0, "{:?}", again.requests);
    assert_eq!(previews_of(&again), []);
    assert!(!again.state.to_string().contains("NEWTOKEN"));

    let changed = run(
        &again.state,
        &replies(custom(&format!("{IMAGE}-2")), (200, PNG)),
    );
    assert_eq!(assets(&changed), 1, "a new image has a new address");
}

#[test]
fn pro_074_bytes_that_are_no_image_give_a_problem_and_no_copy() {
    let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\"><script/></svg>";
    let run = run(&json!({}), &replies(custom(IMAGE), (200, svg)));

    assert_eq!(previews_of(&run), [(ANIMA.to_owned(), None)]);
    assert_eq!(codes(&run), ["preview_not_an_image"]);
    assert_eq!(run.state["phase"], "done", "the run moves on");
    let retried = super::run(&run.state, &replies(custom(IMAGE), (200, PNG)));
    assert_eq!(
        assets(&retried),
        1,
        "no copy is recorded, so the next run asks again"
    );
}

#[test]
fn pro_074_an_unanswered_fetch_keeps_the_copy_and_the_next_run_asks_again() {
    let run = run(&json!({}), &replies(custom(IMAGE), (403, b"")));

    assert_eq!(previews_of(&run), []);
    assert_eq!(codes(&run), ["preview_unavailable"]);
    let retried = super::run(&run.state, &replies(custom(IMAGE), (200, PNG)));
    assert_eq!(assets(&retried), 1);
}

#[test]
fn pro_074_an_image_past_the_cap_gives_a_problem_and_no_copy() {
    let state = run(&json!({}), &replies(custom(IMAGE), (200, PNG))).state;
    let mut slice = state.clone();
    slice["phase"] = json!("previews");
    slice["fetches"] = json!([{ "id": ANIMA, "graphql_id": NODE, "name": "arctesian/anima" }]);
    slice["volatile"] = json!({ ANIMA: format!("{IMAGE}-2") });
    let request = next_request(&slice).unwrap();
    let response = Response {
        link: None,
        status: 200,
        body: Body::TooLarge,
    };

    let out = normalise(&request, &response, &slice);

    assert_eq!(
        out.records,
        [Record::Preview {
            external_id: ANIMA.to_owned(),
            image: None
        }]
    );
    assert_eq!(out.problems[0].code, "preview_too_large");
    assert_eq!(out.state["phase"], "done");
    assert!(out.state["copies"].get(ANIMA).is_none());
}

#[test]
fn pro_074_an_answer_with_errors_or_a_bad_shape_is_a_problem_not_a_failed_run() {
    for (body, code) in [
        (
            br#"{"data":null,"errors":[{"message":"x"}]}"#.to_vec(),
            "previews_unavailable",
        ),
        (b"[]".to_vec(), "previews_unavailable"),
        (b"not json".to_vec(), "previews_unavailable"),
    ] {
        let run = run(&json!({}), &replies(body, (200, PNG)));
        assert_eq!(codes(&run), [code]);
        assert_eq!(run.state["phase"], "done");
    }
    let mut partial: Value = serde_json::from_slice(&generated()).unwrap();
    partial["errors"] = json!([{ "type": "NOT_FOUND" }]);
    let run = run(
        &json!({}),
        &replies(serde_json::to_vec(&partial).unwrap(), (200, PNG)),
    );
    assert_eq!(codes(&run), ["previews_incomplete"]);
    assert_eq!(
        previews_of(&run),
        [(ANIMA.to_owned(), None)],
        "the good nodes still count"
    );
}

#[test]
fn pro_074_a_node_that_was_not_asked_for_or_an_address_elsewhere_is_not_fetched() {
    let nodes = json!([
        { "id": "R_other", "usesCustomOpenGraphImage": true, "openGraphImageUrl": IMAGE },
        { "id": NODE, "usesCustomOpenGraphImage": true, "openGraphImageUrl": "https://evil.example/a.png" },
    ]);
    let run = run(&json!({}), &replies(answer(&nodes), (200, PNG)));

    assert_eq!(assets(&run), 0);
    assert_eq!(codes(&run), ["preview_address_refused"]);
    assert!(!format!("{:?}", run.problems).contains("evil.example"));
}

#[test]
fn pro_074_the_query_asks_for_at_most_one_hundred_repositories() {
    let entries: Vec<Value> = (1..=150_u64)
        .map(|id| {
            let mut entry = repository(id, &format!("me/r{id}"), "2026-11-10T17:01:58Z");
            entry["node_id"] = json!(format!("R_{id}"));
            entry
        })
        .collect();
    let pages = vec![listing(150, &entries[..100]), listing(150, &entries[100..])];

    let run = run(&json!({}), &Replies::new(pages));

    let sizes: Vec<usize> = run
        .requests
        .iter()
        .filter_map(|request| match &request.target {
            Target::Query { variables, .. } => variables["ids"].as_array().map(Vec::len),
            _ => None,
        })
        .collect();
    assert_eq!(sizes, [100, 50]);
}

#[test]
fn prj_017_each_declared_document_is_a_query() {
    assert!(DECLARATION.api_base.starts_with("https://"));
    assert_eq!(
        DECLARATION.queries,
        [
            "query Previews($ids: [ID!]!) { nodes(ids: $ids) { ... on Repository { id usesCustomOpenGraphImage openGraphImageUrl } } }"
        ]
    );
    for document in DECLARATION.queries {
        assert!(document.starts_with("query"), "{document}");
        assert!(!document.contains("mutation") && !document.contains("subscription"));
    }
    assert_eq!(DECLARATION.asset_hosts, ASSET_HOSTS);
    assert_eq!(
        DECLARATION.asset_hosts,
        ["repository-images.githubusercontent.com"]
    );
}

#[test]
fn pro_074_the_first_bytes_name_the_media_type() {
    use crate::previews::image::media_type;
    let webp = b"RIFF\x10\0\0\0WEBPVP8 ";
    for (bytes, media) in [
        (PNG, Some("image/png")),
        (b"\xFF\xD8\xFF\xE0".as_slice(), Some("image/jpeg")),
        (b"GIF87a..".as_slice(), Some("image/gif")),
        (b"GIF89a..".as_slice(), Some("image/gif")),
        (webp.as_slice(), Some("image/webp")),
        (b"RIFF\x10\0\0\0WAVE".as_slice(), None),
        (b"RIFF".as_slice(), None),
        (b"<svg".as_slice(), None),
        (b"".as_slice(), None),
        (b"\x89PNG".as_slice(), None),
    ] {
        assert_eq!(media_type(bytes), media, "{bytes:?}");
    }
}

proptest! {
    /// Any bytes that pass start as one of the four formats.
    #[test]
    fn pro_074_a_kept_image_starts_as_one_of_four_formats(bytes in proptest::collection::vec(any::<u8>(), 0..32)) {
        use crate::previews::image::media_type;
        if let Some(media) = media_type(&bytes) {
            let png = bytes.starts_with(&PNG[..8]);
            let jpeg = bytes.starts_with(&[0xFF, 0xD8, 0xFF]);
            let gif = bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a");
            let webp = bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP".as_slice());
            prop_assert!(png || jpeg || gif || webp, "{media}");
        }
    }
}
