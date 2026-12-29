//! The text that the lead reads always fits the answer of the route (K10 Section 6.5 E).

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use proptest::prelude::*;
use serde_json::Value;
use uuid::Uuid;

use super::{Course, Level, Standing, piece, piece_id, question, workstream};
use crate::{
    ids::{ProjectId, RepositoryId},
    work::{
        projects::{MergeMethod, ProjectRepository},
        workstreams::{
            lead::reading::{ENCODED_MAX, text},
            model::{Merge, Summary, Workstream},
        },
    },
};

/// The size of the text in the answer of the route.
fn encoded(text: &str) -> usize {
    serde_json::to_string(text).unwrap().len()
}

/// A workstream with `pieces` pieces and as many questions, where each text holds `letter` as
/// often as its limit permits.
fn full_of(letter: char, pieces: u128) -> Workstream {
    let long = |count| std::iter::repeat_n(letter, count).collect::<String>();
    let ids: Vec<_> = (1..=50).map(piece_id).collect();
    let mut full = workstream(Level::Work, Course::Active);
    let brief = &mut full.definition.brief;
    for part in [
        &mut brief.purpose,
        &mut brief.not_part_of_it,
        &mut brief.finished_when,
        &mut brief.open_questions,
    ] {
        *part = long(8000);
    }
    full.definition.name = long(80);
    full.summary = Some(Summary {
        text: long(8000),
        at: DateTime::<Utc>::UNIX_EPOCH,
    });
    full.pieces = (1..=pieces)
        .map(|number| {
            let mut one = piece(number, Standing::Accepted);
            one.outline.title = long(120);
            one.outline.description = long(8000);
            one.outline.finish_line = long(2000);
            one.outline.waits_for.clone_from(&ids);
            one.serves = Some(long(2000));
            one.drop_proposed = Some(long(2000));
            one
        })
        .collect();
    full.decisions = (1..=pieces)
        .map(|number| {
            let mut one = question(number, Some(&long(2000)));
            one.question = long(2000);
            one.options = vec![long(500); 4];
            one.recommendation = Some(long(2000));
            one.reason = Some(long(2000));
            one.pieces.clone_from(&ids);
            one
        })
        .collect();
    full
}

/// `count` repositories with this name, as `projects` gives them.
fn named(name: &str, count: u128) -> Vec<ProjectRepository> {
    (1..=count)
        .map(|number| ProjectRepository {
            id: RepositoryId::from(Uuid::from_u128(number)),
            project: ProjectId::from(Uuid::from_u128(1)),
            name: name.to_owned(),
        })
        .collect()
}

#[test]
fn wks_014_more_than_200_repositories_are_cut_with_the_notice() {
    let small = workstream(Level::Work, Course::Active);
    for (count, shown) in [(200, 200), (201, 200)] {
        let read = text(&small, &HashMap::new(), &named("acme/shop", count)).unwrap();
        let read: Value = serde_json::from_str(&read).unwrap();
        assert_eq!(read["repositories"].as_array().unwrap().len(), shown);
        let notice = read["cut"].as_str().unwrap_or_default();
        assert_eq!(notice.contains("more than 200 repositories"), count > 200);
    }
}

#[test]
fn k10_6_5_e_the_largest_workstream_fits_with_the_longest_letters() {
    for letter in ['"', '\\', '\n', '\u{1F600}'] {
        let mut full = full_of(letter, 500);
        let repositories = named(&letter.to_string().repeat(300), 201);
        full.definition.merges = (repositories.iter().take(50))
            .map(|one| Merge {
                repository: one.id,
                branch: "b".repeat(255),
                method: MergeMethod::Squash,
                own_procedure: false,
            })
            .collect();
        let read = text(&full, &HashMap::new(), &repositories).unwrap();
        assert!(encoded(&read) <= ENCODED_MAX, "{letter:?}");
        let read: Value = serde_json::from_str(&read).unwrap();
        assert!(read["cut"].is_string(), "{letter:?}");
        assert_eq!(read["pieceCount"], 500);
    }
}

#[test]
fn k10_6_5_e_the_text_of_the_person_that_is_open_is_cut_last() {
    let mut large = full_of('x', 30);
    for one in &mut large.pieces[..20] {
        one.standing = Standing::Dropped;
    }
    let mut more = large.pieces[..20].to_vec();
    large.pieces.append(&mut more);
    large.pieces.extend(full_of('x', 30).pieces);
    for one in &mut large.decisions {
        one.pieces.clear();
    }
    large
        .pieces
        .extend(full_of('x', 20).pieces.into_iter().map(|mut one| {
            one.standing = Standing::Done;
            one
        }));
    let read = text(&large, &HashMap::new(), &[]).unwrap();
    let read: Value = serde_json::from_str(&read).unwrap();
    let length = |at: usize| read["pieces"][at]["description"].as_str().unwrap().len();
    assert!(read["cut"].is_string());
    assert!(length(0) < 300, "a dropped piece");
    assert_eq!(length(20), 8000, "a piece that goes on");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    #[test]
    fn k10_6_5_e_each_workstream_fits_and_says_when_it_is_cut(
        letter in any::<char>().prop_filter("a text holds no control character", |letter| !letter.is_control()),
        pieces in 0_u128..120,
    ) {
        let full = full_of(letter, pieces);
        let read = text(&full, &HashMap::new(), &[]).unwrap();
        prop_assert!(encoded(&read) <= ENCODED_MAX);
        let read: Value = serde_json::from_str(&read).unwrap();
        let marked = read.to_string().contains("... (cut)");
        prop_assert_eq!(read["cut"].is_string(), marked);
    }
}
