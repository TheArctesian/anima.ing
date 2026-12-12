//! The reach of a child (THR-070): its mode, its folder and its machine are those that its
//! parent may use, never more. A start that asks for more is refused, and the runner shows it.

use std::path::{Component, Path};

use crate::drive::Mode;

/// What a start asked for that its parent may not use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Wider {
    #[error("the child asked for a mode with more access than this thread has")]
    Mode,
    #[error("the child asked for a folder outside the folder of this thread")]
    Folder,
    #[error(
        "a start on a different machine goes through the hub, with the switch and the folders of that machine; this thread can start a child only on this machine"
    )]
    Machine,
}

/// The order of access: a mode with a higher rank may do more with no question.
const fn rank(mode: Mode) -> u8 {
    match mode {
        Mode::Plan => 0,
        Mode::Ask => 1,
        Mode::AcceptEdits => 2,
        Mode::FullAccess => 3,
    }
}

/// Whether a child with `mode`, in `folder`, on the machine `machine` (none for this machine)
/// stays inside the reach of its parent, which has `parent_mode` in `parent_folder`. Both
/// folders are absolute; a folder with `..` is outside.
///
/// # Errors
/// [`Wider`] names the first thing that the child asked for and the parent may not use.
pub fn within(
    (parent_mode, parent_folder): (Mode, &Path),
    (mode, folder): (Mode, &Path),
    machine: Option<&str>,
) -> Result<(), Wider> {
    if machine.is_some() {
        return Err(Wider::Machine);
    }
    if rank(mode) > rank(parent_mode) {
        return Err(Wider::Mode);
    }
    let plain = |path: &Path| {
        path.is_absolute()
            && path
                .components()
                .all(|part| !matches!(part, Component::ParentDir | Component::CurDir))
    };
    if !plain(folder) || !plain(parent_folder) || !folder.starts_with(parent_folder) {
        return Err(Wider::Folder);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Wider, within};
    use crate::drive::Mode;
    use std::path::Path;

    const PARENT: (Mode, &str) = (Mode::AcceptEdits, "/work/repo");

    fn asked(mode: Mode, folder: &str, machine: Option<&str>) -> Result<(), Wider> {
        within(
            (PARENT.0, Path::new(PARENT.1)),
            (mode, Path::new(folder)),
            machine,
        )
    }

    #[test]
    fn thr_070_a_child_may_have_the_reach_of_its_parent_or_less() {
        assert_eq!(asked(Mode::AcceptEdits, "/work/repo", None), Ok(()));
        assert_eq!(asked(Mode::Ask, "/work/repo/crates/a", None), Ok(()));
        assert_eq!(asked(Mode::Plan, "/work/repo", None), Ok(()));
    }

    #[test]
    fn thr_070_a_child_that_asks_for_more_is_refused() {
        assert_eq!(
            asked(Mode::FullAccess, "/work/repo", None),
            Err(Wider::Mode)
        );
        assert_eq!(asked(Mode::Ask, "/work/other", None), Err(Wider::Folder));
        assert_eq!(
            asked(Mode::Ask, "/work/repository", None),
            Err(Wider::Folder)
        );
        assert_eq!(
            asked(Mode::Ask, "/work/repo/../other", None),
            Err(Wider::Folder)
        );
        assert_eq!(asked(Mode::Ask, "relative", None), Err(Wider::Folder));
        assert_eq!(
            asked(Mode::Ask, "/work/repo", Some("nas")),
            Err(Wider::Machine)
        );
    }
}
