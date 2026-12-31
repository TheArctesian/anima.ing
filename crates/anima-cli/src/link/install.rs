//! `anima link install` (HM-T33, R-240 c) shows the install code once, on standard output or in a
//! `0600` file and nowhere else (CMD-014, LOG-007).

use serde_json::json;
use zeroize::Zeroizing;

use super::documents::{LinkInstall, link_install};
use crate::failure::Failure;
use crate::hub::HubError;
use crate::invocation::Invocation;
use crate::one_time_secret::{Secret, ToFile, Works, show_once};

/// The start of each install code, with the version of its form.
const PREFIX: &str = "anima-install.1.";

#[derive(Debug, clap::Args)]
pub struct InstallArgs {
    /// The computer's name, 1 to 64 visible characters.
    name: String,
    /// Give the whole line to paste on the computer, with the code in it.
    #[arg(long)]
    line: bool,
    #[command(flatten)]
    to_file: ToFile,
}

/// The install code: the prefix, the claim, and the invite after a dot when the hub gave one.
/// A claim is base64url, so the first dot after the prefix ends it.
fn install_code(claim: &str, invite: Option<&str>) -> String {
    match invite {
        Some(invite) => format!("{PREFIX}{claim}.{invite}"),
        None => format!("{PREFIX}{claim}"),
    }
}

/// The claim and the invite of an install code; `None` for a text that is not one.
pub(crate) fn opened(code: &str) -> Option<(&str, Option<&str>)> {
    let code = code.trim().strip_prefix(PREFIX)?;
    let (claim, invite) = code
        .split_once('.')
        .map_or((code, None), |(claim, invite)| (claim, Some(invite)));
    (!claim.is_empty() && invite != Some("")).then_some((claim, invite))
}

/// What a person pastes on the computer. The code is in the environment of the script, which only
/// the same user can read, and not in an argument (LNK-008). A code with no invite is for a computer
/// that is on the link already, and the script adds that one only when it is told `again`. `None`
/// for a code that could end the quotes of the shell, which no hub makes.
fn line(code: &str, again: bool) -> Option<String> {
    let plain = |byte: u8| byte.is_ascii_alphanumeric() || b"._~+/=:-".contains(&byte);
    let options = if again { " -s -- --again" } else { "" };
    code.bytes().all(plain).then(|| {
        format!("curl -fsSL https://anima.ing/install.sh | ANIMA_INSTALL_CODE='{code}' sh{options}")
    })
}

impl InstallArgs {
    /// Makes the invite and the claim and shows them once as one install code; the expiry goes
    /// to standard error (or the `--json` answer).
    ///
    /// # Errors
    /// [`Failure`] for a hub refusal (`VALIDATION` for the name, `FORBIDDEN` for an API key,
    /// `UNAVAILABLE` when the hub has no link) or a file that cannot be written.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        self.to_file.check()?;
        let hub = invocation.hub()?;
        let answer = hub
            .run::<LinkInstall>(link_install::Variables {
                name: self.name.clone(),
            })
            .await?
            .create_computer_install;
        let invite = answer.invite.map(Zeroizing::new);
        let claim = Zeroizing::new(answer.claim);
        let code = Zeroizing::new(install_code(
            &claim,
            invite.as_ref().map(|text| text.as_str()),
        ));
        let value = if self.line {
            Zeroizing::new(
                line(&code, invite.is_none()).ok_or(HubError::Malformed { status: 200 })?,
            )
        } else {
            code
        };
        invocation.output.note(&if self.line {
            format!(
                "Paste this line in the terminal of {}, as a user that is not root. It works once and expires {}.",
                self.name, answer.expires_at
            )
        } else {
            format!(
                "Install code for the computer {}; it expires {}. For the whole line to paste there, use --line.",
                self.name, answer.expires_at
            )
        });
        let public = json!({
            "name": self.name,
            "expiresAt": answer.expires_at,
            "joins": invite.is_some(),
        });
        let secret = Secret {
            label: if self.line {
                "install line"
            } else {
                "install code"
            },
            field: if self.line { "line" } else { "code" },
            value: &value,
            to_file: &self.to_file,
            works: Works::Once,
        };
        show_once(invocation, &secret, public)
    }
}

#[cfg(test)]
mod tests {
    use super::{install_code, line, opened};

    #[test]
    fn hm_t33_the_code_holds_the_claim_and_the_invite_after_it() {
        assert_eq!(
            install_code("Q2xhaW0", Some("anima-invite.1.Y29kZQ.hub")),
            "anima-install.1.Q2xhaW0.anima-invite.1.Y29kZQ.hub"
        );
        assert_eq!(install_code("Q2xhaW0", None), "anima-install.1.Q2xhaW0");
    }

    #[test]
    fn hm_t70_a_code_opens_to_the_claim_and_the_invite_and_nothing_else_opens() {
        let invite = "anima-invite.1.Y29kZQ.hub";
        for invite in [Some(invite), None] {
            let code = install_code("Q2xhaW0", invite);
            assert_eq!(opened(&format!(" {code}\n")), Some(("Q2xhaW0", invite)));
        }
        for wrong in [
            "",
            "anima-install.1.",
            "anima-install.1.Q2xhaW0.",
            "anima-install.2.x",
            invite,
        ] {
            assert_eq!(opened(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn hm_t70_the_line_gives_the_code_to_the_script_and_not_as_an_argument() {
        let start = "curl -fsSL https://anima.ing/install.sh | ANIMA_INSTALL_CODE='x' sh";
        assert_eq!(line("x", false).as_deref(), Some(start));
        assert_eq!(line("x", true), Some(format!("{start} -s -- --again")));
        let code = install_code("Q2xhaW0", Some("anima-invite.1.Y29kZQ.hub"));
        assert!(line(&code, false).is_some());
        assert_eq!(line("x'; some-command; '", false), None);
    }
}
