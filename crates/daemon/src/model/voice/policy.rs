//! Where voice control asks for the limits of the device (`contracts/compute/voice-models.md`, Section 4).

use std::pin::Pin;
use std::time::Duration;

use daemon_core::model_work::voice::standing::Standing;
use daemon_core::wire::RefusalCode;

use crate::hub::answer::Answer;
use crate::runtime::model_work::Hub;

const ANSWER: Duration = Duration::from_secs(10);

/// What one question gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    Limits(Standing),
    /// The enrolment ended, or it is for a different hub: the kept answer goes.
    Ended,
    /// No answer that says anything: the kept answer stays.
    Silent,
}

/// One question on its way.
pub type Asking = Pin<Box<dyn Future<Output = Asked> + Send>>;

/// The hub that owns the limits, by its origin, and the way to ask it.
pub struct Source {
    pub origin: String,
    pub ask: Box<dyn Fn() -> Asking + Send + Sync>,
}

impl Source {
    pub(crate) fn hub(hub: Hub) -> Self {
        Self {
            origin: hub.origin.as_text(),
            ask: Box::new(move || Box::pin(ask(hub.clone()))),
        }
    }
}

async fn ask(hub: Hub) -> Asked {
    let tokens = hub.tokens.clone();
    let credential = match tokio::task::spawn_blocking(move || tokens.load()).await {
        Ok(Ok(Some(credential))) if credential.hub == hub.origin => credential,
        Ok(Ok(_)) => return Asked::Ended,
        // The key store can be locked for a while.
        Ok(Err(_)) | Err(_) => return Asked::Silent,
    };
    let answer = hub.client.standing_policy(&credential.token);
    match tokio::time::timeout(ANSWER, answer).await {
        Ok(Answer::Accepted(Some(limits))) => Asked::Limits(limits),
        Ok(Answer::Refused(RefusalCode::TokenRefused | RefusalCode::WrongDevice)) => Asked::Ended,
        _ => Asked::Silent,
    }
}
