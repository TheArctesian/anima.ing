use std::sync::atomic::{AtomicBool, Ordering};

use super::AsThread;

pub(super) fn first_push_is_busy(launcher: AsThread) -> AsThread {
    let first_push = AtomicBool::new(true);
    AsThread::new(move |run| {
        let first = run.program.ends_with("pre-push") && first_push.swap(false, Ordering::SeqCst);
        let launcher = launcher.clone();
        Box::pin(async move {
            if first {
                return Err(std::io::ErrorKind::ExecutableFileBusy.into());
            }
            launcher.start(run).await
        })
    })
}
