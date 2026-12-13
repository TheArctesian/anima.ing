//! A synthetic worker using real enrollment, file grants and signed loopback requests.
//! Nothing here interprets the recipe, contacts Docker or starts a workload.

use anima_hub::{clock::Clock, engine::sealing_keys::hex};
use daemon_core::{
    device_key::{FileKey, HEADER, Header, NONCE_BYTES, Proof, Request, Subject},
    wire::{COMPOSE_FILE, ENVIRONMENT_FILE, KeyAlgorithm, KeyKind, KeyOffer},
};
use reqwest::{Client, StatusCode};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use uuid::Uuid;
use zeroize::Zeroizing;

use super::{RealHub, text};

pub(super) struct Worker<'a> {
    hub: Uuid,
    device: Uuid,
    origin: &'a str,
    clock: &'a dyn Clock,
    client: Client,
    key: FileKey,
    token: Zeroizing<String>,
}

impl<'a> Worker<'a> {
    pub(super) async fn enrol(
        hub: &'a RealHub,
        login: &str,
        device: &str,
        clock: &'a dyn Clock,
    ) -> Self {
        let query = "mutation($id: ID!) { enrolDaemon(deviceId: $id) { code } }";
        let data = hub.data(login, query, json!({"id":device})).await;
        let code = text(&data["enrolDaemon"], "code");
        let key = FileKey::generate().unwrap();
        let offer = KeyOffer {
            algorithm: KeyAlgorithm::Es256,
            public: key.public(),
            kind: KeyKind::File,
            proof: key.sign(&Proof::Enrol { code }.text()).unwrap(),
        };
        let client = Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap();
        let response = client
            .post(format!("{}/daemon/v1/enrol", hub.origin))
            .header("content-type", "application/json")
            .body(json!({"code":code,"key":offer}).to_string())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let enrolled: Value = serde_json::from_str(&response.text().await.unwrap()).unwrap();
        assert_eq!(enrolled["device"], device);
        Self {
            hub: text(&enrolled, "hub").parse().unwrap(),
            device: device.parse().unwrap(),
            origin: &hub.origin,
            clock,
            client,
            key,
            token: Zeroizing::new(text(&enrolled, "token").to_owned()),
        }
    }

    async fn post(&self, route: &str, value: &Value, status: StatusCode) -> Value {
        let body = value.to_string();
        let path = format!("/work/v1/{route}");
        let mut nonce = [0; NONCE_BYTES];
        getrandom::fill(&mut nonce).unwrap();
        let time = self.clock.now();
        let request = Request {
            hub: self.hub,
            device: self.device,
            method: "POST",
            path: &path,
            time,
            nonce: &Header::nonce_text(nonce),
            subject: Subject::Body(body.as_bytes()),
        };
        let signature = self.key.sign(&request.text()).unwrap();
        let header = Header::new(self.key.public().id(), time, nonce, signature).render();
        let response = self
            .client
            .post(format!("{}{path}", self.origin))
            .bearer_auth(self.token.as_str())
            .header(HEADER, header)
            .header("content-type", "application/json")
            .body(body)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), status, "{route}");
        let reply = response.text().await.unwrap();
        if reply.is_empty() {
            Value::Null
        } else {
            serde_json::from_str(&reply).unwrap()
        }
    }

    async fn files(&self, other: &Self, job: &Value) {
        assert_eq!(job["secrets"], json!([COMPOSE_FILE, ENVIRONMENT_FILE]));
        let refused = json!({"error":"SECRET_REFUSED"});
        for (purpose, field) in [
            (COMPOSE_FILE, "fileSha256"),
            (ENVIRONMENT_FILE, "environmentSha256"),
        ] {
            let input = json!({"id":job["id"],"attempt":job["attempt"],"purpose":purpose});
            let wrong = other.post("secret", &input, StatusCode::CONFLICT).await;
            assert_eq!(wrong, refused);
            let released = self.post("secret", &input, StatusCode::OK).await;
            let digest = hex(&Sha256::digest(text(&released, "value").as_bytes()));
            assert_eq!(job["parameters"][field], digest);
            assert_eq!(
                self.post("secret", &input, StatusCode::CONFLICT).await,
                refused
            );
        }
    }

    pub(super) async fn settle(&self, other: &Self, receipt: &Value, health: &str) {
        let claim = json!({
            "device":self.device.to_string(), "switch":"off", "applications":"on",
            "types":["application_apply"], "kinds":["host"], "os":"linux",
            "architecture":"x86_64", "free":{"slots":0,"memoryBytes":0,"diskBytes":0},
            "holds":[], "unclean":false,
        });
        let job = self.post("claim", &claim, StatusCode::OK).await;
        assert_eq!(receipt["deviceId"], self.device.to_string());
        assert_eq!(job["id"], receipt["jobId"]);
        assert_eq!(job["parameters"]["application"], receipt["applicationId"]);
        assert_eq!(job["attempt"], 1);
        let report = |state, result| json!({"id":job["id"],"attempt":job["attempt"],"state":state,"result":result});
        let preparing = report("preparing", Value::Null);
        let wrong = other.post("report", &preparing, StatusCode::CONFLICT).await;
        assert_eq!(wrong, json!({"error":"NOT_HOLDER"}));
        self.post("report", &preparing, StatusCode::OK).await;
        self.files(other, &job).await;
        for state in ["running", "finishing"] {
            self.post("report", &report(state, Value::Null), StatusCode::OK)
                .await;
        }
        let result = json!({"outcome":"succeeded","cause":null,"seconds":1,"health":health,
            "cleanup":{"isolation":"none","checkout":"none","secrets":"none","keychain":"none"}});
        let done = report("done", result);
        let accepted = self.post("report", &done, StatusCode::OK).await;
        // Fresh transport signature, identical terminal report.
        assert_eq!(self.post("report", &done, StatusCode::OK).await, accepted);
    }
}
