//! Capture metadata and Files proposals share one transaction. The raw image is transient.
use super::{
    graphql::on,
    model::{Book, bad, id},
    vision::{self, Candidate},
};
use crate::{
    api_errors::{ErrorCode, begin, coded, commit, internal},
    engine::{
        extensions::LIBRARY,
        files::{self, Field, FieldType, NewProposal, Origin},
        records::Reference,
    },
    fleet::events::Trail,
};
use async_graphql::{Context, InputObject, Result, SimpleObject};
use sqlx::PgConnection;
use uuid::Uuid;

#[derive(SimpleObject, sqlx::FromRow)]
#[graphql(name = "LibraryNote")]
pub(super) struct Note {
    id: String,
    copy_id: String,
    locator: String,
    passage: String,
    handwriting: String,
}
#[derive(InputObject)]
#[graphql(name = "LibraryNoteInput")]
pub(super) struct NoteInput {
    pub id: String,
    pub copy_id: String,
    locator: String,
    passage: String,
    handwriting: String,
    proposal_id: Option<String>,
}
pub(super) async fn notes(ctx: &Context<'_>, copy: &str) -> Result<Vec<Note>> {
    sqlx::query_as("select id::text,copy_id::text,locator,passage,handwriting from library.annotation where copy_id=$1 order by id")
 .bind(id(copy)?).fetch_all(on(ctx).await?).await.map_err(internal)
}
pub(super) async fn add_note(
    ctx: &Context<'_>,
    conn: &mut PgConnection,
    input: &NoteInput,
) -> Result<Note> {
    if input.locator.len() > 200
        || input.passage.len() > 2000
        || input.handwriting.len() > 2000
        || input.passage.trim().is_empty() && input.handwriting.trim().is_empty()
    {
        return Err(bad("passage"));
    }
    let copy = id(&input.copy_id)?;
    let proposal = input.proposal_id.as_deref().map(id).transpose()?;
    if let Some(pid) = proposal {
        decide(
            ctx,
            conn,
            (pid, copy, true),
            vec![
                field("passage", &input.passage),
                field("handwriting", &input.handwriting),
                field("locator", &input.locator),
            ],
        )
        .await?;
    }
    sqlx::query_as("insert into library.annotation(id,copy_id,locator,passage,handwriting,proposal_id) values($1,$2,$3,$4,$5,$6)
 returning id::text,copy_id::text,locator,passage,handwriting")
 .bind(id(&input.id)?).bind(copy).bind(&input.locator).bind(&input.passage).bind(&input.handwriting).bind(proposal)
 .fetch_one(conn).await.map_err(internal)
}
fn field(name: &str, value: &str) -> Field {
    Field {
        name: name.to_owned(),
        kind: FieldType::Text,
        value: value.to_owned(),
        confidence: None,
    }
}
async fn decide(
    ctx: &Context<'_>,
    conn: &mut PgConnection,
    (pid, copy, margin): (Uuid, Uuid, bool),
    fields: Vec<Field>,
) -> Result<()> {
    let count=sqlx::query("update library.capture set copy_id=$1,place_id=(select place_id from library.copy where id=$1)
 where proposal_id=$2 and copy_id is null and (kind='margin')=$3").bind(copy).bind(pid).bind(margin)
 .execute(&mut *conn).await.map_err(internal)?.rows_affected();
    if count != 1 {
        return Err(bad("proposalId"));
    }
    let trail = Trail::from_context(ctx)?;
    let proposal = files::confirm(
        conn,
        pid.into(),
        fields,
        (trail.now, &trail.operator().to_string()),
    )
    .await
    .map_err(|_| coded("The proposal cannot be confirmed.", ErrorCode::Conflict))?;
    trail
        .write(conn, files::proposal_entry(&proposal))
        .await
        .map_err(internal)
}
pub(super) async fn confirm(
    ctx: &Context<'_>,
    conn: &mut PgConnection,
    pid: &str,
    book: &Book,
) -> Result<()> {
    decide(
        ctx,
        conn,
        (id(pid)?, id(&book.id)?, false),
        vec![
            field("title", &book.title),
            field("author", &book.author),
            field("isbn", book.isbn.as_deref().unwrap_or_default()),
            field("translator", book.translator.as_deref().unwrap_or_default()),
            field(
                "edition_year",
                &book
                    .edition_year
                    .map_or_else(String::new, |y| y.to_string()),
            ),
        ],
    )
    .await
}
pub(super) async fn scan(
    ctx: &Context<'_>,
    model: &str,
    image: &str,
    kind: &str,
) -> Result<Vec<Candidate>> {
    on(ctx).await?;
    let mut books = vision::scan(model, image, kind).await?;
    on(ctx).await?;
    let batch = Uuid::now_v7();
    let owner = Reference::new("library_scan", &batch.to_string()).map_err(internal)?;
    let mut tx = begin(ctx).await?;
    for (index, book) in books.iter_mut().enumerate() {
        let trail = Trail::from_context(ctx)?;
        let mut fields = book.evidence();
        if kind == "shelf" {
            fields.push(field(
                "bounds",
                &serde_json::to_string(&book.bounds).map_err(internal)?,
            ));
        }
        let input = NewProposal {
            owner: owner.clone(),
            extension: LIBRARY,
            origin: Origin::Hub,
            attachment: None,
            form: format!("library_{kind}"),
            fields,
        };
        let proposal = files::propose(&mut tx, input, trail.now)
            .await
            .map_err(internal)?;
        book.batch_id = batch.to_string();
        book.proposal_id = proposal.id.to_string();
        sqlx::query("insert into library.capture(proposal_id,batch_id,ordinal,kind,bounds) values($1,$2,$3,$4,$5)")
 .bind(proposal.id).bind(batch).bind(i32::try_from(index).map_err(internal)?).bind(kind).bind(&book.bounds)
 .execute(&mut *tx).await.map_err(internal)?;
        trail
            .write(&mut tx, files::proposal_entry(&proposal))
            .await
            .map_err(internal)?;
    }
    commit(tx).await?;
    Ok(books)
}
