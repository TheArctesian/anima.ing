//! The doubles of the flow: an authority that walks through the states it is given, a zone that
//! writes its records into a double of DNS, that double behind a shared handle, and the records
//! that wait for removal in memory (shared, so a second flow on it is the hub after a restart).

use std::{
    collections::VecDeque,
    net::IpAddr,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU32, Ordering},
    },
    time::Duration,
};

use async_trait::async_trait;
use chrono::TimeDelta;

use crate::{
    fleet::credentials::Secret,
    work::routes::{
        certificates::{
            IssueError,
            acme::{Acme, Authority, ChallengeZone, Downloaded, Order, OrderState, Polling, Waits},
            dns01::{DnsZone, Placement, RecordId, ZoneError},
            removals::PendingRemovals,
        },
        names::RouteName,
        proof::{Caa, LookupFailed, Resolver},
        tests::support::{FakeDns, KEY_PEM, now},
    },
};

pub(crate) const KEY_AUTHORIZATION: &str = "token-of-the-challenge.thumbprint-of-the-key";

/// An authority that walks through `states`, one for each read, then answers `then`.
pub(crate) struct FakeAuthority {
    states: Mutex<VecDeque<OrderState>>,
    pub then: OrderState,
    pub valid_for: TimeDelta,
    pub refuse_download: bool,
    /// The calls in order, and whether DNS showed the record at `answered`.
    pub calls: Mutex<Vec<&'static str>>,
}

impl FakeAuthority {
    pub(crate) fn new(states: &[OrderState]) -> Self {
        Self {
            states: Mutex::new(states.iter().copied().collect()),
            then: OrderState::Pending,
            valid_for: TimeDelta::days(90),
            refuse_download: false,
            calls: Mutex::new(Vec::new()),
        }
    }

    pub(crate) fn calls(&self) -> Vec<&'static str> {
        self.calls.lock().unwrap().clone()
    }

    fn call(&self, name: &'static str) {
        self.calls.lock().unwrap().push(name);
    }
}

#[async_trait]
impl Authority for FakeAuthority {
    async fn order(&self, _name: &RouteName) -> Result<Order, IssueError> {
        self.call("order");
        Ok(Order {
            url: "https://acme.test/order/1".to_owned(),
            challenge: "https://acme.test/challenge/1".to_owned(),
            finalize: "https://acme.test/finalize/1".to_owned(),
            key_authorization: KEY_AUTHORIZATION.to_owned(),
        })
    }

    async fn answered(&self, _order: &Order) -> Result<(), IssueError> {
        self.call("answered");
        Ok(())
    }

    async fn state(&self, _order: &Order) -> Result<OrderState, IssueError> {
        let next = self.states.lock().unwrap().pop_front();
        Ok(next.unwrap_or(self.then))
    }

    async fn finalise(&self, _order: &Order, _name: &RouteName) -> Result<Secret, IssueError> {
        self.call("finalise");
        Ok(Secret::new(KEY_PEM.as_bytes().to_vec()))
    }

    async fn download(
        &self,
        _order: &Order,
        _name: &RouteName,
        _key: &Secret,
    ) -> Result<Downloaded, IssueError> {
        if self.refuse_download {
            return Err(IssueError::Unavailable);
        }
        Ok(Downloaded {
            chain_pem: "-----BEGIN CERTIFICATE-----\nchain\n-----END CERTIFICATE-----\n".to_owned(),
            not_after: now() + self.valid_for,
        })
    }
}

/// The zone of the challenges of the delegated tests.
pub(crate) const CHALLENGE_ZONE: &str = "hub-7.acme.example.net";

/// A zone of `example.com` (or of [`CHALLENGE_ZONE`]) that writes into a double of DNS, when
/// `shows` is on.
pub(crate) struct FakeZone {
    pub dns: Arc<FakeDns>,
    pub domain: &'static str,
    pub shows: bool,
    pub refuse_put: bool,
    /// Writes the record but gives no answer, as a write whose answer did not arrive.
    pub unanswered_put: bool,
    /// The removals that fail before one succeeds.
    pub failing_removals: AtomicU32,
    pub written: Mutex<Vec<(String, String)>>,
    pub removed: Mutex<Vec<String>>,
}

impl FakeZone {
    pub(crate) fn new(dns: &Arc<FakeDns>) -> Arc<Self> {
        Self::with(dns, (true, false))
    }

    /// The zone of the challenges, which holds nothing else.
    pub(crate) fn of_challenges(dns: &Arc<FakeDns>) -> Arc<Self> {
        let mut zone = Self::bare(dns, (true, false));
        zone.domain = CHALLENGE_ZONE;
        Arc::new(zone)
    }

    /// A zone that writes each record but never answers the write.
    pub(crate) fn unanswered(dns: &Arc<FakeDns>) -> Arc<Self> {
        let mut zone = Self::bare(dns, (true, false));
        zone.unanswered_put = true;
        Arc::new(zone)
    }

    /// A zone whose records DNS never shows.
    pub(crate) fn hidden(dns: &Arc<FakeDns>) -> Arc<Self> {
        Self::with(dns, (false, false))
    }

    /// A zone that refuses each record.
    pub(crate) fn refusing(dns: &Arc<FakeDns>) -> Arc<Self> {
        Self::with(dns, (true, true))
    }

    fn with(dns: &Arc<FakeDns>, shape: (bool, bool)) -> Arc<Self> {
        Arc::new(Self::bare(dns, shape))
    }

    fn bare(dns: &Arc<FakeDns>, (shows, refuse_put): (bool, bool)) -> Self {
        Self {
            dns: Arc::clone(dns),
            domain: "example.com",
            shows,
            refuse_put,
            unanswered_put: false,
            failing_removals: AtomicU32::new(0),
            written: Mutex::new(Vec::new()),
            removed: Mutex::new(Vec::new()),
        }
    }

    pub(crate) fn written(&self) -> Vec<(String, String)> {
        self.written.lock().unwrap().clone()
    }

    pub(crate) fn removed(&self) -> Vec<String> {
        self.removed.lock().unwrap().clone()
    }
}

#[async_trait]
impl DnsZone for Arc<FakeZone> {
    fn domain(&self) -> &'static str {
        self.domain
    }

    async fn put_txt(&self, name: &str, value: &str) -> Result<RecordId, ZoneError> {
        if self.refuse_put {
            return Err(ZoneError::Refused);
        }
        let mut written = self.written.lock().unwrap();
        written.push((name.to_owned(), value.to_owned()));
        if self.shows {
            self.dns.set_txt(name, &[value.to_owned()]);
        }
        if self.unanswered_put {
            return Err(ZoneError::Unavailable);
        }
        Ok(record_id(written.len()))
    }

    async fn remove(&self, record: &RecordId) -> Result<(), ZoneError> {
        let failing = self.failing_removals.load(Ordering::SeqCst);
        if failing > 0 {
            self.failing_removals.store(failing - 1, Ordering::SeqCst);
            return Err(ZoneError::Unavailable);
        }
        self.removed
            .lock()
            .unwrap()
            .push(record.as_str().to_owned());
        Ok(())
    }

    async fn find_txt(&self, name: &str, value: &str) -> Result<Vec<RecordId>, ZoneError> {
        let removed = self.removed();
        let written = self.written();
        Ok((1..=written.len())
            .filter(|at| written[at - 1] == (name.to_owned(), value.to_owned()))
            .map(record_id)
            .filter(|id| !removed.contains(&id.as_str().to_owned()))
            .collect())
    }
}

/// The identifier of the record written as number `at`, from 1.
fn record_id(at: usize) -> RecordId {
    RecordId::parse(&format!("{at:032x}")).unwrap()
}

/// The records that wait for removal, as the table of the hub keeps them.
#[derive(Default)]
pub(crate) struct MemoryRemovals(Mutex<Vec<RecordId>>);

impl MemoryRemovals {
    pub(crate) fn count(&self) -> usize {
        self.0.lock().unwrap().len()
    }
}

#[async_trait]
impl PendingRemovals for Arc<MemoryRemovals> {
    async fn waiting(&self) -> Result<Vec<RecordId>, IssueError> {
        Ok(self.0.lock().unwrap().clone())
    }

    async fn keep(&self, record: &RecordId) -> Result<(), IssueError> {
        let mut kept = self.0.lock().unwrap();
        if !kept.contains(record) {
            kept.push(record.clone());
        }
        Ok(())
    }

    async fn forget(&self, record: &RecordId) -> Result<(), IssueError> {
        self.0.lock().unwrap().retain(|kept| kept != record);
        Ok(())
    }
}

/// The double of DNS, shared by the zone that writes and the flow that reads.
pub(crate) struct SharedDns(pub Arc<FakeDns>);

#[async_trait]
impl Resolver for SharedDns {
    async fn txt(&self, name: &str) -> Result<Vec<String>, LookupFailed> {
        self.0.txt(name).await
    }

    async fn addresses(&self, name: &str) -> Result<Vec<IpAddr>, LookupFailed> {
        self.0.addresses(name).await
    }

    async fn caa(&self, name: &str) -> Result<Vec<Caa>, LookupFailed> {
        self.0.caa(name).await
    }

    async fn cname(&self, name: &str) -> Result<Option<String>, LookupFailed> {
        self.0.cname(name).await
    }
}

/// Short waits: three reads of DNS and four of the order, 5 seconds apart.
pub(crate) const WAITS: Waits = Waits {
    dns: Polling {
        tries: 3,
        pause: Duration::from_secs(5),
    },
    order: Polling {
        tries: 4,
        pause: Duration::from_secs(5),
    },
};

/// The flow with `authority` and `zone` in the zone of the names, which reads the DNS of the zone.
pub(crate) fn acme<A: Authority>(authority: A, zone: &Arc<FakeZone>) -> Acme<A> {
    let removals = Arc::new(MemoryRemovals::default());
    acme_with(authority, zone, Placement::InZone, &removals)
}

/// The flow with `authority`, `zone` at `placement`, and the records that wait in `removals`.
pub(crate) fn acme_with<A: Authority>(
    authority: A,
    zone: &Arc<FakeZone>,
    placement: Placement,
    removals: &Arc<MemoryRemovals>,
) -> Acme<A> {
    let challenges = ChallengeZone {
        zone: Box::new(Arc::clone(zone)),
        placement,
        removals: Box::new(Arc::clone(removals)),
    };
    let resolver = SharedDns(Arc::clone(&zone.dns));
    Acme::new(authority, challenges, Box::new(resolver), WAITS)
}
