//! What the page may ask about the shared folders, and the same as the folder program reads it.
use crate::linux::{
    Result,
    owner::{Agreed, after, checked, input, parsed, path, typed},
    session::plain,
};
use serde::{Deserialize, Deserializer, Serialize, de::DeserializeOwned};
use serde_json::Value;
use uuid::Uuid;
use zeroize::Zeroizing;

const MOST_NAME: usize = 64;

/// `args` as a request with the name `action`.
pub fn request<T: DeserializeOwned + Serialize>(
    action: &'static str,
    args: &Value,
) -> Result<Zeroizing<Vec<u8>>> {
    #[derive(Serialize)]
    struct Request<T> {
        action: &'static str,
        #[serde(flatten)]
        asked: T,
    }
    let asked: T = parsed(args, "Invalid folder request.")?;
    input(&Request { action, asked })
}

fn name<'de, D: Deserializer<'de>>(from: D) -> std::result::Result<String, D::Error> {
    checked(from, |text| plain(text, MOST_NAME).as_deref() == Some(text))
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Folder {
    #[serde(rename(deserialize = "folder"))]
    id: Uuid,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Files {
    #[serde(rename(deserialize = "folder"))]
    id: Uuid,
    #[serde(deserialize_with = "path")]
    path: String,
    /// Where the page before this one ended.
    #[serde(
        default,
        deserialize_with = "after",
        skip_serializing_if = "Option::is_none"
    )]
    after: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Create {
    #[serde(deserialize_with = "name")]
    name: String,
    limit_bytes: u64,
    /// The same request again gives the same folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    request_id: Option<Uuid>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Rename {
    #[serde(rename(deserialize = "folder"))]
    id: Uuid,
    #[serde(deserialize_with = "name")]
    name: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SetLimit {
    #[serde(rename(deserialize = "folder"))]
    id: Uuid,
    limit_bytes: u64,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RestorePoint {
    #[serde(rename(deserialize = "folder"))]
    id: Uuid,
    point: Uuid,
    #[serde(deserialize_with = "name")]
    name: String,
    /// As in `Create`.
    #[serde(skip_serializing_if = "Option::is_none")]
    request_id: Option<Uuid>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MakeDirectory {
    #[serde(rename(deserialize = "folder"))]
    id: Uuid,
    #[serde(deserialize_with = "path")]
    path: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MoveFile {
    #[serde(rename(deserialize = "folder"))]
    id: Uuid,
    #[serde(deserialize_with = "path")]
    from: String,
    #[serde(deserialize_with = "path")]
    to: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RemoveFolder {
    #[serde(rename(deserialize = "folder"))]
    id: Uuid,
    #[serde(deserialize_with = "typed")]
    confirm: String,
    #[serde(rename = "confirmed", skip_serializing)]
    _agreed: Agreed,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RemovePoint {
    #[serde(rename(deserialize = "folder"))]
    id: Uuid,
    point: Uuid,
    #[serde(deserialize_with = "typed")]
    confirm: String,
    #[serde(rename = "confirmed", skip_serializing)]
    _agreed: Agreed,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Folder,
    File,
    Other,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RemoveFile {
    /// What the person saw there. The program refuses when it is something else now.
    kind: Kind,
    #[serde(rename(deserialize = "folder"))]
    id: Uuid,
    #[serde(deserialize_with = "path")]
    path: String,
    #[serde(deserialize_with = "typed")]
    confirm: String,
    #[serde(rename = "confirmed", skip_serializing)]
    _agreed: Agreed,
}
