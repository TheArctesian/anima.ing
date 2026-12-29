//! The quality numbers of a remote display session (RA-067, CMD-043): the newest of a live
//! session, and the mean of each over the session when it ends. Pure. The numbers hold no
//! session content (RA-008).

/// The client's own measures of its last second (K4 Section 4, `0.,7.quality,...;`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ClientReport {
    /// From the tunnel's `ping`; `None` when no answer came in that second.
    pub(super) hub_round_trip_ms: Option<u32>,
    pub(super) frames: u32,
    pub(super) dropped_frames: u32,
    pub(super) bytes: u32,
}

/// One `lag` of Anima's gateway (K4 Section 4): the round trip and the processing lag in ms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct GatewayLag {
    pub(super) round_trip_ms: u32,
    pub(super) processing_ms: u32,
}

/// The numbers of RA-067 that the hub hears; a number that its source did not give is `None`.
/// Live: the newest. Ended: the mean over the session. No number is NaN.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct QualityNumbers {
    /// From the client.
    pub hub_round_trip_ms: Option<f64>,
    /// From Anima's gateway; guacd gives none.
    pub gateway_round_trip_ms: Option<f64>,
    /// From Anima's gateway; guacd gives none.
    pub processing_lag_ms: Option<f64>,
    /// From the client.
    pub frames_per_second: Option<f64>,
    /// From the client.
    pub dropped_frames_per_second: Option<f64>,
    /// From the client.
    pub bytes_per_second: Option<f64>,
    /// How many reports of the client the numbers come from.
    pub reports: u32,
}

/// Each number is finite, so equality is reflexive.
impl Eq for QualityNumbers {}

#[derive(Clone, Copy, Debug, Default)]
struct Mean {
    sum: f64,
    count: u32,
}

impl Mean {
    fn add(&mut self, value: u32) {
        self.sum += f64::from(value);
        self.count = self.count.saturating_add(1);
    }

    fn value(self) -> Option<f64> {
        (self.count > 0).then(|| self.sum / f64::from(self.count))
    }
}

/// What the hub keeps of one live session.
#[derive(Clone, Debug, Default)]
pub(super) struct Quality {
    newest: QualityNumbers,
    hub_round_trip: Mean,
    gateway_round_trip: Mean,
    processing_lag: Mean,
    frames: Mean,
    dropped_frames: Mean,
    bytes: Mean,
}

impl Quality {
    pub(super) fn hear_client(&mut self, report: ClientReport) {
        let number = |value: u32| Some(f64::from(value));
        self.newest.hub_round_trip_ms = report.hub_round_trip_ms.and_then(number);
        self.newest.frames_per_second = number(report.frames);
        self.newest.dropped_frames_per_second = number(report.dropped_frames);
        self.newest.bytes_per_second = number(report.bytes);
        self.newest.reports = self.newest.reports.saturating_add(1);
        if let Some(round_trip) = report.hub_round_trip_ms {
            self.hub_round_trip.add(round_trip);
        }
        self.frames.add(report.frames);
        self.dropped_frames.add(report.dropped_frames);
        self.bytes.add(report.bytes);
    }

    pub(super) fn hear_gateway(&mut self, lag: GatewayLag) {
        self.newest.gateway_round_trip_ms = Some(f64::from(lag.round_trip_ms));
        self.newest.processing_lag_ms = Some(f64::from(lag.processing_ms));
        self.gateway_round_trip.add(lag.round_trip_ms);
        self.processing_lag.add(lag.processing_ms);
    }

    pub(super) const fn newest(&self) -> QualityNumbers {
        self.newest
    }

    /// The summary of an ending session (CMD-043); `None` when nothing was heard.
    pub(super) fn summary(&self) -> Option<QualityNumbers> {
        let heard = self.newest.reports > 0 || self.gateway_round_trip.count > 0;
        heard.then(|| QualityNumbers {
            hub_round_trip_ms: self.hub_round_trip.value(),
            gateway_round_trip_ms: self.gateway_round_trip.value(),
            processing_lag_ms: self.processing_lag.value(),
            frames_per_second: self.frames.value(),
            dropped_frames_per_second: self.dropped_frames.value(),
            bytes_per_second: self.bytes.value(),
            reports: self.newest.reports,
        })
    }
}
