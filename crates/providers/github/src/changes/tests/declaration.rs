use crate::DECLARATION;

#[test]
fn src_010_the_declaration_names_each_write_permission_and_why() {
    let scopes = DECLARATION.scopes.join("\n");
    for scope in [
        "Issues: read and write",
        "Contents: read and write",
        "Actions: read and write",
        "Commit statuses: read and write",
    ] {
        assert!(scopes.contains(scope), "scopes lack {scope:?}");
    }
    let reason = DECLARATION.write_reason.expect("GitHub writes");
    for permission in [
        "Issues: write",
        "Contents: write",
        "Actions: write",
        "Commit statuses: write",
    ] {
        assert!(
            reason.contains(permission),
            "the reason lacks {permission:?}"
        );
    }
    assert!(!reason.contains("only reads"));
}
