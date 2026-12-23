//! A source secret's binding to its account (SRC-008, SEC-003).

use crate::fleet::credentials::source::context;
use crate::ids::SourceAccountId;

const ACCOUNT: &str = "0190A000-0000-7000-8020-00000000000A";

fn account(text: &str) -> SourceAccountId {
    text.parse().unwrap()
}

#[test]
fn src_008_context_names_the_account_in_lowercase() {
    assert_eq!(
        context(account(ACCOUNT)),
        b"credentials.source_secrets:0190a000-0000-7000-8020-00000000000a"
    );
}
