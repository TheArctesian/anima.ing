//! RA-021.

use super::Policy;
use super::{
    Desktop, PASSWORD, Secret, Sources, TARGET, connect_by_name_of, connect_values, device,
};

#[test]
fn ra_021_a_root_with_a_trailing_slash_gets_no_double_slash() {
    let device = device("desk");
    let password = Secret::from(PASSWORD.to_owned());
    let sources = Sources {
        device: &device,
        target: TARGET,
        port: Desktop::Rdp.port(&device),
        password: Some(&password),
        certificate: None,
        drive_root: "/srv/drives/",
    };
    let values = connect_values(Policy::of(Desktop::Rdp, sources.device, false), &sources).unwrap();
    let values = connect_by_name_of(Desktop::Rdp, &device, values);
    assert_eq!(values["drive-path"], format!("/srv/drives/{}", device.id));
    assert_eq!(values["cert-fingerprints"], "", "no certificate, no pin");
}
