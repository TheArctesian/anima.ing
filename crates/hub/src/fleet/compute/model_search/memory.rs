//! The kept answers and the limits of the searches (Section 4.1.1). Pure: each call takes the time.

use std::collections::{HashMap, VecDeque};

use chrono::{DateTime, Duration, Utc};

use super::answer::{Found, Scope, Sort};

const KEEP_MINUTES: i64 = 10;
const MOST_ANSWERS: usize = 200;
/// The reads of Hugging Face in one minute for all callers; an approved search makes up to 8.
const READS_A_MINUTE: usize = 60;
const SEARCHES_A_MINUTE_FOR_ONE: usize = 10;

/// The key of an answer: the scope, the ordered organisations, the sort and the text in lower case.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Key {
    scope: Scope,
    organisations: Vec<String>,
    sort: Sort,
    text: String,
}

impl Key {
    #[must_use]
    pub fn new(scope: Scope, organisations: &[String], sort: Sort, text: &str) -> Self {
        Self {
            scope,
            organisations: organisations.to_vec(),
            sort,
            text: text.trim().to_lowercase(),
        }
    }

    pub fn organisations(&self) -> &[String] {
        &self.organisations
    }

    pub fn sort(&self) -> Sort {
        self.sort
    }

    pub fn text(&self) -> &str {
        &self.text
    }
}

/// The answers of the last 10 minutes and the searches of the last minute.
#[derive(Debug, Default)]
pub struct Memory {
    answers: HashMap<Key, (DateTime<Utc>, Vec<Found>)>,
    searches: VecDeque<(DateTime<Utc>, String, usize)>,
}

impl Memory {
    /// The kept answer of this key and when it was read, if it is less than 10 minutes old.
    #[must_use]
    pub fn kept(&self, key: &Key, now: DateTime<Utc>) -> Option<(Vec<Found>, DateTime<Utc>)> {
        self.answers
            .get(key)
            .filter(|(read_at, _)| now - *read_at < Duration::minutes(KEEP_MINUTES))
            .map(|(read_at, found)| (found.clone(), *read_at))
    }

    /// Counts a search of `caller` that makes `reads` reads when both limits permit it; returns
    /// false when one does not.
    pub fn admit(&mut self, caller: &str, reads: usize, now: DateTime<Utc>) -> bool {
        while self
            .searches
            .front()
            .is_some_and(|(at, _, _)| now - *at >= Duration::minutes(1))
        {
            self.searches.pop_front();
        }
        let of_caller = self
            .searches
            .iter()
            .filter(|(_, who, _)| who == caller)
            .count();
        let read: usize = self.searches.iter().map(|(_, _, n)| n).sum();
        if read + reads > READS_A_MINUTE || of_caller >= SEARCHES_A_MINUTE_FOR_ONE {
            return false;
        }
        self.searches.push_back((now, caller.to_owned(), reads));
        true
    }

    /// Keeps an answer; drops old answers, then the oldest when 200 are kept.
    pub fn keep(&mut self, key: Key, found: Vec<Found>, now: DateTime<Utc>) {
        self.answers
            .retain(|_, (read_at, _)| now - *read_at < Duration::minutes(KEEP_MINUTES));
        while self.answers.len() >= MOST_ANSWERS {
            let Some(oldest) = self
                .answers
                .iter()
                .min_by_key(|(_, (read_at, _))| *read_at)
                .map(|(key, _)| key.clone())
            else {
                break;
            };
            self.answers.remove(&oldest);
        }
        self.answers.insert(key, (now, found));
    }
}
