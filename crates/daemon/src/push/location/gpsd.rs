//! Optional headless location source. Read only a local GPS receiver, off the push task.
use crate::config::{home::Home, private_file};
use chrono::{DateTime, Utc};
use daemon_core::wire::{LocationFix, LocationReport};
use std::{os::unix::net::UnixDatagram, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::TcpStream,
    time::{sleep, timeout},
};
use uuid::Uuid;

#[derive(serde::Deserialize)]
struct Position {
    class: String,
    mode: u8,
    time: DateTime<Utc>,
    lat: f64,
    lon: f64,
    eph: Option<f64>,
    epx: Option<f64>,
    epy: Option<f64>,
}

fn decode(line: &str, now: DateTime<Utc>) -> Option<LocationReport> {
    let p: Position = serde_json::from_str(line).ok()?;
    if p.class != "TPV"
        || !matches!(p.mode, 2 | 3)
        || now - p.time > chrono::TimeDelta::seconds(30)
        || p.time - now > chrono::TimeDelta::seconds(5)
    {
        return None;
    }
    let accuracy = p
        .eph
        .filter(|radius| *radius > 0.0)
        .or_else(|| {
            let x = p.epx.filter(|axis| *axis >= 0.0)?;
            let y = p.epy.filter(|axis| *axis >= 0.0)?;
            Some(x.hypot(y))
        })
        .filter(|radius| *radius > 0.0)?;
    let report = LocationReport {
        at: p.time,
        fix: Some(LocationFix {
            source: daemon_core::wire::LocationSource::Gps,
            latitude: p.lat,
            longitude: p.lon,
            accuracy,
        }),
    };
    report.valid(now).then_some(report)
}

async fn sample() -> Option<LocationReport> {
    let mut stream = TcpStream::connect(("127.0.0.1", 2947)).await.ok()?;
    stream
        .write_all(b"?WATCH={\"enable\":true,\"json\":true};\n")
        .await
        .ok()?;
    let mut lines = BufReader::new(stream.take(65536)).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        if let Some(fix) = decode(&line, Utc::now()) {
            return Some(fix);
        }
    }
    None
}

pub(crate) async fn report(home: Home, id: Uuid) {
    loop {
        if !home.dir().join("map-disabled").exists()
            && let Ok(Some(fix)) = timeout(Duration::from_secs(8), sample()).await
            && private_file::folder_private(home.dir()).unwrap_or(false)
            && let Ok(bytes) = serde_json::to_vec(&(id, fix))
            && let Ok(socket) = UnixDatagram::unbound()
            && socket.set_nonblocking(true).is_ok()
        {
            let _ = socket.send_to(&bytes, home.dir().join("map.sock"));
        }
        sleep(Duration::from_secs(60)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_map_gpsd_requires_current_valid_position() {
        let line = r#"{"class":"TPV","mode":3,"time":"2026-12-14T02:15:00Z","lat":37,"lon":-122,"epx":3,"epy":4}"#;
        let now = "2026-12-14T02:15:01Z".parse().unwrap();
        assert!((decode(line, now).unwrap().fix.unwrap().accuracy - 5.0).abs() < f64::EPSILON);
        assert!(decode(&line.replace("TPV", "SKY"), now).is_none());
        assert!(decode(&line.replace(":3,", ":1,"), now).is_none());
        assert!(decode(line, now + chrono::TimeDelta::minutes(2)).is_none());
        assert!(decode(&line.replace("epx\":3", "epx\":-3"), now).is_none());
        let fallback = line.replace("epx\":3", "eph\":0,\"epx\":3");
        assert!((decode(&fallback, now).unwrap().fix.unwrap().accuracy - 5.0).abs() < f64::EPSILON);
        assert!(decode(line, now - chrono::TimeDelta::seconds(10)).is_none());
    }
}
