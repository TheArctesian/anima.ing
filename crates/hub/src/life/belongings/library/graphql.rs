//! Authenticated Library operations. All changes and their audit entries commit together.
use super::{
    capture::{self, Note, NoteInput},
    connections, discovery, films,
    model::Book,
    store, trackers,
    vision::Candidate,
};
use crate::{
    api_errors::{begin, commit, internal, pool},
    engine::extensions::{self, LIBRARY},
    fleet::{
        access::{Authenticated, person_only},
        events::{AuditAction, AuditTarget, Severity, Source, Trail, TrailEntry},
    },
};
use async_graphql::{Context, Object, Result};
use sqlx::PgPool;

pub(super) async fn on<'a>(ctx: &Context<'a>) -> Result<&'a PgPool> {
    person_only(ctx)?;
    let db = pool(ctx)?;
    extensions::require_on(db, LIBRARY)
        .await
        .map_err(extensions::Error::into_graphql)?;
    Ok(db)
}
#[derive(Default)]
pub struct Query;
#[Object(name = "PersonalLibraryQuery")]
impl Query {
    #[graphql(guard = "Authenticated")]
    async fn library_connections(&self, ctx: &Context<'_>) -> Result<Vec<connections::Account>> {
        connections::accounts(on(ctx).await?).await
    }
    #[graphql(guard = "Authenticated")]
    async fn library_incoming(
        &self,
        ctx: &Context<'_>,
        account: String,
    ) -> Result<Vec<connections::ReadingEntry>> {
        connections::incoming(on(ctx).await?, &account).await
    }
    #[graphql(guard = "Authenticated")]
    async fn library_films(&self, ctx: &Context<'_>) -> Result<Vec<films::Film>> {
        films::list(on(ctx).await?).await
    }
    #[graphql(guard = "Authenticated")]
    async fn library_regions(
        &self,
        ctx: &Context<'_>,
        copy_id: String,
    ) -> Result<Vec<discovery::Region>> {
        discovery::regions(on(ctx).await?, &copy_id).await
    }
    #[graphql(guard = "Authenticated")]
    async fn library_search(
        &self,
        ctx: &Context<'_>,
        model: String,
        query: String,
    ) -> Result<Vec<discovery::Hit>> {
        discovery::search(ctx, &model, &query).await
    }

    #[graphql(guard = "Authenticated")]
    async fn library_import_links(
        &self,
        ctx: &Context<'_>,
        provider: String,
        account: String,
    ) -> Result<Vec<trackers::Link>> {
        trackers::links(on(ctx).await?, &provider, &account).await
    }

    #[graphql(guard = "Authenticated")]
    async fn library_lookup(
        &self,
        ctx: &Context<'_>,
        isbn: String,
    ) -> Result<Option<super::lookup::Match>> {
        on(ctx).await?;
        super::lookup::lookup(&isbn, ctx.look_ahead().field("coverJpeg").exists()).await
    }
    #[graphql(guard = "Authenticated")]
    async fn library_notes(&self, ctx: &Context<'_>, copy_id: String) -> Result<Vec<Note>> {
        capture::notes(ctx, &copy_id).await
    }

    #[graphql(guard = "Authenticated")]
    async fn library_books(&self, ctx: &Context<'_>, after: Option<String>) -> Result<Vec<Book>> {
        store::list(on(ctx).await?, after).await
    }
}
#[derive(Default)]
pub struct Mutation;
#[Object(name = "PersonalLibraryMutation")]
impl Mutation {
    #[graphql(guard = "Authenticated")]
    async fn manage_library_connection(
        &self,
        ctx: &Context<'_>,
        input: connections::Input,
    ) -> Result<connections::Connected> {
        connections::manage(ctx, input).await
    }
    #[graphql(guard = "Authenticated")]
    async fn correct_library_region(
        &self,
        ctx: &Context<'_>,
        input: discovery::Correction,
    ) -> Result<String> {
        discovery::correct(ctx, input).await
    }
    #[graphql(guard = "Authenticated")]
    async fn save_library_film(&self, ctx: &Context<'_>, input: films::Input) -> Result<String> {
        films::save(ctx, input).await
    }

    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "K1 fixes the argument list of Mutation.scanLibrary"
    )]
    async fn scan_library(
        &self,
        ctx: &Context<'_>,
        model: String,
        image: String,
        kind: String,
    ) -> Result<Vec<Candidate>> {
        capture::scan(ctx, &model, &image, &kind).await
    }
    #[graphql(guard = "Authenticated")]
    async fn add_library_note(&self, ctx: &Context<'_>, input: NoteInput) -> Result<Note> {
        on(ctx).await?;
        let mut tx = begin(ctx).await?;
        let note = capture::add_note(ctx, &mut tx, &input).await?;
        Trail::from_context(ctx)?
            .write(
                &mut tx,
                TrailEntry {
                    source: Source::Hub,
                    severity: Severity::Info,
                    device: None,
                    message: "Saved a Library annotation.".into(),
                    action: AuditAction::Create,
                    target: AuditTarget::Setting(LIBRARY.entry().setting),
                    change: serde_json::json!({"annotation":input.id}),
                },
            )
            .await
            .map_err(internal)?;
        commit(tx).await?;
        Ok(note)
    }

    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "K1 fixes the argument list of Mutation.saveLibraryBook"
    )]
    async fn save_library_book(
        &self,
        ctx: &Context<'_>,
        input: Book,
        proposal_id: Option<String>,
        tracker: Option<trackers::Import>,
    ) -> Result<Book> {
        on(ctx).await?;
        let mut book = input;
        book.check()?;
        let mut tx = begin(ctx).await?;
        trackers::prepare(&mut tx, &mut book, tracker.as_ref()).await?;
        book.check()?;
        let stored = store::save(&mut tx, &book).await?;
        if let Some(source) = tracker {
            trackers::record(&mut tx, &stored, &source).await?;
        }
        if let Some(pid) = proposal_id {
            capture::confirm(ctx, &mut tx, &pid, &stored).await?;
        }
        Trail::from_context(ctx)?
            .write(
                &mut tx,
                TrailEntry {
                    source: Source::Hub,
                    severity: Severity::Info,
                    device: None,
                    message: "Saved a Library copy.".into(),
                    action: if book.revision == 0 {
                        AuditAction::Create
                    } else {
                        AuditAction::Update
                    },
                    target: AuditTarget::Setting(LIBRARY.entry().setting),
                    change: serde_json::json!({"copy":stored.id,"revision":stored.revision}),
                },
            )
            .await
            .map_err(internal)?;
        commit(tx).await?;
        Ok(stored)
    }
}

pub(super) async fn audit(
    ctx: &Context<'_>,
    conn: &mut sqlx::PgConnection,
    change: serde_json::Value,
) -> Result<()> {
    Trail::from_context(ctx)?
        .write(
            conn,
            TrailEntry {
                source: Source::Hub,
                severity: Severity::Info,
                device: None,
                message: "Updated Library.".into(),
                action: AuditAction::Update,
                target: AuditTarget::Setting(LIBRARY.entry().setting),
                change,
            },
        )
        .await
        .map_err(internal)
}
