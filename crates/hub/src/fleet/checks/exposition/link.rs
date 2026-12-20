//! The link families of the exposition: the path and the bytes of each device of the hub that is
//! on the link (LNK-019). A device is on the link when its host is a link address, as for the
//! check `Connected` (HMD-047). The labels are those of `anima_device_status`: no label holds the
//! link address (K7, INT-002).

use std::net::IpAddr;

use super::{
    model::{CountedPath, LinkCount, LinkCounts, LinkSample},
    render::{Kind, device_labels, typed_family},
    snapshot::labels,
};
use crate::fleet::devices::Device;

/// The link samples of `devices`, in their order. A link that cannot be read gives none.
pub(super) async fn read(counts: &LinkCounts, devices: &[Device]) -> Vec<LinkSample> {
    match counts().await {
        Ok(counted) => samples(devices, &counted),
        Err(fault) => {
            // A fixed fault word: no reply of the link goes to the log (LOG-007).
            tracing::warn!(fault, "the link counters cannot be read for the metrics");
            Vec::new()
        }
    }
}

pub(super) fn samples(devices: &[Device], counts: &[LinkCount]) -> Vec<LinkSample> {
    let on_link = |device: &Device| {
        let host: IpAddr = device.host.parse().ok()?;
        let counted = counts.iter().find(|counted| counted.address == host)?;
        Some(LinkSample {
            device: labels(device),
            path: counted.path,
            sent: counted.sent,
            received: counted.received,
        })
    };
    devices.iter().filter_map(on_link).collect()
}

/// The path series value.
pub(super) const fn path_value(path: CountedPath) -> u8 {
    match path {
        CountedPath::None => 0,
        CountedPath::Direct => 1,
        CountedPath::Relayed => 2,
    }
}

pub(super) fn render(out: &mut String, links: &[LinkSample]) {
    let each = |value: fn(&LinkSample) -> Option<u64>| {
        links.iter().filter_map(move |sample| {
            value(sample).map(|v| (device_labels(&sample.device), v.to_string()))
        })
    };
    typed_family(
        out,
        ("anima_link_device_path", Kind::Gauge),
        "Path of the device on the link: 0 none, 1 direct, 2 relayed.",
        each(|sample| Some(path_value(sample.path).into())),
    );
    typed_family(
        out,
        ("anima_link_device_sent_bytes_total", Kind::Counter),
        "Bytes from the hub to the device since the hub link started.",
        each(|sample| sample.sent),
    );
    typed_family(
        out,
        ("anima_link_device_received_bytes_total", Kind::Counter),
        "Bytes from the device to the hub since the hub link started.",
        each(|sample| sample.received),
    );
}
