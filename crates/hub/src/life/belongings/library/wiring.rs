//! Engine adapters for PLC-004 and LIB-006.
use crate::{
    engine::{
        extensions::{self, LIBRARY},
        places,
        records::Reference,
        timeline::{self, Ask, Basis, Category, Evidence},
    },
    ids::PlaceId,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

pub struct Reading;
#[async_trait]
impl places::Holder for Reading {
    fn name(&self) -> &'static str {
        "library"
    }
    async fn count(&self, c: &mut PgConnection, p: PlaceId) -> Result<u64, places::Unavailable> {
        let n: i64 = sqlx::query_scalar("select count(*) from library.copy where place_id=$1")
            .bind(p)
            .fetch_one(c)
            .await
            .map_err(|_| places::Unavailable("library"))?;
        Ok(n.unsigned_abs())
    }
    async fn move_all(
        &self,
        c: &mut PgConnection,
        from: PlaceId,
        to: PlaceId,
    ) -> Result<u64, places::Unavailable> {
        Ok(
            sqlx::query(
                "update library.copy set place_id=$2,revision=revision+1 where place_id=$1",
            )
            .bind(from)
            .bind(to)
            .execute(c)
            .await
            .map_err(|_| places::Unavailable("library"))?
            .rows_affected(),
        )
    }
}
fn unavailable(e: impl std::error::Error + Send + Sync + 'static) -> timeline::Unavailable {
    timeline::Unavailable {
        adapter: "library",
        cause: Box::new(e),
    }
}
#[async_trait]
impl timeline::Adapter for Reading {
    fn name(&self) -> &'static str {
        "library"
    }
    async fn evidence(
        &self,
        db: &PgPool,
        ask: &Ask,
    ) -> Result<Vec<Evidence>, timeline::Unavailable> {
        if ask
            .categories
            .as_ref()
            .is_some_and(|v| !v.contains(&Category::Reading))
            || !extensions::on_keys(db)
                .await
                .map_err(unavailable)?
                .contains(&LIBRARY)
        {
            return Ok(vec![]);
        }
        let rows=sqlx::query_as::<_,(Uuid,DateTime<Utc>)>("select copy_id,finished::timestamp at time zone 'UTC' as at from library.journal
 where finished::timestamp at time zone 'UTC'>=$1 and finished::timestamp at time zone 'UTC'<$2 and
 ($3::timestamptz is null or (finished::timestamp at time zone 'UTC','book:'||copy_id::text)<($3,$4))
 order by at desc,copy_id desc limit $5")
 .bind(ask.from).bind(ask.to).bind(ask.after.as_ref().map(|m|m.start)).bind(ask.after.as_ref().map(|m|m.reference.as_str()))
 .bind(i64::try_from(ask.limit).unwrap_or(i64::MAX)).fetch_all(db).await.map_err(unavailable)?;
        rows.into_iter()
            .map(|(id, start)| {
                Ok(Evidence {
                    reference: Reference::new("book", &id.to_string()).map_err(unavailable)?,
                    source: "library".into(),
                    rank: 100,
                    category: Category::Reading,
                    title: "Finished a book".into(),
                    start,
                    end: None,
                    received_at: None,
                    basis: Basis::OperatorReported,
                    uncertainty: vec!["Only the completion date is known.".into()],
                    occurrence: None,
                    superseded_by: None,
                })
            })
            .collect()
    }
}
