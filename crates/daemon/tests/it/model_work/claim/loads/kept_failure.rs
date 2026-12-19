//! H181 review evidence (disposable): what the model report of a node says when the keep file cannot be written.
//! The test runs the production loads of `anima_daemon::model::load` against the scripted router of the parent
//! module. It models nothing: each assertion is a fact of the code at the review commit. One assertion pins a gap
//! (it says "gap:"), so a correction of that gap must change it. Delete this file when the tests of T2 of
//! `docs/research/hosting/h181-model-evidence.md` land.
//!
//! Assumptions: the test user is not root (a folder of mode 0500 refuses a new file); a Unix file system.

use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use anima_daemon::model::load::{Shared, usable};
use daemon_core::model_work::cause::Cause;
use daemon_core::model_work::memory::keep::Keep;
use daemon_core::model_work::order::Parameters;
use daemon_core::model_work::settings::ServerSettings;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{Node, copy_in, folders, node};

fn load(node: &Node, copy: Uuid, keep: Option<Keep>) -> Parameters {
    Parameters::Load {
        automatic_share: None,
        server: node.server,
        copy,
        settings: ServerSettings::default(),
        reserve_bytes: None,
        keep,
    }
}

fn kept_mode(root: &Path, mode: u32) {
    let folder = root.join("model-state/keep");
    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(mode)).expect("the mode");
}

fn keep_of(entry: &Value) -> Value {
    json!({ "idleSeconds": entry["idleSeconds"], "pinned": entry["pinned"] })
}

#[tokio::test]
async fn h181_a_failed_keep_write_is_refused_but_its_values_stay_in_the_report_until_a_restart() {
    let node = node().await;
    let a = Uuid::now_v7();
    copy_in(node.root.path(), a);
    let before = Keep {
        idle_seconds: 600,
        pinned: false,
    };
    let first = load(&node, a, Some(before));
    assert_eq!(node.shared.run_with(&first, &node.routers).await, Ok(()));
    let saved = json!({ "idleSeconds": 600, "pinned": false });
    assert_eq!(node.kept(a)["keep"], saved);

    kept_mode(node.root.path(), 0o500);
    let asked = Parameters::Keep {
        copy: a,
        keep: Keep {
            idle_seconds: 60,
            pinned: true,
        },
    };
    let refused = node.shared.run_with(&asked, &node.routers).await;
    let (models, _) = node.report().await;
    kept_mode(node.root.path(), 0o700);
    assert_eq!(refused, Err(Cause::LimitDisk), "the job of the keep fails");
    assert_eq!(
        keep_of(&models[0]),
        json!({ "idleSeconds": 60, "pinned": true }),
        "gap: the report gives the values of the failed keep, which the node holds in memory only"
    );
    assert_eq!(
        node.kept(a)["keep"],
        saved,
        "the file keeps the values before"
    );

    let again = Shared::open(folders(node.root.path()));
    let reloaded = again.run_with(&load(&node, a, None), &node.routers).await;
    assert_eq!(reloaded, Ok(()));
    let (models, _) = again.report(&usable(1.0)).await.expect("the loads");
    let models = models.get(&node.server).cloned().unwrap_or_default();
    assert_eq!(
        keep_of(&models[0]),
        saved,
        "after a restart the node holds the values of the file again"
    );
}
