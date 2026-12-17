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

pub struct Reading;
#[async_trait]
impl places::Holder for Reading {
    fn name(&self) -> &'static str {
        "library"
    }
    async fn count(&self, c: &mut PgConnection, p: PlaceId) -> Result<u64, places::Unavailable> {
        let n: i64 = sqlx::query_scalar("select (select count(*) from library.copy where place_id=$1)+(select count(*) from library.film where place_id=$1)")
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
        let films = sqlx::query(
            "update library.film set place_id=$2,revision=revision+1 where place_id=$1",
        )
        .bind(from)
        .bind(to)
        .execute(&mut *c)
        .await
        .map_err(|_| places::Unavailable("library"))?
        .rows_affected();
        Ok(films
            + sqlx::query(
                "update library.copy set place_id=$2,revision=revision+1 where place_id=$1",
            )
            .bind(from)
            .bind(to)
            .execute(c)
            .await
            .map_err(|_| places::Unavailable("library"))?
            .rows_affected())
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
        if !extensions::on_keys(db)
            .await
            .map_err(unavailable)?
            .contains(&LIBRARY)
        {
            return Ok(vec![]);
        }
        let allowed = |category| {
            ask.categories
                .as_ref()
                .is_none_or(|v| v.contains(&category))
        };
        let rows=sqlx::query_as::<_,(String,DateTime<Utc>,bool,String)>("select reference,at,media,title from (
            select 'book:'||id::text as reference,finished::timestamp at time zone 'UTC' as at,false as media,title from library.books where $5
            union all select 'viewing:'||v.id::text,watched::timestamp at time zone 'UTC',true,f.title from library.viewing v join library.film f on f.id=v.film_id where $6
          ) dates where at>=$1 and at<$2 and ($3::timestamptz is null or (at,reference)<($3,$4))
          order by at desc,reference desc limit $7")
          .bind(ask.from).bind(ask.to).bind(ask.after.as_ref().map(|m|m.start)).bind(ask.after.as_ref().map(|m|m.reference.as_str()))
          .bind(allowed(Category::Reading)).bind(allowed(Category::Media))
          .bind(i64::try_from(ask.limit).unwrap_or(i64::MAX)).fetch_all(db).await.map_err(unavailable)?;
        rows.into_iter()
            .map(|(reference, start, media, title)| {
                Ok(Evidence {
                    reference: Reference::parse(&reference).map_err(unavailable)?,
                    source: "library".into(),
                    rank: 100,
                    category: if media {
                        Category::Media
                    } else {
                        Category::Reading
                    },
                    title: if media {
                        format!("Watched {title}")
                    } else {
                        format!("Finished {title}")
                    },
                    start,
                    end: None,
                    received_at: None,
                    basis: Basis::OperatorReported,
                    uncertainty: vec!["Only the date is known.".into()],
                    occurrence: None,
                    superseded_by: None,
                })
            })
            .collect()
    }
}
