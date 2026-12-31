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
        _ => general(code),
    }
}

fn general(code: &str) -> &'static str {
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
        "erase_began" => "Part of this folder is erased already, so it cannot be put back.",
        "too_many" => "There are too many already.",
        "still_shared" => {
            "The change is saved, but the server could not make sure that sharing on the home network follows it. Restart the server, so that nobody keeps access."
        }
        "limit_below_use" => "The folder already holds more than this limit.",
        "not_running" => "The folder service does not answer. Try again in a moment.",
        "missing" => "The files of this folder are not on the drive.",
        _ => "The server could not finish this. Refresh the page and look before you try again.",
    }
}
