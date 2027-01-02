//! A phone may approve a fixed first install for a program already enabled
//! by this computer. Local repair opt-outs take precedence over the hub.
use super::{Home, approval, existing, package, permission, private_file, provider, supply};
use crate::remote_code::policy;
use agent_threads::drive::Program;

pub(crate) fn missing(home: &Home) -> Vec<String> {
    if private_file::running_user().ok().is_none_or(|uid| uid == 0)
        || !private_file::folder_private(home.dir()).unwrap_or(false)
    {
        return Vec::new();
    }
    let Ok(settings) = policy::read_file(home.dir()) else {
        return Vec::new();
    };
    if !settings.threads {
        return Vec::new();
    }
    // A phone starts no thread of GitHub Copilot yet, so only the computer itself installs it.
    [("codex", Program::Codex), ("claude", Program::ClaudeCode)]
        .into_iter()
        .filter(|(name, program)| {
            settings.offers(*program)
                && matches!(
                    private_file::read(&home.dir().join(approval(name))),
                    Ok(None)
                )
                && provider(home, name).is_none()
                && !existing(name)
        })
        .filter_map(|(name, _)| package(name).map(|pkg| pkg.sha256.clone()))
        .collect()
}

fn record(home: &Home, name: &str, data: &[u8]) -> std::io::Result<()> {
    use std::io::Write as _;
    let mut file = tempfile::NamedTempFile::new_in(home.dir())?;
    file.write_all(data)?;
    file.persist_noclobber(home.dir().join(approval(name)))?;
    Ok(())
}

pub(crate) async fn install_reviewed(home: &Home, digest: &str, config: &crate::config::Config) {
    if !missing(home).iter().any(|id| id == digest) {
        return;
    }
    for name in ["codex", "claude"] {
        if let Some(pkg) = package(name).filter(|pkg| pkg.sha256 == digest)
            && let Some(data) = permission(home, pkg)
            && home.read_config().ok().flatten().as_ref() == Some(config)
            && record(home, name, &data).is_ok()
        {
            let _ = supply(home, name, pkg).await;
        }
    }
}

#[test]
fn phone_review_never_overwrites_a_local_choice() {
    let temp = tempfile::tempdir().unwrap();
    let home = Home::at(temp.path().join("daemon"));
    home.ensure().unwrap();
    record(&home, "codex", b"null").unwrap();
    assert!(record(&home, "codex", b"later").is_err());
    assert_eq!(
        std::fs::read(home.dir().join(approval("codex"))).unwrap(),
        b"null"
    );
}
