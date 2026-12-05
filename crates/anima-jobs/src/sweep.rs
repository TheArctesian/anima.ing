//! The removal of each container and each folder of a job at the start of the program, also after
//! a stop of each program, a `kill -9` or a power cut (PRO-066).

use crate::{Context, folder};

/// True when no container and no folder of a job is left.
pub async fn sweep(context: &Context) -> bool {
    let Some(names) = context.podman.jobs().await else {
        return false;
    };
    let mut clean = true;
    for name in names {
        clean &= context.podman.remove(&name).await;
    }
    for path in folder::leftovers(&context.root) {
        clean &= context.podman.remove_folder(&path).await;
    }
    clean
}
