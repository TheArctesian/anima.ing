//! H181 review evidence for the model reads of H95, H100 and H102 (disposable; record
//! `docs/research/hosting/h181-model-evidence.md`).
//!
//! The tests run the production library, copies, model report, catalogue and model-address route of `anima_hub`
//! with synthetic rows, synthetic daemon reports and one synthetic public GGUF listing with complete hashes: no
//! network, no file read and no download. A test that pins a gap says so in its assertion; a correction must change
//! it. The tests also feed facts to [`evidence`], which is a MODEL of the proposed rule and not production code (its
//! assumptions are in that file). Delete this module when the tests of T1, T2, T4 and T5 of the record land.

mod collisions;
mod evidence;
mod policy;
mod reach;

use std::sync::atomic::{AtomicUsize, Ordering};

use anima_hub::fleet::compute::library::{self, Fetch, FetchError, Model};
use serde_json::{Value, json};

use super::super::{Work, copies, model};
use super::{cleanup, end, finish, loaded, measure, model_claim, model_report, validate};
use crate::{daemon::harness::Daemons, hub::start};

/// Two public repositories of an approved organisation, each with one GGUF file whose SHA-256 the listing gives, so
/// the Hub reads no file.
#[derive(Default)]
pub(super) struct Listings {
    files: AtomicUsize,
}

impl Listings {
    pub(super) fn files_read(&self) -> usize {
        self.files.load(Ordering::SeqCst)
    }
}

fn listing(repository: &str) -> Option<Value> {
    let (letter, size) = match repository {
        "unsloth/Synthetic-A-GGUF" => ('a', 100),
        "unsloth/Synthetic-B-GGUF" => ('b', 200),
        _ => return None,
    };
    let file = json!({ "rfilename": "Synthetic-Q4_K_M.gguf", "size": size,
        "lfs": { "sha256": letter.to_string().repeat(64), "size": size } });
    Some(
        json!({ "id": repository, "sha": letter.to_string().repeat(40), "private": false,
        "gated": false, "disabled": false, "tags": ["gguf", "text-generation"],
        "pipeline_tag": "text-generation",
        "gguf": { "total": 1000, "architecture": "qwen3", "context_length": 4096 },
        "siblings": [file] }),
    )
}

#[expect(
    clippy::unused_async_trait_impl,
    reason = "a synthetic answer needs no wait"
)]
impl Fetch for Listings {
    async fn repository(&self, repository: &str) -> Result<Vec<u8>, FetchError> {
        listing(repository)
            .map(|answer| answer.to_string().into_bytes())
            .ok_or(FetchError::NotFound)
    }

    async fn file(&self, _: &str, _: &str, _: &str) -> Result<Vec<u8>, FetchError> {
        self.files.fetch_add(1, Ordering::SeqCst);
        Err(FetchError::NotFound)
    }
}

pub(super) fn wanted<'a>(repository: &'a str, name: &'a str) -> library::Wanted<'a> {
    library::Wanted {
        repository,
        name: Some(name),
        confirmed: false,
    }
}

/// `addLibraryModel` without its network edge: the same read and save, with the synthetic listing.
pub(super) async fn add(
    pool: &sqlx::PgPool,
    fetch: &Listings,
    repository: &str,
    name: &str,
) -> Model {
    let read = library::read(pool, fetch, &wanted(repository, name))
        .await
        .expect("the synthetic listing reads");
    let mut conn = pool.acquire().await.expect("a connection");
    library::save(&mut conn, &read, start())
        .await
        .expect("the library keeps the model")
}

/// Pulls `address` to the fixture machine and validates the copy on its one ready server; the copy ID.
pub(super) async fn validated(work: &Work, token: &str, address: &str) -> Value {
    work.claim(token, &model_claim(&json!([]))).await;
    model::hardware(work).await;
    let pulled = copies::pull(work, address).await;
    let copy = pulled["data"]["pullModel"]["id"].clone();
    assert!(copy.is_string(), "{pulled}");
    finish(
        work,
        token,
        "model_pull",
        &copies::done(&copy, "downloaded"),
    )
    .await;
    model_report(work, token, &loaded(&copy, "ready", "b8100")).await;
    validate(work, &copy).await;
    let item = measure(work, token, &copy).await;
    let correct = json!({ "outcome": "succeeded", "cause": null, "seconds": 3, "cleanup": cleanup(),
        "model": { "copy": copy, "copyState": "validated", "bytes": 100, "files": 1 } });
    end(work, token, (&item, "done", correct)).await;
    copy
}

/// A model-address credential of the fixture machine.
pub(super) async fn credential(hub: &Daemons) -> String {
    let issued = hub
        .operate(
            "mutation($device: ID!) { issueModelAddressCredential(device: $device) { value } }",
            json!({ "device": crate::daemon::harness::PVE_01 }),
        )
        .await;
    issued["data"]["issueModelAddressCredential"]["value"]
        .as_str()
        .unwrap_or_else(|| panic!("{issued}"))
        .to_owned()
}

/// The route of one request at the model address, with no wait.
pub(super) async fn route(hub: &Daemons, key: &str, model: &str) -> Value {
    let answer = hub
        .graphql(
            Some(key),
            "mutation($model: String!) { routeModelRequest(model: $model, wait: 0) {
                copy server load choice code resolved { model tag copy } } }",
            json!({ "model": model }),
        )
        .await;
    assert!(answer["errors"].is_null(), "{answer}");
    answer["data"]["routeModelRequest"].clone()
}

/// The catalogue that the model address lists (`/v1/models`), as the operator reads it.
pub(super) async fn catalogue(hub: &Daemons) -> Value {
    let answer = hub
        .operate(
            "{ modelAddressModels { id anima { alias variants { tag sizeBytes
                copies { node { id } copyState load } } } } }",
            json!({}),
        )
        .await;
    assert!(answer["errors"].is_null(), "{answer}");
    answer["data"]["modelAddressModels"].clone()
}
