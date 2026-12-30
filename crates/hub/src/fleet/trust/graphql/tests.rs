//! `acceptServerCertificate`'s argument rules (SEC-007, Q2-10).

use async_graphql::ID;

use super::certificate_acceptance;

const DEVICE: &str = "0190d3f2-6c4e-7a1b-8f3e-2b9c4d5e6f70";
const PAIRS: &str = "e3:b0:c4:42:98:fc:1c:14:9a:fb:f4:c8:99:6f:b9:24:\
                     27:ae:41:e4:64:9b:93:4c:a4:95:99:1b:78:52:b8:55";

#[test]
fn sec_007_a_fingerprint_with_space_inside_is_refused_on_its_field() {
    let pasted = PAIRS.replacen(':', ": ", 1);
    let errors = certificate_acceptance(&ID::from(DEVICE), &pasted).unwrap_err();
    let fields: Vec<_> = errors.iter().map(|error| error.field).collect();
    assert_eq!(fields, ["fingerprintSha256"]);
}
