//! The account goes to the device only after its certificate is checked (SEC-007).

use anima_gateway::handshake::{Certificate, Security};
use anima_gateway::rdp::{ClipboardNotes, OpenError, Opened, Wanted, open};
use tokio::io::AsyncWriteExt as _;
use tokio::net::{TcpListener, TcpStream};

use super::device::{Device, Offered, Seen, Setup, WAIT};

const SIZE: (u16, u16) = (320, 240);
pub(super) const USERNAME: &str = "operator";
pub(super) const PASSWORD: &str = "correct horse battery";
const DOMAIN: &str = "WORKGROUP";

pub(super) const TLS: Setup = Setup {
    size: SIZE,
    offered: Offered::Tls,
};
const NLA: Setup = Setup {
    size: SIZE,
    offered: Offered::Nla {
        username: USERNAME,
        password: PASSWORD,
    },
};

/// Asks for a screen larger than the device's.
pub(super) fn wanted(security: Security, certificate: Certificate) -> Wanted<'static> {
    Wanted {
        username: USERNAME,
        password: PASSWORD,
        domain: Some(DOMAIN),
        security,
        certificate,
        size: (1024, 768),
        preset: anima_gateway::frames::Preset::default(),
    }
}

pub(super) async fn opened(
    address: std::net::SocketAddr,
    wanted: Wanted<'_>,
) -> Result<Opened, OpenError> {
    let device = TcpStream::connect(address).await.expect("connected");
    tokio::time::timeout(WAIT, open(device, wanted, ClipboardNotes::default()))
        .await
        .expect("the opening ends in time")
}

#[tokio::test]
async fn a_tls_sign_in_with_the_accepted_certificate_opens_at_the_devices_size() {
    let mut device = Device::start(TLS);
    let accepted = Certificate::Accepted(device.fingerprint);

    let opened = opened(device.address, wanted(Security::Tls, accepted))
        .await
        .expect("opened");

    let size = opened.result.desktop_size;
    assert_eq!((size.width, size.height), SIZE);
    let sign_in = Seen::SignIn {
        username: USERNAME.to_owned(),
        password: PASSWORD.to_owned(),
        domain: Some(DOMAIN.to_owned()),
    };
    assert_eq!(device.next().await, sign_in);
}

#[tokio::test]
async fn any_certificate_opens_when_the_operator_ignores_the_certificate() {
    let device = Device::start(TLS);

    let opened = opened(device.address, wanted(Security::TlsOrNla, Certificate::Any)).await;

    assert_eq!(opened.err(), None);
}

async fn not_rdp(answer: &'static [u8]) -> std::net::SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
    let address = listener.local_addr().expect("an address");
    tokio::spawn(async move {
        let (mut client, _) = listener.accept().await.expect("a client");
        client.write_all(answer).await.expect("answered");
    });
    address
}

#[tokio::test]
async fn a_server_that_closes_at_once_is_not_rdp() {
    let address = not_rdp(b"").await;

    let refused = opened(address, wanted(Security::Tls, Certificate::Any)).await;

    assert_eq!(refused.err(), Some(OpenError::NotRdp));
}

#[tokio::test]
async fn nla_against_a_device_that_offers_tls_only_ends_on_the_security() {
    let device = Device::start(TLS);

    let refused = opened(device.address, wanted(Security::Nla, Certificate::Any)).await;

    assert_eq!(refused.err(), Some(OpenError::Security));
}

#[tokio::test]
async fn tls_against_a_device_that_requires_nla_ends_on_the_security() {
    let device = Device::start(NLA);

    let refused = opened(device.address, wanted(Security::Tls, Certificate::Any)).await;

    assert_eq!(refused.err(), Some(OpenError::Security));
}

#[tokio::test]
async fn nla_with_the_right_account_opens_at_the_devices_size() {
    let device = Device::start(NLA);
    let accepted = Certificate::Accepted(device.fingerprint);

    let opened = opened(device.address, wanted(Security::Nla, accepted))
        .await
        .expect("opened");

    let size = opened.result.desktop_size;
    assert_eq!((size.width, size.height), SIZE);
}

#[tokio::test]
async fn either_security_signs_in_with_nla_on_a_device_that_requires_it() {
    let device = Device::start(NLA);
    let accepted = Certificate::Accepted(device.fingerprint);

    let opened = opened(device.address, wanted(Security::TlsOrNla, accepted)).await;

    assert_eq!(opened.err(), None);
}
