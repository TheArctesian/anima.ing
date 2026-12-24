//! Never infer work identity from a title. A caller must select existing parent IDs explicitly.
use super::model::{Book, bad, id};
use crate::{
    api_errors::{ErrorCode, coded, internal},
    engine::places,
};
use async_graphql::Result;
use sqlx::{PgConnection, PgPool, types::Json};
fn conflict() -> async_graphql::Error {
    coded(
        "A copy or edition changed. Reload the library and review the match.",
        ErrorCode::Conflict,
    )
}
fn failed(e: sqlx::Error) -> async_graphql::Error {
    if e.as_database_error()
        .is_some_and(|d| d.is_unique_violation() || d.is_foreign_key_violation())
    {
        conflict()
    } else {
        internal(e)
    }
}
pub(super) async fn list(db: &PgPool, after: Option<String>) -> Result<Vec<Book>> {
    let start = after.as_deref().map(id).transpose()?;
    let rows=sqlx::query_scalar::<_,Json<Book>>("select to_jsonb(b) from library.books b where ($1::uuid is null or id>$1) order by id limit 200")
 .bind(start).fetch_all(db).await.map_err(internal)?;
    Ok(rows.into_iter().map(|Json(row)| row).collect())
}
async fn parents(conn: &mut PgConnection, b: &Book) -> Result<()> {
    // New copies can refer to existing parents but cannot overwrite them.
    let work = id(&b.work_id)?;
    sqlx::query("insert into library.work(id,title,author,written,written_until,approximate,first_published,origin,synopsis)
 values($1,$2,$3,$4,$5,$6,$7,$8,$9) on conflict(id) do nothing")
 .bind(work).bind(&b.title).bind(&b.author).bind(b.written).bind(b.written_until).bind(b.approximate)
 .bind(b.first_published).bind(&b.origin).bind(&b.synopsis).execute(&mut *conn).await.map_err(failed)?;
    let translation = b.translation_id.as_deref().map(id).transpose()?;
    if let Some(t) = translation {
        sqlx::query("insert into library.translation(id,work_id,translator,language,released) values($1,$2,$3,$4,$5) on conflict(id) do nothing")
 .bind(t).bind(work).bind(b.translator.as_deref().unwrap_or_default()).bind(b.language.as_deref().unwrap_or_default()).bind(b.translation_year)
 .execute(&mut *conn).await.map_err(failed)?;
    }
    sqlx::query("insert into library.edition(id,work_id,translation_id,isbn,released,format) values($1,$2,$3,$4,$5,$6) on conflict(id) do nothing")
 .bind(id(&b.edition_id)?).bind(work).bind(translation).bind(&b.isbn).bind(b.edition_year).bind(&b.format)
 .execute(&mut *conn).await.map_err(failed)?;
    Ok(())
}
pub(super) async fn save(conn: &mut PgConnection, b: &Book) -> Result<Book> {
    let place = b.place_id.as_deref().map(id).transpose()?;
    if let Some(p) = place {
        places::live(conn, p.into())
            .await
            .map_err(|_| bad("placeId"))?;
    }
    let copy = id(&b.id)?;
    if b.revision == 0 {
        parents(conn, b).await?;
    } else {
        edit_parents(conn, b).await?;
    }
    let query = if b.revision == 0 {
        "insert into library.copy(id,edition_id,format,place_id,spot,ownership,person_id,lent_on,revision) values($1,$2,$3,$4,$5,$6,$7,$8::text::date,$9+1)"
    } else {
        "update library.copy set place_id=$4,spot=$5,ownership=$6,person_id=$7,lent_on=$8::text::date,revision=revision+1
 where id=$1 and edition_id=$2 and format=$3 and revision=$9"
    };
    let count = sqlx::query(query)
        .bind(copy)
        .bind(id(&b.edition_id)?)
        .bind(&b.format)
        .bind(place)
        .bind(&b.spot)
        .bind(&b.ownership)
        .bind(b.person_id.as_deref().map(id).transpose()?)
        .bind(&b.lent_on)
        .bind(b.revision)
        .execute(&mut *conn)
        .await
        .map_err(failed)?
        .rows_affected();
    if count != 1 {
        return Err(conflict());
    }
    sqlx::query("insert into library.journal(copy_id,status,finished,rating,page,pages,notes) values($1,$2,$3::text::date,$4,$5,$6,$7)
 on conflict(copy_id) do update set status=$2,finished=$3::text::date,rating=$4,page=$5,pages=$6,notes=$7")
 .bind(copy).bind(&b.status).bind(&b.finished).bind(b.rating).bind(b.page).bind(b.pages).bind(&b.notes)
 .execute(&mut *conn).await.map_err(failed)?;
    let Json(stored) =
        sqlx::query_scalar::<_, Json<Book>>("select to_jsonb(b) from library.books b where id=$1")
            .bind(copy)
            .fetch_one(conn)
            .await
            .map_err(internal)?;
    if stored.work_id != b.work_id
        || stored.translation_id != b.translation_id
        || stored.isbn != b.isbn
    {
        return Err(conflict());
    }
    Ok(stored)
}
async fn edit_parents(conn: &mut PgConnection, b: &Book) -> Result<()> {
    let work = id(&b.work_id)?;
    let edition = id(&b.edition_id)?;
    let translation = b.translation_id.as_deref().map(id).transpose()?;
    // Serialize edits of shared metadata. A stale copy may never overwrite a sibling's changes.
    let locked=sqlx::query_scalar::<_,bool>("select true from library.work w join library.edition e on e.work_id=w.id join library.copy c on c.edition_id=e.id
 where w.id=$1 and e.id=$2 and c.id=$3 and c.revision=$4 and e.translation_id is not distinct from $5 for update of w")
 .bind(work).bind(edition).bind(id(&b.id)?).bind(b.revision).bind(translation)
 .fetch_optional(&mut *conn).await.map_err(internal)?;
    if locked.is_none() {
        return Err(conflict());
    }
    let mut changed=sqlx::query("update library.work set title=$2,author=$3,written=$4,written_until=$5,approximate=$6,first_published=$7,origin=$8,synopsis=$9
 where id=$1 and (title,author,written,written_until,approximate,first_published,origin,synopsis) is distinct from ($2,$3,$4,$5,$6,$7,$8,$9)")
 .bind(work).bind(&b.title).bind(&b.author).bind(b.written).bind(b.written_until).bind(b.approximate).bind(b.first_published).bind(&b.origin).bind(&b.synopsis)
 .execute(&mut *conn).await.map_err(failed)?.rows_affected();
    if let Some(t) = translation {
        changed+=sqlx::query("update library.translation set translator=$2,language=$3,released=$4 where id=$1 and (translator,language,released) is distinct from ($2,$3,$4)")
 .bind(t).bind(b.translator.as_deref().unwrap_or_default()).bind(b.language.as_deref().unwrap_or_default()).bind(b.translation_year)
 .execute(&mut *conn).await.map_err(failed)?.rows_affected();
    }
    changed+=sqlx::query("update library.edition set isbn=$2,released=$3 where id=$1 and (isbn,released) is distinct from ($2,$3)")
 .bind(edition).bind(&b.isbn).bind(b.edition_year).execute(&mut *conn).await.map_err(failed)?.rows_affected();
    if changed > 0 {
        sqlx::query("update library.copy c set revision=revision+1 from library.edition e where c.edition_id=e.id and e.work_id=$1 and c.id<>$2")
 .bind(work).bind(id(&b.id)?).execute(conn).await.map_err(internal)?;
    }
    Ok(())
}
