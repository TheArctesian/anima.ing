use super::*;

mod asset;
mod change;
mod parts;
mod text;

fn long(c: char, count: usize) -> String {
    std::iter::repeat_n(c, count).collect()
}

#[test]
fn src_006_a_provider_request_is_a_get_below_the_api_base() {
    let request = Request::get("/installation/repositories", &[("per_page", "100")]).unwrap();
    // Irrefutable: `Method` has one variant, so a request cannot express a write (PRJ-017, OD-E14).
    let Method::Get = request.method;
    assert_eq!(request.path, "/installation/repositories");
    assert_eq!(request.query, [("per_page".to_owned(), "100".to_owned())]);
}

#[test]
fn src_006_a_path_that_could_leave_the_api_base_is_refused() {
    for (path, error) in [
        ("repos", RequestError::NotAbsolutePath),
        ("//evil.example/x", RequestError::NotAbsolutePath),
        ("/x?u=https://evil.example", RequestError::NamesAHost),
        ("/x/user@evil.example", RequestError::NamesAHost),
    ] {
        assert_eq!(Request::get(path, &[]), Err(error), "{path}");
    }
}

#[test]
fn src_008_a_path_with_a_dot_segment_or_an_encoded_dot_is_refused() {
    for path in [
        "/repos/o/n/git/trees/../../../../../app/installations",
        "/repos/./x",
        "/repos/x/..",
        "/repos/%2E%2E/app",
        "/repos/%2e/x",
        "/repos/a%2Eb",
    ] {
        assert_eq!(
            Request::get(path, &[]),
            Err(RequestError::DotSegment),
            "{path}"
        );
    }
    assert!(Request::get("/repos/o/n.js/git/trees/v1.2", &[]).is_ok());
}
