use super::{AnswerChange, Cause, Checked, build, check, json, list, machine, refused};
use crate::wire::WorkKind;

#[test]
fn source_image_recipe_preserves_machine_authority_and_accepts_only_closed_build_parameters() {
    let repositories = list();
    let mut source = build();
    source["parameters"]
        .as_object_mut()
        .unwrap()
        .remove("version");
    source["parameters"]["recipe"] = json!("source_image_v1");
    source["parameters"]["strategy"] = json!("auto");
    for target in ["linux-x86_64", "linux-aarch64"] {
        for strategy in ["auto", "dockerfile", "railpack"] {
            source["parameters"]["target"] = json!(target);
            source["parameters"]["strategy"] = json!(strategy);
            assert!(matches!(
                check(&source, &machine(&repositories)),
                Checked::Start(_)
            ));
        }
    }
    let changes: [AnswerChange; 8] = [
        |job| job["parameters"]["command"] = json!("echo unsafe"),
        |job| job["parameters"]["version"] = json!("1.0"),
        |job| job["parameters"]["commit"] = json!("main"),
        |job| job["parameters"]["target"] = json!("macos-aarch64"),
        |job| job["parameters"]["strategy"] = json!("shell"),
        |job| job["parameters"]["strategy"] = json!(null),
        |job| job["kind"] = json!("native"),
        |job| {
            job["parameters"]["origin"] = json!("other");
            job["secrets"] = json!(["project_secret"]);
        },
    ];
    let mut node = machine(&repositories);
    node.kinds = &[WorkKind::Container, WorkKind::Native];
    node.isolation = node.kinds;
    for change in changes {
        let mut invalid = source.clone();
        change(&mut invalid);
        assert_eq!(
            refused(&invalid, &node),
            Some(Cause::MemberUnknown),
            "{invalid}"
        );
    }
    node.switch_on = false;
    assert_eq!(refused(&source, &node), Some(Cause::SwitchOff));
    node.switch_on = true;
    let unlisted = super::Repositories::default();
    node.repositories = &unlisted;
    assert_eq!(refused(&source, &node), Some(Cause::RepositoryNotPermitted));
}

#[test]
fn a2k_bind_both_local_receipts_to_the_same_registered_source() {
    use crate::source_jobs::evidence::{built, checkout};
    use uuid::Uuid;

    let repositories = list();
    let mut source = build();
    source["parameters"] = json!({
        "recipe":"source_image_v1", "strategy":"auto", "target":"linux-x86_64",
        "trigger":"operator", "origin":"default_branch", "commit":"AB".repeat(20)
    });
    let Checked::Start(mut job) = check(&source, &machine(&repositories)) else {
        panic!("the registered source fixture must be valid");
    };
    let sha = "ab".repeat(20);
    let observed = json!({"repository":job.repository,"commit":sha});
    let receipt = json!({"phase":"ready","source":observed});
    let ids = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
    let result = json!({
        "schema":1,"integrityVerified":true,"source":observed,
        "workspace":ids.0,"generation":1,"context":ids.1,"attempt":ids.2
    });
    assert_eq!(checkout(&job, &receipt), Some(sha.as_str()));
    assert_eq!(built(&job, ids, &result), Some(sha.as_str()));

    for phase in ["preparing", "pending", "interrupted", "captured"] {
        assert!(checkout(&job, &json!({"source":observed,"phase":phase})).is_none());
    }
    for changed in [
        json!(null),
        json!({"repository":job.repository,"commit":"cd".repeat(20)}),
        json!({"repository":job.repository,"commit":sha,"repository_id":Uuid::now_v7()}),
        json!({"repository":{"forge":"github","owner":"other","name":"app"},"commit":sha}),
    ] {
        let mut before = receipt.clone();
        before["source"] = changed.clone();
        assert!(checkout(&job, &before).is_none());
        let mut after = result.clone();
        after["source"] = changed;
        assert!(built(&job, ids, &after).is_none());
    }
    for field in [
        "schema",
        "workspace",
        "context",
        "attempt",
        "generation",
        "integrityVerified",
    ] {
        let mut changed = result.clone();
        changed[field] = json!(null);
        assert!(built(&job, ids, &changed).is_none(), "{field}");
    }

    let mut zero = receipt;
    zero["source"]["commit"] = json!("0".repeat(40));
    job.parameters["commit"] = zero["source"]["commit"].clone();
    assert!(checkout(&job, &zero).is_none());
    let mut zero_build = result;
    zero_build["source"] = zero["source"].take();
    assert!(built(&job, ids, &zero_build).is_none());
}
