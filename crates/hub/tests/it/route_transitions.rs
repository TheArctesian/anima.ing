//! H183: the transitions of a route that H109 to H114 leave open
//! (docs/research/hosting/h183-route-transitions.md). Each test runs the routes code of the hub
//! against a throwaway PostgreSQL with the devices fixture, whose hosts are literal addresses, so
//! no test resolves a name. The DNS proof and the issuer are doubles. As in the tests of the
//! routes domain, SQL sets the hub's record of the application (task H6) and, where a test says
//! so, the consent at the machine. Nothing here serves: no door, no proxy and no listener.

mod references;
mod replacement;

use std::net::{IpAddr, SocketAddr};

use anima_hub::{
    fleet::{
        credentials::{Secret, Vault},
        targets::AddressPolicy,
    },
    ids::{ApplicationId, DeviceId},
    work::routes::{
        self, NewRoute, Ordering, Route, Settings,
        certificates::{IssueError, Issued, Issuer},
        kinds::{Access, Kind, Shape, StreamRules},
        names::{NameRules, RouteName},
        proof::{Caa, LookupFailed, ProofRule, Resolver, record_value},
    },
};
use async_trait::async_trait;
use chrono::{DateTime, TimeDelta, Utc};
use sqlx::PgPool;

const HUB: &str = "hub.anima.ing";
/// `docker-host` of the devices fixture, at `10.10.0.21`.
const DOCKER_HOST: &str = "0190a000-0000-7000-8002-000000000002";
/// `ollama` of the devices fixture, at `10.10.0.30`.
const OLLAMA: &str = "0190a000-0000-7000-8002-000000000003";
/// The application whose route the tests replace.
const PHOTOS: &str = "0190a000-0000-7000-8009-000000000183";
/// A second application, with a route of its own.
const BLOG: &str = "0190a000-0000-7000-8009-000000000184";

fn now() -> DateTime<Utc> {
    "2026-12-18T09:00:00Z".parse().unwrap()
}

fn settings() -> Settings {
    Settings {
        names: NameRules {
            hub: HUB.to_owned(),
            cookie_domains: vec!["anima.ing".to_owned()],
        },
        proof: ProofRule::Token {
            hub: HUB.to_owned(),
        },
        policy: AddressPolicy::default(),
        hub_listeners: vec!["10.10.0.99:8443".parse().unwrap()],
        streams: StreamRules {
            hosted: false,
            ports: Some(20_000..=20_999),
            hub_ports: vec![8443],
        },
    }
}

fn web(access: Access, port: i64) -> Shape {
    Shape {
        kind: Kind::Web,
        access,
        port: Some(port),
        listen_port: None,
        protocol: None,
        redirect_to: None,
    }
}

fn redirect(access: Access, to: &str) -> Shape {
    Shape {
        kind: Kind::Redirect,
        access,
        port: None,
        listen_port: None,
        protocol: None,
        redirect_to: Some(to.to_owned()),
    }
}

/// A private TCP stream from `listen_port` of the hub to `port`.
fn stream(listen_port: i64, port: i64) -> Shape {
    Shape {
        kind: Kind::TcpStream,
        access: Access::Private,
        port: Some(port),
        listen_port: Some(listen_port),
        protocol: None,
        redirect_to: None,
    }
}

fn route(name: &str, (application, device): (&str, &str), shape: Shape) -> NewRoute {
    NewRoute {
        name: name.to_owned(),
        application: application.parse().unwrap(),
        device: device.parse().unwrap(),
        shape,
    }
}

async fn add(pool: &PgPool, new: &NewRoute) -> Result<Route, routes::Error> {
    let mut conn = pool.acquire().await.unwrap();
    let added = routes::add((pool, &settings()), &mut conn, new, now()).await?;
    Ok(added.route)
}

/// A DNS that holds the proof record of each route it was made from, and nothing else.
struct ProofRecords(Vec<(String, String)>);

#[async_trait]
impl Resolver for ProofRecords {
    async fn txt(&self, name: &str) -> Result<Vec<String>, LookupFailed> {
        Ok(self
            .0
            .iter()
            .filter(|(record, _)| record == name)
            .map(|(_, value)| value.clone())
            .collect())
    }

    async fn addresses(&self, _name: &str) -> Result<Vec<IpAddr>, LookupFailed> {
        Ok(Vec::new())
    }

    async fn caa(&self, _name: &str) -> Result<Vec<Caa>, LookupFailed> {
        Ok(Vec::new())
    }

    async fn cname(&self, _name: &str) -> Result<Option<String>, LookupFailed> {
        Ok(None)
    }
}

/// An issuer that gives one fixed certificate for 90 days.
struct FixedIssuer;

#[async_trait]
impl Issuer for FixedIssuer {
    async fn issue(&self, _name: &RouteName) -> Result<Issued, IssueError> {
        Ok(Issued {
            chain_pem: "-----BEGIN CERTIFICATE-----\nchain\n-----END CERTIFICATE-----\n".to_owned(),
            key_pem: Secret::new(b"not a real key".to_vec()),
            not_after: now() + TimeDelta::days(90),
        })
    }
}

/// Marks each route recorded (the double of task H6) and, when `consent`, consented one minute
/// ago (the double of a claim), then runs one round of the hub: the proof of each name is
/// published, so each name is proven and each web name gets its certificate.
async fn serve_all(pool: &PgPool, vault: &Vault, consent: bool) {
    sqlx::query(
        "update routes.route set application_recorded = true,
             machine_consent = $1, machine_consent_at = case when $1 then $2::timestamptz end",
    )
    .bind(consent)
    .bind(now() - TimeDelta::minutes(1))
    .execute(pool)
    .await
    .unwrap();
    let records = routes::list(pool, None)
        .await
        .unwrap()
        .iter()
        .map(|route| {
            let record = format!("_anima.{}", route.name);
            (record, record_value(HUB, &route.token))
        })
        .collect();
    let ordering = Ordering {
        db: pool,
        vault,
        resolver: &ProofRecords(records),
        issuer: &FixedIssuer,
    };
    routes::round(ordering, &settings(), now()).await.unwrap();
}

/// One name that the proxy would get, without its key.
type Named = (String, Access, Option<String>, ApplicationId);

/// What the hub keeps and what it would give the proxy and the door at `now`.
#[derive(Debug, PartialEq)]
struct Serving {
    routes: Vec<Route>,
    names: Vec<Named>,
    streams: Vec<Route>,
    targets: Vec<Option<(DeviceId, SocketAddr, Kind)>>,
}

async fn serving(pool: &PgPool, vault: &Vault) -> Serving {
    let routes = routes::list(pool, None).await.unwrap();
    let names = routes::served(pool, vault, now())
        .await
        .unwrap()
        .into_iter()
        .map(|served| {
            let name = served.name.to_string();
            (name, served.access, served.redirect_to, served.application)
        })
        .collect();
    let mut targets = Vec::new();
    for route in &routes {
        let target = routes::target_of(pool, route.application, route.name.as_str(), now()).await;
        targets.push(target.ok());
    }
    Serving {
        streams: routes::served_streams(pool, now()).await.unwrap(),
        routes,
        names,
        targets,
    }
}
