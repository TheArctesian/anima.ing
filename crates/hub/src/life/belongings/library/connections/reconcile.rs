use super::ReadingEntry;
use sqlx::PgConnection;
use uuid::Uuid;

// A feed entry cannot mint a copy. Explicit links win. ISBN is automatic
// only when exactly one copy exists. Title/author matches need review.
pub(super) async fn store(
    conn: &mut PgConnection,
    account: Uuid,
    provider: &str,
    items: &[ReadingEntry],
) -> sqlx::Result<()> {
    let label = format!("connected:{account}");
    if provider == "Hardcover" {
        sqlx::query("delete from library.incoming where account_id=$1")
            .bind(account)
            .execute(&mut *conn)
            .await?;
    }
    for item in items {
        if item.external_id.is_empty() || item.external_id.len() > 500 || item.title.len() > 500 {
            continue;
        }
        let value =
            serde_json::to_value(item).map_err(|_| sqlx::Error::Protocol("invalid book".into()))?;
        sqlx::query("insert into library.incoming values($1,$2,$3) on conflict(account_id,external_id) do update set payload=excluded.payload
          where library.incoming.payload is distinct from excluded.payload")
        .bind(account).bind(&item.external_id).bind(&value).execute(&mut *conn).await?;
        if provider == "Letterboxd" {
            viewing(conn, account, item).await?;
            continue;
        }
        sqlx::query("insert into library.source_record(provider,account_name,external_id,copy_id,payload)
          select $1,$2,$3,id,'{}'::jsonb from library.books where isbn=$4 and (select count(*) from library.books where isbn=$4)=1
          on conflict do nothing").bind(provider).bind(&label).bind(&item.external_id).bind(&item.isbn)
          .execute(&mut *conn).await?;
        apply(conn, &label, item, &value).await?;
    }
    Ok(())
}
async fn apply(
    conn: &mut PgConnection,
    label: &str,
    item: &ReadingEntry,
    value: &serde_json::Value,
) -> sqlx::Result<()> {
    let changed=sqlx::query("update library.source_record set payload=$3 where account_name=$1 and external_id=$2 and payload is distinct from $3")
        .bind(label).bind(&item.external_id).bind(value).execute(&mut *conn).await?;
    if changed.rows_affected() == 0 {
        return Ok(());
    }
    // Treat completion and reading state as one field. Preserve explicit local clears.
    sqlx::query("with next as (
      select j.copy_id,case when s.local_overrides ? 'status' then j.status else coalesce($3,j.status) end as status,
      case when s.local_overrides ? 'rating' then j.rating else coalesce($4::double precision,j.rating) end as rating,
      case when s.local_overrides ? 'status' or $3 is null then j.finished when $3='finished' then coalesce($5::text::date,j.finished) end as finished
      from library.source_record s join library.journal j using(copy_id)
      where s.account_name=$1 and s.external_id=$2 for update of j),
      changed as (update library.journal j set status=n.status,finished=n.finished,rating=n.rating from next n where n.copy_id=j.copy_id
      and (j.status,j.finished,j.rating) is distinct from (n.status,n.finished,n.rating) returning j.copy_id)
      update library.copy set revision=revision+1 where id in (select copy_id from changed)")
      .bind(label).bind(&item.external_id).bind(&item.status).bind(item.rating).bind(&item.finished).execute(&mut *conn).await?;

    Ok(())
}
async fn viewing(conn: &mut PgConnection, account: Uuid, item: &ReadingEntry) -> sqlx::Result<()> {
    sqlx::query("insert into library.viewing(id,film_id,watched,account_id,external_id)
        select $1,id,$2::text::date,$3,$4 from library.film where lower(title)=lower($5) and released=$6
        and (select count(*) from library.film where lower(title)=lower($5) and released=$6)=1
        and not exists(select 1 from library.viewing where film_id=library.film.id and watched=$2::text::date and account_id is null)
        on conflict(account_id,external_id) do update set watched=excluded.watched where library.viewing.watched<>excluded.watched")
        .bind(Uuid::now_v7()).bind(&item.finished).bind(account).bind(&item.external_id).bind(&item.title).bind(item.released)
        .execute(conn).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[sqlx::test(migrator = "crate::MIGRATIONS")]
    async fn replay_preserves_local_edits(pool: sqlx::PgPool) -> sqlx::Result<()> {
        let mut db = pool.acquire().await?;
        let account = Uuid::now_v7();
        sqlx::query("insert into library.connection(id,provider,label,secret_id,state) values($1,'Goodreads','reader',gen_random_uuid(),'queued')")
        .bind(account).execute(&mut *db).await?;
        sqlx::raw_sql("insert into library.work(id,title,author) values(gen_random_uuid(),'Sample','Tester');
        insert into library.edition(id,work_id,format,isbn) select gen_random_uuid(),id,'ebook','9780306406157' from library.work;
        insert into library.copy(id,edition_id,format,ownership) select gen_random_uuid(),id,'ebook','owned' from library.edition;
        insert into library.journal(copy_id,status,notes) select id,'unread','private' from library.copy;").execute(&mut *db).await?;
        let mut rows = [ReadingEntry {
            external_id: "42".into(),
            title: "Sample".into(),
            author: "Tester".into(),
            isbn: Some("9780306406157".into()),
            status: Some("finished".into()),
            finished: Some("2020-01-02".into()),
            rating: Some(4.5),
            released: None,
        }];
        for _ in 0..2 {
            store(&mut db, account, "Goodreads", &rows).await?;
        }
        let result:(String,String,i32,bool)=sqlx::query_as("select status,finished::text,revision,rating=4.5 from library.journal join library.copy on id=copy_id").fetch_one(&mut *db).await?;
        assert_eq!(result, ("finished".into(), "2020-01-02".into(), 2, true));
        sqlx::raw_sql("update library.source_record set local_overrides='{\"rating\":true}';update library.journal set rating=null;").execute(&mut *db).await?;
        rows[0].rating = Some(5.);
        store(&mut db, account, "Goodreads", &rows).await?;
        assert!(
            sqlx::query_scalar::<_, bool>("select rating is null from library.journal")
                .fetch_one(&mut *db)
                .await?
        );
        Ok(())
    }
}
