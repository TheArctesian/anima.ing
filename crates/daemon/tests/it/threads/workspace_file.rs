//! TH67 at the daemon socket with a disposable local thread and sandbox files.

use agent_threads::control::{Action, Outcome};
use agent_threads::drive::{Mode, Program};
use agent_threads::files::FilePreview;
use uuid::Uuid;

use super::runner::{Client, Kit};

async fn call(client: &mut Client, action: Action) -> Outcome {
    let id = client.call(action).await;
    client.done(id).await
}

async fn preview(client: &mut Client, thread: Uuid, path: &str) -> FilePreview {
    let answer = call(
        client,
        Action::WorkspaceFile {
            thread,
            path: path.to_owned(),
        },
    )
    .await;
    let Outcome::WorkspaceFile { result } = answer else {
        panic!("preview outcome: {answer:?}");
    };
    result
}

async fn start_local_thread(client: &mut Client, folder: std::path::PathBuf) -> Uuid {
    let started = call(
        client,
        Action::Start {
            program: Program::ClaudeCode,
            provider_address: None,
            folder,
            mode: Mode::FullAccess,
            model: None,
            effort: None,
            speed: None,
            prompt: "ordinary local thread".to_owned(),
            program_path: None,
            draft: None,
            attachments: Vec::new(),
            worktree: false,
            base: None,
            profile: None,
        },
    )
    .await;
    let Outcome::Started { thread, .. } = started else {
        panic!("local thread: {started:?}")
    };

    thread
}

#[tokio::test]
async fn th67_previews_only_bounded_text_in_the_recorded_local_folder() {
    let kit = Kit::new();
    let root = kit.path("work");
    let outside = kit.path("outside");
    std::fs::create_dir_all(root.join("src")).expect("fixture folder");
    std::fs::create_dir(&outside).expect("outside");
    std::fs::write(root.join("src/main.rs"), "fn main() {}\n").expect("text");
    std::fs::write(root.join("src/binary"), b"\x00\x01").expect("binary");
    std::fs::write(root.join("src/long.txt"), "x\n".repeat(3000)).expect("long");
    std::fs::write(root.join(".gitignore"), "private.txt\n").expect("ignore");
    std::fs::write(root.join("private.txt"), "ignored").expect("ignored file");
    std::fs::write(root.join(".env"), "synthetic secret").expect("secret pattern");
    std::fs::write(outside.join("elsewhere.txt"), "different folder").expect("outside file");
    std::os::unix::fs::symlink(&outside, root.join("linked")).expect("directory link");

    let mut client = kit.client().await;
    let thread = start_local_thread(&mut client, root.clone()).await;

    assert_eq!(
        preview(&mut client, thread, "src/main.rs").await,
        FilePreview::Text {
            text: "fn main() {}\n".to_owned(),
            truncated: false,
        }
    );
    assert_eq!(
        preview(&mut client, thread, "src/binary").await,
        FilePreview::NotText
    );
    assert!(matches!(preview(&mut client, thread, "src/long.txt").await,
        FilePreview::Text { text, truncated: true } if text.lines().count() == 2000));

    for path in [
        "../outside/elsewhere.txt",
        "linked/elsewhere.txt",
        "private.txt",
        ".env",
        "src/../private.txt",
    ] {
        assert_eq!(
            preview(&mut client, thread, path).await,
            FilePreview::Unavailable,
            "{path}"
        );
    }
    std::fs::remove_file(root.join("src/main.rs")).expect("swap the selected path");
    std::os::unix::fs::symlink(outside.join("elsewhere.txt"), root.join("src/main.rs"))
        .expect("file link");
    assert_eq!(
        preview(&mut client, thread, "src/main.rs").await,
        FilePreview::Unavailable
    );
}
