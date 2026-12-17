//! A setting that can override the child's relay address refuses that start (Section 7.10).

use std::io::Read as _;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;

pub(super) fn permitted(folder: &Path, env: &[(String, String)], local: bool) -> bool {
    // Include ancestors and the user's settings: either can override an environment value.
    let folders: Vec<_> = folder.ancestors().take(129).collect();
    if folders.len() > 128 {
        return false;
    }
    for folder in folders {
        if !settings_clear(&folder.join(".claude"), local) {
            return false;
        }
    }
    let config = env
        .iter()
        .find(|(name, _)| name == "CLAUDE_CONFIG_DIR")
        .map(|(_, value)| std::path::PathBuf::from(value));
    if let Some(config) = config {
        return config.is_absolute() && settings_clear(&config, local);
    }
    env.iter()
        .find(|(name, _)| name == "HOME")
        .is_none_or(|(_, home)| settings_clear(&Path::new(home).join(".claude"), local))
}

fn settings_clear(folder: &Path, local: bool) -> bool {
    ["settings.json", "settings.local.json"]
        .iter()
        .all(|name| clear(&folder.join(name), local))
}

fn clear(path: &Path, local: bool) -> bool {
    let flags = rustix::fs::OFlags::NONBLOCK | rustix::fs::OFlags::NOCTTY;
    let file = match std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(flags.bits().cast_signed())
        .open(path)
    {
        Ok(file) => file,
        Err(error) => return error.kind() == std::io::ErrorKind::NotFound,
    };
    if !file.metadata().is_ok_and(|meta| meta.is_file()) {
        return false;
    }
    let limit = agent_threads::project::MAX_FILE as u64;
    let mut bytes = Vec::new();
    if file.take(limit + 1).read_to_end(&mut bytes).is_err() || bytes.len() as u64 > limit {
        return false;
    }
    let Ok(serde_json::Value::Object(settings)) = serde_json::from_slice(&bytes) else {
        return false;
    };
    if local && settings.contains_key("apiKeyHelper") {
        return false;
    }
    match settings.get("env") {
        Some(serde_json::Value::Object(env)) if local => {
            env.keys().all(|key| !overrides_local(key))
        }
        None => true,
        Some(serde_json::Value::Object(env)) => [
            "ANTHROPIC_BASE_URL",
            "NODE_EXTRA_CA_CERTS",
            "NODE_TLS_REJECT_UNAUTHORIZED",
        ]
        .iter()
        .all(|name| !env.contains_key(*name)),
        Some(_) => false,
    }
}

fn overrides_local(key: &str) -> bool {
    key.starts_with("ANTHROPIC_")
        || key.starts_with("CLAUDE_CODE_USE_")
        || key.starts_with("CLAUDE_CODE_OAUTH_")
        || matches!(
            key.to_ascii_uppercase().as_str(),
            "HTTP_PROXY"
                | "HTTPS_PROXY"
                | "ALL_PROXY"
                | "NO_PROXY"
                | "NODE_EXTRA_CA_CERTS"
                | "NODE_TLS_REJECT_UNAUTHORIZED"
        )
}
