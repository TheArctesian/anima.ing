//! The lines of the control stream of a direct session (K4 Section 15.2).

use guac_protocol::{ArgValues, ConnectParams, Display};
use tokio::io::AsyncWriteExt as _;
use tokio::time::{Instant, sleep};

use super::policy_for;
use crate::control::{
    FromDevice, FromHub, HERE, LineError, Lines, MOST_LINE_BYTES, Open, SILENCE, write_here,
    write_line,
};
use crate::{Cause, Desktop, Detail, End};

fn open() -> Open {
    let values: ArgValues = [("hostname", "10.0.0.9"), ("port", "22"), ("password", "x")]
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .into_iter()
        .collect();
    let params = ConnectParams {
        display: Display {
            width: 1280,
            height: 720,
            dpi: 96,
        },
        timezone: "UTC".to_owned(),
        name: "ops".to_owned(),
        audio: &[],
        video: &[],
        values,
    };
    Open::new(5900, policy_for(Desktop::Vnc), params)
}

async fn read<T: serde::de::DeserializeOwned>(wire: &[u8]) -> Result<Option<T>, LineError> {
    Lines::new(wire).next().await
}

#[tokio::test]
async fn k4_15_2_a_line_comes_back_as_it_was_written() {
    let mut wire = Vec::new();
    let end = End::detailed(Cause::Timeout, Detail::ClientStoppedReading);
    write_line(&mut wire, &FromDevice::from(end)).await.unwrap();
    write_line(&mut wire, &FromDevice::Opened).await.unwrap();
    assert_eq!(
        String::from_utf8(wire.clone()).unwrap(),
        "{\"type\":\"ended\",\"cause\":\"timeout\",\"detail\":\"client_stopped_reading\"}\n\
         {\"type\":\"opened\"}\n"
    );
    let mut lines = Lines::new(&wire[..]);
    assert!(matches!(
        lines.next().await,
        Ok(Some(FromDevice::Ended {
            cause: Cause::Timeout,
            detail: Detail::ClientStoppedReading
        }))
    ));
    assert!(matches!(lines.next().await, Ok(Some(FromDevice::Opened))));
    assert!(matches!(lines.next::<FromDevice>().await, Ok(None)));
}

#[tokio::test]
async fn k4_15_2_a_line_in_pieces_and_a_dropped_read_lose_nothing() {
    let (mut near, far) = tokio::io::duplex(8);
    let mut lines = Lines::new(far);
    near.write_all(b"{\"type\"").await.unwrap();
    let dropped = tokio::time::timeout(
        std::time::Duration::from_millis(20),
        lines.next::<FromDevice>(),
    );
    assert!(dropped.await.is_err());
    let rest = async { near.write_all(b":\"opened\"}\n").await.unwrap() };
    let (read, ()) = tokio::join!(lines.next::<FromDevice>(), rest);
    assert!(matches!(read, Ok(Some(FromDevice::Opened))));
}

#[tokio::test]
async fn k4_15_2_a_line_that_does_not_read_is_a_fault() {
    for wire in [
        "{\"type\":\"other\"}\n",
        "{\"type\":\"ended\",\"cause\":\"because\",\"detail\":\"plain\"}\n",
        "{}\n",
        " \n",
        "{\"type\":\"opened\"}",
    ] {
        assert!(
            matches!(
                read::<FromDevice>(wire.as_bytes()).await,
                Err(LineError::Unread)
            ),
            "{wire}"
        );
    }
    let long = vec![b' '; MOST_LINE_BYTES];
    assert!(matches!(
        read::<FromDevice>(&long).await,
        Err(LineError::TooLong)
    ));
}

#[tokio::test(start_paused = true)]
async fn k4_15_2_an_empty_line_keeps_the_stream_and_a_silence_ends_it() {
    let (mut near, far) = tokio::io::duplex(64);
    let mut lines = Lines::new(far);
    let begun = Instant::now();
    let device = async {
        for _ in 0..4 {
            sleep(HERE).await;
            write_here(&mut near).await.unwrap();
        }
        write_line(&mut near, &FromDevice::Opened).await.unwrap();
    };
    let (read, ()) = tokio::join!(lines.next::<FromDevice>(), device);
    assert!(matches!(read, Ok(Some(FromDevice::Opened))));
    assert_eq!(begun.elapsed(), 4 * HERE);

    let silent = lines.next::<FromDevice>().await;
    assert!(matches!(silent, Err(LineError::Silent)));
    assert_eq!(begun.elapsed(), 4 * HERE + SILENCE);
}

#[tokio::test]
async fn k4_15_3_a_rule_that_the_device_does_not_know_refuses_the_session() {
    let mut wire = Vec::new();
    write_line(&mut wire, &FromHub::Open(Box::new(open())))
        .await
        .unwrap();
    assert!(matches!(
        read::<FromHub>(&wire).await,
        Ok(Some(FromHub::Open(_)))
    ));
    let text = String::from_utf8(wire).unwrap();
    for (known, more) in [
        (
            "\"view_only\":false",
            "\"view_only\":false,\"no_keys\":true",
        ),
        ("\"port\":5900", "\"port\":5900,\"record\":true"),
    ] {
        let newer = text.replace(known, more);
        assert_ne!(newer, text);
        assert!(
            matches!(
                read::<FromHub>(newer.as_bytes()).await,
                Err(LineError::Unread)
            ),
            "{more}"
        );
    }
}

#[test]
fn k4_15_3_the_gateway_gets_the_display_of_the_device_and_never_a_host_of_the_hub() {
    let values = open().values_here();
    assert_eq!(values.get("hostname"), Some("127.0.0.1"));
    assert_eq!(values.get("port"), Some("5900"));
    assert_eq!(values.get("password"), Some("x"));
}
