//! A private read-only stream of one exact live Docker container.

mod engine;
mod lines;

use std::{
    cell::{Cell, RefCell},
    io,
    os::unix::net::UnixStream,
    path::Path,
    sync::atomic::AtomicUsize,
    time::{Duration, Instant},
};

use anima_applications_wire::{FollowEnd, FollowFrame, Reply};
use rustix::process::{DumpableBehavior, dumpable_behavior, set_dumpable_behavior};

use crate::{
    Container, EngineKind, Inventory, Records, Refusal,
    execution::{Fault, files::Store},
    inventory::reached,
    startup::Ready,
};

use super::{Slot, container, docker_peer::Engine, failed, refused, wire};

const CHECK: Duration = Duration::from_millis(500);
static SLOTS: AtomicUsize = AtomicUsize::new(0);

pub(super) fn no_core_dump() -> io::Result<()> {
    if cfg!(feature = "disposable-follow") {
        set_dumpable_behavior(DumpableBehavior::NotDumpable)?;
    }
    Ok(())
}

pub(super) fn available(ready: &Ready) -> bool {
    cfg!(feature = "disposable-follow")
        && ready.engine() == EngineKind::System
        && dumpable_behavior().ok() == Some(DumpableBehavior::NotDumpable)
}

pub(super) fn run(
    ready: &Ready,
    (id, tail, deadline): (&str, u64, Instant),
    recipient: &mut UnixStream,
    allowed: &impl Fn() -> bool,
) -> Reply {
    if !available(ready) || tail > 1_000 {
        return refused(Refusal::TypeUnknown);
    }
    let Some(_slot) = Slot::claim(&SLOTS, 2) else {
        return refused(Refusal::Busy);
    };
    let path = &ready.paths().socket;
    let Some((engine, stream)) = Engine::open(path) else {
        return refused(Refusal::NoContainer);
    };
    let Some(seen) = engine::inspect(stream, id, deadline) else {
        return refused(Refusal::NoContainer);
    };
    if let Err(reason) = eligible(ready, id, seen.container()) {
        return refused(reason);
    }
    let Some(container) = seen.pin((&engine, path), (id, deadline)) else {
        return refused(Refusal::NoContainer);
    };
    if wire::send(recipient, &Reply::Ready).is_err()
        || wire::await_start(recipient, deadline).is_err()
        || !allowed()
        || !container.current((&engine, path), (id, deadline))
    {
        return failed(Fault::CommandFailed);
    }
    stream_logs(
        (ready, &engine, &seen, &container),
        (id, tail, deadline),
        recipient,
        allowed,
    )
}

fn stream_logs(
    (ready, engine, seen, container): (&Ready, &Engine, &engine::Target, &engine::Pinned),
    (id, tail, deadline): (&str, u64, Instant),
    recipient: &mut UnixStream,
    allowed: &impl Fn() -> bool,
) -> Reply {
    let path = &ready.paths().socket;
    let Some((read_peer, stream)) = Engine::open(path) else {
        return failed(Fault::CommandFailed);
    };
    if !engine.same_live_peer(&read_peer) {
        return failed(Fault::CommandFailed);
    }
    let gate = recipient.try_clone().ok();
    let mut check_at = Instant::now();
    let reason = Cell::new(FollowEnd::SourceReset);
    let current = RefCell::new(|publishing| {
        if Instant::now() >= deadline || !allowed() || !gate.as_ref().is_some_and(wire::connected) {
            reason.set(FollowEnd::Stopped);
            return false;
        }
        if !container.alive()
            || !engine.current()
            || (publishing && eligible(ready, id, seen.container()).is_err())
        {
            reason.set(FollowEnd::TargetLost);
            return false;
        }
        if Instant::now() < check_at {
            return true;
        }
        check_at = Instant::now() + CHECK;
        if !container.current((engine, path), (id, deadline))
            || eligible(ready, id, seen.container()).is_err()
        {
            reason.set(FollowEnd::TargetLost);
            return false;
        }
        true
    });
    let result =
        engine::stream(stream, (id, tail), || current.borrow_mut()(false)).and_then(|source| {
            lines::copy(source, seen.tty(), |frame| {
                wire::send_follow(recipient, &frame, (deadline, || current.borrow_mut()(true)))
            })
        });
    if result.is_err() && !wire::connected(recipient) {
        return failed(Fault::CommandFailed);
    }
    let _ = wire::send_follow(
        recipient,
        &FollowFrame::End {
            reason: reason.get(),
        },
        (deadline, || true),
    );
    Reply::Succeeded
}

fn eligible(ready: &Ready, id: &str, observed: &Container) -> Result<(), Refusal> {
    let paths = ready.paths();
    let store = Store::observe(Path::new(&paths.root)).map_err(|_| Refusal::NoContainer)?;
    let application = observed.project.as_deref().and_then(container::application);
    let installed = application
        .filter(|application| {
            store
                .has_private_file(&paths.application(application).final_form())
                .unwrap_or(false)
        })
        .map(container::installed);
    let inventory = Inventory {
        containers: vec![observed.clone()],
        ..Inventory::default()
    };
    let records = Records {
        applications: installed.into_iter().collect(),
    };
    reached(id, ready.settings(), &inventory, &records)?;
    Ok(())
}
