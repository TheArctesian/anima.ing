//! A provider that answers from a list and keeps what it was asked.

use std::sync::Mutex;

use async_trait::async_trait;
use chrono::{DateTime, TimeZone as _, Utc};
use serde_json::Value;
use zeroize::Zeroizing;

use crate::{Answer, Call, Caller, Credentials, FirstBoot, Method, Order, Unreachable};

/// The answer to each call whose method and address, from the host on, are these.
type Route = (Method, String, u16, String);

#[derive(Default)]
pub struct Fake {
    routes: Vec<Route>,
    pub asked: Mutex<Vec<Asked>>,
}

#[derive(Clone, Debug)]
pub struct Asked {
    pub method: Method,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
    pub pinned: bool,
}

impl Asked {
    pub fn header(&self, name: &str) -> &str {
        let found = self.headers.iter().find(|(key, _)| key == name);
        found.map_or("", |(_, value)| value)
    }

    pub fn json(&self) -> Value {
        serde_json::from_str(&self.body).expect("a JSON body")
    }
}

impl Fake {
    /// `url` is the whole address. The answers of one route are given in turn; the last one stays.
    pub fn on(mut self, method: Method, url: &str, (status, body): (u16, &str)) -> Self {
        self.routes
            .push((method, url.to_owned(), status, body.to_owned()));
        self
    }

    pub fn asked(&self) -> Vec<Asked> {
        self.asked.lock().expect("the list").clone()
    }

    /// The one call with `method`.
    pub fn only(&self, method: Method) -> Asked {
        let mut found = self.asked().into_iter().filter(|one| one.method == method);
        let first = found.next().expect("a call");
        assert!(found.next().is_none(), "more than one call");
        first
    }
}

#[async_trait]
impl Caller for Fake {
    async fn send(&self, call: Call) -> Result<Answer, Unreachable> {
        let mut asked = self.asked.lock().expect("the list");
        let before = (asked.iter())
            .filter(|one| one.method == call.method && one.url == call.url)
            .count();
        asked.push(Asked {
            method: call.method,
            url: call.url.clone(),
            headers: (call.headers.iter())
                .map(|(name, value)| ((*name).to_owned(), value.to_string()))
                .collect(),
            body: (call.body.as_ref())
                .map_or_default(|body| String::from_utf8_lossy(body).into_owned()),
            pinned: call.pinned.is_some(),
        });
        let answers: Vec<&Route> = (self.routes.iter())
            .filter(|route| route.0 == call.method && route.1 == call.url)
            .collect();
        let route = answers.get(before).or(answers.last()).ok_or(Unreachable)?;
        Ok(Answer {
            status: route.2,
            body: route.3.clone().into_bytes(),
        })
    }

    fn now(&self) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 23, 9, 30, 0).unwrap()
    }
}

pub fn credentials(values: &[(&str, &str)]) -> Credentials {
    Credentials::new(
        values
            .iter()
            .map(|(key, value)| ((*key).to_owned(), Zeroizing::new((*value).to_owned()))),
    )
}

pub fn order(location: &str, server_type: &str, image: &str) -> Order {
    Order {
        name: "web-1".to_owned(),
        location: location.to_owned(),
        server_type: server_type.to_owned(),
        image: image.to_owned(),
        ssh_keys: vec!["7".to_owned()],
        size: None,
    }
}

pub fn boot() -> FirstBoot {
    FirstBoot {
        user_data: Zeroizing::new("#cloud-config\nruncmd: []\n".to_owned()),
    }
}
