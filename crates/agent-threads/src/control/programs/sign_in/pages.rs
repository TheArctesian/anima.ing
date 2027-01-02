//! The pages of the vendors on which a person approves a sign-in. Only an address that is known
//! here goes to a browser: an address that a program made up is refused, and the sign-in fails.

use std::collections::BTreeMap;

use url::Url;

use super::{OneTime, SignInWith};
use crate::drive::Program;

const COPILOT_PAGE: &str = "https://github.com/login/oauth/authorize?";
/// The client of GitHub Copilot at GitHub, measured with version 1.0.129.
const COPILOT_CLIENT: &str = "Ov23ctDVkRmgkPke0Mmm";
const GITHUB_DEVICE_PAGE: &str = "https://github.com/login/device";

/// The page in the output of `copilot login`, when its line is complete.
#[must_use]
pub fn copilot_page(output: &[u8]) -> Option<OneTime> {
    let start = output
        .windows(COPILOT_PAGE.len())
        .position(|part| part == COPILOT_PAGE.as_bytes())?;
    let rest = &output[start..];
    let end = rest
        .iter()
        .position(|byte| byte.is_ascii_whitespace() || byte.is_ascii_control())?;
    let page = std::str::from_utf8(&rest[..end]).ok()?;
    copilot_page_ok(page).then(|| OneTime::from(page.to_owned()))
}

/// The page and the code that `OpenCode` gives for a sign-in with a code of a device. The page of
/// an `OpenCode` account holds its code already.
#[must_use]
pub fn device_page(
    with: SignInWith,
    page: &str,
    instructions: &str,
) -> Option<(OneTime, Option<OneTime>)> {
    if !page_ok((Program::Opencode, with), page) {
        return None;
    }
    let code = match with {
        SignInWith::OpencodeAccount => None,
        SignInWith::GithubCopilot => {
            let code = instructions.strip_prefix("Enter code: ")?;
            Some(code_ok(code).then(|| OneTime::from(code.to_owned()))?)
        }
        SignInWith::AnthropicKey | SignInWith::GeminiKey | SignInWith::OpenrouterKey => {
            return None;
        }
    };
    Some((OneTime::from(page.to_owned()), code))
}

/// Whether `page` is the page of this sign-in at its vendor.
#[must_use]
pub fn page_ok((program, with): (Program, SignInWith), page: &str) -> bool {
    match (program, with) {
        (Program::Copilot, SignInWith::GithubCopilot) => copilot_page_ok(page),
        (Program::Opencode, SignInWith::GithubCopilot) => page == GITHUB_DEVICE_PAGE,
        // The server of the vendor chooses the path (read in version 2.7.0).
        (Program::Opencode, SignInWith::OpencodeAccount) => {
            plain(page).is_some_and(|url| url.host_str() == Some("opencode.ai"))
        }
        _ => false,
    }
}

/// Whether `code` is a one-time code of GitHub.
#[must_use]
pub fn code_ok(code: &str) -> bool {
    code.len() == 9
        && code.bytes().enumerate().all(|(at, byte)| match at {
            4 => byte == b'-',
            _ => byte.is_ascii_uppercase() || byte.is_ascii_digit(),
        })
}

/// The address, when it is one of the web with nothing that hides where it goes.
fn plain(page: &str) -> Option<Url> {
    if page.len() > 2048 || !page.bytes().all(|byte| byte.is_ascii_graphic()) {
        return None;
    }
    let url = Url::parse(page).ok()?;
    (url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none()
        && url.fragment().is_none())
    .then_some(url)
}

/// Whether `page` is the page of GitHub for the client of GitHub Copilot, which sends its answer
/// only to this computer.
fn copilot_page_ok(page: &str) -> bool {
    let Some(url) = plain(page) else {
        return false;
    };
    let mut query = BTreeMap::new();
    for (name, value) in url.query_pairs() {
        if query.insert(name, value).is_some() {
            return false;
        }
    }
    let given = |name: &str| query.get(name).map(AsRef::as_ref);
    url.host_str() == Some("github.com")
        && url.path() == "/login/oauth/authorize"
        && given("client_id") == Some(COPILOT_CLIENT)
        && given("code_challenge_method") == Some("S256")
        && ["state", "code_challenge"]
            .into_iter()
            .all(|name| given(name).is_some_and(|value| !value.is_empty()))
        && given("redirect_uri").is_some_and(comes_back_here)
}

fn comes_back_here(address: &str) -> bool {
    address
        .strip_prefix("http://127.0.0.1:")
        .and_then(|rest| rest.strip_suffix("/callback"))
        .is_some_and(|port| port.parse::<u16>().is_ok_and(|port| port > 0))
}
