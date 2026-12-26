//! The state that each connection of the proxy shares (Section 12.3).
//! In door mode only the door's addresses may send a PROXY header (SF-327). A private route
//! answers only nodes of the network of Anima (SF-245). The log holds no path, query, header
//! or cookie (LOG-007, SF-229).

pub mod follow;
pub mod http;
pub mod https;

use std::{
    collections::HashMap,
    net::IpAddr,
    sync::{Arc, Mutex, PoisonError, RwLock},
    time::{Duration, Instant},
};

use rustls::ServerConfig;
use tokio::{io::AsyncReadExt as _, net::TcpStream, time::timeout};
use uuid::Uuid;

use crate::{
    door_header,
    hub::Hub,
    limits::{Gate, Limiter, Timeouts},
    settings::{Private, Settings},
    streams::listeners::{Listeners, Places},
    wire::{self, Counts, Reach, StreamRoute},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub application: Uuid,
    pub reach: Reach,
    /// The one `https://` address of a redirect.
    pub redirect_to: Option<String>,
}

/// What one read of the table of the hub gave.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Refreshed {
    /// How many names serve.
    pub serving: usize,
    /// The names whose certificate is not valid for them.
    pub left_out: Vec<String>,
    /// Whether the table is a different one than at the read before.
    pub changed: bool,
}

/// The table that serves now, and what its read gave.
struct Read {
    table: wire::Table,
    refreshed: Refreshed,
}

pub struct Proxy<H: Hub> {
    hub: H,
    /// Whether each connection comes from the door with a PROXY header.
    door: bool,
    door_addresses: Vec<IpAddr>,
    private: Option<Private>,
    places: Places,
    /// `None` before the first read.
    read: Mutex<Option<Read>>,
    tls: RwLock<Arc<ServerConfig>>,
    names: RwLock<HashMap<String, Entry>>,
    challenges: RwLock<HashMap<String, String>>,
    wanted_streams: Mutex<Vec<StreamRoute>>,
    listeners: Listeners,
    limiter: Mutex<Limiter>,
    timeouts: Timeouts,
    udp_flows: usize,
    udp_idle: Duration,
    udp_new_per_second: u32,
    udp_flows_per_network: usize,
    route_connections: u32,
    tls_gate: Arc<Mutex<Gate>>,
    plain_gate: Arc<Mutex<Gate>>,
    stream_gate: Arc<Mutex<Gate>>,
    counts: Mutex<HashMap<String, Counts>>,
    started: Instant,
    table: crate::withdrawal::Table,
}

impl<H: Hub> Proxy<H> {
    /// A proxy with no name until the first [`Proxy::refresh`].
    ///
    /// # Errors
    /// When the TLS library has no safe default.
    pub fn new(hub: H, settings: &Settings) -> Result<Self, rustls::Error> {
        let (config, _) = crate::tls::server_config(&wire::Table::default())?;
        Ok(Self {
            hub,
            door: settings.door,
            door_addresses: settings.door_addresses.clone(),
            private: settings.private.clone(),
            places: Places {
                public: settings.listen.ip(),
                private: settings.private.as_ref().map(|private| private.address),
                door: settings.door,
            },
            read: Mutex::default(),
            tls: RwLock::new(config),
            names: RwLock::default(),
            challenges: RwLock::default(),
            wanted_streams: Mutex::default(),
            listeners: Listeners::default(),
            limiter: Mutex::new(Limiter::new(settings.limits)),
            timeouts: settings.timeouts,
            udp_flows: settings.udp_flows,
            udp_idle: settings.udp_idle,
            udp_new_per_second: settings.udp_new_per_second,
            udp_flows_per_network: settings.udp_flows_per_network,
            route_connections: settings.limits.connections,
            tls_gate: Arc::new(Mutex::new(Gate::new(settings.tls_caps))),
            plain_gate: Arc::new(Mutex::new(Gate::new(settings.plain_caps))),
            stream_gate: Arc::new(Mutex::new(Gate::new(settings.tls_caps))),
            counts: Mutex::default(),
            started: Instant::now(),
            table: crate::withdrawal::Table::default(),
        })
    }

    /// Reads the table of the hub again. A table that did not change leaves everything as it is:
    /// no certificate is read again, and no open connection wakes.
    ///
    /// # Errors
    /// When the hub does not answer, or the TLS library refuses.
    pub async fn refresh(&self) -> Result<Refreshed, Box<dyn std::error::Error + Send + Sync>> {
        let table = self.hub.table().await?;
        if let Some(read) = &*self.read.lock().unwrap_or_else(PoisonError::into_inner)
            && read.table == table
        {
            return Ok(Refreshed {
                changed: false,
                ..read.refreshed.clone()
            });
        }
        let (config, left_out) = crate::tls::server_config(&table)?;
        let names: HashMap<String, Entry> = table
            .names
            .iter()
            .filter(|named| !left_out.contains(&named.name))
            .map(|named| {
                let entry = Entry {
                    application: named.application,
                    reach: named.reach,
                    redirect_to: named.redirect_to.clone(),
                };
                (named.name.clone(), entry)
            })
            .collect();
        let challenges = table
            .challenges
            .iter()
            .map(|challenge| (challenge.token.clone(), challenge.key_authorization.clone()))
            .collect();
        let refreshed = Refreshed {
            serving: names.len(),
            left_out,
            changed: true,
        };
        *self.tls.write().unwrap_or_else(PoisonError::into_inner) = config;
        *self.names.write().unwrap_or_else(PoisonError::into_inner) = names;
        *self
            .challenges
            .write()
            .unwrap_or_else(PoisonError::into_inner) = challenges;
        self.wanted_streams
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone_from(&table.streams);
        *self.read.lock().unwrap_or_else(PoisonError::into_inner) = Some(Read {
            table,
            refreshed: refreshed.clone(),
        });
        self.table.read_again();
        Ok(refreshed)
    }

    /// Opens and stops the listeners of the streams as the last [`Proxy::refresh`] read them.
    pub async fn keep_streams(self: &Arc<Self>) {
        let wanted = self
            .wanted_streams
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        self.listeners.keep(self, self.places, wanted).await;
    }

    /// Gives the hub what was counted since the last report.
    pub async fn report(&self) {
        let counts =
            std::mem::take(&mut *self.counts.lock().unwrap_or_else(PoisonError::into_inner));
        for (name, counts) in counts {
            if let Err(error) = self.hub.count(&name, counts).await {
                tracing::warn!(error = %error, "the hub did not take the counts");
            }
        }
    }

    pub(crate) const fn hub(&self) -> &H {
        &self.hub
    }

    pub(crate) const fn timeouts(&self) -> Timeouts {
        self.timeouts
    }

    pub(crate) const fn stream_gate(&self) -> &Arc<Mutex<Gate>> {
        &self.stream_gate
    }

    pub(crate) const fn udp_flows(&self) -> usize {
        self.udp_flows
    }

    pub(crate) const fn udp_idle(&self) -> Duration {
        self.udp_idle
    }

    pub(crate) const fn udp_new_per_second(&self) -> u32 {
        self.udp_new_per_second
    }

    pub(crate) const fn udp_flows_per_network(&self) -> usize {
        self.udp_flows_per_network
    }

    pub(crate) const fn route_connections(&self) -> u32 {
        self.route_connections
    }

    /// Returns when the route `name` no longer serves as `entry` after a read of the table.
    pub(crate) async fn withdrawn(&self, name: &str, entry: &Entry) {
        self.table
            .until_withdrawn(|| self.entry(name).as_ref() == Some(entry))
            .await;
    }

    /// Returns when the stream `stream` is no longer in the table after a read of it.
    pub(crate) async fn stream_withdrawn(&self, stream: &StreamRoute) {
        self.table
            .until_withdrawn(|| {
                self.wanted_streams
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .contains(stream)
            })
            .await;
    }

    pub(crate) fn entry(&self, name: &str) -> Option<Entry> {
        let names = self.names.read().unwrap_or_else(PoisonError::into_inner);
        names.get(name).cloned()
    }

    pub(crate) fn reaches(&self, reach: Reach, client: IpAddr) -> bool {
        match (reach, &self.private) {
            (Reach::Public, _) => true,
            (Reach::Private, Some(private)) => private
                .networks
                .iter()
                .any(|network| network.contains(client)),
            (Reach::Private, None) => false,
        }
    }

    pub(crate) fn admit(&self, name: &str) -> bool {
        let admitted = self
            .limiter
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .admit(name, self.now_ms());
        if admitted.is_err() {
            self.add(name, |counts| counts.refused += 1);
        }
        admitted.is_ok()
    }

    pub(crate) fn release(&self, name: &str) {
        self.limiter
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .release(name);
    }

    pub(crate) fn moved(&self, name: &str, bytes_in: u64, bytes_out: u64) {
        self.add(name, |counts| {
            counts.requests += 1;
            counts.bytes_in += bytes_in;
            counts.bytes_out += bytes_out;
        });
        self.limiter
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .add_bytes(name, bytes_in + bytes_out, self.now_ms());
    }

    fn now_ms(&self) -> u64 {
        u64::try_from(self.started.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    fn add(&self, name: &str, change: impl FnOnce(&mut Counts)) {
        let mut counts = self.counts.lock().unwrap_or_else(PoisonError::into_inner);
        change(counts.entry(name.to_owned()).or_default());
    }

    async fn client(&self, stream: &mut TcpStream, peer: IpAddr) -> Option<IpAddr> {
        if !self.door {
            return Some(peer);
        }
        if !door_header::from_door(peer, &self.door_addresses) {
            return None;
        }
        timeout(self.timeouts.handshake, client_of_door(stream))
            .await
            .ok()
            .flatten()
    }
}

async fn client_of_door(stream: &mut TcpStream) -> Option<IpAddr> {
    let mut line = Vec::with_capacity(door_header::HEADER_MAX);
    while line.len() < door_header::HEADER_MAX {
        let byte = stream.read_u8().await.ok()?;
        if byte == b'\n' {
            let text = std::str::from_utf8(&line).ok()?;
            return door_header::client(text.strip_suffix('\r')?);
        }
        line.push(byte);
    }
    None
}
