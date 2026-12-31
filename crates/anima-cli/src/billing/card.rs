//! The payment card on file, from the member `card` of the answer of the site (HM-T71;
//! `contracts/account-usage.md`, Section 2.2), with the words of Settings. The card number is
//! typed on the page of the payment processor: no part of Anima takes it.

use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CardOnFile {
    None,
    Saved {
        brand: String,
        last4: String,
        /// The month (1 to 12) and the year; `None` when the site does not give both.
        expiry: Option<(u64, u64)>,
    },
}

/// `None` when not known: a member of another form, as no member. The rest of the answer stands.
#[must_use]
pub fn parse(value: &Value) -> Option<CardOnFile> {
    if value.is_null() {
        return Some(CardOnFile::None);
    }
    let brand = value.get("brand")?.as_str()?;
    let named = brand.starts_with(|first: char| first.is_ascii_alphabetic())
        && brand.len() <= 32
        && brand
            .chars()
            .all(|letter| letter.is_ascii_alphabetic() || "_ -".contains(letter));
    let last4 = value.get("last4")?.as_str()?;
    if !named || last4.len() != 4 || !last4.bytes().all(|digit| digit.is_ascii_digit()) {
        return None;
    }
    let month = part(value, "exp_month", 1, 12)?;
    let year = part(value, "exp_year", 2000, 9999)?;
    Some(CardOnFile::Saved {
        brand: brand.to_owned(),
        last4: last4.to_owned(),
        expiry: month.zip(year),
    })
}

/// The outer `None` is a member of another kind or out of range; the inner one is no member.
#[expect(
    clippy::option_option,
    reason = "a missing part and a wrong part differ"
)]
fn part(card: &Value, name: &str, low: u64, high: u64) -> Option<Option<u64>> {
    match card.get(name) {
        None | Some(Value::Null) => Some(None),
        Some(value) => value
            .as_u64()
            .filter(|number| (low..=high).contains(number))
            .map(Some),
    }
}

fn brand_name(brand: &str) -> String {
    let known = match brand.to_ascii_lowercase().as_str() {
        "visa" => "Visa",
        "mastercard" => "Mastercard",
        "amex" => "American Express",
        "discover" => "Discover",
        "diners" => "Diners Club",
        "jcb" => "JCB",
        "unionpay" => "UnionPay",
        "cartes_bancaires" => "Cartes Bancaires",
        "unknown" => "Card",
        _ => {
            let mut letters = brand.chars();
            return letters.next().map_or_else(String::new, |first| {
                format!(
                    "{}{}",
                    first.to_ascii_uppercase(),
                    letters.as_str().replace('_', " ")
                )
            });
        }
    };
    known.to_owned()
}

/// A card is good to the end of the month that it shows, taken in UTC; `at` is in Unix seconds.
fn expired(month: u64, year: u64, at: u64) -> bool {
    let next = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    let start = i32::try_from(next.0)
        .ok()
        .zip(u32::try_from(next.1).ok())
        .and_then(|(year, month)| chrono::NaiveDate::from_ymd_opt(year, month, 1))
        .and_then(|day| day.and_hms_opt(0, 0, 0))
        .and_then(|time| u64::try_from(time.and_utc().timestamp()).ok());
    start.is_some_and(|start| at >= start)
}

/// The words of the row "Card", as of `at`, the time of the figures.
#[must_use]
pub fn card_text(card: &CardOnFile, at: u64) -> String {
    let CardOnFile::Saved {
        brand,
        last4,
        expiry,
    } = card
    else {
        return "No card".to_owned();
    };
    let ending = format!("{} ending {last4}", brand_name(brand));
    match *expiry {
        None => ending,
        Some((month, year)) => {
            let word = if expired(month, year, at) {
                "expired"
            } else {
                "expires"
            };
            format!("{ending}, {word} {month:02}/{year}")
        }
    }
}
