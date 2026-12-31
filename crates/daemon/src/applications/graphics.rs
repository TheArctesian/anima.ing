//! Asks the applications program for the setting "Graphics processors" (K10 Section 6.4.2), for
//! the claim member `graphicsProcessors` (Section 4, version 0.12).

use anima_applications_wire::{Command, Reply};
use daemon_core::wire::Switch;

use super::{CONNECT, Client};

impl Client {
    /// The setting as the program answered it; `None` when it gave no such answer, as an older
    /// program, one that is off or one paired with a different hub does.
    pub(crate) async fn graphics_processors(&self) -> Option<Switch> {
        let answer = self.exchange(Command::GraphicsProcessors, CONNECT).await;
        member(answer.ok().map(|(_, reply)| reply))
    }
}

/// The member of the claim for one answer of the program: exactly what it answered, or none.
fn member(reply: Option<Reply>) -> Option<Switch> {
    match reply? {
        Reply::GraphicsProcessors { on: true } => Some(Switch::On),
        Reply::GraphicsProcessors { on: false } => Some(Switch::Off),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn k10_4_the_member_is_what_the_program_answered_and_none_from_an_older_program() {
        let answered = |on| Some(Reply::GraphicsProcessors { on });
        assert_eq!(member(answered(true)), Some(Switch::On));
        assert_eq!(member(answered(false)), Some(Switch::Off));
        let older = Reply::Refused {
            cause: "member_unknown".to_owned(),
        };
        assert_eq!(member(Some(older)), None);
        assert_eq!(member(Some(Reply::Paired)), None);
        assert_eq!(member(None), None, "no answer on the socket");
    }
}
