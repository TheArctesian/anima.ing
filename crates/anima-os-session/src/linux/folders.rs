//! Changes and closer looks at the shared folders. The folder program does the work and checks
//! each request again.
mod request;
#[cfg(test)]
mod tests;

use super::{
    Error, Result,
    owner::{Owner, listed, member_or_null},
};
use request::{
    Create, Files, Folder, MakeDirectory, MoveFile, RemoveFile, RemoveFolder, RemovePoint, Rename,
    RestorePoint, SetLimit, request,
};
use serde_json::{Value, json};

/// The program makes pages, and none is longer than this.
const MOST_ENTRIES: usize = 1_000;
const MOST_POINTS: usize = 1_000;

const READ_SECONDS: u64 = 15;
const CHANGE_SECONDS: u64 = 60;
/// The program stops an erase after about a minute, and its answer must still arrive.
const ERASE_SECONDS: u64 = 120;

pub const INSTALLED: Owner<'static> = Owner {
    program: "/run/current-system/sw/bin/anima-os-folders",
    refusal,
    absent: "This version of Anima OS does not have shared folders.",
};

pub async fn dispatch(owner: &Owner<'_>, operation: &str, args: &Value) -> Result<Value> {
    let result = match operation {
        "folder-details" => details(owner, args).await,
        "folder-files" => files(owner, args).await,
        _ => change(owner, operation, args).await,
    };
    result.map_err(|error| owner.told(error))
}

async fn details(owner: &Owner<'_>, args: &Value) -> Result<Value> {
    let show = request::<Folder>("show", args)?;
    let list = request::<Folder>("list-points", args)?;
    let (mut folder, points) = tokio::try_join!(
        owner.ask("request", &show, READ_SECONDS),
        owner.ask("request", &list, READ_SECONDS),
    )?;
    let mut points = listed(points, "points", MOST_POINTS)?;
    member_or_null(&mut folder, "lastPointAt");
    Ok(json!({"folder":folder,"points":points["points"].take()}))
}

async fn files(owner: &Owner<'_>, args: &Value) -> Result<Value> {
    let asked = request::<Files>("list-files", args)?;
    let mut page = owner.ask("request", &asked, READ_SECONDS).await?;
    member_or_null(&mut page, "hidden");
    listed(page, "entries", MOST_ENTRIES)
}

async fn change(owner: &Owner<'_>, operation: &str, args: &Value) -> Result<Value> {
    let asked = match operation {
        "folder-create" => request::<Create>("create", args),
        "folder-rename" => request::<Rename>("rename", args),
        "folder-set-limit" => request::<SetLimit>("set-limit", args),
        "folder-undelete" => request::<Folder>("undelete", args),
        "folder-point-add" => request::<Folder>("add-point", args),
        "folder-point-restore" => request::<RestorePoint>("restore-point", args),
        "folder-make-directory" => request::<MakeDirectory>("make-directory", args),
        "folder-move-file" => request::<MoveFile>("move-file", args),
        "folder-remove" => request::<RemoveFolder>("remove", args),
        "folder-purge" => request::<RemoveFolder>("purge", args),
        "folder-point-remove" => request::<RemovePoint>("remove-point", args),
        "folder-file-remove" => request::<RemoveFile>("remove-file", args),
        _ => Err(Error::Refused("Unsupported folder operation.")),
    }?;
    let seconds = match operation {
        "folder-purge" | "folder-point-remove" | "folder-file-remove" => ERASE_SECONDS,
        _ => CHANGE_SECONDS,
    };
    owner.ask("request", &asked, seconds).await
}

fn refusal(code: &str) -> &'static str {
    match code {
        "bad_request" => "The server did not accept this. Check what you entered, and try again.",
        "bad_path" => "This name or place cannot be used in a shared folder.",
        "not_a_folder" => "This is a file, not a folder.",
        "not_found" => "This is no longer there. Refresh the page.",
        "name_taken" => "Something else already has this name. Choose another name.",
        "no_space" => "There is not enough space.",
        "in_use" => {
            "This folder cannot be changed now. An app may use it, or it may be in Removed. Refresh the page."
        }
        "not_confirmed" => "The typed name is not the same. Type it again.",
        "busy" => "The server is busy with maintenance or another change. Try again soon.",
        "clock_not_set" => {
            "The clock of the server is not set. Connect the server to the internet, so that it reaches a time server."
        }
        "changed" => "This changed since you looked. Look at it again before you remove it.",
        "unfinished" => "Part of it is erased. Remove it again to go on.",
        "missing" => "The files of this folder are not on the drive.",
        _ => "The server could not finish this. Refresh the page and look before you try again.",
    }
}
