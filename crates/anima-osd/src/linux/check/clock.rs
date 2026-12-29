use super::{Finding, output, property};

pub async fn check() -> Finding {
    let arguments = ["show", "--property=NTP", "--property=NTPSynchronized"];
    judge(output("timedatectl", &arguments).await.ok().as_deref())
}

fn judge(shown: Option<&str>) -> Finding {
    let read = |key| shown.and_then(|text| property(text, key));
    match (read("NTP"), read("NTPSynchronized")) {
        (_, Some("yes")) => Finding::ok("The clock is set from a time server."),
        (Some("no"), Some("no")) => Finding::problem(
            "Automatic time is off, so the clock can drift and sign-in can fail. Restart this computer to start it again.",
        ),
        (Some("yes"), Some("no")) => Finding::problem(
            "No time server has set the clock since the last start. Check the network, wait a few minutes and check again.",
        ),
        _ => Finding::unchecked("The time service did not answer."),
    }
}

#[cfg(test)]
mod tests {
    use super::{super::State, judge};

    #[test]
    fn only_a_clock_that_a_time_server_set_is_ok() {
        for (shown, state) in [
            (Some("NTP=yes\nNTPSynchronized=yes\n"), State::Ok),
            (Some("NTP=yes\nNTPSynchronized=no\n"), State::Problem),
            (Some("NTP=no\nNTPSynchronized=no\n"), State::Problem),
            (Some("NTPSynchronized=no\n"), State::CouldNotCheck),
            (Some(""), State::CouldNotCheck),
            (None, State::CouldNotCheck),
        ] {
            assert_eq!(judge(shown).state, state, "{shown:?}");
        }
    }
}
