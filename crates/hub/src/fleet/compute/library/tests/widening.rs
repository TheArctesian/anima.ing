//! How the publisher of a base model joins the approved list (LIBM-003, R-343).

use crate::fleet::compute::library::publisher::{PublisherApproval, Widening, widening};

fn approved() -> Vec<String> {
    vec!["unsloth".to_owned(), "mlx-community".to_owned()]
}

#[test]
fn a_listed_or_missing_publisher_changes_nothing() {
    let mode = PublisherApproval::BaseModel;
    assert_eq!(
        widening(mode, false, Some("UNSLOTH"), &approved()),
        Widening::Nothing
    );
    assert_eq!(widening(mode, true, None, &approved()), Widening::Nothing);
}
