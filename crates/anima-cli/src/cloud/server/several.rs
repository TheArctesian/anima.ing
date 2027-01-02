//! Several servers in one order (CVM-034): the plan that a person confirms, the order, and what
//! became of each server.

use std::time::Duration;

use tokio::time::{Instant, sleep};

use super::create::{LONGEST_WAIT, Order, POLL};
use crate::cloud::documents::{
    CloudServersCreate, CloudServersOrder, CloudServersPlan, CloudServersRetry,
    cloud_servers_create, cloud_servers_order, cloud_servers_plan, cloud_servers_retry,
};
use crate::failure::Failure;
use crate::hub::{Hub, HubError};
use crate::invocation::Invocation;
use crate::output::{Table, text::enum_name};
use cloud_servers_order::{
    CloudServerState, CloudServersOrderCloudServersOrder as Ordered,
    CloudServersOrderCloudServersOrderLines as Line, CloudServersOrderLineState as LineState,
};
use cloud_servers_plan::CloudServersPlanCloudServersPlan as Plan;

/// The hub sends the servers of an order one after the other.
const NEXT: Duration = Duration::from_secs(2);

#[derive(Debug, clap::Args)]
pub struct RetryArgs {
    /// The ID of the order, as `anima cloud server create --count` gave it.
    order: String,
    /// Return when each server is ordered or refused. `anima cloud server list` shows the rest.
    #[arg(long)]
    no_wait: bool,
}

/// The servers that a person or an agent confirmed from a plan.
pub struct Confirmed {
    pub order: String,
    pub names: Vec<String>,
    pub monthly: Option<f64>,
}

/// What `count` servers of the kind `order` are called and cost. `order.name` is the base.
///
/// # Errors
/// The refusal of the hub, or of the provider through it.
pub async fn plan(
    hub: &Hub,
    account: String,
    (order, count): (&Order, i64),
) -> Result<Plan, HubError> {
    let input = cloud_servers_plan::CloudServersPlanInput {
        account,
        name: order.name.clone(),
        count,
        location: order.location.clone(),
        type_: order.kind.clone(),
        size: order.size().map(|(cores, memory_mb, disk_gb)| {
            cloud_servers_plan::CloudServerSizeInput {
                cores,
                memory_mb,
                disk_gb,
            }
        }),
    };
    let variables = cloud_servers_plan::Variables { input };
    Ok((hub.run::<CloudServersPlan>(variables).await?).cloud_servers_plan)
}

/// Orders the servers of a plan. The same order a second time makes nothing.
///
/// # Errors
/// The refusal of the hub: then it made none of them.
pub async fn send(
    hub: &Hub,
    account: String,
    (order, confirmed): (Order, Confirmed),
) -> Result<Ordered, HubError> {
    let size = order.size().map(|(cores, memory_mb, disk_gb)| {
        cloud_servers_create::CloudServerSizeInput {
            cores,
            memory_mb,
            disk_gb,
        }
    });
    let input = cloud_servers_create::CreateCloudServersInput {
        order: confirmed.order.clone(),
        account,
        names: confirmed.names,
        location: order.location,
        image: order.image,
        type_: order.kind,
        size,
        ssh_keys: order.ssh_keys,
        end: Some(cloud_servers_create::CloudServerEndInput {
            delete_after_hours: order.end.delete_after_hours,
            idle_minutes: order.end.idle_minutes,
        }),
        monthly: confirmed.monthly,
    };
    hub.run::<CloudServersCreate>(cloud_servers_create::Variables { input })
        .await?;
    read(hub, confirmed.order).await
}

/// Orders the refused servers of an order again.
///
/// # Errors
/// The refusal of the hub.
pub async fn retry(hub: &Hub, order: String) -> Result<Ordered, HubError> {
    let variables = cloud_servers_retry::Variables {
        order: order.clone(),
    };
    hub.run::<CloudServersRetry>(variables).await?;
    read(hub, order).await
}

/// # Errors
/// The refusal of the hub, for example for an order that it does not have.
pub async fn read(hub: &Hub, id: String) -> Result<Ordered, HubError> {
    let answer = hub.run::<CloudServersOrder>(cloud_servers_order::Variables { id });
    Ok(answer.await?.cloud_servers_order)
}

/// Asks once for the exact total, then orders and follows the servers.
pub async fn create(
    invocation: &Invocation,
    (account, provider): (String, &str),
    (order, count, no_wait): (Order, i64, bool),
) -> Result<(), Failure> {
    let hub = invocation.hub()?;
    let plan = plan(&hub, account.clone(), (&order, count)).await?;
    if let Some(message) = plan.refusal {
        return Err(Failure::Conflict { message });
    }
    let currency = &plan.account.currency;
    let price = match (plan.monthly_each, plan.monthly) {
        _ if order.kind.is_none() => "They run on your own hardware.".to_owned(),
        (Some(each), Some(all)) => format!(
            "Each costs {each:.2} {currency} a month, all {count} together {all:.2} {currency} a month, before tax."
        ),
        _ => format!("{provider} does not say the price here. Look at its price list first."),
    };
    invocation.before_question(&format!(
        "{} at {} in {}. {price} {provider} bills your account until each one is deleted.",
        plan.names.join(", "),
        plan.account.label,
        order.location,
    ));
    if plan.account.monthly_limit.is_none() && plan.monthly.is_some_and(|all| all > 0.0) {
        invocation.before_question(&format!(
            "This account has no monthly limit. To set one: anima cloud account limit \"{}\" --monthly AMOUNT",
            plan.account.label
        ));
    }
    let question = match plan.monthly {
        Some(all) if all > 0.0 => format!("Make {count} servers for {all:.2} {currency} a month?"),
        _ => format!("Make {count} servers?"),
    };
    (invocation.prompter).confirm(&question)?;
    let confirmed = Confirmed {
        order: plan.order,
        names: plan.names,
        monthly: plan.monthly,
    };
    let ordered = send(&hub, account, (order, confirmed)).await?;
    follow(invocation, &hub, (ordered, no_wait)).await
}

impl RetryArgs {
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let order = read(&hub, self.order).await?;
        let refused: Vec<&str> = (order.lines.iter())
            .filter(|line| line.state == LineState::REFUSED)
            .map(|line| line.name.as_str())
            .collect();
        if refused.is_empty() {
            invocation
                .output
                .note("Each server of this order was ordered. Nothing to try again.");
            return shown(invocation, &order);
        }
        invocation.before_question(&format!(
            "{} at {}, at the price that you confirmed for the order.",
            refused.join(", "),
            order.account.label
        ));
        (invocation.prompter).confirm("Order the refused servers again?")?;
        let ordered = retry(&hub, order.id).await?;
        follow(invocation, &hub, (ordered, self.no_wait)).await
    }
}

/// Shows what became of each server, and ends with a failure when one was not made.
async fn follow(
    invocation: &Invocation,
    hub: &Hub,
    (first, no_wait): (Ordered, bool),
) -> Result<(), Failure> {
    let end = Instant::now() + LONGEST_WAIT;
    let id = first.id.clone();
    let mut order = first;
    let mut told = false;
    while Instant::now() < end {
        let sent = !order
            .lines
            .iter()
            .any(|line| line.state == LineState::WAITING);
        if sent && !told {
            told = true;
            invocation
                .output
                .note("The servers are ordered. They usually join in some minutes.");
        }
        if sent && (no_wait || order.lines.iter().all(is_settled)) {
            break;
        }
        sleep(if sent { POLL } else { NEXT }).await;
        // The hub can be out of reach for a moment; it works on the order without us.
        if let Ok(now) = read(hub, id.clone()).await {
            order = now;
        }
    }
    shown(invocation, &order)?;
    ended(&order, no_wait)
}

/// Whether nothing more happens to the server by itself.
fn is_settled(line: &Line) -> bool {
    line.state == LineState::REFUSED
        || line.server.as_ref().is_none_or(|server| {
            matches!(
                server.state,
                CloudServerState::JOINED | CloudServerState::FAILED
            )
        })
}

fn ended(order: &Ordered, no_wait: bool) -> Result<(), Failure> {
    let count = |wanted: fn(&Line) -> bool| order.lines.iter().filter(|one| wanted(one)).count();
    let refused = count(|line| line.state == LineState::REFUSED);
    if refused > 0 {
        return Err(Failure::Ended {
            message: format!(
                "{refused} of {} servers were not made and cost nothing. To order only those again: anima cloud server retry {}",
                order.lines.len(),
                order.id
            ),
            status: 1,
        });
    }
    let away = count(|line| {
        (line.server.as_ref()).is_none_or(|server| server.state != CloudServerState::JOINED)
    });
    if no_wait || away == 0 {
        return Ok(());
    }
    Err(Failure::Ended {
        message: format!(
            "{away} of {} servers did not become a device. They can still cost money: look with `anima cloud server list`.",
            order.lines.len()
        ),
        status: 1,
    })
}

fn shown(invocation: &Invocation, order: &Ordered) -> Result<(), Failure> {
    invocation.output.data(order, |order| {
        let mut table = Table::new(vec!["NAME", "ORDER", "SERVER", "DEVICE", "FAULT"]);
        for line in &order.lines {
            let server = line.server.as_ref();
            let device = server.and_then(|server| server.device.as_ref());
            let fault = (line.fault.as_deref())
                .or_else(|| server.and_then(|server| server.fault.as_deref()));
            table.row(vec![
                line.name.as_str().into(),
                enum_name(&line.state).into(),
                (server.map_or_default(|server| enum_name(&server.state))).into(),
                (device.map_or_default(|device| device.id.as_str())).into(),
                fault.unwrap_or_default().into(),
            ]);
        }
        table
    })
}
