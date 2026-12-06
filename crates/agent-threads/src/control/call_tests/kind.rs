use super::Action;

/// The number of each kind of call. The match names each kind, so a new kind does not build
/// until it has a number here; the test then fails until it is in a list above.
pub(super) const fn kind(action: &Action) -> usize {
    match action {
        Action::List => 0,
        Action::Watch => 1,
        Action::Start { .. } => 2,
        Action::Send { .. } => 3,
        Action::Answer { .. } => 4,
        Action::Interrupt { .. } => 5,
        Action::Stop { .. } => 6,
        Action::RaiseLimit => 7,
        Action::Accounts => 8,
        Action::Folder { .. } => 9,
        Action::Listings => 10,
        Action::ChangeListing { .. } => 11,
        Action::Models => 12,
        Action::Earlier { .. } => 13,
        Action::Projects => 14,
        Action::ChangeProject { .. } => 15,
        Action::Files { .. } => 16,
        Action::Queue { .. } => 17,
        Action::Requeue { .. } => 18,
        Action::Unqueue { .. } => 19,
        Action::SendQueued { .. } => 20,
        Action::Set { .. } => 21,
        Action::Attach { .. } => 22,
        Action::AttachMore { .. } => 23,
        Action::Unattach { .. } => 24,
        Action::Folders { .. } => 25,
        Action::Git { .. } => 26,
        Action::Version => 27,
        Action::Commands { .. } => 28,
        Action::Compact { .. } => 29,
        Action::CreateProject { .. } => 30,
        Action::StartManaged { .. } => 31,
        Action::SideChat { .. } => 38,
        Action::LocalTerminal { .. } => 39,
        Action::ManagedTranscript { .. } => 32,
        Action::ManagedAttention => 33,
        Action::CloneProject { .. } => 34,
        Action::GitRead(_) => 35,
        Action::WorkspaceChanges(_) => 36,
        Action::WorkspaceFile { .. } => 37,
        Action::WorkspaceViewed(_) => 40,
        Action::WorkspaceReview(_) => 41,
        Action::WorkspacePullRequest(_) => 42,
        Action::StartChild { .. } => 43,
    }
}

pub(super) const KINDS: usize = 44;
