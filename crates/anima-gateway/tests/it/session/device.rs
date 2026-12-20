//! A VNC device on a loopback port for the session tests.

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use anima_gateway::screen::Area;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;

use crate::vnc::rfb;

pub(crate) const SIZE: (usize, usize) = (64, 48);
pub(crate) const ALL: Area = Area {
    x: 0,
    y: 0,
    width: SIZE.0,
    height: SIZE.1,
};

pub(crate) enum Tell {
    Bytes(Vec<u8>),
    StopReading,
    Close,
}

#[derive(Clone, Copy)]
pub(crate) enum SignIn {
    None,
    Password { accepted: bool },
}

pub(crate) struct Device {
    pub(crate) address: SocketAddr,
    pub(crate) tell: mpsc::Sender<Tell>,
    pub(crate) heard: Arc<Mutex<Vec<String>>>,
}

pub(crate) const ASKED_FOR_ALL: &str = "update all";
pub(crate) const ASKED_FOR_CHANGES: &str = "update changes";

impl Device {
    pub(crate) async fn start(sign_in: SignIn) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
        let address = listener.local_addr().expect("an address");
        let (tell, told) = mpsc::channel(16);
        let heard = Arc::new(Mutex::new(Vec::new()));
        let notes = heard.clone();
        tokio::spawn(async move {
            let (client, _) = listener.accept().await.expect("a client");
            // The session ending first is not the device's fault.
            let _ = serve(client, sign_in, told, notes).await;
        });
        Self {
            address,
            tell,
            heard,
        }
    }

    pub(crate) fn heard(&self) -> Vec<String> {
        let all = self.heard.lock().expect("notes").clone();
        all.into_iter()
            .filter(|note| !note.starts_with("update"))
            .collect()
    }

    pub(crate) fn asked(&self) -> Vec<String> {
        let all = self.heard.lock().expect("notes").clone();
        all.into_iter()
            .filter(|note| note.starts_with("update"))
            .collect()
    }
}

async fn serve(
    mut client: TcpStream,
    sign_in: SignIn,
    mut told: mpsc::Receiver<Tell>,
    heard: Arc<Mutex<Vec<String>>>,
) -> std::io::Result<()> {
    if !signed_in(&mut client, sign_in).await? {
        return Ok(());
    }
    loop {
        tokio::select! {
            kind = client.read_u8() => hear(&mut client, kind?, &heard).await?,
            tell = told.recv() => match tell {
                Some(Tell::Bytes(bytes)) => client.write_all(&bytes).await?,
                Some(Tell::StopReading) => return std::future::pending().await,
                Some(Tell::Close) | None => return Ok(()),
            },
        }
    }
}

async fn signed_in(client: &mut TcpStream, sign_in: SignIn) -> std::io::Result<bool> {
    client.write_all(b"RFB 003.008\n").await?;
    client.read_exact(&mut [0; 12]).await?;
    let (offered, accepted) = match sign_in {
        SignIn::None => (1, true),
        SignIn::Password { accepted } => (2, accepted),
    };
    client.write_all(&[1, offered]).await?;
    client.read_u8().await?;
    if offered == 2 {
        client.write_all(&[7; 16]).await?;
        client.read_exact(&mut [0; 16]).await?;
    }
    if !accepted {
        client.write_all(&[0, 0, 0, 1, 0, 0, 0, 0]).await?;
        return Ok(false);
    }
    client.write_all(&[0, 0, 0, 0, 0, 64, 0, 48]).await?;
    client.write_all(&[0; 16]).await?;
    client.write_all(&[0, 0, 0, 0]).await?;
    client.read_u8().await?; // ClientInit
    Ok(true)
}

async fn hear(client: &mut TcpStream, kind: u8, heard: &Mutex<Vec<String>>) -> std::io::Result<()> {
    let mut body = vec![
        0;
        match kind {
            0 => 19,
            2 => 3,
            3 | 150 => 9,
            4 | 6 => 7,
            5 => 5,
            248 => 8,
            _ => 0,
        }
    ];
    client.read_exact(&mut body).await?;
    let note = match kind {
        2 => {
            let count = usize::from(u16::from_be_bytes([body[1], body[2]]));
            client.read_exact(&mut vec![0; count * 4]).await?;
            return Ok(());
        }
        3 if body[0] == 0 => {
            let red = [200, 0, 0].repeat(SIZE.0 * SIZE.1);
            client
                .write_all(&rfb::update(&[rfb::raw(ALL, &red)]))
                .await?;
            ASKED_FOR_ALL.to_owned()
        }
        3 => ASKED_FOR_CHANGES.to_owned(),
        4 => format!(
            "key {} {}",
            u32::from_be_bytes([body[3], body[4], body[5], body[6]]),
            body[0]
        ),
        5 => format!(
            "pointer {} {} {}",
            u16::from_be_bytes([body[1], body[2]]),
            u16::from_be_bytes([body[3], body[4]]),
            body[0]
        ),
        6 => {
            let mut text =
                vec![
                    0;
                    usize::try_from(u32::from_be_bytes([body[3], body[4], body[5], body[6]]))
                        .expect("short")
                ];
            client.read_exact(&mut text).await?;
            format!("cut {}", String::from_utf8_lossy(&text))
        }
        150 => continuous(&body),
        248 => fence(client, &body).await?,
        _ => return Ok(()),
    };
    heard.lock().expect("notes").push(note);
    Ok(())
}

/// `EnableContinuousUpdates`: on or off, and the size of the area.
fn continuous(body: &[u8]) -> String {
    let width = u16::from_be_bytes([body[5], body[6]]);
    let height = u16::from_be_bytes([body[7], body[8]]);
    format!("continuous {} {width}x{height}", body[0])
}

/// `ClientFence`: its flags and its payload, which follows the eight bytes of `body`.
async fn fence(client: &mut TcpStream, body: &[u8]) -> std::io::Result<String> {
    let mut payload = vec![0; usize::from(body[7])];
    client.read_exact(&mut payload).await?;
    let flags = u32::from_be_bytes([body[3], body[4], body[5], body[6]]);
    Ok(format!("fence {flags:#x} {payload:?}"))
}
