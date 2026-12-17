//! Reading accounts, semantic ranking, shelf positions and film history.
use super::documents::{
    self, LibraryConnection, LibraryConnections, LibraryCorrect, LibraryFilm, LibraryFilms,
    LibraryIncoming, LibraryRegions, LibrarySearch,
};
use crate::{failure::Failure, input, invocation::Invocation};
use std::path::PathBuf;
#[derive(Debug, clap::Subcommand)]
pub enum CollectionCommand {
    /// List reading service accounts and their refresh state.
    Connections,
    /// Review unmatched books from a connected tracker.
    Incoming { account: String },
    /// List films and all their watch dates.
    Films,
    /// List the shelf positions captured for a book copy.
    Regions { copy_id: String },
    /// Rank books and passages with a local language model.
    Search { model: String, query: String },
    /// Save a reviewed film and optionally add a viewing date.
    Film { file: PathBuf },
    /// Correct the location of a book in a shelf photo.
    Correct { file: PathBuf },
    /// Manage a reading account. Supply JSON via stdin or a file.
    Connection { file: PathBuf },
}
impl CollectionCommand {
    /// # Errors
    /// Returns the file or hub failure without disclosing the supplied document.
    pub async fn run(self, i: &Invocation) -> Result<(), Failure> {
        let hub = i.hub()?;
        let result = match self {
            Self::Connections => serde_json::json!(
                hub.run::<LibraryConnections>(documents::library_connections::Variables {})
                    .await?
            ),
            Self::Incoming { account } => serde_json::json!(
                hub.run::<LibraryIncoming>(documents::library_incoming::Variables { account })
                    .await?
            ),
            Self::Films => serde_json::json!(
                hub.run::<LibraryFilms>(documents::library_films::Variables {})
                    .await?
            ),
            Self::Regions { copy_id } => serde_json::json!(
                hub.run::<LibraryRegions>(documents::library_regions::Variables { copy_id })
                    .await?
            ),
            Self::Search { model, query } => serde_json::json!(
                hub.run::<LibrarySearch>(documents::library_search::Variables { model, query })
                    .await?
            ),
            Self::Film { file } => serde_json::json!(
                hub.run::<LibraryFilm>(input::json(
                    &input::read(i.prompter, &file, "library", input::MAX_DOCUMENT)?,
                    "library",
                    "anima library film --help"
                )?)
                .await?
            ),
            Self::Correct { file } => serde_json::json!(
                hub.run::<LibraryCorrect>(input::json(
                    &input::read(i.prompter, &file, "library", input::MAX_DOCUMENT)?,
                    "library",
                    "anima library correct --help"
                )?)
                .await?
            ),
            Self::Connection { file } => serde_json::json!(
                hub.run::<LibraryConnection>(input::json(
                    &input::read(i.prompter, &file, "library", input::MAX_DOCUMENT)?,
                    "library",
                    "anima library connection --help"
                )?)
                .await?
            ),
        };
        i.output.raw(&result)
    }
}
