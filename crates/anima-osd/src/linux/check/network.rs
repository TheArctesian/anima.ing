use super::{Finding, output};

pub async fn check() -> Finding {
    let arguments = ["-t", "-f", "STATE,CONNECTIVITY", "general"];
    judge(output("nmcli", &arguments).await.ok().as_deref())
}

/// `NetworkManager` asks no outside service here, so a good result does not claim internet access.
fn judge(shown: Option<&str>) -> Finding {
    match shown.map(str::trim).and_then(|text| text.split_once(':')) {
        Some((_, "portal")) => Finding::problem(
            "This network asks for a sign-in page first. Sign in to it from another device, or choose a different network in Network.",
        ),
        Some(("connected (local only)" | "connected (site only)", _) | (_, "limited")) => {
            Finding::problem(
                "This computer is on a network that has no way to the internet. Check the router, or choose a different network in Network.",
            )
        }
        Some(("connected", _)) => Finding::ok("This computer is connected to a network."),
        Some(("connecting", _)) => {
            Finding::unchecked("The network is still connecting. Check again in a minute.")
        }
        Some(("disconnected" | "disconnecting" | "asleep", _)) => Finding::problem(
            "This computer is not connected to a network. Connect a cable, or choose a Wi-Fi network in Network.",
        ),
        _ => Finding::unchecked("The network service did not answer."),
    }
}

#[cfg(test)]
mod tests {
    use super::{super::State, judge};

    #[test]
    fn only_a_full_connection_is_ok() {
        for (shown, state) in [
            (Some("connected:full\n"), State::Ok),
            (Some("connected:unknown\n"), State::Ok),
            (Some("connected:portal\n"), State::Problem),
            (Some("connected:limited\n"), State::Problem),
            (Some("connected (site only):limited\n"), State::Problem),
            (Some("connected (local only):none\n"), State::Problem),
            (Some("disconnected:none\n"), State::Problem),
            (Some("connecting:none\n"), State::CouldNotCheck),
            (Some("unknown:unknown\n"), State::CouldNotCheck),
            (Some(""), State::CouldNotCheck),
            (None, State::CouldNotCheck),
        ] {
            assert_eq!(judge(shown).state, state, "{shown:?}");
        }
    }
}
