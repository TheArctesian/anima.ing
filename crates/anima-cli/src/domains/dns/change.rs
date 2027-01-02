use serde::{Deserialize, Serialize};
use serde_json::{Value, to_value};

use super::{
    documents::{
        DnsChange, DnsChangeApprove, DnsChangePrepare, dns_change, dns_change_approve,
        dns_change_prepare,
    },
    reading, text,
};
use crate::{
    failure::{Failure, Hint},
    hub::{Hub, HubError},
    invocation::Invocation,
    output::Table,
};
use dns_change_prepare::{DnsChangeAction, DnsChangeInput, DnsRecordKind};

#[derive(Debug, clap::Subcommand)]
pub enum ChangeCommand {
    /// Prepare a new record. Nothing is written before you approve it.
    Create(CreateArgs),
    /// Prepare a new value for a record that Anima made.
    Replace(ReplaceArgs),
    /// Prepare the removal of a record that Anima made.
    Remove(RemoveArgs),
    /// List the changes that wait for your approval.
    List,
    /// Show a prepared change and its state.
    Show {
        /// The ID of the change.
        id: String,
    },
    /// Show a prepared change, ask you, and write it at the provider.
    Approve {
        /// The ID of the change.
        id: String,
    },
}

/// Where the record is.
#[derive(Debug, clap::Args)]
struct Place {
    /// The name of the domain, for example example.com.
    domain: String,
    /// The ID or exact label of the account that has it.
    #[arg(long)]
    account: Option<String>,
}

#[derive(Debug, clap::Args)]
pub struct CreateArgs {
    #[command(flatten)]
    place: Place,
    #[arg(value_enum)]
    kind: Kind,
    /// The full name of the record, for example photos.example.com.
    name: String,
    /// The address, the target name or the text.
    value: String,
    #[command(flatten)]
    way: Way,
}

#[derive(Debug, clap::Args)]
pub struct ReplaceArgs {
    #[command(flatten)]
    place: Place,
    /// The ID of the record.
    record: String,
    /// The new value.
    value: String,
    #[command(flatten)]
    way: Way,
}

#[derive(Debug, clap::Args)]
pub struct RemoveArgs {
    #[command(flatten)]
    place: Place,
    /// The ID of the record.
    record: String,
}

/// How the provider answers for the record.
#[derive(Debug, clap::Args)]
struct Way {
    /// 60 to 86400 seconds. The provider chooses when you leave it out.
    #[arg(long)]
    ttl: Option<i64>,
    /// Visitors reach the address through the provider and do not see it.
    #[arg(long)]
    proxied: bool,
}

#[derive(Clone, Copy, Debug, clap::ValueEnum, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum Kind {
    A,
    Aaaa,
    Cname,
    Txt,
}

#[derive(Clone, Copy, Debug, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum Action {
    Create,
    Replace,
    Remove,
}

/// One exact change as a person or an agent asks for it.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Wanted {
    /// The domain's name, for example `example.com`.
    pub domain: String,
    /// The account's id or exact label, only when two accounts have the domain.
    pub account: Option<String>,
    pub action: Action,
    /// Only for REPLACE and REMOVE: the id of a record with madeByAnima true.
    pub record: Option<String>,
    /// Only for CREATE.
    pub kind: Option<Kind>,
    /// Only for CREATE: the full name, for example `photos.example.com`.
    pub name: Option<String>,
    /// For CREATE and REPLACE: the address, the target name or the text.
    pub value: Option<String>,
    /// 60 to 86400 seconds. Leave it out for the automatic time.
    pub ttl: Option<i64>,
    /// Visitors reach the address through the provider.
    #[serde(default)]
    pub proxied: bool,
}

pub(crate) async fn prepare(
    hub: &Hub,
    wanted: Wanted,
) -> Result<dns_change_prepare::DnsChangeParts, Failure> {
    let (account, domain) = super::domain(hub, wanted.account.as_deref(), &wanted.domain).await?;
    let input = DnsChangeInput {
        account: account.id,
        domain: domain.id,
        action: match wanted.action {
            Action::Create => DnsChangeAction::CREATE,
            Action::Replace => DnsChangeAction::REPLACE,
            Action::Remove => DnsChangeAction::REMOVE,
        },
        record: wanted.record,
        kind: wanted.kind.map(|kind| match kind {
            Kind::A => DnsRecordKind::A,
            Kind::Aaaa => DnsRecordKind::AAAA,
            Kind::Cname => DnsRecordKind::CNAME,
            Kind::Txt => DnsRecordKind::TXT,
        }),
        name: wanted.name,
        value: wanted.value,
        ttl: wanted.ttl,
        proxied: wanted.proxied,
    };
    Ok(hub
        .run::<DnsChangePrepare>(dns_change_prepare::Variables { input })
        .await?
        .prepare_dns_change)
}

pub(crate) async fn show(hub: &Hub, id: String) -> Result<dns_change::DnsChangeParts, Failure> {
    Ok(hub
        .run::<DnsChange>(dns_change::Variables { id })
        .await?
        .dns_change)
}

/// The hub knows a sign-in and not who uses it: a program with a shell can use the sign-in of this
/// command.
pub(super) fn asked_by(change: &Value) -> &'static str {
    if change["byPerson"] == true {
        "a sign-in: you, or a program that uses it"
    } else {
        "a program"
    }
}

/// One side of the change with each part that is written.
pub(super) fn content(change: &Value, name_of_side: &str) -> String {
    let side = &change[name_of_side];
    if side.is_null() {
        // A new record can stand beside others of its name.
        let none = if name_of_side == "before" {
            "nothing is replaced"
        } else {
            "nothing"
        };
        return none.to_owned();
    }
    let part = |name: &str| text(side.get(name));
    let ttl = if side["ttl"].is_null() {
        "automatic TTL".to_owned()
    } else {
        format!("TTL {} s", part("ttl"))
    };
    let through = if side["proxied"] == true {
        "through the provider"
    } else {
        "visitors see this value"
    };
    let (kind, name, value) = (part("kind"), part("name"), part("value"));
    format!("{kind} {name} → {value} ({ttl}, {through})")
}

fn table(change: &impl Serialize) -> Table {
    let change = to_value(change).unwrap_or_default();
    let mut table = Table::record();
    table.pair("Domain", text(change.get("domainName")));
    table.pair("Account", text(change.get("account")));
    table.pair("Now", content(&change, "before"));
    table.pair("After", content(&change, "after"));
    table.pair("State", text(change.get("state")));
    table.pair("Asked by", asked_by(&change));
    if change["fault"].is_string() {
        table.pair("Why", text(change.get("fault")));
    }
    table.pair("Approve before", text(change.get("expiresAt")));
    table.pair("ID", text(change.get("id")));
    table
}

impl ChangeCommand {
    pub(in crate::domains) async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let wanted = match self {
            Self::List => return reading::run_waiting(invocation, &hub).await,
            Self::Show { id } => {
                return invocation.output.data(&show(&hub, id).await?, table);
            }
            Self::Approve { id } => return approve(invocation, &hub, id).await,
            Self::Create(args) => Wanted {
                kind: Some(args.kind),
                name: Some(args.name),
                value: Some(args.value),
                ttl: args.way.ttl,
                proxied: args.way.proxied,
                ..Wanted::at(args.place, Action::Create)
            },
            Self::Replace(args) => Wanted {
                record: Some(args.record),
                value: Some(args.value),
                ttl: args.way.ttl,
                proxied: args.way.proxied,
                ..Wanted::at(args.place, Action::Replace)
            },
            Self::Remove(args) => Wanted {
                record: Some(args.record),
                ..Wanted::at(args.place, Action::Remove)
            },
        };
        let change = prepare(&hub, wanted).await?;
        invocation.output.note(&*format!(
            "Nothing is written yet. To write it: anima domain change approve {}",
            change.id
        ));
        invocation.output.data(&change, table)
    }
}

impl Wanted {
    fn at(place: Place, action: Action) -> Self {
        Self {
            domain: place.domain,
            account: place.account,
            action,
            record: None,
            kind: None,
            name: None,
            value: None,
            ttl: None,
            proxied: false,
        }
    }
}

/// The domain with its state, its owner and its account: two accounts, and one account, can have
/// two domains of one name.
async fn place(hub: &Hub, change: &dns_change::DnsChangeParts) -> Result<String, Failure> {
    let accounts = super::accounts(hub).await?;
    let account = accounts.iter().find(|one| one.id == change.account);
    let gone = || Failure::NotFound {
        message: "The account of this change does not have its domain any more.".to_owned(),
        hint: Some(Hint::run("anima domain list")),
    };
    let account = account.ok_or_else(gone)?;
    let domains = super::domains(hub, account).await?;
    let domain = (domains.iter().find(|one| one.id == change.domain)).ok_or_else(gone)?;
    let state = to_value(&domain.state).unwrap_or_default();
    Ok(format!(
        "{} ({}, owner {}) in the account {}",
        domain.name,
        text(Some(&state)),
        domain.owner,
        account.label
    ))
}

/// `--yes` does not answer this question: a person approves each change of a live record.
async fn approve(invocation: &Invocation, hub: &Hub, id: String) -> Result<(), Failure> {
    if !invocation.prompter.interactive() {
        return Err(Failure::Usage {
            message: "A person approves a DNS change. Run this command in a terminal, without --no-input.".to_owned(),
            hint: None,
        });
    }
    let change = show(hub, id).await?;
    let shown = to_value(&change).unwrap_or_default();
    let place = place(hub, &change).await?;
    invocation.before_question(&format!(
        "{} on the live DNS of {}\n  now:   {}\n  after: {}\n  asked by {}",
        text(shown.get("action")),
        place,
        content(&shown, "before"),
        content(&shown, "after"),
        asked_by(&shown)
    ));
    let answer = invocation
        .prompter
        .ask("Write this change now? [y/N]", "a terminal")?;
    if !matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes") {
        return Err(Failure::Declined);
    }
    let mut variables = dns_change_approve::Variables {
        input: dns_change_approve::ApproveDnsChangeInput {
            id: change.id,
            digest: change.digest,
            totp_code: None,
        },
    };
    let mut done = hub.run::<DnsChangeApprove>(variables.clone()).await;
    let wants_code = |error: &HubError| error.fields().iter().any(|one| one.field == "totpCode");
    if done.as_ref().is_err_and(wants_code) {
        let code =
            (invocation.prompter).ask_secret("Code of your authenticator app", "a terminal")?;
        variables.input.totp_code = Some(code.trim().to_owned());
        done = hub.run::<DnsChangeApprove>(variables).await;
    }
    invocation.output.data(&done?.approve_dns_change, table)
}
