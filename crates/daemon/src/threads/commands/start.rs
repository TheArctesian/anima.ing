//! A checked start in the holder, including its optional relay lease (TH118).

use super::refused;
use crate::threads::holder::{Shared, locked};
use crate::threads::program::{self, Start};
use crate::threads::{
    tree,
    wire::{Action, Outcome, Refusal, Stream, ThreadKey},
};
use std::sync::{Arc, Mutex};

pub(super) async fn run(shared: &Arc<Mutex<Shared>>, action: Action) -> Outcome {
    let Action::Start {
        relay,
        thread,
        program,
        args,
        env,
        folder,
    } = action
    else {
        return refused(Refusal::BadStart);
    };
    let env = super::marked(env, &thread);
    let start = Start {
        program: &program,
        args: &args,
        env: &env,
        folder: &folder,
    };
    start_thread(shared, thread, &start, relay).await
}

async fn start_thread(
    shared: &Arc<Mutex<Shared>>,
    thread: ThreadKey,
    start: &Start<'_>,
    relay: Option<crate::threads::wire::Route>,
) -> Outcome {
    {
        let Ok(state) = shared.lock() else {
            return refused(Refusal::StartFailed);
        };
        if state.draining || state.closing {
            return refused(Refusal::Version);
        }
        if state.threads.contains_key(&thread) {
            return refused(Refusal::ThreadExists);
        }
    }
    if !start.fits() {
        return refused(Refusal::BadStart);
    }
    // A one-click hub on this computer: the run starts behind its wall, or not at all (R-782).
    let Ok(wall) = program::wall_of(shared) else {
        return refused(Refusal::StartFailed);
    };
    let lease = if let Some(route) = relay {
        use crate::threads::wire::Route;
        let program = match &route {
            Route::Vendor(program) => *program,
            Route::Local { .. } => agent_threads::drive::Program::ClaudeCode,
        };

        if let Err(why) =
            program::relay::permitted(program, start, matches!(route, Route::Local { .. })).await
        {
            return refused(why);
        }
        let relays = Arc::clone(&locked(shared).relays);
        let opened = match route {
            Route::Vendor(_) => relays.open(&thread, program).await,
            Route::Local { origin, model } => {
                program::relay::Lease::local(&thread, &origin, model).await
            }
        };
        match opened {
            Ok(lease) => Some((lease, program)),
            Err(why) => return refused(why),
        }
    } else {
        None
    };
    let spawned = match &lease {
        Some((lease, program)) => lease.launch(*program, start, wall.as_ref()),
        _ => start.spawn(wall.as_ref()),
    };
    let Ok(child) = spawned else {
        return refused(Refusal::StartFailed);
    };
    attach(shared, thread, child, (lease.map(|pair| pair.0), None)).await
}

pub(in crate::threads) async fn attach(
    shared: &Arc<Mutex<Shared>>,
    thread: ThreadKey,
    mut child: tokio::process::Child,
    (lease, remote_process): (
        Option<program::relay::Lease>,
        Option<crate::remote_code::launch::ProcessIdentity>,
    ),
) -> Outcome {
    let outer = child.id().expect("a spawned child has its pid before wait");
    // Behind a wall of Linux the program is below it; each stop and look takes the program.
    // While the holder knows a one-click hub, each start of Linux is behind `bwrap` or refused.
    let walled = cfg!(target_os = "linux") && locked(shared).hub.is_some();
    let Some(pid) = program::program_of(outer, walled).await else {
        let _ = child.start_kill();
        return refused(Refusal::StartFailed);
    };
    let started = tree::started(pid).await;
    let input = child.stdin.take().map(program::input);
    let (Some(out), Some(err)) = (child.stdout.take(), child.stderr.take()) else {
        return refused(Refusal::StartFailed);
    };
    if let Ok(mut state) = shared.lock() {
        let mut slot = state.new_slot(pid, started, input);
        slot.relay = lease;
        slot.remote_process = remote_process;
        state.threads.insert(thread.clone(), slot);
        state.enroll_git_read(&thread, pid);
        state.write_record();
    }
    let readers = [
        tokio::spawn(program::read(
            Arc::clone(shared),
            thread.clone(),
            Stream::Out,
            out,
        )),
        tokio::spawn(program::read(
            Arc::clone(shared),
            thread.clone(),
            Stream::Err,
            err,
        )),
    ];
    tokio::spawn(program::wait(Arc::clone(shared), thread, child, readers));
    Outcome::Started { pid }
}
