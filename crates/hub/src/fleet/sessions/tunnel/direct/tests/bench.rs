//! A VNC session between two devices of the link. The test itself is the link of the hub and the shown device.

use std::{sync::Arc, time::Duration};

use session_relay::{
    AskedPicture, Cause, Detail, TicketHash,
    control::{FromDevice, FromHub, Lines, Open, write_line},
};
use sqlx::PgPool;
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _, ReadHalf, WriteHalf},
    time::timeout,
};
use zeroize::Zeroizing;

use super::super::{Asked, Direct, HubReason, Way, open};
use crate::{
    clock::{Clock, FixedClock},
    fleet::{
        credentials::{self, PasswordKind, Secret},
        events::{Bus, ClientAddr},
        sessions::{
            Error, Live, Protocol, StartRequest,
            end::Records,
            start,
            tests::fixture::{
                DOCKER_HOST, add_operator, address, docker_host, now, operator, own_pool, request,
                vault,
            },
        },
        targets::{
            ViewerKey,
            tests::link_path::{COMPUTER, UnixListener, UnixStream, accept, dial_socket},
        },
    },
    ids::SessionId,
};

pub(super) const CLIENT: &str = "fd41:4e49:4d41::8";
pub(super) const ADDRESS: &str = "anima-session:a-secret-address";
pub(super) const VNC_PASSWORD: &str = "vnc tr0ub4dor";
const WAIT: Duration = Duration::from_secs(10);

pub(super) struct Bench {
    pub(super) direct: Direct,
    pub(super) live: Live,
    pub(super) session: SessionId,
    pub(super) token: String,
    pub(super) link: UnixListener,
    _folder: tempfile::TempDir,
}

pub(super) async fn move_shown(pool: &PgPool, host: &str) {
    sqlx::query("update devices.devices set host = $2 where id = $1::text::uuid")
        .bind(DOCKER_HOST)
        .bind(host)
        .execute(pool)
        .await
        .unwrap();
}

pub(super) async fn bench(pool: &PgPool) -> Bench {
    add_operator(pool).await;
    move_shown(pool, COMPUTER).await;
    sqlx::query(
        "update devices.vnc_settings set enabled = true, username = 'viewer' \
         where device_id = $1::text::uuid",
    )
    .bind(DOCKER_HOST)
    .execute(pool)
    .await
    .unwrap();
    let vault = vault();
    let mut conn = pool.acquire().await.unwrap();
    let password = (PasswordKind::Vnc, Secret::from(VNC_PASSWORD.to_owned()));
    credentials::store_password(&mut conn, &vault, (docker_host(), COMPUTER), password)
        .await
        .unwrap();
    drop(conn);
    let (folder, policy, link) = dial_socket();
    let live = Live::default().denying(policy);
    let clock: Arc<dyn Clock> = Arc::new(FixedClock(now()));
    let asked = StartRequest {
        protocol: Protocol::Vnc,
        ..request()
    };
    let ticket = start(pool, &clock, &live, &operator(), address(CLIENT), asked)
        .await
        .unwrap();
    let records = Records::new(&own_pool(pool).await, &Bus::new(16), &clock);
    Bench {
        direct: Direct::new(records, &vault, &live),
        live,
        session: ticket.session,
        token: ticket.token().to_owned(),
        link,
        _folder: folder,
    }
}

pub(super) fn viewer() -> ViewerKey {
    format!("nodekey:{}", "5a".repeat(32)).parse().unwrap()
}

impl Bench {
    pub(super) async fn asked_from(&self, client: ClientAddr) -> Result<Way, Error> {
        let asked = Asked {
            session: self.session,
            operator: &operator(),
            client,
            viewer: &viewer(),
        };
        timeout(WAIT, open(self.direct.clone(), asked))
            .await
            .expect("the hub answers")
    }

    pub(super) async fn asked(&self) -> Way {
        self.asked_from(address(CLIENT)).await.unwrap()
    }

    /// The hub's request at the link, with its line read.
    pub(super) async fn dialled(&self) -> (UnixStream, String) {
        let mut stream = timeout(WAIT, accept(&self.link)).await.unwrap().unwrap();
        let mut line = Vec::new();
        loop {
            match stream.read_u8().await.unwrap() {
                b'\n' => return (stream, String::from_utf8(line).unwrap()),
                byte => line.push(byte),
            }
        }
    }

    /// The link answers with `word`.
    pub(super) async fn answered(&self, word: &str) -> Way {
        let link = async {
            let (mut stream, _) = self.dialled().await;
            stream
                .write_all(format!("{word}\n").as_bytes())
                .await
                .unwrap();
        };
        tokio::join!(self.asked(), link).0
    }

    /// The shown device gave its address.
    pub(super) async fn offered(&self) -> Shown {
        let device = async {
            let (mut stream, line) = self.dialled().await;
            assert_eq!(line, format!("session {COMPUTER} {CLIENT} {}", viewer()));
            stream.write_all(b"ok\n").await.unwrap();
            let mut shown = Shown::new(stream);
            shown
                .says(FromDevice::Offer {
                    address: Zeroizing::new(ADDRESS.to_owned()),
                })
                .await;
            shown
        };
        let (way, shown) = tokio::join!(self.asked(), device);
        assert!(matches!(way, Way::Direct(address) if *address == ADDRESS));
        shown
    }

    /// The client made its request, and the shown device has what `open` holds.
    pub(super) async fn opened(&self) -> (Shown, Box<Open>) {
        let mut shown = self.offered().await;
        shown.redeems(&self.token).await;
        let Some(FromHub::Open(open)) = shown.hears().await else {
            panic!("the hub opens the session");
        };
        (shown, open)
    }
}

pub(super) struct Shown {
    from_hub: Lines<ReadHalf<UnixStream>>,
    to_hub: WriteHalf<UnixStream>,
}

impl Shown {
    fn new(stream: UnixStream) -> Self {
        let (from_hub, to_hub) = tokio::io::split(stream);
        Self {
            from_hub: Lines::new(from_hub),
            to_hub,
        }
    }

    pub(super) async fn says(&mut self, line: FromDevice) {
        write_line(&mut self.to_hub, &line).await.unwrap();
    }

    pub(super) async fn redeems(&mut self, token: &str) {
        self.says(FromDevice::Redeem {
            ticket: TicketHash::of(token).unwrap(),
            picture: AskedPicture::Video,
        })
        .await;
    }

    pub(super) async fn ends(&mut self, cause: Cause, detail: Detail) {
        self.says(FromDevice::Ended { cause, detail }).await;
    }

    /// `None` when the hub closed the stream.
    pub(super) async fn hears(&mut self) -> Option<FromHub> {
        timeout(WAIT, self.from_hub.next())
            .await
            .expect("the hub writes or closes")
            .unwrap()
    }

    pub(super) async fn hears_refusal(&mut self) -> u16 {
        match self.hears().await {
            Some(FromHub::Refuse { status }) => status,
            _ => panic!("the hub refuses"),
        }
    }
}

pub(super) fn hub_reason(way: &Way) -> HubReason {
    match way {
        Way::ThroughHub(reason) => *reason,
        Way::Direct(_) => panic!("the session goes through the hub"),
    }
}
