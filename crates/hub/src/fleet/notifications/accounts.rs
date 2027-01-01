//! What the hub says when an account of an agent program starts to need a new sign-in (THR-346). It
//! names the program, the label and the bots that wait, never the account at the vendor (LOG-007).

use chrono::{DateTime, Utc};
use sqlx::PgConnection;

use super::{Error, NotificationKind, bots::queue};

/// The most bots that one notification names.
const NAMED: usize = 5;

/// Why the account needs a new sign-in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountEnd {
    Refused,
    /// The computer that the sign-in came from signed out, or left the hub.
    ComputerGone,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountNotice {
    /// The name of the program, such as "Claude Code".
    pub program: &'static str,
    pub label: String,
    pub end: AccountEnd,
    /// Whether the account holds an API key: the person gives a new one, and does not sign in.
    pub key: bool,
    /// The bots that use the account.
    pub bots: Vec<String>,
}

impl AccountNotice {
    fn title(&self) -> String {
        let new = if self.key { "key" } else { "sign-in" };
        format!("{} needs a new {new}", self.program)
    }

    fn body(&self) -> String {
        let waits = if self.bots.is_empty() {
            "No bot waits for it.".to_owned()
        } else {
            let named = self.bots.iter().take(NAMED).cloned().collect::<Vec<_>>();
            let more = match self.bots.len() - named.len() {
                0 => String::new(),
                more => format!(" and {more} more"),
            };
            format!("Bots that wait for it: {}{more}.", named.join(", "))
        };
        let label = &self.label;
        let why = match self.end {
            AccountEnd::Refused => format!("The vendor refused the account {label} on the hub."),
            AccountEnd::ComputerGone => {
                format!("The computer of the account {label} signed out, or left the hub.")
            }
        };
        let next = if self.key {
            "Give a new key in Anima."
        } else {
            "Sign in again in Anima."
        };
        format!("{why} {waits} {next}")
    }
}

/// Queues one row for each channel that is on by default; returns the number of rows.
///
/// # Errors
/// `Database` when a read or a write fails.
pub async fn queue_account_notice(
    conn: &mut PgConnection,
    (notice, now): (&AccountNotice, DateTime<Utc>),
) -> Result<u32, Error> {
    let words = (notice.title(), notice.body());
    queue(conn, (NotificationKind::AgentAccount, words), now).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thr_346_the_notice_names_a_few_bots_and_counts_the_others() {
        let mut notice = AccountNotice {
            program: "Codex",
            label: "Work".to_owned(),
            end: AccountEnd::Refused,
            key: false,
            bots: (1..=7).map(|n| format!("b{n}")).collect(),
        };
        assert!(
            notice.body().contains("b1, b2, b3, b4, b5 and 2 more."),
            "{}",
            notice.body()
        );
        notice.bots.truncate(1);
        assert!(notice.body().contains("wait for it: b1."));
        assert!(notice.body().ends_with("Sign in again in Anima."));
        notice.key = true;
        assert_eq!(notice.title(), "Codex needs a new key");
        assert!(notice.body().ends_with("Give a new key in Anima."));
    }
}
