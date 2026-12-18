//! WS-04. Device-issued directory handles, one bounded page per request.
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const PAGE: usize = 48;
pub const MAX_ENTRIES: usize = 100_000;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Request {
    pub ticket: Uuid,
    pub parent: Option<String>,
    pub offset: usize,
}

impl Request {
    #[must_use]
    pub fn valid(&self) -> bool {
        self.offset < MAX_ENTRIES
            && self
                .parent
                .as_ref()
                .is_none_or(|id| id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit()))
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Exchange {
    pub device: Uuid,
    pub storage_directory: Message,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Message {
    Poll,
    Reply { ticket: Uuid, page: Option<Page> },
}

#[derive(Serialize, Deserialize)]
pub struct Page {
    pub parent: String,
    pub children: Vec<String>,
    pub more: bool,
}

impl Page {
    #[must_use]
    pub fn matches(&self, request: &Request) -> bool {
        let parent = std::path::Path::new(&self.parent);
        super::storage::clean(&self.parent)
            && request.parent.as_ref().map_or(self.parent == "/", |id| {
                &super::folder_id(&self.parent) == id
            })
            && self.children.len() <= PAGE
            && (!self.more || self.children.len() == PAGE)
            && self.children.iter().all(|path| {
                super::storage::clean(path) && std::path::Path::new(path).parent() == Some(parent)
            })
            && self.children.windows(2).all(|pair| pair[0] < pair[1])
    }
}
