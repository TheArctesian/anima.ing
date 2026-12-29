//! The shared folders, through the commands of `anima-os-folders`. That program alone changes them.
use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use uuid::Uuid;

use crate::failure::{Failure, Reason};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SharedFolder {
    pub id: Uuid,
    pub name: String,
    /// The folder with the files.
    pub path: PathBuf,
    pub limit_bytes: u64,
    pub used_bytes: Option<u64>,
    /// Present when the folder is in Removed.
    pub removed: Option<Value>,
    /// Who may open the folder, as its program writes it.
    pub access: Vec<Value>,
}

/// A read-only state of a folder at one moment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Point {
    pub folder: Uuid,
    pub point: Uuid,
}

pub trait Shared {
    /// # Errors
    /// The folders cannot be read.
    fn list(&self) -> Result<Vec<SharedFolder>, Failure>;

    /// # Errors
    /// The drive has too little space, or the folder is gone.
    fn add_point(&self, folder: Uuid) -> Result<Point, Failure>;

    /// Whether the point holds every file of the folder.
    ///
    /// # Errors
    /// The point is gone.
    fn is_complete(&self, point: &Point) -> Result<bool, Failure>;

    /// Succeeds when the point or its folder is gone already.
    ///
    /// # Errors
    /// The point is still there.
    fn remove_point(&self, point: &Point) -> Result<(), Failure>;

    /// # Errors
    /// The name is taken, or the drive has too little space.
    fn create(&self, name: &str, limit_bytes: u64) -> Result<SharedFolder, Failure>;

    /// Erases a folder that this program just made. Succeeds when it is gone already.
    ///
    /// # Errors
    /// The folder is still there.
    fn erase(&self, folder: Uuid) -> Result<(), Failure>;

    fn point_path(&self, folder: &SharedFolder, point: &Point) -> PathBuf {
        let above = folder.path.parent().unwrap_or(&folder.path);
        above.join("points").join(point.point.to_string())
    }
}

/// The `anima-os-folders` program.
#[derive(Debug, Clone)]
pub struct FoldersProgram(pub PathBuf);

#[derive(Deserialize)]
struct Reply {
    ok: bool,
    data: Option<Value>,
    error: Option<Refusal>,
}

#[derive(Deserialize)]
struct Refusal {
    code: String,
}

#[derive(Deserialize)]
struct Made {
    id: Uuid,
}

#[derive(Deserialize)]
struct Folders {
    folders: Vec<SharedFolder>,
}

#[derive(Deserialize)]
struct Points {
    points: Vec<KnownPoint>,
}

#[derive(Deserialize)]
struct KnownPoint {
    id: Uuid,
    complete: bool,
}

const UNREAD: Failure = Failure::internal("The shared folders could not be read.");

impl FoldersProgram {
    fn ask<T: DeserializeOwned>(&self, words: &[&str]) -> Result<T, Refused> {
        let output = Command::new(&self.0)
            .args(words)
            .stdin(Stdio::null())
            .output()
            .map_err(|_| Refused::Failed(UNREAD))?;
        read(&output.stdout)
    }

    /// The name of the folder, or `None` when the folder is gone.
    fn name(&self, folder: Uuid) -> Result<Option<SharedFolder>, Failure> {
        Ok(self.list()?.into_iter().find(|known| known.id == folder))
    }
}

/// `not_found` is an answer for a removal, and a failure for the rest.
enum Refused {
    Gone,
    Failed(Failure),
}

impl From<Refused> for Failure {
    fn from(refused: Refused) -> Self {
        match refused {
            Refused::Gone => Self::new(Reason::NeedsPerson, "The shared folder does not exist."),
            Refused::Failed(failure) => failure,
        }
    }
}

fn read<T: DeserializeOwned>(answer: &[u8]) -> Result<T, Refused> {
    let reply: Reply = serde_json::from_slice(answer).map_err(|_| Refused::Failed(UNREAD))?;
    if let (true, Some(data)) = (reply.ok, reply.data) {
        return serde_json::from_value(data).map_err(|_| Refused::Failed(UNREAD));
    }
    let code = reply.error.map_or_else(String::new, |error| error.code);
    Err(match &*code {
        "not_found" => Refused::Gone,
        "busy" => Refused::Failed(Reason::Busy.into()),
        "no_space" => Refused::Failed(Failure::new(
            Reason::NoSpace,
            "The server has too little free space for this shared folder.",
        )),
        "name_taken" => Refused::Failed(Failure::refused("A folder has this name already.")),
        _ => Refused::Failed(Failure::internal("The shared folders refused the change.")),
    })
}

impl Shared for FoldersProgram {
    fn list(&self) -> Result<Vec<SharedFolder>, Failure> {
        Ok(self.ask::<Folders>(&["list"])?.folders)
    }

    fn add_point(&self, folder: Uuid) -> Result<Point, Failure> {
        let made: Made = self.ask(&["restore-point", "add", &folder.to_string()])?;
        Ok(Point {
            folder,
            point: made.id,
        })
    }

    fn is_complete(&self, point: &Point) -> Result<bool, Failure> {
        let words = ["restore-point", "list", &point.folder.to_string()];
        let known: Points = self.ask(&words)?;
        known
            .points
            .iter()
            .find(|known| known.id == point.point)
            .map(|known| known.complete)
            .ok_or(UNREAD)
    }

    fn remove_point(&self, point: &Point) -> Result<(), Failure> {
        let Some(folder) = self.name(point.folder)? else {
            return Ok(());
        };
        let (id, made) = (point.folder.to_string(), point.point.to_string());
        let words = [
            "restore-point",
            "remove",
            &id,
            &made,
            "--confirm",
            &folder.name,
        ];
        match self.ask::<Value>(&words) {
            Ok(_) | Err(Refused::Gone) => Ok(()),
            Err(Refused::Failed(failure)) => Err(failure),
        }
    }

    fn create(&self, name: &str, limit_bytes: u64) -> Result<SharedFolder, Failure> {
        let limit = limit_bytes.to_string();
        let made: Made = self.ask(&["create", "--name", name, "--limit", &limit])?;
        self.name(made.id)?.ok_or(UNREAD)
    }

    fn erase(&self, folder: Uuid) -> Result<(), Failure> {
        let Some(found) = self.name(folder)? else {
            return Ok(());
        };
        let id = folder.to_string();
        if found.removed.is_none() {
            self.ask::<Value>(&["remove", &id, "--confirm", &found.name])?;
        }
        self.ask::<Value>(&["purge", &id, "--confirm", &found.name])?;
        Ok(())
    }
}

/// Moves what is in `from` into `to`, on the same drive.
pub(in crate::work) fn move_contents(from: &Path, to: &Path) -> std::io::Result<()> {
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        std::fs::rename(entry.path(), to.join(entry.file_name()))?;
    }
    std::fs::remove_dir(from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_answers_of_the_folder_program_are_understood() {
        let folder = r#"{"version":1,"ok":true,"data":{"folders":[{"id":"0199a0b1-1111-7aaa-8bbb-000000000001",
            "name":"Films","path":"/persist/folders/x/data","filesId":60600,"limitBytes":9,"usedBytes":null,
            "createdAt":null,"removed":null,"access":[{"who":{"app":"jellyfin"},"right":"read"}],"points":0}]}}"#;
        let read_folder = read::<Folders>(folder.as_bytes());
        assert!(read_folder.is_ok_and(|all| all.folders[0].name == "Films"));

        let refused = |code: &str| {
            let text =
                format!(r#"{{"version":1,"ok":false,"error":{{"code":"{code}","message":"x"}}}}"#);
            read::<Value>(text.as_bytes()).map_err(|refused| Failure::from(refused).reason)
        };
        assert_eq!(refused("busy"), Err(Reason::Busy));
        assert_eq!(refused("no_space"), Err(Reason::NoSpace));
        assert_eq!(refused("not_found"), Err(Reason::NeedsPerson));
        assert_eq!(refused("failed"), Err(Reason::Internal));
        assert!(read::<Value>(b"").is_err());
    }
}
