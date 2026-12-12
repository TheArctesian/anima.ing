//! H111: an older direct or scheduled read cannot overwrite newer route proof.

use async_trait::async_trait;
use tokio::sync::Notify;

use super::support::{FakeDns, HUB, new_route, now, settings};
use crate::work::routes::{
    self, Error,
    proof::{Caa, LookupFailed, Proof, Resolver, record_value},
};

#[derive(Default)]
struct DelayedDns {
    started: Notify,
    release: Notify,
}

#[async_trait]
impl Resolver for DelayedDns {
    async fn txt(&self, _: &str) -> Result<Vec<String>, LookupFailed> {
        self.started.notify_one();
        self.release.notified().await;
        Ok(Vec::new())
    }

    async fn addresses(&self, _: &str) -> Result<Vec<std::net::IpAddr>, LookupFailed> {
        panic!("this route uses its Hub-bound TXT challenge");
    }

    async fn caa(&self, _: &str) -> Result<Vec<Caa>, LookupFailed> {
        panic!("proof does not order a certificate");
    }

    async fn cname(&self, _: &str) -> Result<Option<String>, LookupFailed> {
        panic!("proof does not chase aliases");
    }
}

db_test! {
    async fn h111_drops_the_result_of_a_superseded_proof_observation(pool: PgPool) {
        let settings = settings();
        let mut first = pool.acquire().await.unwrap();
        let route = routes::add(
            (&pool, &settings), &mut first, &new_route("photos.example.com", 3000), now(),
        ).await.unwrap().route;
        let delayed = DelayedDns::default();
        let old = routes::check(&mut first, (&delayed, &settings), route.id, now());
        let newer = async {
            delayed.started.notified().await;
            let dns = FakeDns::default();
            dns.set_txt("_anima.photos.example.com", &[record_value(HUB, &route.token)]);
            let mut second = pool.acquire().await.unwrap();
            let accepted = routes::check(&mut second, (&dns, &settings), route.id, now()).await;
            delayed.release.notify_one();
            accepted.unwrap()
        };
        let (superseded, accepted) = tokio::join!(old, newer);
        assert!(matches!(superseded, Err(Error::ProofSuperseded)));
        assert_eq!((accepted.proof, accepted.failed_reads, accepted.proof_generation),
            (Proof::Proven, 0, 1));
        assert_eq!(routes::get(&pool, route.id).await.unwrap(), accepted);
    }
}
