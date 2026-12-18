//! Two requesters for the H173 model tests: real Hub keys whose confirmed manual ingress
//! covers `example.test` and `apps.example.test`, two zones that overlap.

use axum::Router;
use uuid::Uuid;

use super::{
    Hub, PUBLIC, PgPool, Value, agent_key, browser_token, cookie, fixture_app, json, ledger::Draft,
    read, selected, set_operator, start,
};

pub(super) const GIT: &str = "git.apps.example.test";
pub(super) const MEDIA: &str = "media.apps.example.test";
pub(super) const DOCS: &str = "docs.apps.example.test";

pub(super) struct Requester {
    pub id: Uuid,
    pub key: String,
    pub connection: Value,
    pub connection_id: Uuid,
    /// The digest of the requester's own reviewed wildcard preview.
    pub snapshot: String,
}

impl Requester {
    pub fn draft<'a>(&'a self, name: &'a str, attempt: Uuid) -> Draft<'a> {
        Draft {
            attempt,
            requester: self.id,
            connection: self.connection_id,
            name,
            snapshot: &self.snapshot,
        }
    }
}

/// Two keys with confirmed manual ingress: `example.test`, and `apps.example.test` inside it.
pub(super) struct Requesters {
    hub: Hub,
    login: String,
    app: Router,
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
    let mut made = Vec::new();
    for (name, zone) in [("parent", "example.test"), ("child", "apps.example.test")] {
        let (id, key) = agent_key(&hub, &login, name, true).await;
        let connection = selected(&app, &headers, &key, zone).await;
        let preview = read(&app, &key, &connection, 1).await;
        made.push(Requester {
            id: id.parse().unwrap(),
            key,
            connection_id: connection.as_str().unwrap().parse().unwrap(),
            connection,
            snapshot: preview["data"]["hostingDomainWildcardPreview"]["digest"]
                .as_str()
                .unwrap()
                .to_owned(),
        });
    }
    let child = made.pop().unwrap();
    let parent = made.pop().unwrap();
    Requesters {
        hub,
        login,
        app,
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
