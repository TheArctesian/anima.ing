//! Managed images supply their toolchain environment; user profiles cannot replace it.
//! This selects startup behavior, not caller authorization or a credential grant.
const NAMES: &[&str] = &[
    "HOME",
    "USER",
    "LOGNAME",
    "SHELL",
    "PATH",
    "TMPDIR",
    "LANG",
    "SSL_CERT_FILE",
    "SSL_CERT_DIR",
    "DISABLE_AUTOUPDATER",
    "FORCE_AUTOUPDATE_PLUGINS",
    "NPM_CONFIG_PREFIX",
    "PNPM_HOME",
    "BUN_INSTALL_BIN",
    // The fallback name for the commits of an agent. The Git engine of the runner drops it.
    "GIT_CONFIG_SYSTEM",
];

pub(super) fn environment(daemon: &[(String, String)]) -> Option<Vec<(String, String)>> {
    if !daemon.iter().any(|(name, value)| {
        name == "ANIMA_MANAGED_OWNER_SOCKET" && value == "/run/anima/owner.sock"
    }) {
        return None;
    }
    let secrets = super::secrets_of(daemon);
    Some(
        daemon
            .iter()
            .filter(|(name, value)| NAMES.contains(&name.as_str()) && !secrets.contains(value))
            .cloned()
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_settings_of_the_image_reach_an_agent_and_other_names_do_not() {
        let daemon = [
            ("ANIMA_MANAGED_OWNER_SOCKET", "/run/anima/owner.sock"),
            ("ANIMA_TOKEN", "t0ken"),
            ("LD_PRELOAD", "/home/agent/x.so"),
            ("GIT_CONFIG_SYSTEM", "/etc/anima/agent-gitconfig"),
            ("NPM_CONFIG_PREFIX", "/home/agent/.local"),
        ]
        .map(|(name, value)| (name.to_owned(), value.to_owned()));
        let found = environment(&daemon).expect("the managed environment");
        assert_eq!(found, daemon[3..]);
        assert!(environment(&daemon[1..]).is_none(), "not a managed image");
    }
}
