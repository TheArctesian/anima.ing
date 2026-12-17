//! Read and review personal Library records.
use super::documents;
use crate::{
    hub::Hub,
    library::documents::{
        LibraryAnnotate, LibraryImportLinks, LibraryList, LibraryLookup, LibraryNotes, LibrarySave,
        LibraryScan, library_annotate, library_import_links, library_list, library_lookup,
        library_notes, library_save, library_scan,
    },
    mcp::{
        arguments::{json, parse},
        catalogue::Access,
        definition::{Definition, Effect},
        outcome::ToolError,
        untrusted::cleaned,
    },
};
use rmcp::model::JsonObject;
use serde_json::Value;
#[derive(schemars::JsonSchema, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct NoInput {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryTool {
    Correct,
    Connections,
    Incoming,
    Films,
    Regions,
    Search,
    Film,
    Links,
    List,
    Lookup,
    Save,
    Scan,
    Notes,
    Annotate,
}
impl LibraryTool {
    pub const ALL: [Self; 14] = [
        Self::Correct,
        Self::Connections,
        Self::Incoming,
        Self::Films,
        Self::Regions,
        Self::Search,
        Self::Film,
        Self::Links,
        Self::List,
        Self::Lookup,
        Self::Save,
        Self::Scan,
        Self::Notes,
        Self::Annotate,
    ];
    #[must_use]
    pub fn definition(self) -> Definition {
        match self {
            Self::Correct => Self::correct(),
            Self::Connections => Self::connections(),
            Self::Incoming => Self::incoming(),
            Self::Films => Self::films(),
            Self::Regions => Self::regions(),
            Self::Search => Self::search(),
            Self::Film => Self::film(),
            Self::Links => Self::links(),
            Self::List => Self::list(),
            Self::Lookup => Self::lookup(),
            Self::Save => Self::save(),
            Self::Scan => Self::scan(),
            Self::Notes => Self::notes(),
            Self::Annotate => Self::annotate(),
        }
    }
    fn correct() -> Definition {
        Definition::new::<documents::library_correct::Variables>(
            "anima_library_correct",
            Access::Login,
            Effect::Sets,
            "Correct a spine boundary on a saved shelf photo.",
        )
        .returns(&[("correctLibraryRegion", "string", "Copy identifier.")])
    }
    fn connections() -> Definition {
        Definition::new::<NoInput>(
            "anima_library_connections",
            Access::Login,
            Effect::Reads,
            "List reading service accounts and their refresh state.",
        )
        .returns(&[("libraryConnections", "array", "Library result.")])
    }
    fn incoming() -> Definition {
        Definition::new::<documents::library_incoming::Variables>(
            "anima_library_incoming",
            Access::Login,
            Effect::Reads,
            "Review unmatched books from a connected tracker.",
        )
        .returns(&[("libraryIncoming", "array", "Library result.")])
    }
    fn films() -> Definition {
        Definition::new::<NoInput>(
            "anima_library_films",
            Access::Login,
            Effect::Reads,
            "List the films in the personal library with all recorded viewing dates.",
        )
        .returns(&[("libraryFilms", "array", "Library result.")])
    }
    fn regions() -> Definition {
        Definition::new::<documents::library_regions::Variables>(
            "anima_library_regions",
            Access::Login,
            Effect::Reads,
            "List the shelf positions captured for a book copy.",
        )
        .returns(&[("libraryRegions", "array", "Library result.")])
    }
    fn search() -> Definition {
        Definition::new::<documents::library_search::Variables>(
            "anima_library_search",
            Access::Login,
            Effect::Reads,
            "Rank books and passages with a local language model.",
        )
        .returns(&[("librarySearch", "array", "Library result.")])
    }
    fn film() -> Definition {
        Definition::new::<documents::library_film::Variables>(
            "anima_library_film",
            Access::Login,
            Effect::Sets,
            "Save a reviewed film and optionally add a viewing date.",
        )
        .returns(&[("saveLibraryFilm", "string", "Library result.")])
    }
    fn links() -> Definition {
        Definition::new::<library_import_links::Variables>(
            "anima_library_links",
            Access::Login,
            Effect::Reads,
            "List imported record identities for one provider and local account.",
        )
        .returns(&[("libraryImportLinks", "array", "Imported book identifiers.")])
    }
    fn list() -> Definition {
        Definition::new::<library_list::Variables>(
            "anima_library_list",
            Access::Login,
            Effect::Reads,
            "List up to 200 personal book copies. Continue with the last copy ID as after.",
        )
        .returns(&[("libraryBooks", "array", "Library result.")])
    }
    fn lookup() -> Definition {
        Definition::new::<library_lookup::Variables>(
            "anima_library_lookup",
            Access::Login,
            Effect::Reads,
            "Look up a validated ISBN with Open Library. Sends just the ISBN.",
        )
        .returns(&[("libraryLookup", "object", "Library result.")])
    }
    fn save() -> Definition {
        Definition::new::<library_save::Variables>(
            "anima_library_save",
            Access::Login,
            Effect::Sets,
            "Save a reviewed copy after operator confirmation. Create at revision zero.",
        )
        .returns(&[("saveLibraryBook", "object", "Library result.")])
    }
    fn scan() -> Definition {
        Definition::new::<library_scan::Variables>(
            "anima_library_scan",
            Access::Login,
            Effect::Adds,
            "Read a cover, shelf or margin from base64 JPEG or PNG for review.",
        )
        .returns(&[("scanLibrary", "array", "Library result.")])
    }
    fn notes() -> Definition {
        Definition::new::<library_notes::Variables>(
            "anima_library_notes",
            Access::Login,
            Effect::Reads,
            "Read the personal annotations on one copy.",
        )
        .returns(&[("libraryNotes", "array", "Library result.")])
    }
    fn annotate() -> Definition {
        Definition::new::<library_annotate::Variables>(
            "anima_library_annotate",
            Access::Login,
            Effect::Adds,
            "Add a passage and handwritten note to one copy after review.",
        )
        .returns(&[("addLibraryNote", "object", "Library result.")])
    }
    /// # Errors
    /// Reject invalid inputs or a refused operation.
    pub async fn call(self, hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
        match self {
            Self::Correct => run::<documents::LibraryCorrect>(hub, arguments).await,
            Self::Connections => {
                let NoInput {} = parse(arguments)?;
                Ok(cleaned(json(
                    &hub.run::<documents::LibraryConnections>(
                        documents::library_connections::Variables {},
                    )
                    .await?,
                )))
            }
            Self::Incoming => run::<documents::LibraryIncoming>(hub, arguments).await,
            Self::Films => {
                let NoInput {} = parse(arguments)?;
                Ok(cleaned(json(
                    &hub.run::<documents::LibraryFilms>(documents::library_films::Variables {})
                        .await?,
                )))
            }
            Self::Regions => run::<documents::LibraryRegions>(hub, arguments).await,
            Self::Search => run::<documents::LibrarySearch>(hub, arguments).await,
            Self::Film => run::<documents::LibraryFilm>(hub, arguments).await,
            Self::Links
            | Self::List
            | Self::Lookup
            | Self::Save
            | Self::Scan
            | Self::Notes
            | Self::Annotate => self.book(hub, arguments).await,
        }
    }
    async fn book(self, hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
        match self {
            Self::Links => run::<LibraryImportLinks>(hub, arguments).await,
            Self::List => run::<LibraryList>(hub, arguments).await,
            Self::Lookup => run::<LibraryLookup>(hub, arguments).await,
            Self::Save => run::<LibrarySave>(hub, arguments).await,
            Self::Scan => run::<LibraryScan>(hub, arguments).await,
            Self::Notes => run::<LibraryNotes>(hub, arguments).await,
            Self::Annotate => run::<LibraryAnnotate>(hub, arguments).await,
            _ => unreachable!("only book and annotation tools"),
        }
    }
}

async fn run<Q: graphql_client::GraphQLQuery>(
    hub: &Hub,
    arguments: Option<JsonObject>,
) -> Result<Value, ToolError>
where
    Q::Variables: serde::de::DeserializeOwned,
    Q::ResponseData: serde::Serialize,
{
    Ok(cleaned(json(&hub.run::<Q>(parse(arguments)?).await?)))
}
