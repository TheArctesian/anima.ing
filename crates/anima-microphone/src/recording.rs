//! One conversation with the application: it gives orders, and the microphone is open only between a start and a stop.

use std::{
    os::unix::net::UnixStream,
    sync::{Arc, Mutex, PoisonError},
};

use zeroize::Zeroizing;

use crate::{
    message::{MessageError, Order, Permission, Reply},
    native::{self, Open},
};

fn permission(number: i32) -> Permission {
    match number {
        0 => Permission::NotAsked,
        1 => Permission::Restricted,
        3 => Permission::Allowed,
        _ => Permission::Denied,
    }
}

type Shared = Arc<Mutex<UnixStream>>;

fn send(to: &Shared, reply: &Reply) -> Result<(), MessageError> {
    reply.write(&mut *to.lock().unwrap_or_else(PoisonError::into_inner))
}

fn open(to: &Shared) -> Option<Open> {
    if permission(native::permission()) != Permission::Allowed {
        return None;
    }
    let to = Arc::clone(to);
    Open::start(Box::new(move |samples| {
        // A connection that ended also ends the loop of `run`, which closes the microphone.
        let _ = send(&to, &Reply::Samples(Zeroizing::new(samples.to_vec())));
    }))
}

/// Answers the orders until the application closes the connection. The microphone is closed at each return.
///
/// # Errors
/// [`MessageError`] when the connection breaks or an order does not read.
pub fn run(mut stream: UnixStream) -> Result<(), MessageError> {
    let to: Shared = Arc::new(Mutex::new(stream.try_clone()?));
    let mut microphone: Option<Open> = None;
    while let Some(order) = Order::read(&mut stream)? {
        match order {
            Order::Tell => send(&to, &Reply::Permission(permission(native::permission())))?,
            Order::Ask => send(&to, &Reply::Permission(permission(native::ask())))?,
            Order::Start if microphone.is_some() => {}
            Order::Start => {
                microphone = open(&to);
                if microphone.is_none() {
                    send(&to, &Reply::NotOpened)?;
                }
            }
            Order::Stop => {
                // No samples follow the drop, so `Stopped` is the last message of a recording.
                drop(microphone.take());
                send(&to, &Reply::Stopped)?;
            }
        }
    }
    Ok(())
}
