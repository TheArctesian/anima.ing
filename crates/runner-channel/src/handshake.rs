//! Both sides of the proof of the channel (K12 Sections 4.2 and 11).
//!
//! [`admit`] is the hub: a new challenge, the runner's `hello`, its protocol, its proof compared in
//! constant time, then `welcome` with the proof of the hub. [`prove`] is the runner: its own
//! nonce and proof, then the hub's proof compared in constant time. No byte of the token, the
//! challenge, the nonce or a proof reaches an error. The caller bounds the time and checks the
//! peer user first (`SO_PEERCRED`).

use tokio::io::{AsyncRead, AsyncWrite};

use crate::{
    PROTOCOL, frame,
    message::{
        Code, FromHub, FromRunner, Version, decode_from_hub, decode_from_runner, from_hub,
        from_runner,
    },
    proof::{Challenge, Nonce, Token},
};

/// Why the hub refused a connection: the cause of the event `runner.refused` (Section 6.15.3 of
/// agent-threads.md).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The peer is not the user of the runner (`SO_PEERCRED`).
    Peer,
    /// The proof of the runner is wrong.
    Proof,
    /// The runner speaks a different protocol: its version and its protocol.
    Protocol { version: Version, protocol: u32 },
    /// The first frame was not a `hello`, or the channel ended or timed out.
    Malformed,
}

impl Refusal {
    /// The cause word of the event.
    #[must_use]
    pub const fn cause(&self) -> &'static str {
        match self {
            Self::Peer => "peer",
            Self::Proof => "proof",
            Self::Protocol { .. } => "protocol",
            Self::Malformed => "malformed",
        }
    }
}

/// Why the runner does not trust the hub on a connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Distrust {
    #[error("the peer is not the user of the hub")]
    Peer,
    #[error("the hub refused the protocol of this runner")]
    Protocol,
    #[error("the proof of the hub is wrong")]
    Proof,
    #[error("the hub sent a frame that is not part of the proof")]
    Malformed,
}

async fn send<S: AsyncWrite + Unpin>(stream: &mut S, frame: &[u8]) -> Result<(), ()> {
    frame::write(stream, frame).await.map_err(|_| ())
}

async fn receive<S: AsyncRead + Unpin>(stream: &mut S) -> Option<zeroize::Zeroizing<Vec<u8>>> {
    frame::read(stream).await.ok().flatten()
}

/// The hub's side: proves the hub to the peer on `stream` and checks its proof; the version of an
/// admitted runner.
///
/// # Errors
/// A [`Refusal`]; the caller closes the connection. A runner of a different protocol gets
/// `welcome` with `refused: protocol` and no proof first. A wrong proof gets no answer.
pub async fn admit<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut S,
    token: &Token,
    hub_version: &Version,
) -> Result<Version, Refusal> {
    let hello = FromHub::Hello(from_hub::Hello {
        protocol: PROTOCOL,
        challenge: Challenge::random().map_err(|_| Refusal::Malformed)?,
    });
    let frame = hello.encode().map_err(|_| Refusal::Malformed)?;
    send(stream, &frame)
        .await
        .map_err(|()| Refusal::Malformed)?;
    let FromHub::Hello(from_hub::Hello { challenge, .. }) = hello else {
        return Err(Refusal::Malformed);
    };
    let answer = receive(stream).await.ok_or(Refusal::Malformed)?;
    let Ok(FromRunner::Hello(answer)) = decode_from_runner(&answer) else {
        return Err(Refusal::Malformed);
    };
    let mut welcome = from_hub::Welcome {
        proof: None,
        hub_version: hub_version.clone(),
        refused: None,
    };
    if answer.protocol != PROTOCOL {
        welcome.refused = Code::new("protocol");
        let frame = FromHub::Welcome(welcome)
            .encode()
            .map_err(|_| Refusal::Malformed)?;
        send(stream, &frame)
            .await
            .map_err(|()| Refusal::Malformed)?;
        return Err(Refusal::Protocol {
            version: answer.runner_version,
            protocol: answer.protocol,
        });
    }
    if !token
        .runner_proof(&challenge, &answer.nonce)
        .matches(&answer.proof)
    {
        return Err(Refusal::Proof);
    }
    welcome.proof = Some(token.hub_proof(&answer.nonce, &challenge));
    let frame = FromHub::Welcome(welcome)
        .encode()
        .map_err(|_| Refusal::Malformed)?;
    send(stream, &frame)
        .await
        .map_err(|()| Refusal::Malformed)?;
    Ok(answer.runner_version)
}

/// The runner's side: answers the challenge of the hub on `stream` and checks the proof of the
/// hub; the version of the hub.
///
/// # Errors
/// A [`Distrust`]; the caller closes the connection and dials again later.
pub async fn prove<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut S,
    token: &Token,
    runner_version: &Version,
) -> Result<Version, Distrust> {
    let hello = receive(stream).await.ok_or(Distrust::Malformed)?;
    let Ok(FromHub::Hello(hello)) = decode_from_hub(&hello) else {
        return Err(Distrust::Malformed);
    };
    let nonce = Nonce::random().map_err(|_| Distrust::Malformed)?;
    let answer = FromRunner::Hello(from_runner::Hello {
        proof: token.runner_proof(&hello.challenge, &nonce),
        nonce,
        protocol: PROTOCOL,
        runner_version: runner_version.clone(),
    });
    let frame = answer.encode().map_err(|_| Distrust::Malformed)?;
    send(stream, &frame)
        .await
        .map_err(|()| Distrust::Malformed)?;
    let FromRunner::Hello(from_runner::Hello { nonce, .. }) = answer else {
        return Err(Distrust::Malformed);
    };
    let welcome = receive(stream).await.ok_or(Distrust::Malformed)?;
    let Ok(FromHub::Welcome(welcome)) = decode_from_hub(&welcome) else {
        return Err(Distrust::Malformed);
    };
    if welcome.refused.is_some() {
        return Err(Distrust::Protocol);
    }
    let expected = token.hub_proof(&nonce, &hello.challenge);
    match welcome.proof {
        Some(proof) if expected.matches(&proof) => Ok(welcome.hub_version),
        _ => Err(Distrust::Proof),
    }
}

#[cfg(test)]
mod tests;
