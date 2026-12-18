use super::local_environment;

#[test]
fn local_agent_replaces_vendor_environment() {
    let mut env = [
        "ANTHROPIC_API_KEY",
        "CLAUDE_CODE_OAUTH_TOKEN",
        "ANTHROPIC_AUTH_TOKEN",
        "CLAUDE_CODE_USE_BEDROCK",
        "CLAUDE_CODE_MAX_CONTEXT_TOKENS",
        "HTTPS_PROXY",
        "PATH",
    ]
    .map(|name| (name.to_owned(), "old".to_owned()))
    .to_vec();
    local_environment(&mut env, "synthetic", Some(8192));
    assert!(
        env.iter()
            .any(|(k, v)| k == "CLAUDE_CODE_MAX_CONTEXT_TOKENS" && v == "8192")
    );
    let old: Vec<_> = env
        .iter()
        .filter(|(_, value)| value == "old")
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(old, ["PATH"]);
    assert!(
        env.iter()
            .any(|(name, value)| name == "ANTHROPIC_AUTH_TOKEN" && value == "synthetic")
    );
}
