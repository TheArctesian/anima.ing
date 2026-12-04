use super::{Command, ExitCode};

#[cfg(target_os = "linux")]
pub(super) async fn local_stream(command: &Command) -> Option<ExitCode> {
    match command {
        Command::WorkspaceAuthCodex => Some(anima_daemon::workspace_auth::run().await),
        Command::WorkspaceAuthClaude => Some(anima_daemon::workspace_auth::run_claude().await),
        Command::SourceArtifact => Some(anima_daemon::source_artifact::run().await),
        _ => None,
    }
}
