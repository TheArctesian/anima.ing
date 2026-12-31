//! Our sentences for each code and each state of the sharing program.

/// The states that this console knows. Another one is `unknown`.
pub fn known(state: &str) -> &'static str {
    match state {
        "off" => "off",
        "no_network" => "no_network",
        "away" => "away",
        "on" => "on",
        "failed" => "failed",
        "still_open" => "still_open",
        _ => "unknown",
    }
}

/// What a state means, and what to do next.
pub fn state(state: &str) -> &'static str {
    match state {
        "off" => {
            "No folder is open to anybody. Add a person, and choose the folders that the person can open."
        }
        "no_network" => {
            "Nobody can connect yet. Choose your home network, and sharing starts at once."
        }
        "away" => {
            "The server is not on your home network now, so nobody can connect. Connect it to that network, or choose the network that it is on now."
        }
        "on" => "The people below can open their folders on your home network.",
        "failed" => {
            "Sharing could not start, so nobody can connect. The server tries again every 15 seconds. If this stays, restart the server."
        }
        "still_open" => {
            "Somebody can still be connected, also a person who has no access any more. Restart the server, so that nobody keeps access."
        }
        _ => {
            "This console does not know the state of sharing. Refresh the page, or update the server."
        }
    }
}

/// Our sentence for a request that the program refused.
pub fn refusal(operation: &str, code: &str) -> &'static str {
    match code {
        "not_found" => "This person or folder is no longer there. Refresh the page.",
        "name_taken" => "Another person already has this name. Choose another name.",
        "bad_name" => {
            "This name cannot be used. Use 1 to 32 letters, digits, spaces and the signs - _ . ' and start with a letter or a digit. Some names, such as admin and guest, are not allowed."
        }
        "bad_folder_name" => {
            "The name of a folder cannot be used on the network. Rename the folder first."
        }
        "bad_password" => "This password cannot be used. Use 12 to 128 characters.",
        "weak_password" => {
            "This password is too easy to guess. Choose a longer one, or use the suggested one."
        }
        "too_many" => "There are 32 people already, and that is the most. Remove one first.",
        "in_use" => "A folder is in Removed. Put it back first, or leave it out.",
        "not_confirmed" => "The typed name is not the same. Type it again.",
        "changed" => {
            "The server is not on this network any more. Look at the networks again, and choose again."
        }
        // A new person has to wait for the end of all earlier access, so this can come before the save.
        "still_open" if operation == "sharing-person-add" => {
            "The server could not end the open connections. Restart the server, then look at the list of people."
        }
        "still_open" => {
            "The change is saved, but the server could not end the open connections. Restart the server, so that nobody keeps access."
        }
        "has_people" => "This server has people already. Remove them first.",
        "bad_copy" => "The people in this copy are damaged. Nobody was added.",
        "not_running" => "Sharing does not answer. Try again in a moment.",
        "bad_request" => "The server did not accept this. Check what you entered, and try again.",
        _ => "The server could not finish this. Refresh the page and look before you try again.",
    }
}
