//! `anima-runner credential`: the git credential helper of a run (K12 Section 7.1 step 5). Git
//! runs it as the run user; it reads the token from the file in the home and gives it only for
//! `get` over `https`. The token is never an argument, a remote address or a variable of the
//! environment of the program, and this helper writes no log.

use std::path::Path;

use zeroize::Zeroizing;

use crate::place::GIT_TOKEN_FILE;

/// The answer to one request of git, or `None` when git gets nothing.
#[must_use]
pub fn answer(action: &str, request: &str, token: &str) -> Option<Zeroizing<String>> {
    if action != "get" || token.is_empty() || token.contains(['\n', '\r', '\0']) {
        return None;
    }
    let https = request.lines().any(|line| line == "protocol=https");
    https.then(|| Zeroizing::new(format!("username=x-access-token\npassword={token}\n")))
}

/// Reads the token of the run from `home`.
///
/// # Errors
/// An I/O error when the run has no token.
pub fn token(home: &Path) -> std::io::Result<Zeroizing<String>> {
    let bytes = Zeroizing::new(std::fs::read(home.join(GIT_TOKEN_FILE))?);
    let text = std::str::from_utf8(&bytes).map_err(|_| std::io::ErrorKind::InvalidData)?;
    Ok(Zeroizing::new(text.trim().to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn k12_7_1_git_gets_the_token_for_get_over_https_only() {
        let request = "protocol=https\nhost=github.com\npath=o/r.git\n";
        let given = answer("get", request, "ghs_abc").expect("an answer");
        assert_eq!(
            given.as_str(),
            "username=x-access-token\npassword=ghs_abc\n"
        );
        assert!(answer("store", request, "ghs_abc").is_none());
        assert!(answer("erase", request, "ghs_abc").is_none());
        assert!(answer("get", "protocol=http\nhost=github.com\n", "ghs_abc").is_none());
        assert!(answer("get", request, "ghs\nhost=evil").is_none());
        assert!(answer("get", request, "").is_none());
    }

    #[test]
    fn k12_7_1_the_token_comes_from_the_file_of_the_home() {
        let home = tempfile::tempdir().expect("a folder");
        assert!(token(home.path()).is_err());
        std::fs::write(home.path().join(GIT_TOKEN_FILE), "ghs_abc\n").expect("written");
        assert_eq!(token(home.path()).expect("a token").as_str(), "ghs_abc");
    }
}
