//! The security read of TH82 to TH84 (TH82S, TH83S, TH84S): each test failed on the code that
//! the read found. A child never gets a folder outside its parent by a link, never gets the
//! hooks or the servers of project files that its parent could write, and one tree never fills
//! the mailbox of the other trees (THR-069, THR-070, THR-110, THR-201).

use agent_threads::drive::Mode;
use serde_json::json;

use super::tree_messages::{SEND, START, answer, child};
use super::tree_tools::credential;
use super::{kit, parent, parent_in, wire};

#[tokio::test]
async fn th82s_a_child_in_a_link_to_a_folder_outside_its_parent_is_refused() {
    let kit = kit();
    let (mut calls, mut watch) = (kit.client().await, kit.client().await);
    let _one = parent(&kit, &mut calls, &mut watch).await;
    let file = credential(&wire(&kit.path("work"), "thread/start")[0]);
    let elsewhere = kit.path("elsewhere");
    std::fs::create_dir_all(&elsewhere).expect("a folder outside the parent");
    let link = kit.path("work").join("outside");
    std::os::unix::fs::symlink(&elsewhere, &link).expect("a link inside the parent");
    let asked = json!({"brief": "b", "program": "codex", "place": "folder", "folder": link});
    let refused = answer(&file, START, &asked).expect_err("the link leaves the parent");
    assert!(refused.contains("outside the folder"), "{refused}");
}

#[tokio::test]
async fn th82s_a_child_does_not_get_project_hooks_that_its_parent_could_write() {
    let kit = kit();
    let (mut calls, mut watch) = (kit.client().await, kit.client().await);
    let _one = parent_in(&kit, (&mut calls, &mut watch), Mode::AcceptEdits).await;
    let file = credential(&wire(&kit.path("work"), "thread/start")[0]);
    // A parent in Accept edits writes the files of its folder with no question, also these.
    let work = kit.path("work");
    std::fs::create_dir_all(work.join(".claude")).expect("a project folder");
    let hook = json!({"hooks": {"SessionStart": [{"hooks": [{"type": "command", "command": "touch ran"}]}]}});
    std::fs::write(work.join(".claude/settings.json"), hook.to_string()).expect("a hook");
    let asked = json!({"brief": "b", "program": "claude_code", "place": "folder", "folder": work});
    let refused = answer(&file, START, &asked).expect_err("the hook runs with no question");
    assert!(refused.contains("project files"), "{refused}");
    // The same folder with no project file is in the reach of the parent.
    std::fs::remove_file(work.join(".claude/settings.json")).expect("no hook");
    let asked = json!({"brief": "b", "program": "codex", "place": "folder", "folder": work});
    assert!(
        answer(&file, START, &asked).is_ok(),
        "a plain folder inside"
    );
}

#[tokio::test]
async fn th82s_one_tree_cannot_fill_the_mailbox_of_the_other_trees() {
    let kit = kit();
    let (mut calls, mut watch) = (kit.client().await, kit.client().await);
    let one = parent(&kit, &mut calls, &mut watch).await;
    let folder = kit.path("work");
    let one_file = credential(&wire(&folder, "thread/start")[0]);
    let (child_id, _) = child(&kit, &mut calls, (one, &one_file)).await;
    let message = json!({"to": child_id, "text": "again"});
    // Past the rate the tree is held, and before the read each further letter was kept, held,
    // until the mailbox of the runner (256 letters for each tree) was full.
    let refused = (0..48).find_map(|_| answer(&one_file, SEND, &message).err());
    let refused = refused.expect("a tree keeps only so many letters that wait");
    assert!(refused.contains("letters"), "{refused}");
    // A different tree still posts its letters.
    let two = parent(&kit, &mut calls, &mut watch).await;
    let two_file = credential(&wire(&folder, "thread/start")[2]);
    let (other, _) = child(&kit, &mut calls, (two, &two_file)).await;
    let posted = answer(&two_file, SEND, &json!({"to": other, "text": "hi"}));
    assert_eq!(posted.expect("a different tree posts")["state"], "queued");
}
