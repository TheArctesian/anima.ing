//! One standing watch on the runner of this user: each update that the runner says rings the
//! publication, and so does each new watch, because the rows may have changed while none was
//! open. The content is not read here: the cycle asks the runner for the rows.

use std::sync::Arc;
use std::time::Duration;

use agent_threads::control::{Action, Call};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::UnixStream;
use tokio::sync::Notify;

use crate::config::home::Home;
use crate::runtime::agent_usage::runner;

/// The first wait after a runner that did not answer.
const FIRST_WAIT: Duration = Duration::from_secs(1);
/// The longest wait for a runner that did not answer.
const LONGEST_WAIT: Duration = Duration::from_secs(30);

/// Holds one watch, and ends when the runner closes it. The runner closes its oldest watch when a
/// 17th comes (THR-045): a watch asked again would take the place of a person's watch, whose
/// client asks again in turn, with no end. So the watch is asked only once, and the cycle then
/// runs on its spacing ([`super::Wakes`]). Only a runner that does not answer yet is asked
/// again, after 1 s, doubling to 30 s: that takes the place of no watch.
pub(super) async fn follow(home: Home, changed: Arc<Notify>) {
    let Some(socket) = socket(&home) else {
        return;
    };
    let mut wait = FIRST_WAIT;
    loop {
        if let Some(stream) = runner::connect(&socket).await {
            watch(stream, &changed).await;
            return;
        }
        tokio::time::sleep(wait).await;
        wait = (wait * 2).min(LONGEST_WAIT);
    }
}

fn socket(home: &Home) -> Option<std::path::PathBuf> {
    let dir = home.dir().to_str()?;
    runner::socket(|name| (name == "ANIMA_DAEMON_HOME").then(|| dir.to_owned()))
}

/// Holds the watch of `stream` until the runner closes it.
async fn watch(mut stream: UnixStream, changed: &Notify) {
    let Ok(mut call) = serde_json::to_string(&Call {
        id: 1,
        action: Action::Watch,
    }) else {
        return;
    };
    call.push('\n');
    if stream.write_all(call.as_bytes()).await.is_err() {
        return;
    }
    changed.notify_one();
    let mut said = [0_u8; 8192];
    while stream.read(&mut said).await.is_ok_and(|read| read > 0) {
        changed.notify_one();
    }
}
