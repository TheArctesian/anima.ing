//! The confined daemon connects only after a grant. Send no request data.
use super::{Duration, LocationFix, network_fix};
use tokio::{io::AsyncReadExt as _, net::UnixStream};

pub(super) async fn estimate() -> Option<LocationFix> {
    tokio::time::timeout(Duration::from_secs(9), async {
        let socket = UnixStream::connect("/run/anima-location.sock").await.ok()?;
        receive(socket).await
    })
    .await
    .ok()?
}

async fn receive(socket: UnixStream) -> Option<LocationFix> {
    let mut bytes = Vec::new();
    socket.take(257).read_to_end(&mut bytes).await.ok()?;
    if bytes.len() > 256 {
        return None;
    }
    let (latitude, longitude, city) = serde_json::from_slice(&bytes).ok()?;
    network_fix(latitude, longitude, city)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::AsyncWriteExt as _;

    async fn reply(data: &[u8]) -> Option<LocationFix> {
        let (client, mut service) = UnixStream::pair().unwrap();
        service.write_all(data).await.unwrap();
        service.shutdown().await.unwrap();
        let result = receive(client).await;
        let mut request = Vec::new();
        let count = service.read_to_end(&mut request).await.unwrap();
        assert_eq!(count, 0);
        result
    }

    #[tokio::test]
    async fn device_map_appliance_accepts_only_bounded_network_estimates() {
        let fix = reply(b"[35,-120,true]\n").await.unwrap();
        assert_eq!(fix.source.label(), "network");
        assert_eq!(
            (fix.latitude, fix.longitude, fix.accuracy),
            (35., -120., 100_000.)
        );
        assert_eq!(reply(b"[35,20,false]").await.unwrap().accuracy, 1_000_000.);
        for invalid in ["", "[91,1,true]", "[1,181,true]", "[1,2,1]", "[1,2,true]{}"] {
            assert!(reply(invalid.as_bytes()).await.is_none());
        }
        assert!(
            reply(format!("[1,2,true]{}", " ".repeat(247)).as_bytes())
                .await
                .is_none()
        );
    }
}
