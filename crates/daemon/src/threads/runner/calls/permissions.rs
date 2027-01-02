use agent_threads::control::Action;
use uuid::Uuid;

/// Managed-owner sockets and the ordinary local interface have separate read authority.
pub(super) const fn allowed_socket(action: &Action, managed_owner: bool) -> bool {
    match action {
        Action::StartManaged { .. }
        | Action::ManagedTranscript { .. }
        | Action::ManagedAttention => managed_owner,
        Action::LocalWorkflow { .. }
        | Action::WorkspaceFile { .. }
        | Action::LocalTerminal { .. }
        | Action::WorkspaceChanges(_)
        | Action::WorkspacePullRequest(_)
        | Action::WorkspaceViewed(_)
        | Action::WorkspaceReview(_)
        | Action::SignIn { .. }
        | Action::SignInState
        | Action::CancelSignIn
        | Action::SendAgain { .. } => !managed_owner,
        _ => true,
    }
}

/// Whether only the person may make this call: an answer to a request, a raise of the limit,
/// a start, a change of the account profiles (R-784), a change of how a thread is listed (TH46), the queue of a thread (TH109) and a change
/// of its model, effort or mode (TH110), and the files of a prompt (TH111). A process of an agent may not, so that an agent never
/// approves itself, gives itself more rights or hides a thread from the person.
pub(super) const fn for_the_person(action: &Action) -> bool {
    if let Action::Git { action, .. } = action {
        return action.for_the_person();
    }
    matches!(
        action,
        Action::Answer { .. }
            | Action::RaiseLimit
            | Action::Start { .. }
            | Action::StartManaged { .. }
            | Action::AddProfile { .. }
            | Action::DefaultProfile { .. }
            | Action::SignIn { .. }
            | Action::SignInState
            | Action::CancelSignIn
            | Action::SendAgain { .. }
            | Action::SideChat { .. }
            | Action::LocalTerminal { .. }
            | Action::ChangeListing { .. }
            | Action::ChangeProject { .. }
            | Action::CreateProject { .. }
            | Action::CloneProject { .. }
            | Action::WorkspaceChanges(_)
            | Action::WorkspacePullRequest(_)
            | Action::WorkspaceViewed(_)
            | Action::WorkspaceReview(_)
            | Action::LocalWorkflow { .. }
            | Action::WorkspaceFile { .. }
            | Action::Files { .. }
            | Action::Folders { .. }
            | Action::Queue { .. }
            | Action::Requeue { .. }
            | Action::Unqueue { .. }
            | Action::SendQueued { .. }
            | Action::Set { .. }
            | Action::Commands { .. }
            | Action::Compact { .. }
            | Action::Attach { .. }
            | Action::AttachMore { .. }
            | Action::Unattach { .. }
            | Action::Letters { .. }
            | Action::ReleaseTree { .. }
            | Action::AnswerLimit { .. }
            | Action::ApproveDone { .. }
    )
}

/// The thread a call names, for the line of the log of a refusal (THR-044).
pub(super) const fn thread_of(action: &Action) -> Option<Uuid> {
    match action {
        Action::LocalTerminal { terminal } => Some(terminal.thread()),
        Action::LocalWorkflow { workflow } => Some(workflow.thread()),
        Action::SideChat { parent: thread, .. }
        | Action::StartManaged { thread, .. }
        | Action::Send { thread, .. }
        | Action::Answer { thread, .. }
        | Action::Interrupt { thread }
        | Action::SendAgain { thread }
        | Action::Stop { thread }
        | Action::ChangeListing { thread, .. }
        | Action::Earlier { thread, .. }
        | Action::ManagedTranscript { thread, .. }
        | Action::WorkspaceFile { thread, .. }
        | Action::Files { thread, .. }
        | Action::Queue { thread, .. }
        | Action::Requeue { thread, .. }
        | Action::Unqueue { thread, .. }
        | Action::SendQueued { thread, .. }
        | Action::Set { thread, .. }
        | Action::Compact { thread }
        | Action::Attach { thread, .. }
        | Action::AttachMore { thread, .. }
        | Action::Unattach { thread, .. }
        | Action::Letters { thread }
        | Action::ReleaseTree { thread }
        | Action::AnswerLimit { thread, .. }
        | Action::ApproveDone { thread }
        | Action::Git { thread, .. } => Some(*thread),
        Action::WorkspaceChanges(request) => Some(request.thread),
        Action::WorkspacePullRequest(request) => Some(request.thread),
        Action::WorkspaceViewed(request) => Some(request.thread),
        Action::WorkspaceReview(request) => Some(request.thread),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
