use serde_json::{Value, json};
use source_exchange::{Body, Normalised, Problem, Request, Response, Target};

use super::*;

mod branches;
mod flow;
mod inspection;
mod listing;
mod oversize;
mod previews;
mod sign_rules;
mod token;

pub(super) fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(path).unwrap()
}

pub(super) fn repository(id: u64, full_name: &str, pushed_at: &str) -> Value {
    let mut entry: Value = serde_json::from_slice(&fixture("repository.json")).unwrap();
    entry["id"] = json!(id);
    entry["full_name"] = json!(full_name);
    entry["name"] = json!(full_name.rsplit('/').next().unwrap());
    entry["pushed_at"] = json!(pushed_at);
    entry
}

pub(super) fn listing(total: usize, repositories: &[Value]) -> Vec<u8> {
    serde_json::to_vec(&json!({
        "total_count": total,
        "repository_selection": "all",
        "repositories": repositories,
    }))
    .unwrap()
}

pub(super) fn empty_tree() -> Vec<u8> {
    br#"{"sha":"0","tree":[],"truncated":false}"#.to_vec()
}

pub(super) struct Replies {
    pub pages: Vec<Vec<u8>>,
    pub tree: (u16, Vec<u8>),
    pub deployments: (u16, Vec<u8>),
    /// GitHub's answer to the query of the social previews.
    pub previews: (u16, Vec<u8>),
    /// The answer to the fetch of each image.
    pub image: (u16, Vec<u8>),
}

impl Replies {
    pub fn new(pages: Vec<Vec<u8>>) -> Self {
        Self {
            pages,
            tree: (200, empty_tree()),
            deployments: (200, b"[]".to_vec()),
            previews: (200, br#"{"data":{"nodes":[]}}"#.to_vec()),
            image: (404, Vec::new()),
        }
    }

    fn answer(&self, request: &Request) -> (u16, Vec<u8>) {
        if matches!(request.target, Target::Query { .. }) {
            self.previews.clone()
        } else if matches!(request.target, Target::Asset { .. }) {
            self.image.clone()
        } else if request.path == "/installation/repositories" {
            let page: usize = query(request, "page").parse().unwrap();
            (200, self.pages[page - 1].clone())
        } else if request.path.contains("/git/trees/") {
            self.tree.clone()
        } else if request.path.ends_with("/commits") {
            (200, b"[]".to_vec())
        } else {
            self.deployments.clone()
        }
    }
}

/// The slice after GitHub answers the query of the social previews with no node.
pub(super) fn previews_answered(state: &Value) -> Value {
    let request = next_request(state).unwrap();
    assert!(
        matches!(request.target, Target::Query { .. }),
        "{request:?}"
    );
    let response = Response {
        link: None,
        status: 200,
        body: Body::Read(br#"{"data":{"nodes":[]}}"#),
    };
    normalise(&request, &response, state).state
}

pub(super) fn query<'a>(request: &'a Request, name: &str) -> &'a str {
    request
        .query
        .iter()
        .find(|(key, _)| key == name)
        .map_or("", |(_, value)| value.as_str())
}

pub(super) struct Run {
    pub records: Vec<Record>,
    pub problems: Vec<Problem>,
    pub requests: Vec<Request>,
    pub state: Value,
}

pub(super) fn run(state: &Value, replies: &Replies) -> Run {
    let mut state = begin(state);
    let mut done = Run {
        records: Vec::new(),
        problems: Vec::new(),
        requests: Vec::new(),
        state: Value::Null,
    };
    while let Some(request) = next_request(&state) {
        assert!(done.requests.len() < 1000, "the run does not end");
        let (status, body) = replies.answer(&request);
        let out = normalise(
            &request,
            &Response {
                link: None,
                status,
                body: Body::Read(&body),
            },
            &state,
        );
        done.requests.push(request);
        done.records.extend(out.records);
        let stuck = out.state == state;
        done.problems.extend(out.problems);
        state = out.state;
        if stuck {
            break;
        }
    }
    done.state = state;
    done
}

pub(super) fn signs_of(run: &Run, id: &str, origin: Origin) -> Vec<Sign> {
    run.records
        .iter()
        .find_map(|record| match record {
            Record::Signs {
                external_id,
                origin: found,
                signs,
            } if external_id == id && *found == origin => Some(signs.clone()),
            _ => None,
        })
        .unwrap()
}

pub(super) fn tree_only(kind: SignKind, path: &str) -> Vec<Sign> {
    vec![Sign {
        kind,
        path: Some(path.to_owned()),
    }]
}

pub(super) const ANIMA: &str = "612345678";

pub(super) fn one_repository() -> Vec<Vec<u8>> {
    vec![listing(
        1,
        &[repository(
            612_345_678,
            "arctesian/anima",
            "2026-11-10T17:01:58Z",
        )],
    )]
}
