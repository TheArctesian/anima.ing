//! Who is at the other end of the socket. A person allows the microphone for Anima, so no other program may start this
//! one and record through it (VOC-041).

/// The desktop application, stable and Nightly.
const APPLICATIONS: [&str; 2] = ["ing.anima.desktop", "ing.anima.desktop.nightly"];
pub const MICROPHONE: &str = "ing.anima.microphone";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expected {
    Application,
    Microphone,
}

/// The code requirement for the other end. `team` is the team that signed this program: both ends come from one build.
/// A build of a person has no team, so there only the identifier is checked, which any program can claim.
#[must_use]
pub fn requirement(expected: Expected, team: Option<&str>) -> String {
    let named = match expected {
        Expected::Microphone => format!("identifier \"{MICROPHONE}\""),
        Expected::Application => {
            let [stable, nightly] = APPLICATIONS;
            format!("(identifier \"{stable}\" or identifier \"{nightly}\")")
        }
    };
    match team {
        Some(team) => format!(
            "{named} and anchor apple generic and certificate leaf[subject.OU] = \"{team}\""
        ),
        None => named,
    }
}

/// Whether the other end of `stream` is the expected program of the same build. A signature that does not read is a no.
#[cfg(target_os = "macos")]
#[must_use]
pub fn is(stream: &std::os::unix::net::UnixStream, expected: Expected) -> bool {
    use std::os::fd::AsRawFd as _;
    let Some(team) = crate::native::own_team() else {
        return false;
    };
    let team = (!team.is_empty()).then_some(team.as_str());
    crate::native::peer_meets(stream.as_raw_fd(), &requirement(expected, team))
}
