//! Public-client OAuth device grant. No password or provider cookie enters Anima.
use super::super::model::isbn;
use super::{Grant, ReadingEntry, client, response};
use chrono::Utc;
use serde_json::{Value, json};

async fn token(path: &str, params: &[(&str, &str)]) -> Option<Value> {
    let body: String = reqwest::Url::parse_with_params("https://api.hardcover.app", params)
        .ok()?
        .query()?
        .to_owned();
    let request = client()?
        .post(format!("https://api.hardcover.app/oauth2/{path}"))
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body);
    let (status, raw) = response(request).await?;
    if !matches!(status, 200 | 400 | 401) {
        return None;
    }
    serde_json::from_slice(&raw).ok()
}
pub(super) async fn start(client: String) -> Option<(Grant, Option<String>)> {
    if client.is_empty() || client.len() > 180 || client.contains(char::is_whitespace) {
        return None;
    }
    let body = token(
        "device",
        &[
            ("client_id", &client),
            ("scope", "read:me:content read:library"),
        ],
    )
    .await?;
    let code = body["user_code"].as_str()?.to_owned();
    let device = body["device_code"].as_str()?.to_owned();
    let interval = body["interval"].as_i64().unwrap_or(5).clamp(5, 120);
    let until = Utc::now().timestamp() + body["expires_in"].as_i64().unwrap_or(600).clamp(1, 3600);
    Some((
        Grant::Device {
            client,
            device,
            interval,
            until,
        },
        Some(code),
    ))
}
pub(super) enum State {
    Wait(i64),
    Expired,
    Ready,
    Changed,
}
pub(super) async fn authorize(grant: &mut Grant) -> Option<State> {
    let now = Utc::now().timestamp();
    let (client, previous, body) = match grant {
        Grant::Device {
            client,
            device,
            until,
            interval,
        } => {
            if *until <= now {
                return Some(State::Expired);
            }
            let body = token(
                "token",
                &[
                    ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                    ("client_id", client),
                    ("device_code", device),
                ],
            )
            .await?;
            if body["error"] == "slow_down" {
                *interval += 5;
            }
            if matches!(
                body["error"].as_str(),
                Some("authorization_pending" | "slow_down")
            ) {
                return Some(State::Wait(*interval));
            }
            (client, None, body)
        }
        Grant::Session {
            client,
            refresh,
            until,
            ..
        } if *until <= now + 120 => {
            let body = token(
                "token",
                &[
                    ("client_id", client),
                    ("grant_type", "refresh_token"),
                    ("refresh_token", refresh),
                ],
            )
            .await?;
            (client, Some(refresh.as_str()), body)
        }
        _ => return Some(State::Ready),
    };
    if body.get("error").is_some() {
        return Some(State::Expired);
    }
    *grant = session(&body, client, previous, now)?;
    Some(State::Changed)
}
fn session(body: &Value, client: &str, previous: Option<&str>, now: i64) -> Option<Grant> {
    let access = body["access_token"].as_str()?.to_owned();
    let refresh = body["refresh_token"].as_str().or(previous)?.to_owned();
    let until = now
        + body["expires_in"]
            .as_i64()
            .unwrap_or(3600)
            .clamp(1, 31_536_000);
    Some(Grant::Session {
        client: client.to_owned(),
        access,
        refresh,
        until,
    })
}
async fn query(access: &str, document: &str, variables: Value) -> Option<Value> {
    let request = client()?
        .post("https://api.hardcover.app/v1/graphql")
        .bearer_auth(access)
        .header("Content-Type", "application/json")
        .body(json!({"query":document,"variables":variables}).to_string());
    let (200, bytes) = response(request).await? else {
        return None;
    };
    let mut value: Value = serde_json::from_slice(&bytes).ok()?;
    if value.get("errors").is_some() {
        return None;
    }
    Some(value["data"].take())
}
fn item(row: &Value) -> Option<ReadingEntry> {
    let book = &row["book"];
    let edition = &row["edition"];
    let status = match row["status_id"].as_i64()? {
        1 => "unread",
        2 => "reading",
        3 => "finished",
        4 | 5 => "stopped",
        _ => return None,
    };
    let authors = book["cached_contributors"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|v| v["contribution"].is_null() || v["contribution"] == "Author")
        .filter_map(|v| v["author"]["name"].as_str())
        .collect::<Vec<_>>()
        .join(", ");
    Some(ReadingEntry {
        external_id: row["book_id"].as_i64()?.to_string(),
        title: book["title"].as_str()?.to_owned(),
        author: authors,
        isbn: edition["isbn_13"]
            .as_str()
            .or_else(|| edition["isbn_10"].as_str())
            .and_then(isbn),
        status: Some(status.into()),
        rating: row["rating"].as_f64().filter(|r| (0.0..=5.0).contains(r)),
        finished: row["last_read_date"]
            .as_str()
            .and_then(|d| d.get(..10))
            .and_then(|s| s.parse::<chrono::NaiveDate>().ok())
            .map(|d| d.to_string()),
        released: None,
    })
}
pub(super) async fn read(access: &str) -> Option<Vec<ReadingEntry>> {
    let user = query(access, "query { me { id } }", json!({})).await?["me"][0]["id"].as_i64()?;
    let mut rows = Vec::new();
    let mut after = 0;
    for _ in 0..1000 {
        let page=query(access,"query($user:Int!,$after:Int!){user_books(where:{user_id:{_eq:$user},id:{_gt:$after}},order_by:{id:asc},limit:100){id book_id status_id rating last_read_date book{title cached_contributors} edition{isbn_13 isbn_10}}}",json!({"user":user,"after":after})).await?;
        let entries = page["user_books"].as_array()?;
        rows.extend(entries.iter().filter_map(item));
        if entries.len() < 100 {
            return Some(rows);
        }
        let next = entries.last()?["id"].as_i64()?;
        if next <= after {
            return None;
        }
        after = next;
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    }
    None
}
