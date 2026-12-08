//! Search tests against answers of `/api/models` recorded on 2026-12-05 in `tests/recorded/`.

use std::sync::{
    Mutex,
    atomic::{AtomicUsize, Ordering},
};

use chrono::{DateTime, Duration, Utc};

use super::{
    Error, Memory, Request, Scope, Settings, Sort, Source, SourceError, answer, answered, searched,
    source,
};
use crate::fleet::compute::library::Format;

const UNSLOTH: &[u8] = include_bytes!("tests/recorded/unsloth-qwen3.json");
const MLX: &[u8] = include_bytes!("tests/recorded/mlx-community-qwen3.json");

#[derive(Default)]
struct Recorded {
    reads: AtomicUsize,
}

#[expect(
    clippy::unused_async_trait_impl,
    reason = "a recorded answer needs no wait"
)]
impl Source for Recorded {
    async fn models(
        &self,
        author: Option<&str>,
        _text: &str,
        _sort: Sort,
    ) -> Result<Vec<u8>, SourceError> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        match author {
            Some("unsloth") => Ok(UNSLOTH.to_vec()),
            Some("mlx-community") => Ok(MLX.to_vec()),
            Some(_) => Ok(b"[]".to_vec()),
            None => Err(SourceError::Unavailable),
        }
    }
}

fn settings(community: bool) -> Settings {
    Settings {
        approved: vec!["mlx-community".to_owned(), "unsloth".to_owned()],
        community,
    }
}

fn request(text: &str, scope: Scope, first: usize) -> Request {
    Request {
        text: text.to_owned(),
        scope,
        sort: Sort::Downloads,
        first,
    }
}

fn now() -> DateTime<Utc> {
    "2026-12-05T12:00:00Z".parse().unwrap()
}

#[tokio::test]
async fn an_approved_search_merges_the_organisations_by_downloads() {
    let memory = Mutex::new(Memory::default());
    let search = answered(
        &Recorded::default(),
        &memory,
        request("qwen3", Scope::Approved, 6),
        &settings(false),
        "a",
        now(),
    )
    .await
    .unwrap();
    let names: Vec<&str> = search
        .repositories
        .iter()
        .map(|each| each.found.repository.as_str())
        .collect();
    assert_eq!(names.len(), 6);
    assert_eq!(names[0], "unsloth/Qwen3.8-27B-GGUF");
    assert!(names.contains(&"mlx-community/Qwen3.8-27B-4bit"));
    let first = &search.repositories[0];
    assert!(first.approved && first.featured);
    assert_eq!(first.found.formats, vec![Format::Gguf]);
    assert_eq!(first.found.base_model.as_deref(), Some("Qwen/Qwen3.8-27B"));
    assert_eq!(first.found.licence.as_deref(), Some("apache-2.0"));
    assert_eq!(search.organisations_left_out, 0);
}

#[tokio::test]
async fn a_kept_answer_reads_nothing_and_keeps_its_read_time() {
    let memory = Mutex::new(Memory::default());
    let recorded = Recorded::default();
    let ask = || request(" Qwen3 ", Scope::Approved, 3);
    answered(&recorded, &memory, ask(), &settings(false), "a", now())
        .await
        .unwrap();
    let later = now() + Duration::minutes(5);
    let again = answered(
        &recorded,
        &memory,
        request("qwen3", Scope::Approved, 3),
        &settings(false),
        "b",
        later,
    )
    .await
    .unwrap();
    assert_eq!(recorded.reads.load(Ordering::SeqCst), 2);
    assert_eq!(again.read_at, now());
    let stale = now() + Duration::minutes(11);
    answered(&recorded, &memory, ask(), &settings(false), "a", stale)
        .await
        .unwrap();
    assert_eq!(recorded.reads.load(Ordering::SeqCst), 4);
}

#[tokio::test]
async fn the_community_search_is_refused_while_the_setting_is_off() {
    let memory = Mutex::new(Memory::default());
    let recorded = Recorded::default();
    let refused = answered(
        &recorded,
        &memory,
        request("", Scope::Community, 5),
        &settings(false),
        "a",
        now(),
    )
    .await;
    assert!(matches!(refused, Err(Error::Validation(field)) if field.field == "scope"));
    assert_eq!(recorded.reads.load(Ordering::SeqCst), 0);
    let failed = answered(
        &recorded,
        &memory,
        request("", Scope::Community, 5),
        &settings(true),
        "a",
        now(),
    )
    .await;
    assert!(matches!(
        failed,
        Err(Error::Source(SourceError::Unavailable))
    ));
}

#[tokio::test]
async fn a_bad_text_or_count_is_refused_before_any_read() {
    let memory = Mutex::new(Memory::default());
    let recorded = Recorded::default();
    for (text, first, field) in [
        ("a\u{7}b", 5, "text"),
        (&"x".repeat(81)[..], 5, "text"),
        ("q", 0, "first"),
        ("q", 51, "first"),
    ] {
        let refused = answered(
            &recorded,
            &memory,
            request(text, Scope::Approved, first),
            &settings(false),
            "a",
            now(),
        )
        .await;
        assert!(matches!(refused, Err(Error::Validation(each)) if each.field == field));
    }
    assert_eq!(recorded.reads.load(Ordering::SeqCst), 0);
}

#[test]
fn the_limits_count_reads_for_all_and_searches_for_one_caller() {
    let mut memory = Memory::default();
    for _ in 0..10 {
        assert!(memory.admit("a", 1, now()));
    }
    assert!(!memory.admit("a", 1, now()));
    for index in 0..6 {
        assert!(memory.admit(&format!("b{index}"), 8, now()));
    }
    assert!(!memory.admit("c", 8, now()));
    assert!(memory.admit("c", 2, now()));
    assert!(memory.admit("a", 1, now() + Duration::minutes(1)));
}

#[test]
fn private_empty_and_badly_named_entries_are_dropped() {
    let body = br#"[
        {"id":"unsloth/Good-GGUF","tags":["gguf","license:apache-2.0","base_model:quantized:x/y"],"pipeline_tag":"text-generation"},
        {"id":"unsloth/Secret-GGUF","private":true,"tags":["gguf"]},
        {"id":"unsloth/Empty","tags":["region:us"]},
        {"id":"unsloth/../x","tags":["gguf"]},
        {"id":"unsloth/Odd","tags":["mlx","license:<b>x</b>"],"pipeline_tag":"Text Gen"}
    ]"#;
    let found = answer::parse(body).unwrap();
    let names: Vec<&str> = found.iter().map(|each| each.repository.as_str()).collect();
    assert_eq!(names, ["unsloth/Good-GGUF", "unsloth/Odd"]);
    assert_eq!(found[0].base_model, None);
    assert_eq!(found[0].task.as_deref(), Some("text-generation"));
    assert_eq!(
        (found[1].licence.as_deref(), found[1].task.as_deref()),
        (None, None)
    );
    let too_many = format!("[{}]", vec!["{}"; answer::MOST_ENTRIES + 1].join(","));
    assert!(matches!(
        answer::parse(too_many.as_bytes()),
        Err(SourceError::Unreadable)
    ));
}

#[test]
fn unsloth_and_mlx_community_come_first_and_at_most_eight_are_searched() {
    let approved: Vec<String> = [
        "zeta",
        "Unsloth",
        "alpha",
        "mlx-community",
        "b",
        "c",
        "d",
        "e",
        "f",
        "g",
    ]
    .map(str::to_owned)
    .to_vec();
    let (organisations, left_out) = searched(&approved);
    assert_eq!(organisations[..3], ["Unsloth", "mlx-community", "alpha"]);
    assert_eq!((organisations.len(), left_out), (8, 2));
}

#[test]
fn the_address_is_the_fixed_origin_with_encoded_values() {
    let url = source::address(Some("unsloth"), "a&author=x #y", Sort::Trending).unwrap();
    assert_eq!(url.host_str(), Some("huggingface.co"));
    assert_eq!(url.scheme(), "https");
    let authors: Vec<_> = url
        .query_pairs()
        .filter(|(key, _)| key == "author")
        .collect();
    assert_eq!(authors.len(), 1);
    assert!(
        url.query_pairs()
            .any(|(key, value)| key == "search" && value == "a&author=x #y")
    );
    assert!(
        url.query_pairs()
            .any(|(key, value)| key == "sort" && value == "trendingScore")
    );
    assert!(url.fragment().is_none());
}
