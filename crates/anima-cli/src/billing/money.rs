//! An amount of the account and how Settings writes it.

use serde_json::Value;

/// An amount before tax, in the smallest unit of its currency.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Money {
    pub minor: u64,
    pub currency: String,
}

/// A currency of the answer: three letters (ISO 4217, any case), made upper case.
#[must_use]
pub fn currency(value: &Value) -> Option<String> {
    let code = value.as_str()?;
    (code.len() == 3 && code.bytes().all(|byte| byte.is_ascii_alphabetic()))
        .then(|| code.to_ascii_uppercase())
}

/// `$4.12` for US dollars, as the page writes it in English; other currencies by their code.
#[must_use]
pub fn amount_text(money: &Money) -> String {
    written(money, false)
}

/// A price as the site writes it: `$19`, and the cents only when it has some.
#[must_use]
pub fn price_figure(money: &Money) -> String {
    written(money, true)
}

/// `whole` leaves out cents of nought.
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
