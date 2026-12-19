//! Two requesters for the H173 model tests: real Hub keys whose confirmed manual ingress
//! covers `example.test` and `apps.example.test`, two zones that overlap.

use axum::Router;
use uuid::Uuid;

use super::{
    CONFIRM, Hub, PUBLIC, PgPool, Value, agent_key, browser_token, confirm_zone, confirmation,
    cookie, fixture_app, json, ledger::Draft, post, prepare, read, set_operator, start,
};

pub(super) const GIT: &str = "git.apps.example.test";
pub(super) const MEDIA: &str = "media.apps.example.test";
pub(super) const DOCS: &str = "docs.apps.example.test";

#[derive(Clone)]
pub(super) struct Requester {
    pub id: Uuid,
    pub key: String,
    pub connection: Value,
    pub connection_id: Uuid,
    /// The digest of the requester's own reviewed wildcard preview.
    pub snapshot: String,
    /// The H116 receipt of the reviewed ingress revision.
    pub ingress: Uuid,
}

impl Requester {
    pub fn draft<'a>(&'a self, name: &'a str, attempt: Uuid) -> Draft<'a> {
        Draft {
            attempt,
            requester: self.id,
            connection: self.connection_id,
            name,
            snapshot: &self.snapshot,
            ingress: self.ingress,
        }
    }
}

/// The operator's signed-in browser, which confirms ingress revisions.
struct Browser<'a> {
    app: &'a Router,
    cookie: &'a str,
}

impl Browser<'_> {
    /// Confirms the next ingress revision and returns its H116 receipt and H117 preview digest.
    async fn confirm(
        &self,
        key: &str,
        connection: &Value,
        expected: Option<i32>,
    ) -> (Uuid, String) {
        let headers = [("origin", PUBLIC), ("cookie", self.cookie)];
        let proposal = prepare(self.app, key, connection, expected).await;
        let confirmed = post(self.app, &headers, CONFIRM, confirmation(&proposal))
            .await
            .json();
        let receipt = &confirmed["data"]["selectHostingDomainIngress"];
        let revision = expected.unwrap_or(0) + 1;
        assert_eq!(receipt["revision"], revision, "{confirmed}");
        let preview = read(self.app, key, connection, revision).await;
        let digest = &preview["data"]["hostingDomainWildcardPreview"]["digest"];
        (
            receipt["id"].as_str().unwrap().parse().unwrap(),
            digest.as_str().unwrap().to_owned(),
        )
    }
}

/// Two keys with confirmed manual ingress: `example.test`, and `apps.example.test` inside it.
pub(super) struct Requesters {
    hub: Hub,
    login: String,
    app: Router,
    browser: String,
    pub parent: Requester,
    pub child: Requester,
}

pub(super) async fn requesters(pool: &PgPool) -> Requesters {
    set_operator(pool).await;
    let hub = Hub::new(pool, start());
    let login = hub.token().await;
    let app = fixture_app(pool, Some("8.8.8.8"), true);
    let browser = cookie(&browser_token(&app).await);
    let headers = [("origin", PUBLIC), ("cookie", browser.as_str())];
    let review = Browser {
        app: &app,
        cookie: &browser,
    };
    let mut made = Vec::new();
    for (name, zone) in [("parent", "example.test"), ("child", "apps.example.test")] {
        let (id, key) = agent_key(&hub, &login, name, true).await;
        let connection = confirm_zone(&app, &headers, &key, zone).await;
        let (ingress, snapshot) = review.confirm(&key, &connection, None).await;
        made.push(Requester {
            id: id.parse().unwrap(),
            key,
            connection_id: connection.as_str().unwrap().parse().unwrap(),
            connection,
            snapshot,
            ingress,
        });
    }
    let child = made.pop().unwrap();
    let parent = made.pop().unwrap();
    Requesters {
        hub,
        login,
        app,
        browser,
        parent,
        child,
    }
}

impl Requesters {
    /// The owners of both manual wildcard previews. Manual guidance stays available.
    pub async fn guidance(&self) -> Vec<Value> {
        let mut owners = Vec::new();
        for requester in [&self.parent, &self.child] {
            let preview = read(&self.app, &requester.key, &requester.connection, 1).await;
            owners
                .push(preview["data"]["hostingDomainWildcardPreview"]["desired"]["owner"].clone());
        }
        owners
    }

    /// The requester after the browser confirms the ingress revision after `expected`.
    pub async fn reviewed(&self, requester: &Requester, expected: i32) -> Requester {
        let review = Browser {
            app: &self.app,
            cookie: &self.browser,
        };
        let (ingress, snapshot) = review
            .confirm(&requester.key, &requester.connection, Some(expected))
            .await;
        Requester {
            snapshot,
            ingress,
            ..requester.clone()
        }
    }

    pub async fn revoke(&self, requester: &Requester) {
        let answer = self
            .hub
            .post(
                Some(&self.login),
                "mutation($id: ID!) { revokeApiKey(id: $id) }",
                json!({ "id": requester.id }),
            )
            .await;
        assert_eq!(
            answer["data"]["revokeApiKey"],
            json!(requester.id),
            "{answer}"
        );
    }
}
