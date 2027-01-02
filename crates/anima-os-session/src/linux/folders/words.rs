/// Our sentence for a code of the folder program, as an answer to `operation`.
pub fn refusal(operation: &str, code: &str) -> &'static str {
    match (operation, code) {
        ("folder-undelete", "name_taken") => {
            "Another folder has this name now. Rename that one first."
        }
        ("folder-purge", "unfinished") => "Part of it is erased. Choose Erase now again to go on.",
        ("folder-create" | "folder-point-restore", "too_many") => {
            "There are too many folders already. Erase one in Removed first."
        }
        ("folder-point-add", "too_many") => {
            "There are too many restore points already. Remove one first."
        }
        ("folder-files", "too_many") => "This folder holds too many files to show here.",
        (_, "no_space") => no_space(operation),
        _ => general(code),
    }
}

/// Old restore points are never removed for a request, so the person must make the space.
fn no_space(operation: &str) -> &'static str {
    match operation {
        "folder-create" => {
            "The drive has too little free space for this limit. Choose a smaller limit, or erase folders in Removed and restore points that you do not need. The server removes no restore point for a new folder."
        }
        "folder-set-limit" => {
            "The drive has too little free space for this limit. Choose a smaller limit, or erase folders in Removed and restore points that you do not need."
        }
        "folder-point-restore" => {
            "The drive has too little free space for one more folder with the same limit. Make the limit of this folder smaller, or erase folders in Removed and restore points that you do not need. The server removes no restore point for a new folder."
        }
        "folder-point-add" => {
            "The drive has too little free space for one more restore point made by hand. Make the limit of this folder smaller, or erase folders in Removed and restore points that you do not need. The server removes no old restore point for a new one made by hand."
        }
        "folder-undelete" => {
            "The drive has too little free space to put this folder back. Make the limit of another folder smaller, or erase restore points that you do not need."
        }
        _ => "There is not enough space.",
    }
}

fn general(code: &str) -> &'static str {
    match code {
        "bad_request" => "The server did not accept this. Check what you entered, and try again.",
        "bad_path" => "This name or place cannot be used in a shared folder.",
        "not_a_folder" => "This is a file, not a folder.",
        "not_found" => "This is no longer there. Refresh the page.",
        "name_taken" => "Something else already has this name. Choose another name.",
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
        "erase_began" => "Part of this folder is erased already, so it cannot be put back.",
        "too_many" => "There are too many already.",
        "still_shared" => {
            "The change is saved, but sharing on the home network does not follow it yet. The server tries again by itself, and you can try again too. Until then the list may show the folder as it was before. If this takes more than some minutes, restart the server, so that nobody keeps access."
        }
        "limit_below_use" => "The folder already holds more than this limit.",
        "not_running" => "The folder service does not answer. Try again in a moment.",
        "missing" => "The files of this folder are not on the drive.",
        _ => "The server could not finish this. Refresh the page and look before you try again.",
    }
}
