//! Our sentences for each code of the bring-over program.
use crate::linux::owner::member_or_null;
use serde_json::{Map, Value};

/// Gives the check of a job its `words`: a sentence for each code in `left` and `warnings`. The
/// codes stay beside them.
pub fn explain(check: &mut Value) {
    if !check.is_object() {
        return;
    }
    member_or_null(check, "warnings");
    let left = check["left"].as_array().into_iter().flatten();
    let warnings = check["warnings"].as_array().into_iter().flatten();
    let words: Map<_, _> = left
        .chain(warnings)
        .map(|item| &item["code"])
        .filter_map(Value::as_str)
        .map(|code| (code.to_owned(), Value::from(sentence(code))))
        .collect();
    check["words"] = Value::Object(words);
}

fn sentence(code: &str) -> &'static str {
    match code {
        "link" => "It is a link to another place.",
        "special" => "It is not an ordinary file.",
        "bad_path" => "Its name or its place cannot be used here.",
        "name_taken" => "Something in the folder already has this name.",
        "no_access" => "The old drive or server does not let this server read it.",
        "other_drive" => "It is on another drive.",
        "system" => "The old computer keeps it for itself.",
        "unreadable" => "The old drive or server could not read it.",
        "changing" => "It changed again and again while it was read.",
        "not_found" => "It is not there any more.",
        "not_closed_well" => {
            "This drive was not removed safely the last time. Its newest changes may be missing."
        }
        "part_not_found" => "A part that you left out is not there any more.",
        _ => "The reason is not known.",
    }
}

/// Our sentence for a job that failed, where a person sees the job and what can be done with it.
pub fn failed(code: &str) -> &'static str {
    match code {
        "source_changed" => "The old copy changed while it was read. Go on to try again.",
        "not_found" => "What you chose is not there any more. Choose again.",
        _ => refusal(code),
    }
}

/// Our sentence for a request that the program refused.
pub fn refusal(code: &str) -> &'static str {
    match code {
        "not_private" => {
            "This address is not on your home network. Enter the address that the old server has at home."
        }
        "no_answer" => {
            "The old server does not answer. Check that it is on, and that the address is correct."
        }
        "sign_in_refused" => "The old server did not accept this name and password.",
        "old_protocol" => {
            "The old server is too old for a safe connection. Connect its drive to this server instead."
        }
        "not_found" => "This is no longer there. Refresh the page.",
        "name_taken" => "Something in the folder already has this name.",
        "no_space" => "There is not enough space in the folder.",
        "source_changed" => {
            "The files changed after the check. Start again, so that they are checked again."
        }
        "source_gone" => "The drive or the old server is not connected any more.",
        "not_closed_well" => {
            "This drive was not ejected. Connect it to the computer it came from, or to another Linux computer, eject it there, then try again."
        }
        "folders_unavailable" => "The folder service does not answer. Try again in a moment.",
        "busy" => "The server is busy with other work. Wait for it to finish, and try again.",
        "bad_path" => {
            "This choice cannot be used. A name may be too long, two folders may have the same name, or one may be inside another."
        }
        "not_ready" => "This work cannot do that now. Refresh the page.",
        "too_many" => {
            "This is too much for one time. Choose at most 100 folders, or finish the other work first."
        }
        "bad_checksum" => {
            "The drive of this server gave back other bytes than it got. Check the drive."
        }
        "bad_request" => "The server did not accept this request. Refresh the page and try again.",
        _ => "The server could not finish this. Refresh the page and look before you try again.",
    }
}
