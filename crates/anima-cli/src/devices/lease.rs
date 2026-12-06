//! Request and manage Code test device leases (TH141).

use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use crate::{
    failure::Failure,
    hub::subscription::Subscription,
    invocation::Invocation,
    output::{
        Table,
        stream::{self, Reader},
    },
};

mod documents;
use documents::{
    AndroidEmulatorOffers, DeviceLeaseConfirmPhone, DeviceLeaseList, DeviceLeasePhoneReceipt,
    DeviceLeaseRelease, DeviceLeaseRenew, DeviceLeaseRequest, DeviceLeaseWatch,
    android_emulator_offers, device_lease_confirm_phone, device_lease_list,
    device_lease_phone_receipt, device_lease_release, device_lease_renew, device_lease_request,
    device_lease_watch,
};

#[derive(Debug, clap::Subcommand)]
pub enum LeaseCommand {
    /// List device leases visible to this token.
    List,
    /// List fresh Android emulator image and hardware profile pairs.
    AndroidOffers,
    /// Watch the current status and changes of one lease.
    Watch(WatchArgs),
    /// Request a test device from the hub.
    Request(RequestArgs),
    /// Extend the exact generation of a lease.
    Renew(LeaseArgs),
    /// End the exact generation of a lease and queue cleanup when needed.
    Release(LeaseArgs),
    /// Read the itemized cleanup receipt of a returned test phone.
    PhoneCleanupReceipt(LeaseArgs),
    /// Confirm cleanup before a returned test phone is available again.
    ConfirmPhoneCleanup(PhoneConfirmation),
}

#[derive(Debug, clap::Args)]
pub struct WatchArgs {
    /// The lease ID.
    id: Uuid,
}

#[derive(Debug, clap::Args)]
pub struct LeaseArgs {
    /// The lease ID.
    id: Uuid,
    #[arg(long)]
    generation: i32,
}

#[derive(Debug, clap::Args)]
pub struct PhoneConfirmation {
    #[command(flatten)]
    lease: LeaseArgs,
    /// The receipt ID shown by phone-cleanup-receipt.
    #[arg(long)]
    receipt: Uuid,
}

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
enum Platform {
    Ios,
    Android,
}

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
enum Kind {
    Simulator,
    Emulator,
    TestPhone,
}

#[derive(Debug, clap::Args)]
pub struct RequestArgs {
    /// Reuse this ID to retry the same request safely.
    #[arg(long)]
    request_id: Uuid,
    #[arg(long, value_enum)]
    platform: Platform,
    #[arg(long, value_enum)]
    kind: Kind,
    /// The iOS runtime from inventory or the image from `android-offers`.
    #[arg(long)]
    runtime: Option<String>,
    /// The iOS type from inventory or the matching profile from `android-offers`.
    #[arg(long)]
    device_type: Option<String>,
    /// The enrolled test phone's ID.
    #[arg(long)]
    phone: Option<Uuid>,
}

impl RequestArgs {
    fn input(self) -> device_lease_request::RequestDeviceLeaseInput {
        use device_lease_request::{DeviceLeaseKind, DeviceLeasePlatform};
        device_lease_request::RequestDeviceLeaseInput {
            request_id: self.request_id.to_string(),
            platform: match self.platform {
                Platform::Ios => DeviceLeasePlatform::IOS,
                Platform::Android => DeviceLeasePlatform::ANDROID,
            },
            kind: match self.kind {
                Kind::Simulator => DeviceLeaseKind::SIMULATOR,
                Kind::Emulator => DeviceLeaseKind::EMULATOR,
                Kind::TestPhone => DeviceLeaseKind::TEST_PHONE,
            },
            runtime_id: self.runtime,
            device_type_id: self.device_type,
            test_phone_id: self.phone.map(|phone| phone.to_string()),
        }
    }
}

impl LeaseCommand {
    /// Run the lease operation against the configured hub.
    ///
    /// # Errors
    ///
    /// Returns the hub's refusal or a local output error.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        match self {
            Self::Watch(args) => args.run(invocation).await,
            Self::List => {
                let result = hub
                    .run::<DeviceLeaseList>(device_lease_list::Variables)
                    .await?;
                show(invocation, result.device_leases)
            }
            Self::AndroidOffers => {
                let result = hub
                    .run::<AndroidEmulatorOffers>(android_emulator_offers::Variables)
                    .await?;
                android_offers(invocation, &result.android_emulator_offers)
            }
            Self::Request(args) => {
                let result = hub
                    .run::<DeviceLeaseRequest>(device_lease_request::Variables {
                        input: args.input(),
                    })
                    .await?;
                show(invocation, result.request_device_lease)
            }
            Self::Renew(args) => {
                let result = hub
                    .run::<DeviceLeaseRenew>(device_lease_renew::Variables {
                        id: args.id.to_string(),
                        generation: i64::from(args.generation),
                    })
                    .await?;
                show(invocation, result.renew_device_lease)
            }
            Self::Release(args) => {
                let result = hub
                    .run::<DeviceLeaseRelease>(device_lease_release::Variables {
                        id: args.id.to_string(),
                        generation: i64::from(args.generation),
                    })
                    .await?;
                show(invocation, result.release_device_lease)
            }
            Self::PhoneCleanupReceipt(args) => {
                let result = hub
                    .run::<DeviceLeasePhoneReceipt>(device_lease_phone_receipt::Variables {
                        id: args.id.to_string(),
                        generation: i64::from(args.generation),
                    })
                    .await?;
                show(invocation, result.device_lease_phone_cleanup_receipt)
            }
            Self::ConfirmPhoneCleanup(args) => {
                let result = hub
                    .run::<DeviceLeaseConfirmPhone>(device_lease_confirm_phone::Variables {
                        id: args.lease.id.to_string(),
                        generation: i64::from(args.lease.generation),
                        receipt: args.receipt.to_string(),
                    })
                    .await?;
                show(invocation, result.confirm_device_lease_phone_cleanup)
            }
        }
    }
}

impl WatchArgs {
    async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let variables = device_lease_watch::Variables {
            id: self.id.to_string(),
        };
        let mut updates = Subscription::open::<DeviceLeaseWatch>(&hub, variables).await?;
        while let Some(answer) = updates.next().await {
            let view = serde_json::to_value(answer?.device_lease_changed).map_err(|error| {
                Failure::Write {
                    reason: error.to_string(),
                }
            })?;
            if stream::emit(invocation.output.json(), &view, |lease| {
                format!(
                    "{}  {}  {}",
                    lease["id"].as_str().unwrap_or("—"),
                    lease["generation"],
                    lease["stage"].as_str().unwrap_or("—"),
                )
            })? == Reader::Gone
            {
                break;
            }
        }
        Ok(())
    }
}

fn android_offers(
    invocation: &Invocation,
    offers: &[android_emulator_offers::AndroidEmulatorOffersAndroidEmulatorOffers],
) -> Result<(), Failure> {
    invocation.output.data(&offers, |offers| {
        let mut table = Table::new(vec!["IMAGE", "HARDWARE PROFILE", "EXPIRES"]);
        for offer in *offers {
            table.row(vec![
                offer.runtime_id.clone().into(),
                offer.device_type_id.clone().into(),
                offer.expires_at.clone().into(),
            ]);
        }
        table
    })
}

fn show(invocation: &Invocation, lease: impl Serialize) -> Result<(), Failure> {
    let value = serde_json::to_value(lease).map_err(|error| Failure::Write {
        reason: error.to_string(),
    })?;
    invocation.output.data(&value, |value| {
        let mut table = Table::new(vec![
            "LEASE",
            "GENERATION",
            "PLATFORM",
            "KIND",
            "STAGE",
            "ENDS",
        ]);
        let rows = value
            .as_array()
            .map_or_else(|| std::slice::from_ref(value), Vec::as_slice);
        for row in rows {
            let field = |name: &str| row.get(name).and_then(Value::as_str).unwrap_or("—");
            table.row(vec![
                field("id").into(),
                row["generation"].to_string().into(),
                field("platform").into(),
                field("kind").into(),
                field("stage").into(),
                field("endsAt").into(),
            ]);
        }
        table
    })
}
