//! Public instructions are fixed strings. Never reflect a device or provider error.
pub(super) fn message(code: &str) -> &'static str {
    match code {
        "RATE_LIMITED" => {
            "Too many new remote thread requests. Try again shortly with the same request ID."
        }
        "target_unavailable" | "target_stale" => {
            "Refresh the computer and folder list. For a new project, check that the computer and hub support project creation."
        }
        "LAUNCH_UNKNOWN" | "COMMAND_UNKNOWN" => {
            "No receipt yet. Check again with the same request ID before starting new work."
        }
        "LAUNCH_CONFLICT" | "COMMAND_CONFLICT" => {
            "This request ID already belongs to another action. Check its receipt before starting new work."
        }
        "COMMANDS_FULL" => "Wait for an earlier action on this computer to finish.",
        "FILES_UNSUPPORTED" => "Update Anima on this computer to send attachments.",
        "FILES_UNAVAILABLE" => "Upload the files again before sending.",
        "WORK_OFF" | "threads_off" => "This computer is no longer accepting remote work.",
        "FORBIDDEN" | "TOKEN_REFUSED" => "Check your account and remote work permissions.",
        "DEVICE_NOT_FOUND" | "WRONG_DEVICE" => {
            "Refresh the computer list and select an available computer."
        }
        "THREAD_NOT_FOUND" | "thread_unknown" => {
            "Refresh the thread list and select an available thread."
        }
        "thread_ended" => "This thread was stopped. Start a new one.",
        "MALFORMED" => "Check the identifiers in this request.",
        _ => "Remote thread request refused.",
    }
}

#[cfg(test)]
mod tests {
    use super::message;

    #[test]
    fn refusal_guidance_distinguishes_target_and_receipt_without_echoing_input() {
        assert!(message("target_unavailable").contains("Refresh the computer"));
        assert!(message("LAUNCH_UNKNOWN").contains("same request ID"));
        assert!(message("COMMAND_CONFLICT").contains("another action"));
        assert_eq!(
            message("private contents"),
            "Remote thread request refused."
        );
    }
}
