//! The plan of the account from the answer of the site (`contracts/account-usage.md`): the same
//! members and the same words as Settings of a hosted hub (HM-T68). The price is the pool's
//! figure (HM-D43): this repository holds none (R-434).

use serde::Serialize;
use serde_json::Value;

pub const ESTIMATE_NOTE: &str = "So far this month, before tax. This is an estimate, not a bill. Your invoice arrives after the month ends.";
pub const NOT_CHARGED: &str = "Nothing is charged on this plan";
pub const NOT_AVAILABLE: &str = "Not available just now";
pub const OWES: &str = "Your account has an amount due from an earlier month.";
pub const PAID_BY_ANOTHER: &str = "Another Anima.ing account pays for this hub.";

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// An amount before tax, in the smallest unit of its currency.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Money {
    pub minor: u64,
    pub currency: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HubPlan {
    pub id: String,
    pub plan: String,
    pub charged: bool,
    /// The price of a month awake and of a month asleep; `None` on a plan that is not charged,
    /// with no prices, or from a pool before HM-D43.
    pub month_price: Option<(Money, Money)>,
    pub paid_by_another: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub period: String,
    /// The end of the counted time, in Unix seconds.
    pub until: u64,
    pub hubs: Vec<HubPlan>,
    pub awake_seconds: u64,
    pub asleep_seconds: u64,
    /// The amount of the month so far for the account; `None` when no hub is charged or the
    /// pool has no prices.
    pub amount: Option<Money>,
    pub owes: bool,
}

/// The plan in `answer`; `None` when a member that it uses is missing or of another kind, which
/// the command shows as "Not available just now".
#[must_use]
pub fn parse(answer: &Value) -> Option<Plan> {
    let period = answer.get("period")?.as_str()?;
    let month: usize = period.get(5..7)?.parse().ok()?;
    if period.len() != 7 || !(1..=12).contains(&month) || period.get(..4)?.parse::<u16>().is_err() {
        return None;
    }
    let currency = answer.get("currency")?.as_str()?;
    if currency.len() != 3 || !currency.bytes().all(|byte| byte.is_ascii_alphabetic()) {
        return None;
    }
    let currency = currency.to_ascii_uppercase();
    let priced = answer.get("prices_set")?.as_bool()?;
    let hubs = answer
        .get("hubs")?
        .as_array()?
        .iter()
        .map(|hub| hub_plan(hub, priced, &currency))
        .collect::<Option<Vec<_>>>()?;
    let (awake_seconds, asleep_seconds) = seconds(answer.get("lines")?)?;
    let total = answer.get("total")?.as_u64()?;
    let charged = hubs.iter().any(|hub| hub.charged);
    Some(Plan {
        period: period.to_owned(),
        until: answer.get("until")?.as_u64()?,
        hubs,
        awake_seconds,
        asleep_seconds,
        amount: (charged && priced).then_some(Money {
            minor: total,
            currency,
        }),
        owes: answer.get("owes").and_then(Value::as_bool) == Some(true),
    })
}

fn hub_plan(hub: &Value, priced: bool, currency: &str) -> Option<HubPlan> {
    let plan = hub.get("plan")?.as_str().filter(|plan| !plan.is_empty())?;
    let charged = plan != "free";
    let money = |minor| Money {
        minor,
        currency: currency.to_owned(),
    };
    let price = hub.get("month_price").and_then(|price| {
        Some((
            price.get("running")?.as_u64()?,
            price.get("asleep")?.as_u64()?,
        ))
    });
    Some(HubPlan {
        id: hub
            .get("id")?
            .as_str()
            .filter(|id| !id.is_empty())?
            .to_owned(),
        plan: capitalised(plan),
        charged,
        month_price: price
            .filter(|_| charged && priced)
            .map(|(running, asleep)| (money(running), money(asleep))),
        paid_by_another: hub.get("paid_by_another").and_then(Value::as_bool) == Some(true),
    })
}

fn seconds(lines: &Value) -> Option<(u64, u64)> {
    lines
        .as_array()?
        .iter()
        .try_fold((0, 0), |(awake, asleep), line| {
            let seconds = line.get("seconds")?.as_u64()?;
            match line.get("kind")?.as_str()? {
                "running" => Some((awake + seconds, asleep)),
                "asleep" => Some((awake, asleep + seconds)),
                _ => None,
            }
        })
}

fn capitalised(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

/// `$4.12` for US dollars, as the page writes it in English; other currencies by their code.
#[must_use]
pub fn amount_text(money: &Money) -> String {
    written(money, false)
}

/// `whole` leaves out cents of nought, as the site writes a price ("$19").
fn written(money: &Money, whole: bool) -> String {
    let digits: u32 = if ["JPY", "KRW"].contains(&money.currency.as_str()) {
        0
    } else {
        2
    };
    let unit = 10_u64.pow(digits);
    let figure = if digits == 0 || (whole && money.minor.is_multiple_of(unit)) {
        (money.minor / unit).to_string()
    } else {
        format!("{}.{:02}", money.minor / unit, money.minor % unit)
    };
    match money.currency.as_str() {
        "USD" => format!("${figure}"),
        "EUR" => format!("€{figure}"),
        "GBP" => format!("£{figure}"),
        code => format!("{figure} {code}"),
    }
}

/// One figure when a month asleep costs the same as a month awake, else both.
#[must_use]
pub fn price_text((running, asleep): &(Money, Money)) -> String {
    let month = format!("{} a month", written(running, true));
    if running.minor == asleep.minor {
        format!("{month}, plus tax")
    } else {
        format!("{month} awake, {} asleep, plus tax", written(asleep, true))
    }
}

/// As the page: one decimal under 10 hours, whole hours above, rounded down.
#[must_use]
pub fn hours_text(seconds: u64) -> String {
    let tenths = seconds / 360;
    if tenths < 100 {
        format!("{}.{} h", tenths / 10, tenths % 10)
    } else {
        format!("{} h", seconds / 3600)
    }
}

/// How and when the account is billed: one invoice for each month, made after it ends.
#[must_use]
pub fn billing_text(plan: &Plan) -> String {
    let charged: Vec<&HubPlan> = plan.hubs.iter().filter(|hub| hub.charged).collect();
    if charged.is_empty() {
        return NOT_CHARGED.to_owned();
    }
    if charged.iter().all(|hub| hub.paid_by_another) {
        return PAID_BY_ANOTHER.to_owned();
    }
    let (year, month) = (
        plan.period
            .get(..4)
            .and_then(|year| year.parse::<u16>().ok())
            .unwrap_or_default(),
        plan.period
            .get(5..7)
            .and_then(|month| month.parse::<usize>().ok())
            .unwrap_or(1),
    );
    let name = |year: u16, month: usize| format!("{} {year}", MONTHS[(month - 1) % 12]);
    let next = if month == 12 {
        name(year + 1, 1)
    } else {
        name(year, month + 1)
    };
    format!(
        "Billed once a month. The invoice for {} comes at the start of {next}.",
        name(year, month)
    )
}
