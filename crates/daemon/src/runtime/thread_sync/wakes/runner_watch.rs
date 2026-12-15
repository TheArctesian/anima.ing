//! One standing watch on the runner of this user: each update that the runner says rings the
//! publication, and so does each new watch, because the rows may have changed while none was
//! open. The content is not read here: the cycle asks the runner for the rows.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use agent_threads::control::{Action, Call};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::sync::Notify;
use tokio::time::Instant;

use crate::config::home::Home;
use crate::runtime::agent_usage::runner;

/// The first wait after a watch ends.
const FIRST_WAIT: Duration = Duration::from_secs(1);
/// The longest wait. The runner closes its oldest watch when a 17th comes (THR-045); this watch
/// is then asked again at most this often, so it never takes the place of a person's watch in a
/// loop.
const LONGEST_WAIT: Duration = Duration::from_secs(30);
/// A watch that stayed open this long ended for a new reason: the wait starts again.
const HELD: Duration = Duration::from_mins(5);

pub(super) async fn follow(home: Home, changed: Arc<Notify>) {
    let mut wait = FIRST_WAIT;
    loop {
        let began = Instant::now();
        if let Some(socket) = socket(&home) {
            watch(&socket, &changed).await;
        }
        wait = if began.elapsed() >= HELD {
            FIRST_WAIT
        } else {
            (wait * 2).min(LONGEST_WAIT)
        };
        tokio::time::sleep(wait).await;
    }
}

fn socket(home: &Home) -> Option<std::path::PathBuf> {
    let dir = home.dir().to_str()?;
    runner::socket(|name| (name == "ANIMA_DAEMON_HOME").then(|| dir.to_owned()))
}

/// Holds one watch until the runner closes it.
async fn watch(socket: &Path, changed: &Notify) {
    let Some(mut stream) = runner::connect(socket).await else {
        return;
    };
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
