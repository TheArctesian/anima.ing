//! The address of a custom preview, which can hold a token, is never in the stored slice: it
//! lives under the volatile key until the fetch (K-E1 Section 1a).

use source_exchange::stored_slice;

use super::*;

/// The slice of a run that stopped right after the query page, as the engine holds it in memory.
fn stopped_after_the_query(replies: &Replies) -> Value {
    let mut state = begin(&json!({}));
    while let Some(request) = next_request(&state) {
        let (status, body) = replies.answer(&request);
        let response = Response {
            link: None,
            status,
            body: Body::Read(&body),
        };
        state = normalise(&request, &response, &state).state;
        if matches!(request.target, Target::Query { .. }) {
            return state;
        }
    }
    panic!("the run sent no query");
}

#[test]
fn k_e1_1a_a_run_that_resumes_without_the_address_asks_the_query_again() {
    let url = format!("{IMAGE}?token=SECRET_IMAGE_TOKEN");
    let replies = replies(custom(&url), (200, PNG));
    let stored = stored_slice(&stopped_after_the_query(&replies));

    let resumed = run(&stored, &replies);

    let targets: Vec<&Target> = resumed.requests.iter().map(|r| &r.target).collect();
    assert_eq!(
        targets,
        [
            &Target::Query {
                document: QUERY,
                variables: json!({ "ids": [NODE] })
            },
            &Target::Asset { url }
        ]
    );
    let image = Image {
        media_type: "image/png",
        bytes: PNG.to_vec(),
    };
    assert_eq!(previews_of(&resumed), [(ANIMA.to_owned(), Some(image))]);
    assert_eq!(resumed.state["phase"], "done");
    assert_eq!(resumed.state.get("volatile"), None);
}
