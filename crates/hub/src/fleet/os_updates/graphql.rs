mod reports;

pub use reports::{ReportsOf, device_report, expected_offline_until, history, reports_loader};

use async_graphql::{Context, ID, InputObject, Json, Object, Result};
use serde_json::{Value, json};

use super::{Connection, OsUpdateAction, run};
use crate::{
    api_errors::{ErrorCode, coded, internal, schema_dependency},
    fleet::{
        access::{Authenticated, person_only},
        credentials::Vault,
        devices,
        events::{AuditAction, AuditTarget, Severity, Source, Trail, TrailEntry},
        ssh,
        targets::AddressPolicy,
    },
    ids::DeviceId,
};
use sqlx::PgPool;

#[derive(Default)]
pub struct Query;

#[Object(name = "OsUpdatesQuery")]
impl Query {
    #[graphql(guard = "Authenticated")]
    async fn device_os_update(&self, ctx: &Context<'_>, device_id: ID) -> Result<Json<Value>> {
        let (_, mut link) = connection(ctx, device_id, false).await?;
        run(&mut link, None, None)
            .await
            .map(Json)
            .map_err(|error| refusal(&error))
    }

    /// The OS devices of the fleet with their newest reports and their releases (AOS-034).
    #[graphql(guard = "Authenticated")]
    async fn os_update_fleet(&self, ctx: &Context<'_>) -> Result<reports::OsUpdateFleet> {
        reports::fleet(ctx).await
    }
}

#[derive(InputObject)]
pub struct OsUpdateRequest {
    action: OsUpdateAction,
    #[graphql(default)]
    confirmed: bool,
    review_revision: Option<String>,
    starts_at: Option<String>,
    ends_at: Option<String>,
    window_id: Option<String>,
}

#[derive(Default)]
pub struct Mutation;

#[Object(name = "OsUpdatesMutation")]
impl Mutation {
    #[graphql(guard = "Authenticated")]
    async fn request_device_os_update(
        &self,
        ctx: &Context<'_>,
        device_id: ID,
        input: OsUpdateRequest,
    ) -> Result<bool> {
        person_only(ctx)?;
        let OsUpdateRequest {
            action,
            confirmed,
            review_revision,
            starts_at,
            ends_at,
            window_id,
        } = input;
        let review = validate_review(action, confirmed, review_revision.as_deref())?;
        let frame = super::window::frame(
            action,
            review,
            (starts_at.as_deref(), ends_at.as_deref()),
            window_id.as_deref(),
        )
        .map_err(|_| {
            coded(
                "Choose a valid restart window or its current ID.",
                ErrorCode::Validation,
            )
        })?;
        let (device, mut link) = connection(ctx, device_id, frame.is_some()).await?;
        let db = schema_dependency::<PgPool>(ctx)?;
        let mut tx = db.begin().await.map_err(internal)?;
        Trail::from_context(ctx)?
            .write(
                &mut tx,
                TrailEntry {
                    source: Source::Device,
                    severity: Severity::Info,
                    device: Some((device.id, device.name.clone())),
                    message: format!("OS update {action:?} requested for {}.", device.name),
                    action: AuditAction::Update,
                    target: AuditTarget::Device(device.id),
                    change: json!({"osUpdate":format!("{action:?}"),"confirmed":confirmed,"reviewRevision":review_revision,"startsAt":starts_at,"endsAt":ends_at,"windowId":window_id}),
                },
            )
            .await
            .map_err(internal)?;
        tx.commit().await.map_err(internal)?;
        let result = match frame {
            Some(command) => super::window::request(&mut link, &command).await,
            None => run(&mut link, Some(action), review).await,
        }
        .map_err(|error| refusal(&error))?;
        Ok(result["requested"] == true)
    }
}

async fn connection(
    ctx: &Context<'_>,
    id: ID,
    enrolled_only: bool,
) -> Result<(devices::Device, Connection)> {
    let id = id
        .parse::<DeviceId>()
        .map_err(|_| coded("Invalid device id.", ErrorCode::Validation))?;
    let db = schema_dependency::<PgPool>(ctx)?;
    let device = devices::get(db, id).await.map_err(|error| match error {
        devices::Error::NotFound(_) => coded("No such device.", ErrorCode::NotFound),
        other => internal(other),
    })?;
    let policy = schema_dependency::<AddressPolicy>(ctx)?;
    let address = device
        .host
        .parse::<std::net::Ipv6Addr>()
        .ok()
        .filter(|ip| crate::fleet::targets::on_link((*ip).into()) && policy.permits((*ip).into()))
        .ok_or_else(|| {
            coded(
                "OS updates require the device's private Anima connection.",
                ErrorCode::Conflict,
            )
        })?;
    // Older links ignore the open request. Only fall back before sending any action.
    if let Ok(stream) = crate::fleet::targets::os_update(policy, address).await {
        return Ok((device, Connection::Enrolled(stream)));
    }
    if enrolled_only {
        return Err(refusal(&super::Error::Unsupported));
    }
    let link = ssh::link(
        db,
        schema_dependency::<Vault>(ctx)?,
        policy,
        &device,
        Trail::from_context(ctx)?.now,
    )
    .await
    .map_err(|error| match error {
        ssh::LinkError::NoCredential | ssh::LinkError::NoHostKey | ssh::LinkError::SshOff =>
            coded("Anima could not open the node’s update channel. Check that it is online. Older nodes need a one-time signed upgrade through the console or configured SSH.", ErrorCode::Unavailable),
        other => refusal(&other.into()),
    })?;
    Ok((device, Connection::Legacy(Box::new(link))))
}

fn refusal(error: &super::Error) -> async_graphql::Error {
    let code = if matches!(error, super::Error::ReviewChanged) {
        ErrorCode::Conflict
    } else {
        ErrorCode::Unavailable
    };
    coded(error.to_string(), code)
}

fn review_required() -> async_graphql::Error {
    coded(
        "Review the current update before restarting.",
        ErrorCode::Validation,
    )
}

fn validate_review(
    action: OsUpdateAction,
    confirmed: bool,
    revision: Option<&str>,
) -> Result<Option<&str>> {
    if action.restarts() && !confirmed {
        return Err(coded(
            "Confirm restarting the device first.",
            ErrorCode::Validation,
        ));
    }
    Ok(match revision {
        None if !action.restarts() => None,
        Some(revision) if action.restarts() && revision.len() == 64 => {
            ssh::HexDigits::parse(revision).ok_or_else(review_required)?;
            Some(revision)
        }
        _ => return Err(review_required()),
    })
}
