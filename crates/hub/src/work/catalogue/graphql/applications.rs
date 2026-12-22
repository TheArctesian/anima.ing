//! The K1 root `catalogueApplications` (tasks H317 and H320): each application that the hub
//! installed on a device from the catalogue, against the catalogue now, with the notes and the
//! change of the recipe of an offered update. A read of records of the hub: no machine is
//! reached and nothing changes. It never reads the environment file of a machine, and the recipe
//! files hold no secret, so a read key may read it.

use std::sync::Arc;

use async_graphql::{Context, ID, Object, Result, SimpleObject};
use catalogue::gpu::Backend;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid, pool, schema_dependency},
    clock::Clock,
    fleet::access::Authenticated,
    ids::DeviceId,
    work::{
        catalogue::{
            Listed, entry,
            installed::{
                Installed, Recipe, Skipped, State, notes_between, of_device, offer, record, unified,
            },
            parts::{EntryDeprecation, EntryVersionNote},
        },
        containers::{
            self,
            graphql::{ApplicationApplyRequest, queue_new_in},
            skips::{self, Skip, SkipKind},
        },
    },
};

/// Queues the install of `listed` in the form of `backend` on `device` and records it (task
/// H317), in one transaction: an install that the hub does not record is not queued.
pub(super) async fn queue_install(
    ctx: &Context<'_>,
    (listed, backend): (&Listed, Option<Backend>),
    device: DeviceId,
    files: (String, String),
) -> Result<ApplicationApplyRequest> {
    let application = Uuid::now_v7();
    let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
    let mut tx = pool(ctx)?.begin().await.map_err(internal)?;
    let root = ("installCatalogueEntry", device, application);
    let apply = queue_new_in(ctx, &mut tx, root, files).await?;
    let installed = Installed::of(listed, backend, (application, device), now);
    record(&mut tx, &installed).await.map_err(internal)?;
    tx.commit().await.map_err(internal)?;
    Ok(apply)
}

/// One application that the hub installed from the catalogue, against the catalogue now (K1
/// `CatalogueApplication`).
pub struct Application {
    installed: Installed,
    listed: Option<&'static Listed>,
    state: State,
}

impl Application {
    fn new(installed: Installed, skips: &[Skip]) -> Self {
        let listed = entry(&installed.entry);
        let skipped: Vec<Skipped<'_>> = (skips.iter())
            .filter(|skip| skip.kind == SkipKind::EntryVersion && skip.subject == installed.entry)
            .filter_map(|skip| {
                Some(Skipped {
                    version: &skip.skipped,
                    recipe_revision: skip.revision.as_deref()?,
                })
            })
            .collect();
        let state = offer(&installed, listed, &skipped);
        Self {
            installed,
            listed,
            state,
        }
    }
}

#[Object(name = "CatalogueApplication")]
impl Application {
    async fn application_id(&self) -> ID {
        ID(self.installed.application.to_string())
    }

    async fn device_id(&self) -> ID {
        ID(self.installed.device.to_string())
    }

    async fn entry_id(&self) -> &str {
        &self.installed.entry
    }

    /// The name of the entry at the install.
    async fn name(&self) -> &str {
        &self.installed.name
    }

    /// The version of the entry at the install.
    async fn version(&self) -> &str {
        &self.installed.version
    }

    /// The revision of the entry at the install (HOST-065).
    async fn revision(&self) -> u32 {
        self.installed.revision
    }

    async fn installed_at(&self) -> DateTime<Utc> {
        self.installed.installed_at
    }

    async fn state(&self) -> State {
        self.state
    }

    /// The deprecation of the entry now; null when it is not deprecated or left the catalogue.
    async fn deprecated(&self) -> Option<EntryDeprecation<'static>> {
        let listed = self.listed?;
        listed.entry.anima.deprecated.as_ref().map(EntryDeprecation)
    }

    /// The update that the catalogue offers, for `UPDATE` and `SKIPPED`; null otherwise.
    async fn update(&self) -> Option<Update<'_>> {
        let listed = self.listed?;
        matches!(self.state, State::Update | State::Skipped).then_some(Update {
            installed: &self.installed,
            listed,
        })
    }
}

/// The update to the entry that the catalogue pins now (K1 `CatalogueUpdate`).
pub struct Update<'a> {
    installed: &'a Installed,
    listed: &'static Listed,
}

/// The change of one recipe file, as a unified diff (K1 `CatalogueRecipeChange`).
#[derive(SimpleObject)]
#[graphql(name = "CatalogueRecipeChange")]
pub struct Change {
    /// The file of the recipe: `compose.yaml` or its GPU form, or `environment.example`.
    file: String,
    /// The unified diff of the installed file against the offered one, three lines of context.
    diff: String,
}

impl Update<'_> {
    /// The Compose file of the update: the GPU form of the install, while the recipe has it.
    fn compose_file(&self) -> &'static str {
        let backend = (self.installed.backend)
            .filter(|backend| self.listed.form_backends().contains(backend));
        backend.map_or("compose.yaml", Backend::file)
    }
}

#[Object(name = "CatalogueUpdate")]
impl Update<'_> {
    /// The version that the catalogue pins now.
    async fn version(&self) -> &str {
        &self.listed.entry.version
    }

    /// The revision of the entry that the catalogue pins now.
    async fn revision(&self) -> u32 {
        self.listed.entry.anima.revision
    }

    /// The notes of each version that the update crosses, newest first (HOST-057); empty when
    /// none was written.
    async fn notes(&self) -> Vec<EntryVersionNote<'static>> {
        let notes = &self.listed.entry.anima.version_notes;
        let (installed, offered) = (&self.installed.version, &self.listed.entry.version);
        (notes_between(notes, installed, offered).into_iter())
            .map(EntryVersionNote)
            .collect()
    }

    /// Each recipe file that the update changes (HOST-068): the Compose file and
    /// `environment.example` of the install against those of the catalogue now. Never the
    /// environment file of the machine.
    async fn changes(&self) -> Vec<Change> {
        let offered = Recipe::of(self.listed, self.installed.backend);
        let installed = &self.installed.recipe;
        let files = [
            (self.installed.compose_file(), self.compose_file()),
            ("environment.example", "environment.example"),
        ];
        let texts = [
            (&installed.compose, &offered.compose),
            (&installed.example, &offered.example),
        ];
        (files.into_iter().zip(texts))
            .filter_map(|((before_file, after_file), (before, after))| {
                let names = (
                    format!("installed/{before_file}"),
                    format!("offered/{after_file}"),
                );
                let diff = unified(before, after, (&names.0, &names.1));
                (!diff.is_empty()).then(|| Change {
                    file: after_file.to_owned(),
                    diff,
                })
            })
            .collect()
    }
}

/// The revision of the recipe that the catalogue pins now for an entry.
fn revision_of(id: &str) -> Option<String> {
    entry(id).map(|listed| listed.revision.clone())
}

fn device_error(error: containers::Error) -> async_graphql::Error {
    match error {
        containers::Error::NotFound(_) => coded("No device has this ID.", ErrorCode::NotFound),
        other => internal(other),
    }
}

#[derive(Default)]
pub struct Query;

#[Object(name = "CatalogueApplicationsQuery")]
impl Query {
    /// Each application that the hub installed on the device from the catalogue, with its state
    /// against the catalogue now (tasks H317 and H320).
    #[graphql(guard = "Authenticated")]
    async fn catalogue_applications(
        &self,
        ctx: &Context<'_>,
        device_id: ID,
    ) -> Result<Vec<Application>> {
        let device = device_id
            .parse::<DeviceId>()
            .map_err(|_| invalid(&[FieldError::new("deviceId", "That device id is not valid.")]))?;
        let db = pool(ctx)?;
        let skips = skips::of_device(db, device, revision_of)
            .await
            .map_err(device_error)?;
        let installed = of_device(db, device).await.map_err(internal)?;
        Ok((installed.into_iter())
            .map(|one| Application::new(one, &skips))
            .collect())
    }
}
