//! What a person sees at a terminal, and that a pipe sees none of it (CMD-020, CMD-023, CMD-027).

use serde_json::json;

use crate::kit::Anima;
use crate::kit::fake_hub::{FakeHub, data, refusal};
use crate::kit::terminal::{Terminal, assert_modes_restored};

fn at_a_colour_terminal() -> Anima {
    Anima::new()
        .with("TERM", "xterm-256color")
        .with("LC_ALL", "en_US.UTF-8")
}

async fn own_hub(anima: &Anima, keys: &str) -> (FakeHub, i32, String) {
    let hub = FakeHub::start().await;
    hub.answer("StartCommandLineSignIn", refusal("UNAVAILABLE", "Not now."));
    let mut terminal = Terminal::start_showing_modes(anima, &["auth", "login"]);
    terminal.expect("Enter to choose").await;
    // The address is typed ahead of its question, as a paste would be.
    terminal.type_line(&format!("{keys}\r{}", hub.origin)).await;
    let (code, screen) = terminal.finish().await;
    (hub, code, screen)
}

#[tokio::test]
async fn cmd_023_an_arrow_or_a_number_chooses_the_hub_of_your_own() {
    for keys in ["\u{1b}[B", "2"] {
        let (hub, code, screen) = own_hub(&at_a_colour_terminal(), keys).await;
        assert_eq!(code, 7, "{screen}");
        assert!(
            hub.seen()
                .iter()
                .any(|seen| seen.operation == "StartCommandLineSignIn"),
            "{screen}"
        );
        // A Windows pseudo-console draws the screen again with codes of its own.
        #[cfg(unix)]
        assert!(screen.contains("  A hub of your own\r\n"), "{screen:?}");
        #[cfg(unix)]
        assert!(screen.contains("\u{1b}[1;31merror:\u{1b}[0m"), "{screen:?}");
        assert_modes_restored(&screen);
    }
}

#[tokio::test]
async fn cmd_027_no_color_keeps_the_list_and_drops_every_colour() {
    let anima = at_a_colour_terminal().with("NO_COLOR", "1");
    let (_hub, _code, screen) = own_hub(&anima, "2").await;
    assert!(screen.contains("❯ 1  Anima account"), "{screen:?}");
    #[cfg(unix)]
    assert!(!screen.contains("\u{1b}[1m"), "{screen:?}");
    #[cfg(unix)]
    assert!(!screen.contains("\u{1b}[1;3"), "{screen:?}");
}

#[tokio::test]
async fn cmd_023_ctrl_c_at_the_list_changes_nothing_and_restores_the_terminal() {
    let anima = at_a_colour_terminal();
    let mut terminal = Terminal::start_showing_modes(&anima, &["auth", "login"]);
    terminal.expect("Enter to choose").await;
    terminal.press("\u{3}").await;
    let (code, screen) = terminal.finish().await;
    assert_eq!(code, 1, "{screen}");
    assert!(screen.contains("the question was cancelled"), "{screen}");
    assert!(!anima.config_dir().join("config.json").exists());
    assert_modes_restored(&screen);
}

#[cfg(unix)]
#[tokio::test]
async fn cmd_023_a_dumb_terminal_gets_the_question_in_words() {
    let anima = Anima::new().with("TERM", "dumb");
    let mut terminal = Terminal::start(&anima, &["auth", "login"]);
    terminal
        .expect("Sign in: 1) Anima account  2) A hub of your own [1]: ")
        .await;
    terminal.type_line("3").await;
    let (code, screen) = terminal.finish().await;
    assert_eq!(code, 2, "{screen}");
    assert!(screen.contains("error: Choose 1 or 2."), "{screen}");
    assert!(!screen.contains('\u{1b}'), "{screen:?}");
}

#[tokio::test]
async fn cmd_020_a_pipe_gets_no_colour_and_no_symbol() {
    let hub = FakeHub::start().await;
    hub.answer(
        "Me",
        data(
            json!({ "me": { "id": "0190a000-0000-7000-8001-000000000001",
                              "username": "ada", "totpEnabled": true } }),
        ),
    );
    let anima = at_a_colour_terminal()
        .with("ANIMA_HUB", &hub.origin)
        .with("ANIMA_TOKEN", "a-login-token");
    let run = anima.run(&["auth", "status"]).await;
    assert_eq!(
        run.succeeds().stdout,
        format!(
            "Hub            {}\nUser           ada\nToken          a login token, from ANIMA_TOKEN\nAuthenticator  on\n",
            hub.origin
        )
    );
    let run = anima.run(&["context", "use", "none"]).await;
    assert!(run.stderr.starts_with("error: "), "{run:?}");
    assert!(!run.stderr.contains('\u{1b}'), "{run:?}");
}
