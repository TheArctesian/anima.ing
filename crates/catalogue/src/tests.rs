//! Tests of the static test of a recipe (HOST-047).

mod artex;
mod commands;
mod database;
mod entries;
mod generator;
mod linuxserver;
mod overrides;
mod placement;
mod ports;
mod privileges;
mod refused;
mod reviewed;
mod shipped;

use crate::{Code, Recipe, check};

const IMAGE: &str =
    "example/notes@sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

const ENTRY: &str = r#"{
  "id": "notes",
  "name": "Notes",
  "description": "Notes in a browser.",
  "version": "1.2.3",
  "author": "Example",
  "tags": ["notes"],
  "compose_url": "compose.yaml",
  "env_url": "environment.example",
  "documentation_url": "https://example.org/notes",
  "icon_url": null,
  "anima": {
    "revision": 1,
    "images": [
      {
        "service": "notes",
        "image": "example/notes@sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        "tag": "1.2.3",
        "resolved": "2026-11-20",
        "platforms": ["linux/amd64", "linux/arm64"]
      }
    ],
    "marks": [],
    "volumes": [{ "volume": "notes", "copy": "sqlite" }],
    "generated": ["NOTES_SECRET"],
    "sign_in": { "kind": "first-visit", "note": "The first account that signs up is the administrator." },
    "test": {
      "service": "notes",
      "port": 8080,
      "reach": "http",
      "path": "/health",
      "statuses": [200],
      "body": null,
      "limit_seconds": 60
    },
    "pinned": "2026-11-20",
    "last_test": { "result": "not-tested" }
  }
}"#;

const COMPOSE: &str = r"services:
  notes:
    image: example/notes@sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef
    environment:
      SECRET: ${NOTES_SECRET}
    security_opt:
      - no-new-privileges:true
    cap_drop:
      - ALL
    ports:
      - target: 8080
        published: 8080
        host_ip: 127.0.0.1
        protocol: tcp
    volumes:
      - type: volume
        source: notes
        target: /var/notes
volumes:
  notes:
";

const ENVIRONMENT: &str = "# generated at install\nNOTES_SECRET=\n";

fn sound() -> Recipe {
    Recipe {
        folder: "notes".to_owned(),
        entry: Some(ENTRY.to_owned()),
        compose: Some(COMPOSE.to_owned()),
        environment: Some(ENVIRONMENT.to_owned()),
        gpu_forms: Vec::new(),
    }
}

fn codes(recipe: &Recipe) -> Vec<Code> {
    check(recipe)
        .into_iter()
        .map(|finding| finding.code)
        .collect()
}

fn replaced(text: &str, old: &str, new: &str) -> String {
    assert!(text.contains(old), "{old}");
    text.replacen(old, new, 1)
}

fn with_entry(old: &str, new: &str) -> Recipe {
    Recipe {
        entry: Some(replaced(ENTRY, old, new)),
        ..sound()
    }
}

fn with_compose(old: &str, new: &str) -> Recipe {
    Recipe {
        compose: Some(replaced(COMPOSE, old, new)),
        ..sound()
    }
}
