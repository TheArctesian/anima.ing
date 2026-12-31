//! `connect` values answered to guacd 1.6.0's recorded `args` (K4 Section 3, GW-012, GW-013,
//! RA-021, RA-033, SEC-007).

mod drive;
mod preset;
mod switches;

use std::{
    collections::HashMap,
    net::{IpAddr, Ipv4Addr},
};

use chrono::DateTime;
use guac_protocol::{ConnectParams, Decoder, Display, Handshake, HandshakeStep, Instruction};

use super::super::arguments::{BadConnectValue, Sources, audio, connect_values, time_zone};
use super::super::policy::Policy;
use super::device;
use crate::fleet::credentials::Secret;
use crate::fleet::devices::Device;
use crate::fleet::{
    sessions::{Desktop, tests::Inputs},
    trust::ServerCertificate,
};

const RDP_ARGS: &[u8] = include_bytes!("fixtures/guacd-1.6.0-rdp-args.guac");
const VNC_ARGS: &[u8] = include_bytes!("fixtures/guacd-1.6.0-vnc-args.guac");

const DISPLAY: Display = Display {
    width: 1280,
    height: 800,
    dpi: 96,
};
const PASSWORD: &str = "correct horse battery staple";
/// The address the hub resolved `desk.example.net` to (R-032).
const TARGET: IpAddr = IpAddr::V4(Ipv4Addr::new(10, 20, 0, 5));
const DRIVE_ROOT: &str = "/var/lib/guacd/drives";
const FINGERPRINT: &str = "0a:1b:2c:3d:4e:5f:60:71:82:93:a4:b5:c6:d7:e8:f9:\
                           0a:1b:2c:3d:4e:5f:60:71:82:93:a4:b5:c6:d7:e8:f9";

fn certificate() -> ServerCertificate {
    ServerCertificate {
        fingerprint_sha256: FINGERPRINT.to_owned(),
        subject: Some("CN=desk".to_owned()),
        not_after: None,
        first_seen_at: DateTime::UNIX_EPOCH,
    }
}

fn values_for(desktop: Desktop, device: &Device) -> guac_protocol::ArgValues {
    let password = Secret::from(PASSWORD.to_owned());
    let certificate = certificate();
    let sources = Sources {
        device,
        target: TARGET,
        port: desktop.port(device),
        password: Some(&password),
        certificate: Some(&certificate),
        drive_root: DRIVE_ROOT,
    };
    connect_values(Policy::of(desktop, sources.device, false), &sources).unwrap()
}

fn params(desktop: Desktop, device: &Device, zone: Option<&str>) -> ConnectParams {
    ConnectParams {
        display: DISPLAY,
        timezone: time_zone(zone),
        name: "alice".to_owned(),
        audio: audio(desktop, device),
        video: &[],
        values: values_for(desktop, device),
    }
}

const fn fixture(desktop: Desktop) -> &'static [u8] {
    match desktop {
        Desktop::Rdp => RDP_ARGS,
        Desktop::Vnc => VNC_ARGS,
    }
}

fn reply(desktop: Desktop, params: ConnectParams) -> (Vec<String>, Vec<Instruction>) {
    let args = Decoder::new().feed(fixture(desktop)).unwrap().remove(0);
    let names = args.args[1..].to_vec();
    let (mut handshake, select) = Handshake::new(desktop.select(), params);
    assert_eq!(select.args, [desktop.select()]);
    match handshake.on_instruction(args) {
        Ok(HandshakeStep::Send(sent)) => (names, sent),
        _ => panic!("the handshake answers args"),
    }
}

fn connect_by_name(names: &[String], sent: &[Instruction]) -> HashMap<String, String> {
    let connect = sent.last().unwrap();
    assert_eq!(connect.opcode, "connect");
    assert_eq!(connect.args[0], "VERSION_1_5_0");
    assert_eq!(connect.args.len(), names.len() + 1, "one value per name");
    names
        .iter()
        .cloned()
        .zip(connect.args[1..].iter().cloned())
        .collect()
}

fn connect_for(desktop: Desktop, device: &Device) -> HashMap<String, String> {
    let (names, sent) = reply(desktop, params(desktop, device, Some("Europe/Berlin")));
    connect_by_name(&names, &sent)
}

/// Every name has exactly its expected value, or empty; every expected name is asked for.
fn assert_exactly(values: &HashMap<String, String>, expected: &[(&str, &str)]) {
    for (name, value) in values {
        let want = expected
            .iter()
            .find(|(n, _)| n == name)
            .map_or("", |(_, v)| *v);
        assert_eq!(value, want, "value of {name}");
    }
    for (name, _) in expected {
        assert!(values.contains_key(*name), "{name} is in args");
    }
}

#[test]
fn k4_3_rdp_values_land_at_their_names_and_every_other_name_is_empty() {
    let device = device("desk.example.net");
    let fingerprint = format!("sha256:{FINGERPRINT}");
    let drive = format!("{DRIVE_ROOT}/{}", device.id);
    assert_exactly(
        &connect_for(Desktop::Rdp, &device),
        &[
            ("hostname", "10.20.0.5"),
            ("port", "3390"),
            ("username", "ops"),
            ("domain", "LAB"),
            ("password", PASSWORD),
            ("security", "nla-ext"),
            ("ignore-cert", "true"),
            ("cert-fingerprints", &fingerprint),
            ("resize-method", "reconnect"),
            ("enable-audio-input", "true"),
            ("enable-drive", "true"),
            ("drive-path", &drive),
            ("create-drive-path", "true"),
        ],
    );
}

#[test]
fn k4_3_vnc_values_land_at_their_names_and_every_other_name_is_empty() {
    let device = device("desk.example.net");
    assert_exactly(
        &connect_for(Desktop::Vnc, &device),
        &[
            ("hostname", "10.20.0.5"),
            ("port", "5901"),
            ("username", "viewer"),
            ("password", PASSWORD),
        ],
    );
}

fn connect_by_name_of(
    desktop: Desktop,
    device: &Device,
    values: guac_protocol::ArgValues,
) -> HashMap<String, String> {
    let asked = ConnectParams {
        display: DISPLAY,
        timezone: time_zone(None),
        name: "alice".to_owned(),
        audio: audio(desktop, device),
        video: &[],
        values,
    };
    let (names, sent) = reply(desktop, asked);
    connect_by_name(&names, &sent)
}

#[test]
fn k4_time_zone_is_the_clients_when_zone_shaped_else_utc() {
    assert_eq!(time_zone(Some("Europe/Berlin")), "Europe/Berlin");
    assert_eq!(time_zone(Some("Etc/GMT+5")), "Etc/GMT+5");
    for bad in [
        "",
        "/etc/passwd",
        ":Europe/Berlin",
        "UTC; rm -rf",
        "a//b",
        "4.port,2.22;",
    ] {
        assert_eq!(time_zone(Some(bad)), "UTC", "{bad:?}");
    }
    assert_eq!(time_zone(None), "UTC");
}

fn client_zone(inputs: &mut Inputs) -> String {
    const HOSTILE: [&str; 8] = [
        "hostname",
        "drive-path",
        "password",
        "8.hostname,9.evil.host;",
        "../../etc/passwd",
        "Etc/GMT+5\0",
        "/proc/self/environ",
        "Europe/Zürich",
    ];
    const ALPHABET: &[u8] = b"Aa0_+-/.,;: \n\0";
    if inputs.below(3) == 0 {
        HOSTILE[inputs.below(HOSTILE.len())].to_owned()
    } else {
        inputs.text(ALPHABET, 70)
    }
}

#[test]
fn gw_013_no_client_display_or_zone_changes_a_connect_value() {
    let device = device("desk");
    let baseline = connect_for(Desktop::Rdp, &device);
    let mut inputs = Inputs(0x5eed_0604);
    let side = |inputs: &mut Inputs| 1 + u32::try_from(inputs.below(8192)).unwrap();
    for _ in 0..300 {
        let mut asked = params(Desktop::Rdp, &device, Some(&client_zone(&mut inputs)));
        asked.display = Display {
            width: side(&mut inputs),
            height: side(&mut inputs),
            dpi: 48 + u32::try_from(inputs.below(433)).unwrap(),
        };
        let zone = asked.timezone.clone();
        let (names, sent) = reply(Desktop::Rdp, asked);
        assert_eq!(connect_by_name(&names, &sent), baseline, "zone {zone:?}");
        assert_eq!(sent.len(), 7, "no extra instruction for zone {zone:?}");
    }
}

#[test]
fn log_007_a_password_that_is_not_text_is_refused_without_its_bytes() {
    let device = device("desk");
    let password = Secret::new(vec![0xff, 0xfe, b's', b'3', b'c']);
    let sources = Sources {
        device: &device,
        target: TARGET,
        port: Desktop::Vnc.port(&device),
        password: Some(&password),
        certificate: None,
        drive_root: DRIVE_ROOT,
    };
    let error = connect_values(Policy::of(Desktop::Vnc, sources.device, false), &sources)
        .err()
        .unwrap();
    assert_eq!(
        error,
        BadConnectValue::NotText {
            argument: "password"
        }
    );
    let shown = format!("{error} {error:?}");
    assert!(!shown.contains("s3c") && !shown.contains("255"), "{shown}");
}
