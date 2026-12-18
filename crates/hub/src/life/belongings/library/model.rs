//! Signed historical years, edition identifiers and copy-level constraints.
use crate::api_errors::{FieldError, invalid};
use async_graphql::{Error, InputObject, Result, SimpleObject};
use serde::Deserialize;
use uuid::Uuid;

#[derive(Clone, Deserialize, SimpleObject, InputObject)]
#[graphql(name = "LibraryBook", input_name = "LibraryBookInput")]
pub(super) struct Book {
    pub id: String,
    pub revision: i32,
    pub work_id: String,
    pub translation_id: Option<String>,
    pub edition_id: String,
    pub title: String,
    pub author: String,
    pub written: Option<i32>,
    pub written_until: Option<i32>,
    pub approximate: bool,
    pub first_published: Option<i32>,
    pub origin: String,
    pub synopsis: String,
    pub translator: Option<String>,
    pub language: Option<String>,
    pub translation_year: Option<i32>,
    pub edition_year: Option<i32>,
    pub isbn: Option<String>,
    pub format: String,
    pub place_id: Option<String>,
    pub spot: String,
    pub ownership: String,
    pub person_id: Option<String>,
    pub lent_on: Option<String>,
    pub status: String,
    pub finished: Option<String>,
    pub rating: Option<f64>,
    pub page: Option<i32>,
    pub pages: Option<i32>,
    pub notes: String,
}

pub(super) fn bad(field: &'static str) -> Error {
    invalid(&[FieldError::new(field, "Check this Library value.")])
}
pub(super) fn id(value: &str) -> Result<Uuid> {
    Uuid::parse_str(value)
        .ok()
        .filter(|u| !u.is_nil())
        .ok_or_else(|| bad("id"))
}
pub(super) fn isbn(value: &str) -> Option<String> {
    let raw: String = value
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .collect();
    let digits = raw.as_bytes();
    if !raw.is_ascii() {
        return None;
    }
    let prefix = match digits.len() {
        10 => {
            let mut total = 0;
            for (i, c) in digits.iter().enumerate() {
                let n = match c {
                    b'0'..=b'9' => usize::from(c - b'0'),
                    b'X' | b'x' if i == 9 => 10,
                    _ => return None,
                };
                total += n * (10 - i);
            }
            if total % 11 != 0 {
                return None;
            }
            format!("978{}", &raw[..9])
        }
        13 if (raw.starts_with("978") || raw.starts_with("979"))
            && digits.iter().all(u8::is_ascii_digit) =>
        {
            raw[..12].to_owned()
        }
        _ => return None,
    };
    let total: u32 = prefix
        .bytes()
        .enumerate()
        .map(|(i, b)| u32::from(b - b'0') * if i % 2 == 0 { 1 } else { 3 })
        .sum();
    let full = format!("{prefix}{}", (10 - total % 10) % 10);
    (digits.len() == 10 || raw == full).then_some(full)
}
impl Book {
    pub fn check(&mut self) -> Result<()> {
        for raw in [
            Some(&self.id),
            Some(&self.work_id),
            Some(&self.edition_id),
            self.translation_id.as_ref(),
            self.person_id.as_ref(),
            self.place_id.as_ref(),
        ]
        .into_iter()
        .flatten()
        {
            id(raw)?;
        }
        if self.title.trim().is_empty()
            || self.title.len() > 500
            || self.author.len() > 500
            || self.synopsis.len() > 16000
            || self.notes.len() > 32000
            || self.spot.len() > 240
            || self.origin.len() > 500
        {
            return Err(bad("title"));
        }
        if self.translation_id.is_none()
            && (self.translator.is_some()
                || self.language.is_some()
                || self.translation_year.is_some())
        {
            return Err(bad("translationId"));
        }
        if [
            self.written,
            self.written_until,
            self.first_published,
            self.edition_year,
            self.translation_year,
        ]
        .into_iter()
        .flatten()
        .any(|n| n == 0 || n.unsigned_abs() > 99999)
            || self
                .written_until
                .is_some_and(|y| self.written.is_none_or(|a| y < a))
        {
            return Err(bad("written"));
        }
        if let Some(value) = &self.isbn {
            self.isbn = Some(isbn(value).ok_or_else(|| bad("isbn"))?);
        }
        self.check_copy()
    }

    fn check_copy(&self) -> Result<()> {
        if !matches!(self.format.as_str(), "physical" | "ebook" | "audio")
            || (self.format == "physical") != self.place_id.is_some()
            || self.place_id.is_none() && !self.spot.is_empty()
        {
            return Err(bad("placeId"));
        }
        if !matches!(
            self.ownership.as_str(),
            "owned" | "lent" | "borrowed" | "wanted"
        ) || (self.ownership == "lent") != self.person_id.is_some()
            || self.person_id.is_some() != self.lent_on.is_some()
        {
            return Err(bad("personId"));
        }
        for date in [&self.finished, &self.lent_on].into_iter().flatten() {
            date.parse::<chrono::NaiveDate>().map_err(|_| bad("date"))?;
        }
        if !matches!(
            self.status.as_str(),
            "reading" | "finished" | "unread" | "stopped"
        ) || self.finished.is_some() && self.status != "finished"
            || self.rating.is_some_and(|r| !(0.0..=5.0).contains(&r))
            || self.page.is_some_and(|p| p < 0)
            || self
                .pages
                .is_some_and(|n| n < 1 || self.page.unwrap_or_default() > n)
        {
            return Err(bad("status"));
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn isbn_keeps_editions_distinct_and_refuses_invented_checksums() {
        assert_eq!(isbn("0-306-40615-2"), Some("9780306406157".into()));
        assert_eq!(isbn("0-8044-2957-X"), Some("9780804429573".into()));
        assert_eq!(isbn("9780306406150"), None);
        assert_eq!(isbn("4006381333931"), None);
    }
}
