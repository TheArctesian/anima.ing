//! Changes and closer looks at the shared folders. The folder program does the work and checks
//! each request again.
mod request;
#[cfg(test)]
mod tests;
mod words;

use super::{
    Error, Result,
    owner::{Ask, Limit, Owner, UNKNOWN, listed, member_or_null},
};
use request::{
    Create, Files, Folder, MakeDirectory, MoveFile, RemoveFile, RemoveFolder, RemovePoint, Rename,
    RestorePoint, SetLimit, request,
};
use serde_json::{Value, json};

/// The program makes pages, and none is longer than this.
const MOST_ENTRIES: usize = 1_000;
const MOST_POINTS: usize = 1_000;

/// The list of all folders is also a part of other pages.
const LIST: Limit = Limit::Read(10);
const READ: Limit = Limit::Read(15);
/// Each of these can also change who opens the folder on the network, so sharing must answer too.
const CHANGE: Limit = Limit::Change(90);
/// The program stops an erase after about a minute, and its answer must still arrive.
const ERASE: Limit = Limit::Change(120);
/// An erase, and then the word to sharing.
const PURGE: Limit = Limit::Change(150);

pub const INSTALLED: Owner<'static> = Owner {
    program: "/run/current-system/sw/bin/anima-os-folders",
    refusal: words::refusal,
    absent: "This version of Anima OS does not have shared folders.",
};

/// Every folder, also the removed ones.
pub async fn list(owner: &Owner<'_>) -> Result<Value> {
    let answer = read(
        owner,
        Ask {
            operation: "folders",
            word: "list",
            input: b"",
            limit: LIST,
        },
    )
    .await;
    let mut all = answer.map_err(|error| match owner.told(error) {
        told @ Error::Refused(_) => told,
        _ => Error::Refused("The shared folders are unavailable."),
    })?;
    if !all["folders"].is_array() {
        return Err(UNKNOWN);
    }
    for folder in all["folders"].as_array_mut().into_iter().flatten() {
        completed(folder);
    }
    Ok(all)
}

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
        read(owner, request_to_read("folder-details", &show)),
        read(owner, request_to_read("folder-details", &list)),
    )?;
    let mut points = listed(points, "points", MOST_POINTS)?;
    completed(&mut folder);
    Ok(json!({"folder":folder,"points":points["points"].take()}))
}

async fn files(owner: &Owner<'_>, args: &Value) -> Result<Value> {
    let asked = request::<Files>("list-files", args)?;
    let mut page = read(owner, request_to_read("folder-files", &asked)).await?;
    member_or_null(&mut page, "hidden");
    listed(page, "entries", MOST_ENTRIES)
}

async fn change(owner: &Owner<'_>, operation: &str, args: &Value) -> Result<Value> {
    let mut answer = changed(owner, operation, args).await?;
    // An older program refuses a field that it does not know before it does anything.
    if answer.as_ref().is_err_and(|code| code == "bad_request")
        && let Some(older) = without_identity(args)
    {
        answer = changed(owner, operation, &older).await?;
    }
    answer.map_err(|code| owner.refused(operation, &code))
}

fn without_identity(args: &Value) -> Option<Value> {
    let mut members = args.as_object()?.clone();
    members.remove("requestId")?;
    Some(Value::Object(members))
}

/// The answer of the program, or the code of its refusal.
async fn changed(
    owner: &Owner<'_>,
    operation: &str,
    args: &Value,
) -> Result<std::result::Result<Value, String>> {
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
    let limit = match operation {
        "folder-purge" => PURGE,
        "folder-point-remove" | "folder-file-remove" => ERASE,
        _ => CHANGE,
    };
    let ask = Ask {
        operation,
        word: "request",
        input: &asked,
        limit,
    };
    owner.answer(ask).await
}

const fn request_to_read<'a>(operation: &'a str, input: &'a [u8]) -> Ask<'a> {
    Ask {
        operation,
        word: "request",
        input,
        limit: READ,
    }
}

/// The program does one thing at a time, so a read waits behind a long change. The console cannot
/// see from here whether that is why, and the sentence is true in both cases.
async fn read(owner: &Owner<'_>, ask: Ask<'_>) -> Result<Value> {
    owner.ask(ask).await.map_err(|error| match error {
        Error::TimedOut => Error::Refused(
            "The folder service does not answer yet. It may still be busy with a change. Try again in a moment.",
        ),
        error => error,
    })
}

/// An older program does not give all of these.
fn completed(folder: &mut Value) {
    member_or_null(folder, "lastPointAt");
    if let Some(removed) = folder.get_mut("removed") {
        member_or_null(removed, "eraseBegan");
    }
}
