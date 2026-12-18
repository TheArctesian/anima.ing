use super::super::model::isbn;
use super::{ReadingEntry, client, response};
use serde::Deserialize;
pub(super) fn validate(provider: &str, raw: &str) -> Option<String> {
    if raw.len() > 2048 {
        return None;
    }
    let parsed = reqwest::Url::parse(raw).ok()?;
    if parsed.scheme() != "https"
        || parsed.port().is_some()
        || parsed.password().is_some()
        || !parsed.username().is_empty()
        || parsed.fragment().is_some()
    {
        return None;
    }
    let parts: Vec<_> = parsed.path().trim_matches('/').split('/').collect();
    let valid = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    };
    match (provider, parsed.host_str()?, parts.as_slice()) {
        ("Goodreads", "www.goodreads.com" | "goodreads.com", ["review", "list_rss", user])
            if valid(user) && user.starts_with(|c: char| c.is_ascii_digit()) =>
        {
            let mut clean = reqwest::Url::parse("https://www.goodreads.com").ok()?;
            clean.set_path(parsed.path());
            for (k, v) in parsed.query_pairs() {
                if !matches!(k.as_ref(), "key" | "shelf") {
                    return None;
                }
                clean.query_pairs_mut().append_pair(&k, &v);
            }
            Some(clean.into())
        }
        ("Letterboxd", "letterboxd.com", [user, "rss"])
            if valid(user) && parsed.query().is_none() =>
        {
            Some(format!("https://letterboxd.com/{user}/rss/"))
        }
        _ => None,
    }
}
#[derive(Deserialize)]
struct Rss {
    channel: Channel,
}
#[derive(Deserialize)]
struct Channel {
    title: String,
    #[serde(default)]
    item: Vec<Entry>,
}
#[derive(Default, Deserialize)]
#[serde(default)]
struct Entry {
    book_id: String,
    book_link: String,
    title: String,
    author_name: String,
    isbn: String,
    user_rating: String,
    user_read_at: String,
    user_shelves: String,
    guid: String,
    #[serde(rename = "filmTitle")]
    film: String,
    #[serde(rename = "filmYear")]
    year: String,
    #[serde(rename = "watchedDate")]
    watched: String,
}
fn date(raw: &str) -> Option<String> {
    if let Some(day) = raw
        .get(..10)
        .and_then(|s| s.parse::<chrono::NaiveDate>().ok())
    {
        return Some(day.to_string());
    }
    chrono::DateTime::parse_from_rfc2822(raw)
        .ok()
        .map(|d| d.date_naive().to_string())
}
fn book(e: Entry, shelf: &str) -> Option<ReadingEntry> {
    let external_id = if e.book_id.is_empty() {
        e.book_link
            .split("book/show/")
            .nth(1)?
            .chars()
            .take_while(char::is_ascii_digit)
            .collect()
    } else {
        e.book_id
    };
    if external_id.is_empty() || e.title.trim().is_empty() {
        return None;
    }
    let tags = if e.user_shelves.is_empty() {
        shelf
    } else {
        &e.user_shelves
    };
    let finished = date(&e.user_read_at);
    let status = if tags.split(',').any(|s| s.trim() == "currently-reading") {
        Some("reading")
    } else if finished.is_some() || tags.split(',').any(|s| s.trim() == "read") {
        Some("finished")
    } else if tags.contains("to-read") {
        Some("unread")
    } else {
        None
    };
    Some(ReadingEntry {
        external_id,
        title: e.title,
        author: e.author_name,
        isbn: isbn(&e.isbn),
        status: status.map(str::to_owned),
        rating: e
            .user_rating
            .parse::<f64>()
            .ok()
            .filter(|n| *n > 0.0 && *n <= 5.0),
        finished,
        released: None,
    })
}
fn film(e: Entry) -> Option<ReadingEntry> {
    if e.film.is_empty() || e.guid.is_empty() {
        return None;
    }
    Some(ReadingEntry {
        external_id: e.guid,
        title: e.film,
        author: String::new(),
        isbn: None,
        status: None,
        rating: None,
        finished: Some(date(&e.watched)?),
        released: e.year.parse().ok(),
    })
}
fn parse(provider: &str, bytes: &[u8], shelf: &str) -> Option<Vec<ReadingEntry>> {
    let text = std::str::from_utf8(bytes).ok()?;
    if text.contains("<!DOCTYPE") || text.contains("<!ENTITY") {
        return None;
    }
    let feed: Rss = quick_xml::de::from_str(text).ok()?;
    if feed.channel.title.is_empty() {
        return None;
    }
    Some(
        feed.channel
            .item
            .into_iter()
            .filter_map(|e| {
                if provider == "Letterboxd" {
                    film(e)
                } else {
                    book(e, shelf)
                }
            })
            .collect(),
    )
}
pub(super) async fn read(provider: &str, url: &str) -> Option<Vec<ReadingEntry>> {
    let checked = validate(provider, url)?;
    let parsed = reqwest::Url::parse(&checked).ok()?;
    let shelf = parsed
        .query_pairs()
        .find(|(key, _)| key == "shelf")
        .map_or_else(String::new, |(_, v)| v.into_owned());
    let (200, bytes) = response(client()?.get(parsed)).await? else {
        return None;
    };
    parse(provider, &bytes, &shelf)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn handles_namespaces_and_rejects_unknown_hosts() {
        assert!(
            validate(
                "Goodreads",
                "https://www.goodreads.com.example/review/list_rss/12"
            )
            .is_none()
        );
        assert!(validate("Letterboxd", "https://letterboxd.com/reader/rss/").is_some());
        let rss=br#"<rss xmlns:letterboxd="https://letterboxd.com"><channel><title>Diary</title><item><guid>1</guid><letterboxd:filmTitle>Moon</letterboxd:filmTitle><letterboxd:filmYear>2009</letterboxd:filmYear><letterboxd:watchedDate>2025-01-02</letterboxd:watchedDate></item></channel></rss>"#;
        assert_eq!(parse("Letterboxd", rss, "").unwrap()[0].title, "Moon");
        let rss=b"<rss><channel><title>Shelf</title><item><book_id>42</book_id><title>One</title><isbn>0306406152</isbn><user_read_at>Fri, 02 Jan 2026 11:00:00 +0000</user_read_at></item></channel></rss>";
        let item = &parse("Goodreads", rss, "read").unwrap()[0];
        assert_eq!(item.isbn.as_deref(), Some("9780306406157"));
        assert_eq!(item.finished.as_deref(), Some("2026-01-02"));
    }
}
