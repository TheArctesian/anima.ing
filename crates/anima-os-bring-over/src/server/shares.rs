//! The list of the shares of a server, from `smbclient`. The kernel cannot ask for it.
use std::{
    fs::File,
    io::{Read as _, Seek as _, Write as _},
    process::{Command, Stdio},
};

use rustix::fs::{MemfdFlags, memfd_create};
use zeroize::Zeroizing;

use super::{Login, negotiate};
use crate::{Error, Result};

const ANSWER_BYTES: u64 = 1 << 20;
const FAILED: Error = Error::Failed("The list of shares cannot be read.");
/// What a server says when it does not accept the account.
const REFUSALS: [&str; 6] = [
    "NT_STATUS_LOGON_FAILURE",
    "NT_STATUS_ACCESS_DENIED",
    "NT_STATUS_ACCOUNT_",
    "NT_STATUS_PASSWORD_",
    "NT_STATUS_WRONG_PASSWORD",
    "NT_STATUS_NO_SUCH_USER",
];

/// The names of the shared folders, sorted. Printers and hidden shares are left out.
///
/// # Errors
/// The server is away or too old, or refuses the sign-in.
pub fn list(login: Login<'_>, program: &str) -> Result<Vec<String>> {
    negotiate::require_version_3(login.address)?;
    let mut child = Command::new("timeout")
        .args(["--kill-after=2", "30", program, "--list", &login.host()])
        .args(["--ip-address", &login.ip(), "--grepable"])
        // The settings of this server do not count here.
        .args(["--configfile", "/dev/null", "--debuglevel", "0"])
        .args(["--option", "client min protocol=SMB3_00"])
        .args(["--option", "client ipc min protocol=SMB3_00"])
        .args(["--use-kerberos", "off"])
        // Its standard input: a file in memory without a name, which no other program can open.
        .args(["--authentication-file", "/proc/self/fd/0"])
        .env_clear()
        .envs(std::env::var_os("PATH").map(|path| ("PATH", path)))
        .env("LC_ALL", "C.UTF-8")
        .stdin(credentials(login)?)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| FAILED)?;
    let answer = child.stdout.take().map(text).ok_or(FAILED)??;
    let complaint = child.stderr.take().map(text).ok_or(FAILED)??;
    let status = child.wait().map_err(|_| FAILED)?;
    if status.success() {
        return Ok(read(&answer));
    }
    let refused = |said: &str| REFUSALS.iter().any(|refusal| said.contains(refusal));
    Err(if refused(&answer) || refused(&complaint) {
        Error::SignInRefused
    } else {
        Error::NoAnswer
    })
}

fn text(output: impl std::io::Read) -> Result<String> {
    let mut bytes = Vec::new();
    let read = output.take(ANSWER_BYTES).read_to_end(&mut bytes);
    read.map_err(|_| FAILED)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn credentials(login: Login<'_>) -> Result<File> {
    let (domain, name) = login.account();
    let (domain, password) = (domain.unwrap_or_default(), login.password());
    let mut lines = Zeroizing::new(String::with_capacity(
        64 + name.len() + domain.len() + password.len(),
    ));
    for part in ["username = ", name, "\npassword = ", password, "\n"] {
        lines.push_str(part);
    }
    if !domain.is_empty() {
        for part in ["domain = ", domain, "\n"] {
            lines.push_str(part);
        }
    }
    let file = memfd_create("anima-bring-over", MemfdFlags::CLOEXEC).map_err(|_| FAILED)?;
    let mut file = File::from(file);
    file.write_all(lines.as_bytes())
        .and_then(|()| file.rewind())
        .map_err(|_| FAILED)?;
    Ok(file)
}

fn read(answer: &str) -> Vec<String> {
    let shares = answer.lines().filter_map(|line| {
        let name = line.strip_prefix("Disk|")?.split('|').next()?;
        let shown = crate::path::works(name) && !name.ends_with('$') && !name.contains('\\');
        shown.then(|| name.to_owned())
    });
    let mut shares: Vec<_> = shares.collect();
    shares.sort();
    shares.dedup();
    shares
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::request::Password;
    use std::{net::TcpListener, os::unix::fs::PermissionsExt as _, path::Path, thread};

    #[test]
    fn only_shared_folders_are_listed() {
        let answer = "Disk|photos|Our photos\nDisk|C$|Default share\nIPC|IPC$|IPC\n\
            Printer|laser|\nDisk|Films 2|\nDisk|../x|\nSMB1 disabled -- no workgroup available\n";
        assert_eq!(read(answer), ["Films 2", "photos"]);
    }

    /// The list from a stand-in for `smbclient`, which writes what it got into `folder`.
    fn listed(folder: &Path, end: &str) -> Result<Vec<String>> {
        let program = folder.join("smbclient");
        // The build of the package has /bin/sh and no /usr/bin/env.
        let script = format!(
            "#!/bin/sh\necho \"$@\" > {0}/arguments\nexport -p > {0}/environment\n\
             while read -r line; do echo \"$line\"; done < /proc/self/fd/0 > {0}/input\n{end}\n",
            folder.display()
        );
        std::fs::write(&program, script).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut answer = vec![0, 0, 0, 128];
            answer.extend(b"\xfeSMB\x40\0\0\0");
            answer.resize(4 + 68, 0);
            answer.extend([0x11, 3]);
            answer.resize(4 + 128, 0);
            stream.write_all(&answer).unwrap();
            let mut rest = Vec::new();
            let _ = stream.read_to_end(&mut rest);
        });
        let password = Password::new("PLANTED, \"word\"".into());
        let login = Login {
            address,
            name: Some("HOME\\ann"),
            password: Some(&password),
        };
        let answer = list(login, program.to_str().unwrap());
        server.join().unwrap();
        answer
    }

    #[test]
    fn the_password_reaches_the_program_only_through_its_input() {
        let folder = tempfile::tempdir().unwrap();
        let shares = listed(folder.path(), "echo 'Disk|photos|'");
        assert_eq!(shares.unwrap(), ["photos"]);
        let file = |name: &str| std::fs::read_to_string(folder.path().join(name)).unwrap();
        assert_eq!(
            file("input"),
            "username = ann\npassword = PLANTED, \"word\"\ndomain = HOME\n"
        );
        let shown = file("arguments") + &file("environment");
        assert!(shown.contains("SMB3_00") && shown.contains("127.0.0.1"));
        assert!(
            !shown.contains("PLANTED") && !shown.contains("CARGO"),
            "{shown}"
        );
    }

    #[test]
    fn a_refused_sign_in_is_not_a_server_that_is_off() {
        let folder = tempfile::tempdir().unwrap();
        let refused = "echo 'session setup failed: NT_STATUS_LOGON_FAILURE'; exit 1";
        assert_eq!(listed(folder.path(), refused), Err(Error::SignInRefused));
        let refused = "echo 'tree: NT_STATUS_ACCESS_DENIED' >&2; exit 1";
        assert_eq!(listed(folder.path(), refused), Err(Error::SignInRefused));
        let gone = "echo 'NT_STATUS_IO_TIMEOUT'; exit 1";
        assert_eq!(listed(folder.path(), gone), Err(Error::NoAnswer));
    }
}
