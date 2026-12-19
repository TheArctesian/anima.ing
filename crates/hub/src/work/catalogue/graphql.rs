//! The K1 roots of the catalogue (HOST-047, tasks H38 and H60) and of the hardware profiles (AOS-051).
//! An API key may ask for the install of a tested entry (R-234), but not of a shell (OD-HOST-54) or of a generated entry with no passed test on a machine.
//! An install that no refusal stops queues a managed apply, which needs an operator session.

use async_graphql::{Context, ID, Object, Result};

use super::files_of;
use super::model::{EntryClass, Tier, protocol_names};
use super::parts::{
    EntryNeeds, EntryPaidHosting, GeneratedFrom, NetworkPort, OptionalPart, Port, Stream,
};
use super::profiles::{HardwareProfile, hardware_profiles};
use super::{Ask, EntryKind, Install, Listed, MarkKind, Refusal, entries, entry, install};
use crate::{
    api_errors::{FieldError, internal, invalid},
    fleet::access::{Authenticated, Identity},
    ids::DeviceId,
    work::containers::graphql::{ApplicationApplyRequest, queue_new},
};

/// The answer to an install: the refusal, or the apply that the hub queued (K1
/// `CatalogueInstall`).
pub struct Installed {
    install: Install,
    apply: Option<ApplicationApplyRequest>,
}

/// True when the request is a person signed in to the Anima app in a browser (OD-HOST-54).
fn in_browser(ctx: &Context<'_>) -> bool {
    ctx.data_opt::<Identity>()
        .is_some_and(Identity::is_person_in_browser)
}

#[derive(Default)]
pub struct Query;

#[derive(Default)]
pub struct Mutation;

/// Merged into the root `Query`.
#[Object(name = "CatalogueQuery")]
impl Query {
    /// Each entry of the catalogue that passed the static test, in the order of the
    /// identifiers.
    #[graphql(guard = "Authenticated")]
    async fn catalogue_entries(&self) -> &'static [Listed] {
        entries()
    }

    /// The listed entry with this identifier; null when none is listed.
    #[graphql(guard = "Authenticated")]
    async fn catalogue_entry(&self, id: String) -> Option<&'static Listed> {
        entry(&id)
    }

    /// Each GPU hardware profile of Anima OS, in the order of `os/profiles/default.nix`
    /// (AOS-051). No mutation changes it.
    #[graphql(guard = "Authenticated")]
    async fn hardware_profiles(&self) -> Vec<HardwareProfile> {
        hardware_profiles()
    }
}

/// Merged into the root `Mutation`.
#[Object(name = "CatalogueMutation")]
impl Mutation {
    /// Asks for the install of an entry on a device. A shell needs a person in the Anima app in
    /// a browser, a generated entry needs `digest`, the digest of its image, and, from anything
    /// but that app, a passed test on a machine with that image, and an entry with a database
    /// waits for task H6. An install that none of these stops queues the Compose file of the
    /// entry as a new managed application of the device, with a new value for each generated
    /// variable (task H60).
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "K1 fixes the argument list of Mutation.installCatalogueEntry"
    )]
    async fn install_catalogue_entry(
        &self,
        ctx: &Context<'_>,
        entry_id: String,
        device_id: ID,
        digest: Option<String>,
    ) -> Result<Installed> {
        let device = device_id
            .parse::<DeviceId>()
            .map_err(|_| invalid(&[FieldError::new("deviceId", "That device id is not valid.")]))?;
        let ask = Ask {
            in_browser: in_browser(ctx),
            digest: digest.as_deref(),
        };
        let listed = entry(&entry_id);
        let answer = install(listed, ask);
        let apply = match (listed, answer.refusal) {
            (Some(listed), None) => {
                let files = files_of(listed).map_err(internal)?;
                Some(queue_new(ctx, "installCatalogueEntry", device, files).await?)
            }
            _ => None,
        };
        Ok(Installed {
            install: answer,
            apply,
        })
    }
}

#[Object(name = "CatalogueInstall")]
impl Installed {
    /// Why the hub does not install the entry; null when it queued the install.
    async fn refusal(&self) -> Option<Refusal> {
        self.install.refusal
    }

    /// The fixed text of the refusal, for a person.
    async fn reason(&self) -> Option<&'static str> {
        self.install.refusal.map(Refusal::reason)
    }

    /// The entry publishes a port on the network: the machine needs "Open to the network".
    async fn needs_open_to_network(&self) -> bool {
        self.install.needs_open_to_network
    }

    /// The managed apply that the hub queued; null with a refusal.
    async fn apply(&self) -> Option<&ApplicationApplyRequest> {
        self.apply.as_ref()
    }
}

#[Object(name = "CatalogueEntry")]
impl Listed {
    /// Recipe-approved settings for separate Catalogue override review.
    async fn override_slots(&self) -> Vec<super::overrides::CatalogueOverrideSlot> {
        if self.tested_with_its_images() {
            self.entry
                .anima
                .override_slots
                .iter()
                .map(Into::into)
                .collect()
        } else {
            Vec::new()
        }
    }

    async fn id(&self) -> &str {
        &self.entry.id
    }

    async fn name(&self) -> &str {
        &self.entry.name
    }

    async fn description(&self) -> &str {
        &self.entry.description
    }

    /// The version of the application.
    async fn version(&self) -> &str {
        &self.entry.version
    }

    /// The revision of the shipped recipe accepted by Hosting handoff.
    async fn hosting_revision(&self) -> &str {
        &self.revision
    }

    async fn author(&self) -> &str {
        &self.entry.author
    }

    async fn tags(&self) -> &[String] {
        &self.entry.tags
    }

    async fn kind(&self) -> EntryKind {
        self.entry.anima.kind.into()
    }

    /// An `https://` address of the icon, or null.
    async fn icon_url(&self) -> Option<&str> {
        self.entry.icon_url.as_deref()
    }

    async fn documentation_url(&self) -> &str {
        &self.entry.documentation_url
    }

    /// What the entry needs beyond the default rules of a Compose file.
    async fn marks(&self) -> Vec<MarkKind> {
        self.entry.anima.marks.iter().map(MarkKind::from).collect()
    }

    /// The ports on the network of the `NETWORK_PORT` marks.
    async fn network_ports(&self) -> Vec<NetworkPort> {
        self.ports_on_network()
            .into_iter()
            .map(|(port, protocols)| {
                NetworkPort(Port {
                    port,
                    protocols: protocol_names(&protocols),
                })
            })
            .collect()
    }

    /// What a person may do with the entry: an application, or a shell (OD-HOST-54).
    async fn class(&self) -> EntryClass {
        self.entry.anima.class.into()
    }

    /// Tested by Anima (tier 1) or generated from the data of a publisher (tier 2).
    async fn tier(&self) -> Tier {
        self.tier_of_origin()
    }

    /// The publisher of a generated entry; null for a tested entry.
    async fn origin(&self) -> Option<GeneratedFrom<'_>> {
        self.entry.anima.origin.as_ref().map(GeneratedFrom)
    }

    /// The person who reviewed the generated entry; null when no person did, as for a tested
    /// entry (SF-255).
    async fn reviewed_by(&self) -> Option<&str> {
        self.read_by().map(|(by, _)| by)
    }

    /// The day (`YYYY-MM-DD`) of that review; null when no person reviewed the entry.
    async fn reviewed_on(&self) -> Option<&str> {
        self.read_by().map(|(_, on)| on)
    }

    /// The published ports other than the port of the test.
    async fn streams(&self) -> Vec<Stream> {
        (self.entry.anima.streams.iter())
            .map(|stream| {
                Stream(Port {
                    port: stream.port,
                    protocols: protocol_names(&stream.protocols),
                })
            })
            .collect()
    }

    /// The parts of the application that are off.
    async fn optional_parts(&self) -> Vec<OptionalPart<'_>> {
        self.entry.anima.optional.iter().map(OptionalPart).collect()
    }

    /// The digest of each image (`sha256:` and 64 hexadecimal digits).
    async fn digests(&self) -> Vec<&str> {
        self.image_digests()
    }

    /// The day (`YYYY-MM-DD`) of the last test on a machine, which passed; null: not tested on
    /// a machine.
    async fn last_machine_test(&self) -> Option<&str> {
        self.machine_test_day()
    }

    /// The day (`YYYY-MM-DD`) of the last pin of the image digests.
    async fn pinned(&self) -> &str {
        &self.entry.anima.pinned
    }

    /// What the hub answers to an install of this entry by this request, with no digest.
    async fn install(&self, ctx: &Context<'_>) -> Installed {
        let ask = Ask {
            in_browser: in_browser(ctx),
            digest: None,
        };
        Installed {
            install: install(Some(self), ask),
            apply: None,
        }
    }

    /// The text of the Compose file. It holds no secret.
    async fn compose_file(&self) -> &str {
        &self.compose
    }

    /// The names of the variables of the environment file, never a value.
    async fn environment_variables(&self) -> &[String] {
        &self.variables
    }

    /// What the application needs of a machine; null when nobody read it (HOST-058).
    async fn needs(&self) -> Option<EntryNeeds<'_>> {
        self.entry.anima.needs.as_ref().map(EntryNeeds)
    }

    /// The licence of the upstream project; null when nobody read it (HOST-059).
    async fn paid_hosting(&self) -> Option<EntryPaidHosting<'_>> {
        self.entry.anima.paid_hosting.as_ref().map(EntryPaidHosting)
    }

    /// The kinds of graphics processor of the GPU forms of the recipe (task H280).
    async fn gpu_forms(&self) -> Vec<&'static str> {
        self.gpu_forms
            .iter()
            .map(|form| form.backend.name())
            .collect()
    }
}
