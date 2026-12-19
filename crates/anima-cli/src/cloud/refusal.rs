//! The words of a refused account read, for a person and for an agent (CMD-021, MCP-010).

use super::Read;
use crate::billing::{self, account::AccountError};
use crate::failure::{Failure, exit};
use crate::hub::cloud::CloudError;
use crate::mcp::outcome::ToolError;

/// A discovery page that the account did not give, or a page that breaks the contract (G8 of the
/// H174 record). The words name the capacity and no reason that the account did not send.
const NO_CAPACITY: &str = "The capacity of your Anima.ing account is not available just now.";

/// A discovery read with no page names the capacity. Each other refusal keeps the words of the
/// account.
pub(super) fn of(read: &Read, error: AccountError) -> Failure {
    match (read, error) {
        (Read::Resources(_), AccountError::Cloud(CloudError::Unavailable)) => Failure::Ended {
            message: NO_CAPACITY.to_owned(),
            status: exit::UNAVAILABLE,
        },
        (_, error) => billing::failure(error),
    }
}

/// An account that is not available (exit code 7, CMD-021) as a refusal that an agent can act on,
/// with the next step of the hub's `UNAVAILABLE`. Each other failure keeps its own sentence.
pub(crate) fn for_agent(failure: Failure) -> ToolError {
    match failure {
        Failure::Ended {
            message,
            status: exit::UNAVAILABLE,
        } => ToolError::Refused(format!("{message} Try again later.")),
        other => ToolError::Failed(other),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::cloud::{Query, Status};
    use crate::hub::{Code, TokenKind};
    use crate::mcp::outcome::sentence;

    fn discovery() -> Read {
        Read::Resources(Query::default())
    }

    #[test]
    fn h218_a_refused_discovery_page_names_the_capacity_with_exit_7() {
        let ordered = json!({"version":1,"reason":"observed","revision":"r1","observed_at":1,
            "expires_at":2,"can_order":true,"offers":[]});
        for answer in [
            Ok(ordered),
            Ok(json!({"version":2,"reason":"observed","can_order":false,"offers":[]})),
            Err(CloudError::Unavailable.into()),
        ] {
            let refused = discovery().settle(answer).expect_err("no page");
            let words = refused.to_string();
            assert!(
                words.contains("capacity") && !words.contains("plan"),
                "{words}"
            );
            assert_eq!(
                (refused.exit_code(), refused.code()),
                (exit::UNAVAILABLE, Code::Unavailable.as_str())
            );
        }
        let unconfigured =
            json!({"version":1,"reason":"capacity_unconfigured","can_order":false,"offers":[]});
        let page = discovery().settle(Ok(unconfigured)).expect("a page");
        assert_eq!(page["reason"], "capacity_unconfigured");
        let signed_out = discovery().settle(Err(CloudError::SignedOut.into()));
        assert_eq!(signed_out.map_err(|f| f.exit_code()), Err(exit::SIGN_IN));
        let order = Read::Status(Status {
            request: "a".repeat(32),
        });
        let status = order.settle(Err(CloudError::Unavailable.into()));
        let words = status.expect_err("no order").to_string();
        assert!(!words.contains("capacity"), "{words}");
        let plan = billing::failure(CloudError::Unavailable.into()).to_string();
        assert!(plan.contains("plan"), "{plan}");
    }

    #[test]
    fn h218_an_agent_gets_the_words_of_the_command_and_the_next_step() {
        let refused = discovery().settle(Err(CloudError::Unavailable.into()));
        let person = refused.as_ref().expect_err("no page").to_string();
        let agent = sentence(&for_agent(refused.expect_err("no page")), TokenKind::ApiKey);
        assert_eq!(agent, format!("{person} Try again later."));
        let signed_out = for_agent(billing::failure(CloudError::SignedOut.into()));
        let agent = sentence(&signed_out, TokenKind::ApiKey);
        assert!(agent.contains("run anima billing login"), "{agent}");
    }
}
