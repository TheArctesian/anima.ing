//! Calls of the backup program: short ones with one answer, and long ones in a unit of their own.
use crate::linux::{Error, Result, command, session::plain};
use serde_json::{Value, json};
use std::time::Duration;
use uuid::Uuid;
use zeroize::Zeroizing;

/// Long work that is refused, for example because the drive is away, ends within this time.
const START: Duration = Duration::from_secs(2);
const MOST_MESSAGE: usize = 240;

/// Where the programs are. Tests put their own in place of these.
pub struct Program<'a> {
    pub backup: &'a str,
    pub systemd_run: &'a str,
    pub systemctl: &'a str,
}

impl Program<'static> {
    pub const INSTALLED: Self = Self {
        backup: "/run/current-system/sw/bin/anima-os-backup",
        systemd_run: "systemd-run",
        systemctl: "systemctl",
    };
}

pub struct Call {
    words: Vec<String>,
    input: Option<Zeroizing<Vec<u8>>>,
    seconds: u64,
    secret: bool,
}

impl Call {
    pub fn new(words: &[&str], seconds: u64) -> Self {
        Self {
            words: owned(words),
            input: None,
            seconds,
            secret: false,
        }
    }

    pub fn and(mut self, words: &[&str]) -> Self {
        self.words.extend(owned(words));
        self
    }

    pub fn input(mut self, bytes: Vec<u8>) -> Self {
        self.input = Some(Zeroizing::new(bytes));
        self
    }

    /// The call takes or gives the recovery key, so no text of the program is passed on.
    pub fn secret(mut self) -> Self {
        self.secret = true;
        self
    }
}

pub struct Long(Vec<String>);

impl Long {
    pub fn new(words: &[&str]) -> Self {
        Self(owned(words))
    }

    pub fn and(mut self, words: &[&str]) -> Self {
        self.0.extend(owned(words));
        self
    }
}

fn owned(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

impl Program<'_> {
    /// The `data` of the one answer.
    pub async fn answer(&self, call: Call) -> Result<Value> {
        let mut words: Vec<_> = call.words.iter().map(String::as_str).collect();
        words.push("--json");
        let input = call.input.as_ref().map(|bytes| bytes.as_slice());
        let mut reply = command::json_answer(self.backup, &words, input, call.seconds).await?;
        if reply["version"] != 1 {
            return Err(UNKNOWN);
        }
        if reply["ok"] == true && reply["data"].is_object() {
            return Ok(reply["data"].take());
        }
        let error = &reply["error"];
        let general = refusal(error["code"].as_str().unwrap_or_default());
        let own = error["message"]
            .as_str()
            .filter(|_| !call.secret)
            .and_then(|message| plain(message, MOST_MESSAGE));
        Err(own.map_or(Error::Refused(general), Error::Backup))
    }

    /// Starts the work and answers with the id of its job. The unit belongs to the system, so it
    /// goes on when the console locks.
    pub async fn start(&self, work: Long) -> Result<Value> {
        let job = Uuid::now_v7().to_string();
        let unit = format!("anima-backup-job-{job}.service");
        let mut words = vec![
            "--quiet",
            "--wait",
            "--collect",
            "--service-type=exec",
            // systemd would put a variable in place of a `$` in a path.
            "--expand-environment=no",
            "--unit",
            &unit,
            // Without a description systemd writes the whole command, with a private path, to
            // its log. The answer of the program holds names too.
            "--description=Backup work",
            "--property=StandardOutput=null",
            "--property=UMask=0077",
            "--property=Nice=15",
            "--property=IOSchedulingClass=idle",
            // Each call of restic has its own limit, and the first copy of all things can take days.
            "--property=RuntimeMaxSec=infinity",
            // restic removes its lock at the drive.
            "--property=TimeoutStopSec=2min",
            // A dump of the memory could hold a key.
            "--property=LimitCORE=0",
            // As the nightly copy has them, in os/modules/backup.nix.
            "--property=CPUWeight=20",
            "--property=MemoryHigh=1G",
            "--property=OOMScoreAdjust=500",
            "--property=TasksMax=128",
            "--",
            self.backup,
        ];
        words.extend(work.0.iter().map(String::as_str));
        words.extend(["--job", &job, "--json"]);
        match command::exit_status(self.systemd_run, &words, START).await? {
            Some(0) => {}
            Some(status) => return Err(Error::Refused(refusal(of_status(status)))),
            None => self.running(&unit).await?,
        }
        Ok(json!({"job":job}))
    }

    async fn running(&self, unit: &str) -> Result<()> {
        let words = ["show", "--property=ActiveState", "--value", "--", unit];
        let state = command::run(self.systemctl, &words, None, 5).await;
        match state.as_deref() {
            Ok("active" | "activating" | "deactivating") => Ok(()),
            _ => Err(Error::Refused(
                "It is not clear whether the work started. Look at the job list before you try again.",
            )),
        }
    }
}

pub const UNKNOWN: Error =
    Error::Refused("The backup program gave an answer that this console does not know.");

/// The code for an exit status of the program, as its contract lists them.
fn of_status(status: i32) -> &'static str {
    match status {
        2 => "bad_request",
        3 => "busy",
        4 => "target_away",
        5 => "key_refused",
        6 => "no_space",
        7 => "incomplete",
        8 => "check_failed",
        9 => "needs_person",
        10 => "cancelled",
        11 => "clock_behind",
        12 => "clock_not_set",
        _ => "internal",
    }
}

fn refusal(code: &str) -> &'static str {
    match code {
        "bad_request" => "The backup program did not accept this request. Refresh and try again.",
        "busy" => "Other backup work is using these copies. Wait for it to finish.",
        "target_away" => "The backup drive is not connected.",
        "key_refused" => "This key does not open the copies.",
        "no_space" => "There is not enough space.",
        "incomplete" => "Some files could not be copied.",
        "check_failed" => "The copies did not pass the check.",
        "needs_person" => "The expected copies are not on this drive.",
        "cancelled" => "The work was cancelled.",
        "clock_behind" | "clock_not_set" => {
            "The clock of the server is not set. Connect the server to the internet, so that it reaches a time server."
        }
        _ => "The backup program could not finish. Try again.",
    }
}
