//! Builds the release version from `ANIMA_VERSION` into `anima-daemon` by the rule of `anima`
//! (R-122, ROL-051, INS-003, OD-17); unset, the crate version stays for `--version`, and the
//! batch says that the version is unknown (R-897). `ANIMA_COMMIT` names the source commit
//! (ROL-051); unset, the commit is unknown.

#[path = "../anima-cli/release_version.rs"]
mod release_version;

/// The variable that names the source commit of a release build.
const COMMIT: &str = "ANIMA_COMMIT";

fn main() {
    println!("cargo::rerun-if-env-changed={}", release_version::VARIABLE);
    println!("cargo::rerun-if-env-changed={COMMIT}");
    let release = std::env::var(release_version::VARIABLE)
        .ok()
        .filter(|text| !text.is_empty());
    let crate_version = env!("CARGO_PKG_VERSION");
    let Ok(version) = release_version::chosen(release.as_deref(), crate_version) else {
        panic!(
            "{} must be MAJOR.MINOR.PATCH (BLD-002)",
            release_version::VARIABLE
        );
    };
    if version != crate_version {
        println!("cargo::rustc-env=CARGO_PKG_VERSION={version}");
    }
    if release.is_some() {
        println!("cargo::rustc-env=ANIMA_DAEMON_RELEASE={version}");
    }
    if let Some(commit) = std::env::var(COMMIT).ok().filter(|text| !text.is_empty()) {
        let hex = commit.len() == 40
            && commit
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        assert!(hex, "{COMMIT} must be 40 lower-case hexadecimal digits");
        println!("cargo::rustc-env=ANIMA_DAEMON_COMMIT={commit}");
    }
}
