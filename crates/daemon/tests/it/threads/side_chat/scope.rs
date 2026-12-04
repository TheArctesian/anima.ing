use agent_threads::files::FilePreview;

use super::{Action, Client, Outcome, Path, Uuid, call};

pub(super) async fn assert_workspace_scope(
    calls: &mut Client,
    folder: &Path,
    parent: Uuid,
    child: Uuid,
) {
    std::fs::write(folder.join("preview-proof.txt"), "The parent workspace\n")
        .expect("preview fixture");
    let preview = |thread| Action::WorkspaceFile {
        thread,
        path: "preview-proof.txt".to_owned(),
    };
    assert!(matches!(
        call(calls, preview(parent)).await,
        Outcome::WorkspaceFile {
            result: FilePreview::Text { .. }
        }
    ));
    assert_eq!(
        call(calls, preview(child)).await,
        Outcome::WorkspaceFile {
            result: FilePreview::Unavailable
        }
    );
    use agent_threads::control::terminal;
    let opening = Action::LocalTerminal {
        terminal: terminal::Action::Open {
            thread: child,
            rows: 24,
            cols: 80,
        },
    };
    assert!(matches!(
        call(calls, opening).await,
        Outcome::LocalTerminal {
            terminal: terminal::Outcome::Refused { .. }
        }
    ));
}
