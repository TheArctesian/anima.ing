//! The applications program of an exchange of an apply: it answers each command on the socket
//! as the fixture says.
use std::sync::atomic::AtomicBool;

use anima_applications_wire::Health;

use super::*;

pub(super) async fn serve(
    socket: Socket,
    (invocations, closed): (Arc<AtomicUsize>, Arc<AtomicBool>),
    fixture: ApplyFixture,
) {
    while let Ok((stream, _)) = socket.listener.accept().await {
        tokio::spawn(one(stream, (invocations.clone(), closed.clone()), fixture));
    }
}

async fn one(
    mut stream: UnixStream,
    (invocations, closed): (Arc<AtomicUsize>, Arc<AtomicBool>),
    fixture: ApplyFixture,
) {
    let message: Message = read(&mut stream).await;
    match message.command {
        Command::Probe => write_reply(&mut stream, &Reply::Paired).await,
        Command::ProbeApply => write_reply(&mut stream, &Reply::ApplyAvailable).await,
        Command::ProbeConfigurationV1 => {
            assert!(fixture == ApplyFixture::OlderConfigurationOwner);
            // An older owner closes the probe connection without a recognized reply.
            closed.store(true, Ordering::SeqCst);
        }
        Command::ItemWithConfigurationV1 { .. } => {
            panic!("an older owner received a new work command")
        }
        Command::ProbeCancelV1 => probe_cancel(&mut stream, fixture).await,
        Command::PublicPorts => {
            write_reply(&mut stream, &Reply::PublicPorts { ports: Vec::new() }).await;
        }
        Command::Adopted => {
            let list = anima_applications_wire::AdoptedList::default();
            write_reply(&mut stream, &Reply::Adopted { list }).await;
        }
        Command::GraphicsProcessors => {
            write_reply(&mut stream, &Reply::GraphicsProcessors { on: true }).await;
        }
        Command::ProbeFollow | Command::Follow { .. } => {
            write_reply(
                &mut stream,
                &Reply::Refused {
                    cause: "type_unknown".to_owned(),
                },
            )
            .await;
        }
        Command::Item { json } => {
            let item: Value = serde_json::from_str(&json).unwrap();
            assert_eq!(item["type"], "application_apply");
            assert!(item.get("applicationConfigurationV1").is_none());
            assert!(item.get("applicationApplyCancelV1").is_none());
            invocations.fetch_add(1, Ordering::SeqCst);
            apply(&mut stream, &closed, fixture).await;
        }
    }
}

/// An owner of version 0.12 knows no cancel: it closes the probe (K10 Section 6.4.6).
async fn probe_cancel(stream: &mut UnixStream, fixture: ApplyFixture) {
    if fixture == ApplyFixture::CancellingOwner {
        write_reply(stream, &Reply::CancelV1Available).await;
    }
}

async fn apply(stream: &mut UnixStream, closed: &AtomicBool, fixture: ApplyFixture) {
    receive_and_start(stream).await;
    if fixture == ApplyFixture::UnconfirmedVersion {
        write_reply(
            stream,
            &Reply::Failed {
                cause: "orphan".to_owned(),
            },
        )
        .await;
        return;
    }
    write_reply(stream, &Reply::CheckingHealth).await;
    if fixture == ApplyFixture::StopInHealth {
        assert_eq!(stream.read(&mut [0; 1]).await.unwrap(), 0);
        closed.store(true, Ordering::SeqCst);
        return;
    }

    write_reply(
        stream,
        &Reply::Applied {
            health: Health::Healthy,
        },
    )
    .await;
}

async fn receive_and_start(stream: &mut UnixStream) {
    write_reply(stream, &Reply::NeedsFiles).await;
    for expected in [COMPOSE, ENVIRONMENT] {
        let length = stream.read_u32().await.unwrap() as usize;
        let mut bytes = vec![0_u8; length];
        stream.read_exact(&mut bytes).await.unwrap();
        assert_eq!(bytes, expected.as_bytes());
    }
    write_reply(stream, &Reply::Ready).await;
    assert!(matches!(read::<Decision>(stream).await, Decision::Start));
}
