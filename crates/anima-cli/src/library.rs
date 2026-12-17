//! Personal Library, including the same review operations used by the client.
pub mod collection;
pub mod documents;
pub mod tools;
use self::documents::{
    LibraryAnnotate, LibraryImportLinks, LibraryList, LibraryLookup, LibraryNotes, LibrarySave,
    LibraryScan, library_import_links, library_list, library_lookup, library_notes, library_scan,
};
use crate::{failure::Failure, input, invocation::Invocation};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use std::path::PathBuf;

#[derive(Debug, clap::Subcommand)]
pub enum LibraryCommand {
    #[command(flatten)]
    Collection(collection::CollectionCommand),
    /// Show imported record identities for one local account label.
    Links { provider: String, account: String },
    /// List copies, 200 at a time.
    List {
        #[arg(long)]
        after: Option<String>,
    },
    /// Look up an edition by ISBN.
    Lookup { isbn: String },
    /// Save reviewed `LibrarySave` variables from a JSON file or -.
    Save { file: PathBuf },
    /// Scan a cover, shelf or margin with a local vision model on the hub.
    Scan {
        #[arg(long)]
        model: String,
        #[arg(long)]
        kind: String,
        file: PathBuf,
    },
    /// Read the annotations for a copy.
    Notes { copy_id: String },
    /// Save `LibraryAnnotate` variables from a JSON file or -.
    Annotate { file: PathBuf },
}
impl LibraryCommand {
    /// # Errors
    /// Returns the input or hub failure without the contents of the document.
    pub async fn run(self, i: &Invocation) -> Result<(), Failure> {
        let hub = i.hub()?;
        let document =
            |path: &PathBuf| input::read(i.prompter, path, "library record", input::MAX_DOCUMENT);
        let out = match self {
            Self::Collection(command) => return command.run(i).await,
            Self::Links { provider, account } => serde_json::json!(
                hub.run::<LibraryImportLinks>(library_import_links::Variables {
                    provider,
                    account
                })
                .await?
            ),
            Self::List { after } => serde_json::json!(
                hub.run::<LibraryList>(library_list::Variables { after })
                    .await?
            ),
            Self::Lookup { isbn } => serde_json::json!(
                hub.run::<LibraryLookup>(library_lookup::Variables { isbn })
                    .await?
            ),
            Self::Notes { copy_id } => serde_json::json!(
                hub.run::<LibraryNotes>(library_notes::Variables { copy_id })
                    .await?
            ),
            Self::Scan { model, kind, file } => {
                let bytes = input::read(i.prompter, &file, "book photo", 675_000)?;
                let image = STANDARD.encode(bytes.as_slice());
                serde_json::json!(
                    hub.run::<LibraryScan>(library_scan::Variables { model, kind, image })
                        .await?
                )
            }
            Self::Save { file } => serde_json::json!(
                hub.run::<LibrarySave>(input::json(
                    &document(&file)?,
                    "copy",
                    "anima library save --help"
                )?)
                .await?
            ),
            Self::Annotate { file } => serde_json::json!(
                hub.run::<LibraryAnnotate>(input::json(
                    &document(&file)?,
                    "annotation",
                    "anima library annotate --help"
                )?)
                .await?
            ),
        };
        i.output.raw(&out)
    }
}
