//! Request consent on the foreground UI thread only on explicit enable.
use super::{DateTime, LocationReport, State, observation};
use tauri::{Runtime, Webview};
use tokio::sync::oneshot;
use windows::{
    Devices::Geolocation::{GeolocationAccessStatus, Geolocator, PositionStatus},
    Foundation::TimeSpan,
    core::Error,
};

#[derive(Default)]
pub(super) struct Source {}

impl From<Error> for State {
    fn from(error: Error) -> Self {
        if error.code() == windows::Win32::Foundation::E_ACCESSDENIED {
            State::Denied
        } else {
            State::Unavailable
        }
    }
}

async fn authorize<R: Runtime>(view: &Webview<R>) -> Result<(), State> {
    let (tx, rx) = oneshot::channel();
    view.run_on_main_thread(move || {
        if !tx.is_closed() && tx.send(Geolocator::RequestAccessAsync()).is_err() {
            tauri_plugin_log::log::debug!("Location request ended");
        }
    })
    .map_err(|_| State::Unavailable)?;
    let access = rx.await.map_err(|_| State::Unavailable)??.await?;
    if access == GeolocationAccessStatus::Allowed {
        Ok(())
    } else {
        Err(State::Denied)
    }
}

impl Source {
    pub(super) async fn sample<R: Runtime>(
        &mut self,
        view: &Webview<R>,
        ask: bool,
    ) -> Result<LocationReport, State> {
        if ask {
            authorize(view).await?;
        }
        let locator = Geolocator::new()?;
        if locator.LocationStatus()? == PositionStatus::Disabled {
            return Err(State::Denied);
        }
        let position = locator
            .GetGeopositionAsyncWithAgeAndTimeout(
                TimeSpan {
                    Duration: 150_000_000,
                },
                TimeSpan {
                    Duration: 200_000_000,
                },
            )?
            .await?;
        let coordinate = position.Coordinate()?;
        let point = coordinate.Point()?.Position()?;
        // WinRT counts 100 ns ticks from 1601-01-01.
        let ticks = coordinate.Timestamp()?.UniversalTime;
        let millis = ticks.div_euclid(10_000) - 11_644_473_600_000;
        let at = DateTime::from_timestamp_millis(millis).ok_or(State::Unavailable)?;
        Ok(observation(
            at,
            point.Latitude,
            point.Longitude,
            coordinate.Accuracy()?,
        ))
    }
}
