//! The words of `git` as a screen may show them: no credential of a URL, and a limit of size.
//!
//! Pure.

/// Keeps the host and path of a URL while hiding user information, query and fragment.
#[must_use]
pub fn destination(url: &str) -> String {
    if let Some((scheme, rest)) = url.split_once("://") {
        let rest = rest.split(['?', '#']).next().unwrap_or_default();
        let end = rest.find('/').unwrap_or(rest.len());
        if let Some(at) = rest[..end].rfind('@') {
            return format!("{scheme}://***@{}", &rest[at + 1..]);
        }
        return format!("{scheme}://{rest}");
    }
    url.to_owned()
}

/// The words of `git` with each credential of a URL removed (`https://name:secret@host`), cut
/// to a size a screen can show.
#[must_use]
pub fn without_credentials(said: &str) -> String {
    const MOST: usize = 2000;
    let mut clean = String::with_capacity(said.len().min(MOST));
    let mut rest = said;
    while let Some(at) = rest.find("://") {
        let (before, after) = rest.split_at(at + 3);
        clean.push_str(before);
        let end = after
            .find(|c: char| c.is_whitespace() || matches!(c, '\'' | '"' | '<' | '>'))
            .unwrap_or(after.len());
        let address = after[..end].split(['?', '#']).next().unwrap_or_default();
        let authority = address.split('/').next().unwrap_or_default();
        let shown = authority.rfind('@').map_or(address, |user_end| {
            clean.push_str("***@");
            &address[user_end + 1..]
        });
        clean.push_str(shown);
        rest = &after[end..];
    }
    clean.push_str(rest);
    let cut = clean
        .char_indices()
        .nth(MOST)
        .map_or(clean.len(), |(at, _)| at);
    clean.truncate(cut);
    clean.trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_credential_in_a_url_is_never_in_the_words_of_an_error() {
        let said = "fatal: unable to access 'https://ada:ghp_SECRET123@github.com/a/b.git/': 403\n\
                    remote: ssh://git@host/x and https://plain.example/y";
        let clean = without_credentials(said);
        assert!(!clean.contains("ghp_SECRET123"), "{clean}");
        assert!(!clean.contains("ada:"), "{clean}");
        assert!(clean.contains("https://***@github.com/a/b.git/"), "{clean}");
        assert!(clean.contains("ssh://***@host/x"), "{clean}");
        assert!(clean.contains("https://plain.example/y"), "{clean}");
    }

    #[test]
    fn git_keeps_url_paths_while_removing_query_credentials_and_fragments() {
        let address = "https://ada:SYNTHETIC_PASSWORD@example.invalid/team/repo.git?token=SYNTHETIC_QUERY#SYNTHETIC_FRAGMENT";
        let shown = "https://***@example.invalid/team/repo.git";
        assert_eq!(destination(address), shown);
        assert_eq!(
            without_credentials(&format!("git: could not open '{address}': 403")),
            format!("git: could not open '{shown}': 403")
        );
    }
}
