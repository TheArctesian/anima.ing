mod arguments;
mod ending;
mod join_record;
mod policy;
mod rdp_vnc_args;
mod wire;

use chrono::DateTime;
use uuid::Uuid;

use crate::fleet::devices::{
    Device, MetricsSource, OperatingSystem, QualityPreset, RdpSecurity, RdpSettings, ResizeMethod,
    SshAuth, SshSettings, TransferPolicy, VncSettings,
};
use crate::ids::{DeviceId, SiteId};

const DEVICE_ID: &str = "0190a000-0000-7000-8002-0000000000aa";

/// Every RDP switch is on, so each value K4 Section 3 sets is set.
pub(super) fn device(host: &str) -> Device {
    Device {
        id: DEVICE_ID.parse::<DeviceId>().unwrap(),
        site: SiteId::from(Uuid::nil()),
        name: "desk".to_owned(),
        host: host.to_owned(),
        ip: None,
        kind: "workstation".to_owned(),
        os: OperatingSystem::Windows,
        tags: Vec::new(),
        maintenance: false,
        ssh: SshSettings {
            enabled: false,
            port: 22,
            username: String::new(),
            auth: SshAuth::Password,
        },
        rdp: RdpSettings {
            enabled: true,
            port: 3390,
            username: "ops".to_owned(),
            domain: Some("LAB".to_owned()),
            security: RdpSecurity::NlaExt,
            ignore_certificate: true,
            resize: ResizeMethod::Reconnect,
            audio_out: true,
            microphone: true,
            shared_drive: true,
        },
        vnc: VncSettings {
            enabled: true,
            port: 5901,
            username: Some("viewer".to_owned()),
        },
        mac_address: None,
        mac_address_reported: false,
        metrics_source: MetricsSource::default(),
        distribution: None,
        session_limit: None,
        quality_preset: QualityPreset::default(),
        transfer: TransferPolicy::default(),
        created_at: DateTime::UNIX_EPOCH,
        updated_at: DateTime::UNIX_EPOCH,
    }
}
