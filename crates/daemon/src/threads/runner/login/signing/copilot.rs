//! `copilot login`, measured with version 1.0.129 (TH263): it prints the page of GitHub, listens on
//! this computer for the answer of the browser, and ends.

use std::time::Duration;

use agent_threads::control::{SignInPhase, copilot_page};
use tokio::io::{AsyncRead, AsyncReadExt as _};
use zeroize::{Zeroize as _, Zeroizing};

use super::program::Running;
use super::{End, Stand, Start};

/// The most output that is read for the page and the end; the rest is dropped.
const LARGEST: usize = 16 * 1024;
const PART: usize = 1024;
/// What the program prints when the person does not approve it at GitHub.
const DENIED: &[u8] = b"The user has denied";
/// A part of the address of a page for a sign-in, also of one that this build does not know.
const SIGN_IN_PAGE: &[u8] = b"/login/";
/// The program would open the browser by itself. The app opens the page, after its address is
/// checked.
const NO_BROWSER: (&str, &str) = ("BROWSER", "/usr/bin/true");
/// A process that the program left behind can keep its output open after the end.
const LAST_WORDS: Duration = Duration::from_secs(1);

pub(super) async fn sign_in(start: &Start, stand: &Stand) -> Option<End> {
    let mut running = Running::spawn(start, &["login", "--web-flow"], &[NO_BROWSER])?;
    let output = (running.child.stdout.take()?, running.child.stderr.take()?);
    let mut said = Zeroizing::new(Vec::with_capacity(LARGEST));
    let known = tokio::select! {
        known = listen(output, &mut said, stand) => known,
        () = async {
            let _ = running.child.wait().await;
            tokio::time::sleep(LAST_WORDS).await;
        } => true,
    };
    if !known {
        return Some(End::Failed);
    }
    let status = running.child.wait().await.ok()?;
    Some(if status.success() {
        End::Done
    } else if said.windows(DENIED.len()).any(|part| part == DENIED) {
        End::Refused
    } else {
        End::Failed
    })
}

/// Reads both outputs to their end, and says the page when it is there. False at a page that
/// this build does not know.
async fn listen(
    (mut output, mut errors): (impl AsyncRead + Unpin, impl AsyncRead + Unpin),
    said: &mut Vec<u8>,
    stand: &Stand,
) -> bool {
    let (mut more, mut more_errors) = (true, true);
    let (mut printed, mut failed) = ([0_u8; PART], [0_u8; PART]);
    while more || more_errors {
        let part = tokio::select! {
            read = output.read(&mut printed), if more => {
                let read = read.unwrap_or(0);
                more = read > 0;
                &printed[..read]
            }
            read = errors.read(&mut failed), if more_errors => {
                let read = read.unwrap_or(0);
                more_errors = read > 0;
                &failed[..read]
            }
        };
        let room = LARGEST.saturating_sub(said.len()).min(part.len());
        said.extend_from_slice(&part[..room]);
        if stand.now() == SignInPhase::Starting {
            if let Some(page) = copilot_page(said) {
                stand.is(SignInPhase::Waiting { page, code: None });
            } else if names_a_page(said) {
                return false;
            }
        }
    }
    printed.zeroize();
    failed.zeroize();
    true
}

/// Whether a line that is complete holds the address of a page for a sign-in.
fn names_a_page(said: &[u8]) -> bool {
    let whole = said.iter().rposition(|byte| *byte == b'\n').unwrap_or(0);
    said[..whole].split(u8::is_ascii_whitespace).any(|word| {
        word.starts_with(b"https://")
            && word
                .windows(SIGN_IN_PAGE.len())
                .any(|part| part == SIGN_IN_PAGE)
    })
}
