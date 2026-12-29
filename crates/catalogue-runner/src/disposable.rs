//! Whether this machine may be used up by a test.

use std::path::Path;

/// The image of a test virtual machine holds this file; no installed Anima OS has it.
pub const TEST_MACHINE_FILE: &str = "/etc/anima-disposable-test-machine";

/// What the machine says about itself.
#[derive(Clone, Copy, Debug)]
pub struct Host {
    pub linux: bool,
    /// `ANIMA_DISPOSABLE` is `1`.
    pub declared: bool,
    /// A runner that GitHub makes for one job, or a test virtual machine. A self-hosted runner
    /// keeps its state, so it is neither.
    pub made_for_a_test: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum NotDisposable {
    #[error("ANIMA_DISPOSABLE is not 1")]
    NotDeclared,
    #[error("the test runs on Linux only")]
    NotLinux,
    #[error("this is not a runner of GitHub or a test virtual machine")]
    NotATestMachine,
}

impl Host {
    /// `variable` gives the value of an environment variable.
    #[must_use]
    pub fn read(variable: impl Fn(&str) -> Option<String>) -> Self {
        let is = |name: &str, value: &str| variable(name).as_deref() == Some(value);
        Self {
            linux: cfg!(target_os = "linux"),
            declared: is("ANIMA_DISPOSABLE", "1"),
            made_for_a_test: (is("GITHUB_ACTIONS", "true")
                && is("RUNNER_ENVIRONMENT", "github-hosted"))
                || Path::new(TEST_MACHINE_FILE).is_file(),
        }
    }

    /// # Errors
    /// The first reason that the machine is not one to use up.
    pub const fn check(self) -> Result<(), NotDisposable> {
        if !self.declared {
            Err(NotDisposable::NotDeclared)
        } else if !self.linux {
            Err(NotDisposable::NotLinux)
        } else if !self.made_for_a_test {
            Err(NotDisposable::NotATestMachine)
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Host, NotDisposable};

    const RUNNER: Host = Host {
        linux: true,
        declared: true,
        made_for_a_test: true,
    };

    #[test]
    fn host_047_only_a_declared_test_machine_is_used_up() {
        assert_eq!(RUNNER.check(), Ok(()));
        let refused = |host: Host| host.check().err();
        assert_eq!(
            refused(Host {
                declared: false,
                ..RUNNER
            }),
            Some(NotDisposable::NotDeclared)
        );
        assert_eq!(
            refused(Host {
                linux: false,
                ..RUNNER
            }),
            Some(NotDisposable::NotLinux)
        );
        assert_eq!(
            refused(Host {
                made_for_a_test: false,
                ..RUNNER
            }),
            Some(NotDisposable::NotATestMachine)
        );
    }

    #[test]
    fn host_047_a_self_hosted_runner_is_not_disposable() {
        let host = |environment: &'static str| {
            Host::read(move |name| match name {
                "ANIMA_DISPOSABLE" => Some("1".to_owned()),
                "GITHUB_ACTIONS" => Some("true".to_owned()),
                "RUNNER_ENVIRONMENT" => Some(environment.to_owned()),
                _ => None,
            })
        };
        assert!(host("github-hosted").made_for_a_test);
        assert!(!host("self-hosted").made_for_a_test);
    }
}
