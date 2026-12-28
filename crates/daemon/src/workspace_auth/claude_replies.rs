//! The one returned code of a person, read from the pipe of the owner; raw input stays local.
use std::io::{BufRead, Read};
use zeroize::Zeroizing;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Reply {
    code: String,
}

pub(super) fn receiver() -> tokio::sync::mpsc::Receiver<Zeroizing<String>> {
    let (send, receive) = tokio::sync::mpsc::channel(1);
    // Native blocking input must not keep Tokio's runtime alive after cancellation.
    std::thread::spawn(move || {
        let mut input = std::io::stdin().lock();
        let mut bytes = Zeroizing::new(Vec::new());
        if input
            .by_ref()
            .take(2049)
            .read_until(b'\n', &mut bytes)
            .is_err()
            || bytes.len() > 2048
            || bytes.last() != Some(&b'\n')
        {
            return;
        }
        let Ok(reply) = serde_json::from_slice::<Reply>(&bytes) else {
            return;
        };
        let code = Zeroizing::new(reply.code);
        if !agent_threads::managed::provider_login::valid_code(&code) {
            return;
        }
        if send.blocking_send(code).is_err() {
            return;
        }
        // Any second input or EOF closes the receiver and cancels the live worker.
        let _ = input.read(&mut [0_u8; 1]);
    });
    receive
}
