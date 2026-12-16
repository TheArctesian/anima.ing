//! Disposable A2s proof. A synthetic signed worker retains bytes without any actual build.
mod cli;
mod edge;
mod interleave;
mod manifests;
mod owner;

use super::{
    Body, PERMITTED, PVE_01, PgPool, Receipt, Request, StatusCode, Store, Value, Work, claim_of,
    downloads::{artifact_routes, send},
    header,
    images::{digest, image_archive},
    json, offered, report_of, upload,
};
use crate::projects::{Repo, kit_at, list};
use axum::{Router, response::Response};
use http_body_util::BodyExt as _;
use uuid::Uuid;

const PATH: &str = "/builds/v1/retained-summary";
const QUEUE: &str =
    "mutation($input:SourceBuildInput!){queueSourceBuild(input:$input){id state attempt}}";
const LOOKUP: &str =
    "query($input:SourceBuildInput!){sourceBuildRecovery(input:$input){id state attempt}}";

struct Case {
    app: Router,
    token: String,
    linked: String,
    agent: String,
    owner: String,
    input: Value,
    expected: Value,
    claim: Value,
    account: String,
    intake: Receipt,
    directory: tempfile::TempDir,
    pool: PgPool,
}

async fn claim(work: &Work, token: &str, store: Store) -> Value {
    let mut body = claim_of(PVE_01, &json!([]));
    body["buildRecipes"] = json!(["source_image_v1"]);
    let daemon = work.daemons.clone().with_artifact_storage(store);
    let request = Request::post("/work/v1/claim")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::from(body.to_string()))
        .unwrap();
    let (code, raw) = daemon.send(request, PERMITTED).await;
    assert_eq!(code, StatusCode::OK);
    let job = serde_json::from_str(&raw).unwrap();
    for state in ["preparing", "running", "finishing"] {
        assert_eq!(
            work.report(token, &report_of(&job, state)).await.0,
            StatusCode::OK
        );
    }
    job
}

async fn retain(work: &Work, app: &Router, token: &str, job: &Value) -> (Value, Receipt) {
    let (archive, manifest) = image_archive();
    let mut offer = offered(job);
    offer.bytes = archive.len() as u64;
    offer.archive_digest = digest(&archive);
    offer.manifest_digest = manifest.clone();
    let sent = work
        .daemons
        .signers
        .sign(upload(token, &offer, Body::from(archive)), work.now())
        .await;
    let uploaded = send(app, sent, PERMITTED).await;
    assert_eq!(uploaded.status(), StatusCode::OK);
    let receipt: Receipt =
        serde_json::from_slice(&uploaded.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(receipt.artifact, offer);
    let done = Request::post("/work/v1/report")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::from(report_of(job, "done").to_string()))
        .unwrap();
    let done = work.daemons.signers.sign(done, work.now()).await;
    assert_eq!(send(app, done, PERMITTED).await.status(), StatusCode::OK);
    (
        json!({"status":"retained-bytes-verified","source":"unproven","target":"linux/amd64",
        "archiveBytes":offer.bytes.to_string(),"selectedDigest":manifest}),
        receipt,
    )
}

async fn credentials(kit: &crate::projects::Kit) -> (String, String, String) {
    let owner = kit.post("{me{id}}", json!({})).await["data"]["me"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let command = kit
        .post(
            "mutation {issueCommandLineToken(computer:\"Fixture\"){token}}",
            json!({}),
        )
        .await;
    let linked = command["data"]["issueCommandLineToken"]["token"]
        .as_str()
        .unwrap()
        .to_owned();
    let keys=kit.post("mutation($i:ApiKeyInput!){createApiKey(input:$i){secret}}",json!({
            "i":{"name":"disposable","scope":"WRITE","madeFor":"AGENT",
            "expiresAt":crate::hub::start()+chrono::TimeDelta::days(1),"permissions":["HOSTING_REQUEST"]}
        })).await;
    let agent = keys["data"]["createApiKey"]["secret"]
        .as_str()
        .unwrap()
        .to_owned();
    (owner, linked, agent)
}

impl Case {
    async fn new(pool: PgPool) -> Self {
        let work = Work::new(&pool).await;
        let worker = work.daemons.token_for(PVE_01).await;
        let kit = kit_at(&pool, work.daemons.clock.clone()).await;
        let account = kit.connect().await;
        let mut repo = Repo::new(31, "me/source");
        repo.private = false;
        list(&kit.stub, &[repo]);
        kit.run(account).await;
        let project = kit.project("source").await;
        let mut input = json!({"input":{"repository":project["repositories"][0]["id"],"request":Uuid::now_v7(),
            "commit":"ab".repeat(20),"target":"LINUX_X86_64","strategy":"AUTO"}});
        let queue = kit.post(QUEUE, input.clone()).await;
        let directory = tempfile::tempdir().unwrap();
        let store = Store::open(&directory.path().join("artifacts"), 1 << 20, 1).unwrap();
        let job = claim(&work, &worker, store.clone()).await;
        assert_eq!(job["id"], queue["data"]["queueSourceBuild"]["id"]);
        let app = artifact_routes(&work, &pool, store);
        let (expected, intake) = retain(&work, &app, &worker, &job).await;
        let answer = kit.post(LOOKUP, input.clone()).await;
        let recovered = &answer["data"]["sourceBuildRecovery"];
        assert_eq!(recovered["state"], "done");
        input["job"] = recovered["id"].clone();
        input["attempt"] = recovered["attempt"].clone();
        let (owner, linked, agent) = credentials(&kit).await;
        Self {
            app,
            token: kit.token,
            linked,
            agent,
            owner,
            input,
            expected,
            claim: job,
            account: account.to_string(),
            intake,
            directory,
            pool,
        }
    }

    fn archive(&self) -> std::path::PathBuf {
        self.directory.path().join("artifacts").join(format!(
            "{}-{}",
            self.input["job"].as_str().unwrap(),
            self.input["attempt"]
        ))
    }

    async fn positive(&self, token: &str) {
        let response = send(&self.app, request(token, &self.input), PERMITTED).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers()[header::CACHE_CONTROL],
            "private, no-store"
        );
        let actual: Value =
            serde_json::from_slice(&response.into_body().collect().await.unwrap().to_bytes())
                .unwrap();
        assert_eq!(actual, self.expected);
    }
}

fn request(token: &str, input: &Value) -> Request<Body> {
    Request::post(PATH)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(input.to_string()))
        .unwrap()
}

async fn refused(response: Response, code: StatusCode) {
    assert_eq!(response.status(), code);
    assert_eq!(
        response.headers()[header::CACHE_CONTROL],
        "private, no-store"
    );
    assert_eq!(
        response
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .len(),
        0
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn a2s_only_the_original_operator_can_check_a_selected_manifest(pool: PgPool) {
    let case = Case::new(pool).await;
    case.positive(&case.token).await;
    case.positive(&case.linked).await;
    cli::exercise(&case).await;
    let denied = request(&case.agent, &case.input);
    refused(
        send(&case.app, denied, PERMITTED).await,
        StatusCode::FORBIDDEN,
    )
    .await;
    let mut delegated = request(&case.token, &case.input);
    delegated
        .headers_mut()
        .insert("anima-actor", header::HeaderValue::from_static("agent"));
    refused(
        send(&case.app, delegated, PERMITTED).await,
        StatusCode::FORBIDDEN,
    )
    .await;
    for field in [
        "job",
        "attempt",
        "input/commit",
        "input/repository",
        "input/request",
        "input/target",
        "input/strategy",
    ] {
        let mut changed = case.input.clone();
        *changed.pointer_mut(&format!("/{field}")).unwrap() = match field {
            "attempt" => json!(2),
            "input/commit" => json!("cd".repeat(20)),
            "input/target" => json!("LINUX_AARCH64"),
            "input/strategy" => json!("RAILPACK"),
            _ => json!(Uuid::now_v7()),
        };
        refused(
            send(&case.app, request(&case.linked, &changed), PERMITTED).await,
            StatusCode::NOT_FOUND,
        )
        .await;
    }
    let mut expanded = case.input.clone();
    expanded["input"]["url"] = json!("unknown");
    refused(
        send(&case.app, request(&case.token, &expanded), PERMITTED).await,
        StatusCode::BAD_REQUEST,
    )
    .await;
    assert_eq!(
        sqlx::query_scalar::<_, i64>("select count(*) from jobs.jobs")
            .fetch_one(&case.pool)
            .await
            .unwrap(),
        1
    );
    assert_ne!(case.owner, "");
    case.pool.close().await;
}
