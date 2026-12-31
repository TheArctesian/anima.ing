//! What `anima billing` and `anima_billing_plan` give: the plan as rows of words, and the same
//! facts as one object with the figures beside their words (HM-T68).

use serde::Serialize;

use super::card::{CardOnFile, card_text};
use super::money::{Money, amount_text};
use super::monthly::{self, MonthlyUsage};
use super::plan::{
    ESTIMATE_NOTE, FURTHER_HUB, NOT_AVAILABLE, NOT_CHARGED, OWES, Plan, billing_text, hours_text,
    price_text,
};

/// The page of the account, where the plan changes and the invoices are.
pub const ACCOUNT_PAGE: &str = "https://cloud.anima.ing/account";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HubSummary {
    pub id: String,
    pub plan: String,
    pub charged: bool,
    /// The price of a month awake and asleep, in the smallest unit of `currency`; left out when
    /// it is not known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub month_price: Option<MonthPrice>,
    /// The price in words, as Settings writes it.
    pub price: String,
    pub paid_by_another: bool,
    /// A hub beside the one that the plan includes, which draws on the monthly usage (R-906).
    pub further: bool,
}

#[derive(Debug, Serialize)]
pub struct MonthPrice {
    pub running: u64,
    pub asleep: u64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub period: String,
    pub figures_at: String,
    pub hubs: Vec<HubSummary>,
    pub awake_seconds: u64,
    pub asleep_seconds: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// The amount of the month so far, before tax, in the smallest unit of `currency`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<u64>,
    /// The amount in words, or why there is none.
    pub so_far: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimate: Option<&'static str>,
    /// The monthly usage and extra use (R-906, HM-T69); left out when the answer gives none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub monthly_usage: Option<MonthlyUsage>,
    pub billing: String,
    pub owes: bool,
    /// The card on file in words (HM-T71); left out when not known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<String>,
    /// Whether a card is saved; left out when not known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_saved: Option<bool>,
    pub account_page: &'static str,
}

/// The price of one hub in words: the price, that nothing is charged, or that it is not known.
fn price_words(charged: bool, further: bool, price: Option<&(Money, Money)>) -> String {
    match (charged, price) {
        (false, _) => NOT_CHARGED.to_owned(),
        (true, _) if further => FURTHER_HUB.to_owned(),
        (true, Some(price)) => price_text(price),
        (true, None) => NOT_AVAILABLE.to_owned(),
    }
}

fn so_far(plan: &Plan) -> String {
    match &plan.amount {
        Some(amount) => amount_text(amount),
        None if plan.hubs.iter().any(|hub| hub.charged) => NOT_AVAILABLE.to_owned(),
        None => NOT_CHARGED.to_owned(),
    }
}

/// `until` as `2026-11-20 08:00 UTC`.
fn figures_at(until: u64) -> String {
    i64::try_from(until)
        .ok()
        .and_then(|seconds| chrono::DateTime::from_timestamp(seconds, 0))
        .map_or_else(String::new, |at| {
            at.format("%Y-%m-%d %H:%M UTC").to_string()
        })
}

#[must_use]
pub fn summary(plan: &Plan) -> Summary {
    let hubs = plan
        .hubs
        .iter()
        .map(|hub| HubSummary {
            id: hub.id.clone(),
            plan: hub.plan.clone(),
            charged: hub.charged,
            month_price: hub
                .month_price
                .as_ref()
                .map(|(running, asleep)| MonthPrice {
                    running: running.minor,
                    asleep: asleep.minor,
                }),
            price: price_words(hub.charged, hub.further, hub.month_price.as_ref()),
            paid_by_another: hub.paid_by_another,
            further: hub.further,
        })
        .collect();
    Summary {
        period: plan.period.clone(),
        figures_at: figures_at(plan.until),
        hubs,
        awake_seconds: plan.awake_seconds,
        asleep_seconds: plan.asleep_seconds,
        currency: plan.amount.as_ref().map(|amount| amount.currency.clone()),
        amount: plan.amount.as_ref().map(|amount| amount.minor),
        so_far: so_far(plan),
        estimate: plan.amount.is_some().then_some(ESTIMATE_NOTE),
        monthly_usage: plan.monthly.as_ref().map(monthly::summary),
        billing: billing_text(plan),
        owes: plan.owes,
        card: plan.card.as_ref().map(|card| card_text(card, plan.until)),
        card_saved: plan.card.as_ref().map(|card| *card != CardOnFile::None),
        account_page: ACCOUNT_PAGE,
    }
}

impl Summary {
    /// What the MCP tool gives: whether a card is saved, and nothing of the card itself.
    #[must_use]
    pub fn for_tool(mut self) -> Self {
        self.card = None;
        self
    }
}

/// The rows of the text output, in the order of Settings.
#[must_use]
pub fn rows(summary: &Summary) -> Vec<(String, String)> {
    let mut rows = Vec::new();
    let one = summary.hubs.len() == 1;
    for hub in &summary.hubs {
        let of = if one {
            String::new()
        } else {
            format!(" of {}", hub.id)
        };
        rows.push((format!("Plan{of}"), hub.plan.clone()));
        rows.push((format!("Price{of}"), hub.price.clone()));
    }
    if summary.hubs.is_empty() {
        rows.push(("Plan".to_owned(), "No hosted hub".to_owned()));
    }
    let use_words = format!(
        "{} awake, {} asleep",
        hours_text(summary.awake_seconds),
        hours_text(summary.asleep_seconds)
    );
    rows.push(("This month so far".to_owned(), summary.so_far.clone()));
    rows.push(("Use".to_owned(), use_words));
    if let Some(note) = summary.estimate {
        rows.push(("Estimate".to_owned(), note.to_owned()));
    }
    if let Some(usage) = &summary.monthly_usage {
        rows.extend(monthly::rows(usage));
    }
    rows.push(("Billing".to_owned(), summary.billing.clone()));
    if let Some(card) = &summary.card {
        rows.push(("Card".to_owned(), card.clone()));
    }
    if summary.owes {
        rows.push(("Amount due".to_owned(), OWES.to_owned()));
    }
    rows.push(("Figures".to_owned(), summary.figures_at.clone()));
    rows.push(("Account".to_owned(), summary.account_page.to_owned()));
    rows
}
