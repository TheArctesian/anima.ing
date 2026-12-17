//! Read and review personal Library records.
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryTool {
    Links,
    List,
    Lookup,
    Save,
    Scan,
    Notes,
    Annotate,
}
impl LibraryTool {
    pub const ALL: [Self; 7] = [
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
            Self::Links => Definition::new::<library_import_links::Variables>(
                "anima_library_links",
                Access::Login,
                Effect::Reads,
                "List imported record identities for one provider and local account.",
            )
            .returns(&[("libraryImportLinks", "array", "Imported book identifiers.")]),
            Self::List => Definition::new::<library_list::Variables>(
                "anima_library_list",
                Access::Login,
                Effect::Reads,
                "List up to 200 personal book copies. Continue with the last copy ID as after.",
            )
            .returns(&[("libraryBooks", "array", "Library result.")]),
            Self::Lookup => Definition::new::<library_lookup::Variables>(
                "anima_library_lookup",
                Access::Login,
                Effect::Reads,
                "Look up a validated ISBN with Open Library. Sends just the ISBN.",
            )
            .returns(&[("libraryLookup", "object", "Library result.")]),
            Self::Save => Definition::new::<library_save::Variables>(
                "anima_library_save",
                Access::Login,
                Effect::Sets,
                "Save a reviewed copy after operator confirmation. Create at revision zero.",
            )
            .returns(&[("saveLibraryBook", "object", "Library result.")]),
            Self::Scan => Definition::new::<library_scan::Variables>(
                "anima_library_scan",
                Access::Login,
                Effect::Adds,
                "Read a cover, shelf or margin from base64 JPEG or PNG for review.",
            )
            .returns(&[("scanLibrary", "array", "Library result.")]),
            Self::Notes => Definition::new::<library_notes::Variables>(
                "anima_library_notes",
                Access::Login,
                Effect::Reads,
                "Read the personal annotations on one copy.",
            )
            .returns(&[("libraryNotes", "array", "Library result.")]),
            Self::Annotate => Definition::new::<library_annotate::Variables>(
                "anima_library_annotate",
                Access::Login,
                Effect::Adds,
                "Add a passage and handwritten note to one copy after review.",
            )
            .returns(&[("addLibraryNote", "object", "Library result.")]),
        }
    }
    /// # Errors
    /// Reject invalid inputs or a refused operation.
    pub async fn call(self, hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
        Ok(cleaned(match self {
            Self::Links => json(&hub.run::<LibraryImportLinks>(parse(arguments)?).await?),
            Self::List => json(&hub.run::<LibraryList>(parse(arguments)?).await?),
            Self::Lookup => json(&hub.run::<LibraryLookup>(parse(arguments)?).await?),
            Self::Save => json(&hub.run::<LibrarySave>(parse(arguments)?).await?),
            Self::Scan => json(&hub.run::<LibraryScan>(parse(arguments)?).await?),
            Self::Notes => json(&hub.run::<LibraryNotes>(parse(arguments)?).await?),
            Self::Annotate => json(&hub.run::<LibraryAnnotate>(parse(arguments)?).await?),
        }))
    }
}
