//! The K1 roots of the import of bots and of the Anima bot file (THR-292, task TH222):
//! `botImportPreview` and `botExport`. The preview makes no bot and stores nothing; neither root
//! writes an audit entry, an event or a log line, and no error repeats a byte of a file
//! (THR-280, LOG-007).

use async_graphql::{Context, ID, InputObject, Object, Result, SimpleObject};

use super::error::{bad_id, to_graphql};
use super::types::{BotSchedule, launch_program};
use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid, pool},
    fleet::{
        access::Authenticated,
        agent_threads::graphql::LaunchProgram,
        bots::{
            Error,
            import::{
                self, Draft, Skip, Source, SourceFile,
                fetch::{self, Place},
                link::{self, Kind},
            },
            model::EventKind,
        },
    },
    ids::RepositoryId,
    work::projects,
};

/// One file of the source. The text is never logged and never stored, and this type has no
/// `Debug`, so no error or trace prints it.
#[derive(InputObject)]
struct BotImportFile {
    path: String,
    text: String,
}

/// Give files, or repositoryId, or link: one of them.
#[derive(InputObject)]
struct BotImportInput {
    source: Source,
    #[graphql(default)]
    files: Vec<BotImportFile>,
    repository_id: Option<ID>,
    link: Option<String>,
}

#[derive(SimpleObject)]
struct BotImportPreview {
    drafts: Vec<BotImportDraft>,
    skipped: Vec<BotImportSkip>,
}

#[derive(SimpleObject)]
struct BotImportDraft {
    origin: String,
    name: String,
    program: LaunchProgram,
    instructions: String,
    schedule: Option<BotSchedule>,
    events: Vec<EventKind>,
    left_out: Vec<String>,
}

#[derive(SimpleObject)]
struct BotImportSkip {
    origin: String,
    reason: String,
}

impl From<Draft> for BotImportDraft {
    fn from(draft: Draft) -> Self {
        Self {
            origin: draft.origin,
            name: draft.name,
            program: launch_program(draft.program),
            instructions: draft.instructions,
            schedule: draft.schedule.map(Into::into),
            events: draft.events,
            left_out: draft.left_out,
        }
    }
}

impl From<Skip> for BotImportSkip {
    fn from(skip: Skip) -> Self {
        Self {
            origin: skip.origin,
            reason: skip.reason,
        }
    }
}

fn one_of_them() -> async_graphql::Error {
    invalid(&[FieldError::new(
        "input",
        "Give files, or repositoryId, or link: one of them.",
    )])
}

fn unreadable() -> async_graphql::Error {
    coded(
        "The hub cannot read this repository now: it is unknown, left out or not connected, or \
         Projects is off.",
        ErrorCode::NotFound,
    )
}

/// The repository that `link` names and the place in it, when the hub reads that repository.
async fn linked(db: &sqlx::PgPool, text: &str) -> Result<(RepositoryId, link::Link)> {
    let link = link::parse(text).ok_or_else(|| {
        invalid(&[FieldError::new(
            "link",
            "Give a link https://github.com/<owner>/<repo>/blob|tree/<ref>/<path>.",
        )])
    })?;
    let name = format!("github.com/{}", link.repository);
    let found = projects::repository_of_name(db, &name)
        .await
        .map_err(internal)?
        .ok_or_else(unreadable)?;
    Ok((found.1, link))
}

/// The files of the repository or of the link, and the files that the hub did not read.
async fn remote(
    ctx: &Context<'_>,
    source: Source,
    (repository, link): (Option<ID>, Option<String>),
) -> Result<(Vec<SourceFile>, Vec<Skip>)> {
    let db = pool(ctx)?;
    let (id, link) = match (repository, link) {
        (Some(id), None) => (id.parse().map_err(|_| bad_id("repositoryId"))?, None),
        (None, Some(text)) => {
            let (id, link) = linked(db, &text).await?;
            (id, Some(link))
        }
        _ => return Err(one_of_them()),
    };
    let readable = projects::readable(db, id).await.ok_or_else(unreadable)?;
    let place = match &link {
        Some(link) => Place {
            source,
            git_ref: Some(&link.git_ref),
            path: &link.path,
            file: link.kind == Kind::File,
        },
        None => Place {
            source,
            git_ref: None,
            path: source.folder(),
            file: false,
        },
    };
    let gathered = fetch::gather(ctx, &readable, &place).await?;
    Ok((gathered.files, gathered.skipped))
}

#[derive(Default)]
pub struct Query;

#[Object(name = "BotImportQuery")]
impl Query {
    /// Reads the bot definitions of another app and gives drafts; it makes no bot and stores
    /// nothing (THR-292). Any token of read scope.
    #[graphql(guard = "Authenticated")]
    async fn bot_import_preview(
        &self,
        ctx: &Context<'_>,
        input: BotImportInput,
    ) -> Result<BotImportPreview> {
        let given = usize::from(!input.files.is_empty())
            + usize::from(input.repository_id.is_some())
            + usize::from(input.link.is_some());
        if given != 1 {
            return Err(one_of_them());
        }
        let (files, mut skipped) = if input.files.is_empty() {
            remote(ctx, input.source, (input.repository_id, input.link)).await?
        } else {
            let files: Vec<SourceFile> = (input.files.into_iter())
                .map(|file| SourceFile {
                    path: file.path,
                    text: file.text,
                })
                .collect();
            import::check(&files)
                .map_err(|refused| invalid(&[FieldError::new("files", refused.to_string())]))?;
            (files, Vec::new())
        };
        let preview = import::preview(input.source, files);
        skipped.extend(preview.skipped);
        Ok(BotImportPreview {
            drafts: preview.drafts.into_iter().map(Into::into).collect(),
            skipped: skipped.into_iter().map(Into::into).collect(),
        })
    }

    /// One bot as an Anima bot file (anima.bot/1): name, program, instructions, schedule and
    /// events; never a sign-in, the askers, the place or the repository (THR-292). Any token.
    #[graphql(guard = "Authenticated")]
    async fn bot_export(&self, ctx: &Context<'_>, id: ID) -> Result<String> {
        let id = id.parse().map_err(|_| bad_id("id"))?;
        let bot = crate::fleet::bots::get(pool(ctx)?, id)
            .await
            .map_err(to_graphql)?
            .ok_or_else(|| to_graphql(Error::NotFound))?;
        Ok(import::export(&bot.definition))
    }
}
