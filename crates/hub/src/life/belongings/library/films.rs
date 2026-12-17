use super::{
    graphql::{audit, on},
    model::{bad, id},
};
use crate::{
    api_errors::{ErrorCode, begin, coded, commit, internal},
    engine::places,
};
use async_graphql::{Context, InputObject, Result, SimpleObject};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(SimpleObject, sqlx::FromRow)]
#[graphql(name = "LibraryFilm")]
pub(super) struct Film {
    id: String,
    title: String,
    released: Option<i32>,
    format: String,
    place_id: Option<String>,
    revision: i32,
    watched: Vec<String>,
}
#[derive(InputObject)]
#[graphql(name = "LibraryFilmInput")]
pub(super) struct Input {
    id: String,
    title: String,
    released: Option<i32>,
    format: String,
    place_id: Option<String>,
    revision: i32,
    watched: Option<String>,
}
pub(super) async fn list(db: &PgPool) -> Result<Vec<Film>> {
    sqlx::query_as("select f.id::text,f.title,f.released::integer,f.format,f.place_id::text,f.revision,
      array(select watched::text from library.viewing where film_id=f.id order by watched desc) watched
      from library.film f order by f.title,f.id").fetch_all(db).await.map_err(internal)
}
pub(super) async fn save(ctx: &Context<'_>, b: Input) -> Result<String> {
    on(ctx).await?;
    let film = id(&b.id)?;
    if b.title.trim().is_empty()
        || b.title.len() > 500
        || !matches!(b.format.as_str(), "dvd" | "bluray" | "digital")
        || b.format == "digital" && b.place_id.is_some()
        || b.released.is_some_and(|n| !(1..=9999).contains(&n))
    {
        return Err(bad("film"));
    }
    let place = b.place_id.as_deref().map(id).transpose()?;
    let mut tx = begin(ctx).await?;
    if let Some(p) = place {
        places::live(&mut tx, p.into())
            .await
            .map_err(|_| bad("placeId"))?;
    }
    let count=sqlx::query("insert into library.film(id,title,released,format,place_id)
      select $1,$2,$3,$4,$5 where $6=0 or exists(select from library.film where id=$1)
      on conflict(id) do update set title=$2,released=$3,format=$4,place_id=$5,revision=library.film.revision+1
      where library.film.revision=$6")
      .bind(film).bind(b.title.trim()).bind(b.released).bind(&b.format).bind(place).bind(b.revision)
      .execute(&mut *tx).await.map_err(internal)?.rows_affected();
    if count != 1 {
        return Err(coded(
            "Reload this film before editing.",
            ErrorCode::Conflict,
        ));
    }
    if let Some(day) = b.watched {
        let watched = day
            .parse::<chrono::NaiveDate>()
            .map_err(|_| bad("watched"))?;
        sqlx::query("insert into library.viewing(id,film_id,watched) values($1,$2,$3)")
            .bind(Uuid::now_v7())
            .bind(film)
            .bind(watched)
            .execute(&mut *tx)
            .await
            .map_err(internal)?;
    }
    audit(ctx, &mut tx, serde_json::json!({"film":film})).await?;
    commit(tx).await?;
    Ok(b.id)
}
