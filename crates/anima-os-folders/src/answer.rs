//! Requests in, one JSON result out.
use crate::{
    Error, FILES_ID, Request, Result,
    folders::{By, Facts, Folders, PointOf, Shown},
    record::{Folder, PointKind},
    reserve::Space,
    retention,
    volumes::Volumes,
};
use serde_json::{Value, json};
use std::time::Duration;
use uuid::Uuid;

pub fn reply(result: Result<Value>) -> Value {
    match result {
        Ok(data) => json!({ "version": 1, "ok": true, "data": data }),
        Err(error) => json!({
            "version": 1,
            "ok": false,
            "error": { "code": error.code(), "message": error.to_string() },
        }),
    }
}

pub fn answer<V: Volumes>(
    folders: &mut Folders<V>,
    request: Request,
    now: Option<u64>,
) -> Result<Value> {
    if request.only_reads() {
        read(folders, &request)
    } else {
        change(folders, request, now)
    }
}

fn read<V: Volumes>(folders: &Folders<V>, request: &Request) -> Result<Value> {
    match request {
        Request::Show { id } => {
            let facts = folders.facts();
            Ok(view(&facts, folders.volumes(), facts.record.folder(*id)?))
        }
        Request::ListPoints { id } => {
            let facts = folders.facts();
            let points: Vec<_> = facts.record.folder(*id)?.kept_points().collect();
            Ok(json!({ "points": points }))
        }
        Request::ListFiles { id, path, after } => {
            let page = folders.list_files(*id, path, after.as_deref())?;
            Ok(serde_json::to_value(page)?)
        }
        Request::Check {} => Ok(json!({ "differences": folders.differences() })),
        _ => Ok(list(&folders.facts(), folders.volumes(), None)),
    }
}

/// `change` is the time of the oldest change that waits or runs and is not in the facts.
pub fn list(facts: &Facts, volumes: &impl Volumes, change: Option<Duration>) -> Value {
    let all = facts.record.folders.iter();
    let all: Vec<_> = all.map(|folder| view(facts, volumes, folder)).collect();
    json!({
        "folders": all,
        "room": room(facts, volumes),
        "changeSeconds": change.map(|change| change.as_secs()),
    })
}

/// The free space of the drive that all folders share, and what the server did about it.
fn room(facts: &Facts, volumes: &impl Volumes) -> Value {
    let (room, space) = (&facts.notes.room, volumes.space().ok());
    json!({
        "state": room.state,
        "since": room.since,
        "freeBytes": space.map(|space| space.free),
        "lowBelowBytes": space.map(Space::reserve),
        "enoughAboveBytes": space.map(Space::goal),
    })
}

fn change<V: Volumes>(
    folders: &mut Folders<V>,
    request: Request,
    now: Option<u64>,
) -> Result<Value> {
    let made = |id: Uuid| Ok(json!({ "id": id }));
    let done = |()| json!({});
    match request {
        Request::Create {
            name,
            limit_bytes,
            request_id,
        } => folders
            .create(name, limit_bytes, By { request_id, now })
            .and_then(made),
        Request::Rename { id, name } => folders.rename(id, name).map(done),
        Request::SetLimit { id, limit_bytes } => folders.set_limit(id, limit_bytes).map(done),
        Request::SetAccess { id, who, right } => folders.set_access(id, who, right).map(done),
        Request::Remove { id, confirm } => folders.remove(id, &confirm, now).map(done),
        Request::Undelete { id } => folders.undelete(id).map(done),
        Request::Purge { id, confirm } => folders.purge(id, &confirm).map(done),
        Request::AddPoint { id } => folders.add_point(id, PointKind::Manual, now).and_then(made),
        Request::AddTemporaryPoint { id, point } => folders
            .add_temporary_point(PointOf { folder: id, point }, now)
            .map(|complete| json!({ "id": point, "complete": complete })),
        Request::RemovePoint { id, point, confirm } => {
            folders.remove_point(id, point, &confirm).map(done)
        }
        Request::RestorePoint {
            id,
            point,
            name,
            request_id,
        } => folders
            .restore_point(PointOf { folder: id, point }, name, By { request_id, now })
            .and_then(made),
        Request::Daily { id } => now
            .ok_or(Error::Clock)
            .and_then(|now| folders.daily(id, now))
            .map(done),
        Request::MakeRoom {} => now
            .ok_or(Error::Clock)
            .and_then(|now| folders.make_room(now))
            .map(|step| json!({ "step": step })),
        Request::NoteMissed { id, code } => folders.note_missed(id, code, now).map(done),
        Request::MakeDirectory { id, path } => folders.make_directory(id, &path).map(done),
        Request::MoveFile { id, from, to } => folders.move_file(id, &from, &to).map(done),
        Request::RemoveFile {
            id,
            path,
            kind,
            confirm,
        } => {
            let shown = Shown {
                kind,
                name: &confirm,
            };
            folders.remove_file(id, &path, shown).map(done)
        }
        Request::List {}
        | Request::Show { .. }
        | Request::Check {}
        | Request::ListPoints { .. }
        | Request::ListFiles { .. } => read(folders, &request),
    }
}

fn view(facts: &Facts, volumes: &impl Volumes, folder: &Folder) -> Value {
    let removed = folder.removed.as_ref().map(|removed| {
        json!({
            "at": removed.at,
            "lastDay": removed.last_day,
            "days": removed.days,
            "eraseBegan": removed.erase_began,
        })
    });
    let days = facts.notes.days(folder.id);
    let files = facts.files(folder.id);
    // In the order of the record, because a date can be wrong.
    let last_daily = retention::daily(&folder.points).last();
    json!({
        "id": folder.id,
        "name": folder.name,
        "path": files,
        "filesId": FILES_ID,
        "limitBytes": folder.limit_bytes,
        "usedBytes": volumes.used(&files),
        "createdAt": folder.created_at,
        "removed": removed,
        "access": folder.access,
        "points": folder.kept_points().count(),
        "lastPointAt": folder.kept_points().last().and_then(|point| point.created_at),
        "daily": {
            "lastAt": last_daily.map(|(_, created_at)| created_at),
            "missed": days.missed,
            "removedForSpace": days.removed_for_space,
            "removedForSpaceAt": days.removed_for_space_at,
        },
    })
}
