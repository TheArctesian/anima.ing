//! One `GeoClue` client per consenting session. Its private bus connection closes on stop.
use super::{DateTime, LocationReport, State, Utc, fresh, observation};
use std::time::Duration;
use tauri::{Runtime, Webview};
use zbus::{Connection, Proxy, zvariant::OwnedObjectPath};

const BUS: &str = "org.freedesktop.GeoClue2";

#[derive(Default)]
pub(super) struct Source {
    client: Option<Proxy<'static>>,
    started: bool,
}

async fn connect() -> zbus::Result<Proxy<'static>> {
    let bus = Connection::system().await?;
    let manager = Proxy::new(
        &bus,
        BUS,
        "/org/freedesktop/GeoClue2/Manager",
        "org.freedesktop.GeoClue2.Manager",
    )
    .await?;
    let path: OwnedObjectPath = manager.call("GetClient", &()).await?;
    // Query Active and Location directly after wake, even if bus signals were missed.
    let client: Proxy<'static> = zbus::proxy::Builder::new(&bus)
        .destination(BUS)?
        .path(path)?
        .interface("org.freedesktop.GeoClue2.Client")?
        .cache_properties(zbus::proxy::CacheProperties::No)
        .build()
        .await?;
    // Tauri installs Anima.ing.desktop. Street accuracy avoids requiring a GPS receiver.
    client.set_property("DesktopId", "Anima.ing").await?;
    client.set_property("RequestedAccuracyLevel", 6_u32).await?;
    client.set_property("TimeThreshold", 30_u32).await?;
    Ok(client)
}

async fn read(client: &Proxy<'_>) -> zbus::Result<Option<LocationReport>> {
    let path: OwnedObjectPath = client.get_property("Location").await?;
    if path.as_str() == "/" {
        return Ok(None);
    }
    let location = Proxy::new(
        client.connection(),
        BUS,
        path,
        "org.freedesktop.GeoClue2.Location",
    )
    .await?;
    let (seconds, micros): (u64, u64) = location.get_property("Timestamp").await?;
    let Some(at) = seconds
        .checked_mul(1_000_000)
        .and_then(|s| s.checked_add(micros))
        .and_then(|n| i64::try_from(n).ok())
        .and_then(DateTime::from_timestamp_micros)
    else {
        return Ok(None);
    };
    let report = observation(
        at,
        location.get_property("Latitude").await?,
        location.get_property("Longitude").await?,
        location.get_property("Accuracy").await?,
    );
    Ok(fresh(&report, Utc::now()).then_some(report))
}

impl Source {
    pub(super) async fn sample<R: Runtime>(
        &mut self,
        _: &Webview<R>,
        _: bool,
    ) -> Result<LocationReport, State> {
        if self.client.is_none() {
            if self.started {
                return Err(State::Denied);
            }
            let client = connect().await.map_err(|_| State::Unavailable)?;
            self.started = true;
            client
                .call::<_, _, ()>("Start", &())
                .await
                .map_err(|_| State::Denied)?;
            self.client = Some(client);
        }
        let client = self.client.as_ref().ok_or(State::Unavailable)?;
        loop {
            if !client
                .get_property::<bool>("Active")
                .await
                .map_err(|_| State::Unavailable)?
            {
                return Err(State::Denied);
            }
            if let Some(report) = read(client).await.map_err(|_| State::Unavailable)? {
                return Ok(report);
            }
            tokio::time::sleep(Duration::from_secs(3)).await;
        }
    }
}
