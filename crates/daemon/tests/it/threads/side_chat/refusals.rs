use super::*;

#[tokio::test]
async fn th81_side_chat_refuses_unknown_anchors_and_unverified_forks() {
    let kit = kit();
    let folder = kit.path("work");
    let mut calls = kit.client().await;
    let mut watch = kit.client().await;
    let parent = parent(&kit, &mut calls, &mut watch).await;
    assert!(refused(
        &call(&mut calls, request(parent, "unknown-turn")).await
    ));
    assert_eq!(wire(&folder, "thread/fork"), [] as [Value; 0]);

    let enabled_mcp = folder.join("enabled-mcp");
    std::fs::write(&enabled_mcp, "").expect("enable synthetic MCP");
    assert!(
        refused(&call(&mut calls, request(parent, FIRST)).await),
        "a configured MCP server makes the side chat unavailable"
    );
    assert_eq!(wire(&folder, "config/read").len(), 1);
    assert!(
        wire(&folder, "thread/fork").is_empty(),
        "the preflight must refuse before fork"
    );
    std::fs::remove_file(enabled_mcp).expect("disable synthetic MCP");
    std::fs::write(folder.join("release-goal"), "").expect("allow goal receipt");
    for (case, checks) in [
        ("shifted-fork", 0),
        ("widened-fork", 0),
        ("active-goal", 1),
        ("early-turn", 2),
    ] {
        let flag = folder.join(case);
        std::fs::write(&flag, "").expect("select invalid provider response");
        assert!(
            refused(&call(&mut calls, request(parent, FIRST)).await),
            "the runner refuses {case}"
        );
        assert_eq!(wire(&folder, "thread/goal/get").len(), checks, "{case}");
        std::fs::remove_file(flag).expect("clear provider response");
    }
    assert_eq!(
        wire(&folder, "thread/fork").len(),
        4,
        "each invalid provider case reached fork"
    );
    assert_eq!(
        wire(&folder, "turn/start").len(),
        2,
        "no refused child was prompted"
    );
}
