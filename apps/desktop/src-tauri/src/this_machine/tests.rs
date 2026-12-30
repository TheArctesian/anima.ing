mod interfaces;
mod vpn_client;

use std::{
    net::{Ipv4Addr, TcpListener},
    time::{Duration, Instant},
};

use super::{
    OperatingSystem, SSH_PATIENCE, SSH_PORT, ThisMachine, ThisMachineError,
    address::{accepts_connection, is_vpn_address, ssh_answers},
    name::{first_line, output_of, short_host_name},
};

const PATIENCE: Duration = Duration::from_millis(300);

#[test]
fn the_vpn_range_is_100_64_0_0_slash_10() {
    assert!(is_vpn_address(Ipv4Addr::new(100, 64, 0, 0)));
    assert!(is_vpn_address(Ipv4Addr::new(100, 64, 0, 7)));
    assert!(is_vpn_address(Ipv4Addr::new(100, 127, 255, 255)));
    assert!(!is_vpn_address(Ipv4Addr::new(100, 63, 255, 255)));
    assert!(!is_vpn_address(Ipv4Addr::new(100, 128, 0, 0)));
    assert!(!is_vpn_address(Ipv4Addr::new(100, 192, 0, 0)));
    assert!(!is_vpn_address(Ipv4Addr::new(192, 64, 0, 1)));
    assert!(!is_vpn_address(Ipv4Addr::new(192, 168, 1, 20)));
    assert!(!is_vpn_address(Ipv4Addr::new(10, 64, 0, 1)));
}

#[test]
fn ssh_is_probed_on_port_22_with_300_ms_of_patience() {
    assert_eq!(SSH_PORT, 22);
    assert_eq!(SSH_PATIENCE, Duration::from_millis(300));
}

#[test]
fn ssh_answers_on_the_given_port_of_the_vpn_address_and_never_without_one() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    assert!(ssh_answers(Some(Ipv4Addr::LOCALHOST), port, SSH_PATIENCE));
    assert!(!ssh_answers(None, port, SSH_PATIENCE));
}

#[test]
fn an_address_that_does_not_answer_is_given_up_on_after_its_patience() {
    // TEST-NET-1 (RFC 5737) is not routed; a closed loopback port can be held open by an inheriting child.
    let started = Instant::now();
    assert!(!accepts_connection(
        (Ipv4Addr::new(192, 0, 2, 1), 22).into(),
        PATIENCE
    ));
    assert!(started.elapsed() < Duration::from_secs(2));
}

#[test]
fn the_computer_name_is_the_first_trimmed_line() {
    assert_eq!(
        first_line("Stephen’s MacBook Pro\n".as_bytes()),
        Some("Stephen’s MacBook Pro".to_owned())
    );
    assert_eq!(
        first_line(b"  studio  \nextra\n"),
        Some("studio".to_owned())
    );
    assert_eq!(first_line(b""), None);
    assert_eq!(first_line(b"  \n"), None);
    assert_eq!(first_line(&[0xff, 0xfe, b'\n']), None);
}

#[test]
fn a_host_name_drops_its_domain() {
    assert_eq!(short_host_name("studio.local"), Some("studio".to_owned()));
    assert_eq!(short_host_name(" nas \n"), Some("nas".to_owned()));
    assert_eq!(short_host_name(".local"), None);
    assert_eq!(short_host_name(""), None);
}

#[test]
fn a_name_program_that_prints_too_much_is_cut_to_1_kib() {
    let output = output_of("head", &["-c", "4096", "/dev/zero"], PATIENCE).unwrap();
    assert_eq!(output.len(), 1024);
}

#[test]
fn a_name_program_that_hangs_is_given_up_on_after_its_patience() {
    let started = Instant::now();
    assert_eq!(output_of("sleep", &["5"], Duration::from_millis(50)), None);
    assert!(started.elapsed() < Duration::from_secs(2));
}

#[test]
fn this_machine_crosses_to_the_client_in_k1_terms() {
    let machine = ThisMachine {
        name: "studio".to_owned(),
        user: "stephen".to_owned(),
        os: OperatingSystem::Macos,
        vpn_address: Some(Ipv4Addr::new(100, 64, 0, 7)),
        ssh_listening: true,
    };
    let json = serde_json::to_value(&machine).unwrap();
    assert_eq!(
        json,
        serde_json::json!({
            "name": "studio",
            "user": "stephen",
            "os": "MACOS",
            "vpnAddress": "100.64.0.7",
            "sshListening": true,
        })
    );
    let off = ThisMachine {
        os: OperatingSystem::Linux,
        vpn_address: None,
        ssh_listening: false,
        ..machine
    };
    let json = serde_json::to_value(&off).unwrap();
    assert_eq!(json["os"], "LINUX");
    assert_eq!(json["vpnAddress"], serde_json::Value::Null);
}

#[test]
fn the_error_crosses_to_the_client_as_a_code_and_fixed_text() {
    let json = serde_json::to_value(ThisMachineError::Failed).unwrap();
    assert_eq!(json["code"], "failed");
    assert_eq!(json["message"], "this computer could not be read");
    let json = serde_json::to_value(ThisMachineError::Unavailable).unwrap();
    assert_eq!(json["code"], "unavailable");
}
