//! Local Windows user, approved native programs and the private phone workspace.
use super::{Home, Mode, Path, PathBuf, Program, Target, policy, private_file};
const ROOT: &str = "/Anima-Workspaces";

/// Only the interactive profile, never a redirected or system daemon.
#[must_use]
pub fn personal(dir: &Path) -> bool {
    std::env::var_os("LOCALAPPDATA")
        .is_some_and(|local| Path::new(&local).join("Anima/daemon") == dir)
        && std::env::var_os("USERPROFILE").is_some_and(|p| Path::new(&p).is_absolute())
        && private_file::folder_private(dir).unwrap_or(false)
}

#[must_use]
pub fn installed(name: &str) -> Option<PathBuf> {
    if !matches!(name, "codex" | "claude") {
        return None;
    }
    let local = PathBuf::from(std::env::var_os("USERPROFILE")?).join(".local/bin");
    std::iter::once(local)
        .chain(std::env::split_paths(&std::env::var_os("PATH")?))
        .filter(|folder| folder.is_absolute())
        .map(|folder| folder.join(format!("{name}.exe")))
        .find(|path| {
            path.is_file()
                && path
                    .ancestors()
                    .all(|part| anima_windows::files::secure(part, false).unwrap_or(false))
        })
}

pub(super) fn program(home: &Home, tool: Program) -> Option<PathBuf> {
    let name = match tool {
        Program::Codex => "codex",
        Program::ClaudeCode => "claude",
        Program::Grok | Program::Copilot | Program::Opencode => return None,
    };
    installed(name).or_else(|| crate::provider_install::provider(home, name))
}
pub(super) fn targets(home: &Home, config: &crate::config::Config) -> Option<Vec<Target>> {
    let settings = policy::read_file(home.dir()).ok()?;
    if !settings.threads || settings.ceiling != Mode::Ask {
        return None;
    }
    let sync: serde_json::Value =
        serde_json::from_slice(&private_file::read(&home.dir().join("thread-sync.json")).ok()??)
            .ok()?;
    let user = std::env::var_os("USERPROFILE")?;
    let root = policy::real(Path::new(&user))?.join("Anima-Workspaces");
    if !shareable(home, &root)
        || sync["workspace"]
            != serde_json::json!({"path":root,"device":config.device,"hub":config.hub.as_text()})
        || sync["shareTranscripts"] != true
        || !private_file::folder_private(&root).ok()?
        || !settings.allowed_folders.contains(&root)
    {
        return None;
    }
    Some(
        settings
            .targets
            .into_iter()
            .filter(|row| row.folder == root && program(home, row.program).is_some())
            .map(|mut row| {
                row.folder = ROOT.into();
                row
            })
            .collect(),
    )
}

pub(super) fn shareable(home: &Home, folder: &Path) -> bool {
    let Ok(mut usage) = crate::config::agent_usage::UsageSettings::read(home) else {
        return false;
    };
    usage.fold_case = true;
    let Some(text) = folder.to_str() else {
        return false;
    };
    let plain = Path::new(text.strip_prefix(r"\\?\").unwrap_or(text));
    !usage.off && !usage.excludes(&[plain, folder], None)
}
