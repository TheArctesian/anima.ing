use super::ok;
use crate::live::contents::directory_parse;

#[test]
fn prj_030_a_listing_that_is_not_readable_is_a_problem() {
    use source_exchange::{Body, Response};

    assert_eq!(
        directory_parse(&ok(b"nope")).unwrap_err().code,
        "reply_unreadable"
    );
    let too_large = Response {
        link: None,
        status: 200,
        body: Body::TooLarge,
    };
    assert_eq!(
        directory_parse(&too_large).unwrap_err().code,
        "reply_too_large"
    );
    let missing = Response {
        link: None,
        status: 404,
        body: Body::Read(b"{}"),
    };
    assert_eq!(
        directory_parse(&missing).unwrap_err().code,
        "unexpected_status"
    );
}
