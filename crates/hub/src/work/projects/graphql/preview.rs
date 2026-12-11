//! The hub's copy of a repository's custom social preview (K1 `ProjectRepository.preview`,
//! PRO-074). The client shows only this copy and fetches no address of a project.

use std::{collections::HashMap, sync::Arc};

use async_graphql::{
    ComplexObject, Context, Result, SimpleObject,
    dataloader::{DataLoader, Loader},
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use sqlx::PgPool;

use super::views::RepositoryView;
use crate::{
    api_errors::{ErrorCode, coded, internal, pool, schema_dependency},
    ids::RepositoryId,
    work::projects::store::previews,
};

#[derive(Clone, SimpleObject)]
#[graphql(name = "RepositoryPreview", complex)]
pub struct PreviewView {
    #[graphql(skip)]
    repository: RepositoryId,
    /// image/png, image/jpeg, image/gif or image/webp.
    media_type: String,
    /// At most 1048576 (1 MiB).
    byte_size: i32,
}

#[ComplexObject]
impl PreviewView {
    /// The bytes of the image in standard base64. Read only when selected, so a list that asks
    /// for the type and the size loads no image.
    async fn data(&self, ctx: &Context<'_>) -> Result<String> {
        let bytes = previews::bytes_of(pool(ctx)?, self.repository)
            .await
            .map_err(internal)?
            .ok_or_else(|| coded("The preview was removed.", ErrorCode::NotFound))?;
        Ok(STANDARD.encode(bytes))
    }
}

/// The type and the size of the previews of a page of repositories, in one query (API-005).
pub struct PreviewSizes(PgPool);

impl Loader<RepositoryId> for PreviewSizes {
    type Value = PreviewView;
    type Error = Arc<sqlx::Error>;

    async fn load(
        &self,
        keys: &[RepositoryId],
    ) -> Result<HashMap<RepositoryId, PreviewView>, Self::Error> {
        let sizes = previews::sizes(&self.0, keys).await.map_err(Arc::new)?;
        Ok(sizes
            .into_iter()
            .map(|size| {
                let view = PreviewView {
                    repository: size.repository_id,
                    media_type: size.media_type,
                    byte_size: size.byte_size,
                };
                (size.repository_id, view)
            })
            .collect())
    }
}

/// The loader of `ProjectRepository.preview`, registered once by the schema.
#[must_use]
pub fn preview_loader(pool: PgPool) -> DataLoader<PreviewSizes> {
    DataLoader::new(PreviewSizes(pool), tokio::spawn)
}

#[ComplexObject]
impl RepositoryView {
    /// The hub's copy of the social preview that the owner set on GitHub; null when there is
    /// none, or when it is the image that GitHub makes (PRO-074).
    async fn preview(&self, ctx: &Context<'_>) -> Result<Option<PreviewView>> {
        schema_dependency::<DataLoader<PreviewSizes>>(ctx)?
            .load_one(self.repository)
            .await
            .map_err(internal)
    }
}
