//! The fixed steps of each work type that runs in a job (K10 Section 6): text of this program, never
//! of the hub. The steps run inside the isolation, so the requests to GitHub use the network of the
//! job, and the part of the daemon that speaks to the hub makes none (MET-020, W1-P1).

use crate::wire::{WorkJob, WorkType};

use super::{socket::Steps, types::Version};

/// The lowest version of the runner program that this daemon accepts (SF-014): a release of
/// `actions/runner` that GitHub still takes jobs from.
pub const LOWEST_RUNNER: Version = Version(2, 329, 0);

/// The exit code of a step that could not get or unpack its program.
pub const EXIT_STEP: i32 = 10;

/// The exit code when the SHA-256 of the runner program is not the one of the item.
pub const EXIT_MISMATCH: i32 = 11;

/// The line of the runner program when GitHub gave it a job; before it the runner only waits.
pub const RUNNER_JOB_STARTED: &str = "Running job:";

/// The folder of the secrets in the job folder; each file goes as its step reads it (K10 Section 8).
pub const SECRETS: &str = ".anima/secrets";

/// The runner program of GitHub Actions for one job (Section 6.2). The program comes from the fixed
/// address of `actions/runner` and the version, and runs only when its SHA-256 is the one of the
/// item. The JIT configuration goes to the runner in its environment, which only its own user can
/// read, and never on a command line (W1-P2); the file goes before the runner starts.
pub const RUNNER: &str = r#"set -eu
cd /work
url="https://github.com/actions/runner/releases/download/v${ANIMA_RUNNER_VERSION}/actions-runner-linux-${ANIMA_RUNNER_ARCH}-${ANIMA_RUNNER_VERSION}.tar.gz"
echo "anima: get the runner program ${ANIMA_RUNNER_VERSION}"
curl -fsSL --proto '=https' --max-time 600 -o runner.tar.gz "$url" || exit 10
echo "${ANIMA_RUNNER_SHA256}  runner.tar.gz" | sha256sum -c - >/dev/null 2>&1 || exit 11
mkdir runner
tar -xzf runner.tar.gz -C runner || exit 10
rm -f runner.tar.gz
ACTIONS_RUNNER_INPUT_JITCONFIG="$(cat /work/.anima/secrets/jit_config)"
export ACTIONS_RUNNER_INPUT_JITCONFIG
rm -f /work/.anima/secrets/jit_config
echo "anima: start the runner program"
cd runner
exec ./run.sh
"#;

/// The name of the architecture in the file names of `actions/runner`, for this machine.
fn runner_architecture(architecture: &str) -> Option<&'static str> {
    match architecture {
        "x86_64" => Some("x64"),
        "aarch64" => Some("arm64"),
        _ => None,
    }
}

/// The steps of a checked item. A `build` has none yet: its recipe steps come with task A2.
#[must_use]
pub fn for_job(job: &WorkJob) -> Option<Steps> {
    if job.work_type != WorkType::Runner {
        return None;
    }
    let text = |name: &str| job.parameters.get(name)?.as_str().map(str::to_owned);
    Some(Steps::Runner {
        version: text("runnerVersion")?,
        sha256: text("runnerSha256")?,
    })
}

/// The text of the steps and their variables. The job program checks each value again, as the
/// daemon is a different program (K10 Section 6); `None` when one does not hold or this machine has
/// no runner program.
#[must_use]
pub fn of(
    steps: &Steps,
    architecture: &str,
) -> Option<(&'static str, Vec<(&'static str, String)>)> {
    match steps {
        Steps::Runner { version, sha256 } => {
            let holds = Version::parse(version).is_some()
                && sha256.len() == 64
                && sha256.bytes().all(|b| b.is_ascii_hexdigit());
            let architecture = runner_architecture(architecture)?;
            holds.then(|| (RUNNER, runner_environment(version, sha256, architecture)))
        }
    }
}

/// The variables of [`RUNNER`]: the version and the SHA-256 that the checks of the item passed.
fn runner_environment(
    version: &str,
    sha256: &str,
    architecture: &'static str,
) -> Vec<(&'static str, String)> {
    vec![
        ("ANIMA_RUNNER_VERSION", version.to_owned()),
        ("ANIMA_RUNNER_SHA256", sha256.to_ascii_lowercase()),
        ("ANIMA_RUNNER_ARCH", architecture.to_owned()),
    ]
}
