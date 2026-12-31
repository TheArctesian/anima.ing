//! A device mutation's event and audit entry, written in its transaction; they never hold a
//! secret (LOG-004, LOG-005, LOG-007).

use std::num::NonZeroU8;

use serde_json::{Value, json};
use uuid::Uuid;

use super::credential_input::CredentialKind;
use crate::fleet::{
    credentials::PasswordKind,
    devices::{
        RdpSettings, TransferPolicy, VncSettings,
        model::{Device, DeviceChange, NewDevice, Site, SshSettings},
        screen_sharing::{Finish, SCREEN_SHARING_PORT},
    },
    events::{AuditAction, AuditTarget, Severity, Source, TrailEntry},
};

fn ssh_json(ssh: &SshSettings) -> Value {
    // `signIn`, not `auth`: the audit log hides values under keys that name a credential.
    json!({
        "enabled": ssh.enabled,
        "port": ssh.port,
        "username": ssh.username,
        "signIn": ssh.auth.as_str(),
    })
}

fn rdp_json(rdp: &RdpSettings) -> Value {
    json!({
        "enabled": rdp.enabled,
        "port": rdp.port,
        "username": rdp.username,
        "domain": rdp.domain,
        "security": rdp.security.as_str(),
        "ignoreCertificate": rdp.ignore_certificate,
        "resizeMethod": rdp.resize.as_str(),
        "audioOut": rdp.audio_out,
        "microphone": rdp.microphone,
        "sharedDrive": rdp.shared_drive,
    })
}

fn vnc_json(vnc: &VncSettings) -> Value {
    json!({ "enabled": vnc.enabled, "port": vnc.port, "username": vnc.username })
}

fn transfer_json(transfer: TransferPolicy) -> Value {
    json!({
        "upload": transfer.upload,
        "download": transfer.download,
        "copy": transfer.copy,
        "paste": transfer.paste,
    })
}

pub(in crate::fleet::devices) fn site_added(site: &Site) -> TrailEntry {
    TrailEntry {
        source: Source::Device,
        severity: Severity::Info,
        device: None,
        message: format!("Site {} added.", site.name),
        action: AuditAction::Create,
        target: AuditTarget::Site(site.id),
        change: json!({ "name": site.name, "subnet": site.subnet.to_string() }),
    }
}

pub(in crate::fleet::devices) fn device_added(
    device: &Device,
    new: &NewDevice,
    default_check: bool,
) -> TrailEntry {
    let mut change = json!({
        "siteId": new.site.to_string(),
        "name": new.name,
        "host": new.host,
        "kind": new.kind,
        "os": new.os.as_str(),
        "tags": new.tags,
        "ssh": ssh_json(&new.ssh),
        "rdp": rdp_json(&new.remote.rdp),
        "vnc": vnc_json(&new.remote.vnc),
        "macAddress": new.remote.mac_address.map(|mac| mac.to_string()),
        "metricsSource": new.remote.metrics_source.as_str(),
        "transfer": transfer_json(new.remote.transfer),
        "sessionLimit": new.remote.session_limit.map(NonZeroU8::get),
        "qualityPreset": new.remote.quality_preset.as_str(),
    });
    if default_check {
        change["defaultCheck"] = json!(true);
    }
    TrailEntry {
        source: Source::Device,
        severity: Severity::Info,
        device: Some((device.id, device.name.clone())),
        message: format!("Device {} added.", device.name),
        action: AuditAction::Create,
        target: AuditTarget::Device(device.id),
        change,
    }
}

pub(super) fn device_updated(device: &Device, change: &DeviceChange) -> TrailEntry {
    let mut fields = serde_json::Map::new();
    let mut put = |key: &str, value: Option<Value>| {
        if let Some(value) = value {
            fields.insert(key.to_owned(), value);
        }
    };
    put("siteId", change.site.map(|site| json!(site.to_string())));
    put("name", change.name.as_ref().map(|v| json!(v)));
    put("host", change.host.as_ref().map(|v| json!(v)));
    put("kind", change.kind.as_ref().map(|v| json!(v)));
    put("os", change.os.map(|os| json!(os.as_str())));
    put("tags", change.tags.as_ref().map(|v| json!(v)));
    put("maintenance", change.maintenance.map(|v| json!(v)));
    put("ssh", change.ssh.as_ref().map(ssh_json));
    put("rdp", change.remote.rdp.as_ref().map(rdp_json));
    put("vnc", change.remote.vnc.as_ref().map(vnc_json));
    put(
        "macAddress",
        change
            .remote
            .mac_address
            .map(|mac| json!(mac.map(|mac| mac.to_string()))),
    );
    put(
        "metricsSource",
        change
            .remote
            .metrics_source
            .map(|source| json!(source.as_str())),
    );
    put("transfer", change.remote.transfer.map(transfer_json));
    put(
        "sessionLimit",
        change
            .remote
            .session_limit
            .map(|limit| json!(limit.map(NonZeroU8::get))),
    );
    put(
        "qualityPreset",
        change
            .remote
            .quality_preset
            .map(|preset| json!(preset.as_str())),
    );
    TrailEntry {
        source: Source::Device,
        severity: Severity::Info,
        device: Some((device.id, device.name.clone())),
        message: format!("Device {} updated.", device.name),
        action: AuditAction::Update,
        target: AuditTarget::Device(device.id),
        change: Value::Object(fields),
    }
}

/// The deleted device's name, host and site, so the entry outlives the device (DEV-015).
pub(super) fn device_deleted(device: &Device) -> TrailEntry {
    TrailEntry {
        source: Source::Device,
        severity: Severity::Info,
        device: Some((device.id, device.name.clone())),
        message: format!("Device {} deleted.", device.name),
        action: AuditAction::Delete,
        target: AuditTarget::Device(device.id),
        change: json!({
            "name": device.name,
            "host": device.host,
            "siteId": device.site.to_string(),
        }),
    }
}

/// Never the secret; `encrypted`, because the audit log hides any key that names a passphrase.
pub(super) fn credential_set(device: &Device, kind: CredentialKind) -> TrailEntry {
    let change = match kind {
        CredentialKind::Password => json!({ "kind": "password" }),
        CredentialKind::PrivateKey { passphrase } => {
            json!({ "kind": "privateKey", "encrypted": passphrase })
        }
    };
    TrailEntry {
        source: Source::Device,
        severity: Severity::Info,
        device: Some((device.id, device.name.clone())),
        message: format!("Device {} SSH credential set.", device.name),
        action: AuditAction::Update,
        target: AuditTarget::Credential(device.id),
        change,
    }
}

pub(super) fn credential_cleared(device: &Device) -> TrailEntry {
    TrailEntry {
        source: Source::Device,
        severity: Severity::Info,
        device: Some((device.id, device.name.clone())),
        message: format!("Device {} SSH credential cleared.", device.name),
        action: AuditAction::Delete,
        target: AuditTarget::Credential(device.id),
        change: json!({ "cleared": true }),
    }
}

/// The protocol a password is for: as audit text and as message text.
const fn protocol(kind: PasswordKind) -> (&'static str, &'static str) {
    match kind {
        PasswordKind::Rdp => ("rdp", "RDP"),
        PasswordKind::Vnc => ("vnc", "VNC"),
    }
}

/// Names the protocol and that a password was stored, never the password.
pub(super) fn password_set(device: &Device, kind: PasswordKind) -> TrailEntry {
    let (audit, message) = protocol(kind);
    TrailEntry {
        source: Source::Device,
        severity: Severity::Info,
        device: Some((device.id, device.name.clone())),
        message: format!("Device {} {message} password set.", device.name),
        action: AuditAction::Update,
        target: AuditTarget::Credential(device.id),
        change: json!({ "protocol": audit, "kind": "password" }),
    }
}

pub(super) fn password_cleared(device: &Device, kind: PasswordKind) -> TrailEntry {
    let (audit, message) = protocol(kind);
    TrailEntry {
        source: Source::Device,
        severity: Severity::Info,
        device: Some((device.id, device.name.clone())),
        message: format!("Device {} {message} password cleared.", device.name),
        action: AuditAction::Delete,
        target: AuditTarget::Credential(device.id),
        change: json!({ "protocol": audit, "kind": "password", "cleared": true }),
    }
}

/// The site's new wake relay, by id and name, or null when it was cleared (D-7).
pub(super) fn wake_relay_changed(site: &Site, relay: Option<&Device>) -> TrailEntry {
    let (device, message, change) = match relay {
        Some(relay) => (
            Some((relay.id, relay.name.clone())),
            format!("Site {} wake relay set to {}.", site.name, relay.name),
            json!({ "id": relay.id.to_string(), "name": relay.name }),
        ),
        None => (
            None,
            format!("Site {} wake relay cleared.", site.name),
            Value::Null,
        ),
    };
    TrailEntry {
        source: Source::Device,
        severity: Severity::Info,
        device,
        message,
        action: AuditAction::Update,
        target: AuditTarget::Site(site.id),
        change: json!({ "wakeRelay": change }),
    }
}

/// The operator asked the device's daemon to set up screen sharing (LVS-001, LVS-006).
pub(super) fn screen_sharing_requested(device: &Device, request: Uuid) -> TrailEntry {
    TrailEntry {
        source: Source::Device,
        severity: Severity::Info,
        device: Some((device.id, device.name.clone())),
        message: format!("Device {} screen sharing setup requested.", device.name),
        action: AuditAction::Update,
        target: AuditTarget::Device(device.id),
        change: json!({
            "screenSharing": { "request": request.to_string(), "state": "pending" },
            "vnc": { "enabled": true, "port": SCREEN_SHARING_PORT, "username": null },
        }),
    }
}

/// The daemon's report of a setup (K8 Section 11): the state only, never the password (LOG-007).
pub(in crate::fleet::devices) fn screen_sharing_reported(
    device: &Device,
    (request, finish): (Option<Uuid>, Finish),
) -> TrailEntry {
    let (severity, target) = if finish.stores_password {
        (Severity::Info, AuditTarget::Credential(device.id))
    } else {
        (Severity::Warning, AuditTarget::Device(device.id))
    };
    TrailEntry {
        source: Source::Device,
        severity,
        device: Some((device.id, device.name.clone())),
        message: format!("Device {}: {}", device.name, finish.message),
        action: AuditAction::Update,
        target,
        change: json!({
            "screenSharing": {
                "request": request.map(|request| request.to_string()),
                "state": finish.state.as_str(),
            },
            "protocol": "vnc",
            "kind": if finish.stores_password { Some("password") } else { None },
            "source": "daemon",
        }),
    }
}
