//! The proxy follows the table of the hub (HOST-046): a change serves soon after the hub has it, and a table that
//! stays the same costs little. The clock of these tests is paused, so it runs only while every task waits.

use std::{
    collections::BTreeMap,
    io,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::Duration,
};

use tokio::{
    io::DuplexStream,
    time::{Instant, sleep, timeout},
};
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::{
    hub::Hub,
    serve::{
        Proxy,
        follow::{follow, pause_after},
    },
    settings,
    wire::{Counts, Dial, Named, Reach, Table, WireError},
};

const NAME: &str = "photos.example.com";
/// Within this time a change of the hub's table is in force at the proxy.
const SOON: Duration = Duration::from_secs(2);

/// A hub that shows one name while `shown`, and does not answer while `away`.
struct OneName {
    certificate: (String, String),
    shown: AtomicBool,
    away: AtomicBool,
    reads: AtomicUsize,
    counted: Mutex<Vec<Counts>>,
}

#[expect(
    clippy::unused_async_trait_impl,
    reason = "the trait gives each answer as a future; the double answers at once"
)]
impl Hub for OneName {
    type Stream = DuplexStream;

    async fn table(&self) -> Result<Table, WireError> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        if self.away.load(Ordering::SeqCst) {
            return Err(WireError::Malformed);
        }
        let named = Named {
            name: NAME.to_owned(),
            application: Uuid::nil(),
            chain_pem: self.certificate.0.clone(),
            key_pem: Zeroizing::new(self.certificate.1.clone()),
            reach: Reach::Public,
            redirect_to: None,
        };
        let shown = self.shown.load(Ordering::SeqCst);
        Ok(Table {
            names: shown.then_some(named).into_iter().collect(),
            ..Table::default()
        })
    }

    async fn connect(&self, _dial: Dial) -> io::Result<DuplexStream> {
        Err(io::ErrorKind::NotConnected.into())
    }

    async fn count(&self, _name: &str, counts: Counts) -> Result<(), WireError> {
        self.counted.lock().unwrap().push(counts);
        Ok(())
    }
}

fn proxy(shown: bool) -> Arc<Proxy<OneName>> {
    let key = rcgen::KeyPair::generate().unwrap();
    let params = rcgen::CertificateParams::new(vec![NAME.to_owned()]).unwrap();
    let hub = OneName {
        certificate: (params.self_signed(&key).unwrap().pem(), key.serialize_pem()),
        shown: AtomicBool::new(shown),
        away: AtomicBool::new(false),
        reads: AtomicUsize::new(0),
        counted: Mutex::default(),
    };
    let env: BTreeMap<String, String> = [
        ("ANIMA_ROUTE_PROXY_LISTEN", "127.0.0.1:443"),
        ("ANIMA_ROUTE_PROXY_HUB_SOCKET", "/run/anima/routes.sock"),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_owned(), value.to_owned()))
    .collect();
    let settings = settings::from_env(&env).unwrap().unwrap();
    Arc::new(Proxy::new(hub, &settings).unwrap())
}

#[tokio::test(start_paused = true)]
async fn host_046_a_new_name_serves_and_a_withdrawn_one_ends_soon_after_the_hub_has_it() {
    let proxy = proxy(false);
    let following = tokio::spawn(follow(Arc::clone(&proxy)));
    sleep(Duration::from_secs(90)).await;
    assert_eq!(proxy.entry(NAME), None);

    proxy.hub().shown.store(true, Ordering::SeqCst);
    sleep(SOON).await;
    let entry = proxy.entry(NAME).expect("the new name serves");

    let open = proxy.withdrawn(NAME, &entry);
    tokio::pin!(open);
    assert!(
        timeout(Duration::from_secs(90), &mut open).await.is_err(),
        "an open connection stays while its name serves"
    );
    proxy.hub().shown.store(false, Ordering::SeqCst);
    timeout(SOON, open)
        .await
        .expect("an open connection ends with its name");
    assert_eq!(proxy.entry(NAME), None);
    following.abort();
}

#[tokio::test(start_paused = true)]
async fn host_046_a_hub_that_is_away_leaves_the_names_and_is_asked_less_often() {
    let proxy = proxy(true);
    let following = tokio::spawn(follow(Arc::clone(&proxy)));
    sleep(SOON).await;
    proxy.hub().away.store(true, Ordering::SeqCst);
    sleep(SOON).await;
    let before = proxy.hub().reads.load(Ordering::SeqCst);
    sleep(Duration::from_secs(60)).await;
    let asked = proxy.hub().reads.load(Ordering::SeqCst) - before;
    assert!((1..=7).contains(&asked), "{asked} reads in a minute");
    assert!(proxy.entry(NAME).is_some(), "the last table still serves");

    proxy.hub().shown.store(false, Ordering::SeqCst);
    proxy.hub().away.store(false, Ordering::SeqCst);
    sleep(Duration::from_secs(12)).await;
    assert_eq!(proxy.entry(NAME), None, "the hub is followed again");
    following.abort();
}

#[tokio::test(start_paused = true)]
async fn host_046_the_hub_gets_the_counts_once_a_minute() {
    let proxy = proxy(true);
    let following = tokio::spawn(follow(Arc::clone(&proxy)));
    let from = Instant::now();
    while from.elapsed() < Duration::from_secs(185) {
        proxy.moved(NAME, 1, 2);
        sleep(Duration::from_secs(1)).await;
    }
    let counted = proxy.hub().counted.lock().unwrap().clone();
    assert_eq!(
        counted.len(),
        4,
        "at the start and each minute: {counted:?}"
    );
    assert!(counted[1..].iter().all(|counts| counts.requests == 60));
    following.abort();
}

#[tokio::test]
async fn host_046_only_a_different_table_is_a_change() {
    let proxy = proxy(true);
    let first = proxy.refresh().await.unwrap();
    assert!(first.changed);
    let again = proxy.refresh().await.unwrap();
    assert!(!again.changed);
    assert_eq!((again.serving, first.serving), (1, 1));
    assert!(proxy.entry(NAME).is_some());
    proxy.hub().shown.store(false, Ordering::SeqCst);
    let without = proxy.refresh().await.unwrap();
    assert_eq!((without.changed, without.serving), (true, 0));
}

#[test]
fn host_046_a_long_table_is_read_less_often() {
    let pauses = [0, 1, 100, 60_000].map(|ms| pause_after(Duration::from_millis(ms)));
    assert_eq!(pauses, [1, 1, 5, 60].map(Duration::from_secs));
}
