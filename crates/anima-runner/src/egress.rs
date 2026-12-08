//! The egress probe of K12 Section 2.4: the runner tries to reach places that the host firewall
//! must hide from it. An answer means the rule is missing (`open`); silence everywhere means the
//! rule holds (`restricted`); a probe that cannot run gives `unknown`. [`judge`] is pure.

use std::{
    io,
    net::{Ipv4Addr, SocketAddr, SocketAddrV4},
    time::Duration,
};

use anima_runner_channel::message::Egress;
use tokio::{net::TcpStream, task::JoinSet, time::timeout};

/// The time that one probe waits for an answer.
pub const WAIT: Duration = Duration::from_secs(3);

/// The port of the gateway that the probe tries.
const GATEWAY_PORT: u16 = 443;

/// What one probe found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// A connection or a refusal: something on the way answered.
    Answered,
    /// No answer in the time.
    Silent,
    /// No route, or no permission: the probe could not run.
    CannotRun,
}

/// The egress from the answers of each probe. An answer of any one makes it `open`; no probe
/// makes it `unknown`.
#[must_use]
pub fn judge(answers: &[Answer]) -> Egress {
    if answers.contains(&Answer::Answered) {
        Egress::Open
    } else if answers.is_empty() || answers.contains(&Answer::CannotRun) {
        Egress::Unknown
    } else {
        Egress::Restricted
    }
}

/// The answer of one attempt to connect.
#[must_use]
pub fn answer_of(attempt: Option<io::Result<()>>) -> Answer {
    match attempt {
        None => Answer::Silent,
        Some(Ok(())) => Answer::Answered,
        Some(Err(error)) => match error.kind() {
            io::ErrorKind::ConnectionRefused | io::ErrorKind::ConnectionReset => Answer::Answered,
            io::ErrorKind::TimedOut => Answer::Silent,
            _ => Answer::CannotRun,
        },
    }
}

/// The gateway of the default route in the text of `/proc/net/route`.
#[must_use]
pub fn default_gateway(routes: &str) -> Option<Ipv4Addr> {
    routes.lines().skip(1).find_map(|line| {
        let mut fields = line.split_whitespace();
        let (_, destination, gateway) = (fields.next()?, fields.next()?, fields.next()?);
        if destination != "00000000" {
            return None;
        }
        let raw = u32::from_str_radix(gateway, 16).ok()?;
        Some(Ipv4Addr::from(raw.swap_bytes()))
    })
}

/// The targets: the gateway, when one is known, and `extra`.
#[must_use]
pub fn targets(gateway: Option<Ipv4Addr>, extra: &[SocketAddr]) -> Vec<SocketAddr> {
    gateway
        .map(|gateway| SocketAddr::V4(SocketAddrV4::new(gateway, GATEWAY_PORT)))
        .into_iter()
        .chain(extra.iter().copied())
        .collect()
}

/// Probes each target at the same time, each for at most `wait`.
pub async fn probe(targets: &[SocketAddr], wait: Duration) -> Egress {
    let mut probes = JoinSet::new();
    for target in targets.iter().copied() {
        probes.spawn(async move {
            let attempt = timeout(wait, TcpStream::connect(target)).await.ok();
            answer_of(attempt.map(|result| result.map(drop)))
        });
    }
    let mut answers = Vec::with_capacity(targets.len());
    while let Some(answer) = probes.join_next().await {
        answers.push(answer.unwrap_or(Answer::CannotRun));
    }
    judge(&answers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn k12_2_4_any_answer_is_open_silence_everywhere_is_restricted() {
        use Answer::{Answered, CannotRun, Silent};
        assert_eq!(judge(&[Silent, Silent, Silent]), Egress::Restricted);
        assert_eq!(judge(&[Silent, Answered, CannotRun]), Egress::Open);
        assert_eq!(judge(&[Silent, CannotRun]), Egress::Unknown);
        assert_eq!(judge(&[]), Egress::Unknown);
    }

    #[test]
    fn k12_2_4_a_refusal_is_an_answer_and_no_route_cannot_run() {
        let refused = io::Error::from(io::ErrorKind::ConnectionRefused);
        let unreachable = io::Error::from(io::ErrorKind::NetworkUnreachable);
        assert_eq!(answer_of(Some(Err(refused))), Answer::Answered);
        assert_eq!(answer_of(Some(Ok(()))), Answer::Answered);
        assert_eq!(answer_of(None), Answer::Silent);
        assert_eq!(answer_of(Some(Err(unreachable))), Answer::CannotRun);
    }

    #[test]
    fn k12_2_4_the_gateway_is_read_from_the_default_route() {
        let routes = "Iface\tDestination\tGateway\tFlags\n\
                      eth0\t0006A8C0\t00000000\t0001\n\
                      eth0\t00000000\t0106A8C0\t0003\n";
        assert_eq!(default_gateway(routes), Some(Ipv4Addr::new(192, 168, 6, 1)));
        assert_eq!(default_gateway("Iface\tDestination\n"), None);
        assert_eq!(default_gateway("Iface\nbroken"), None);
    }

    #[tokio::test]
    async fn k12_2_4_a_listening_address_makes_the_egress_open() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bound");
        let open = listener.local_addr().expect("an address");
        assert_eq!(probe(&[open], WAIT).await, Egress::Open);
        drop(listener);
        assert_eq!(
            probe(&[open], WAIT).await,
            Egress::Open,
            "a refusal is an answer"
        );
        assert_eq!(probe(&[], WAIT).await, Egress::Unknown);
    }
}
