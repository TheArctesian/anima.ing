//! Against `swtpm`, the software TPM of the TPM 2.0 reference code. A system with no `swtpm`
//! skips each test with a line; the real TPM of a machine is HT-NEW-w7tpm.

use std::io::Write as _;
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use super::{Stream, Tpm, TpmError, Wrapped};

/// One test at a time: two tests that took the same free port would meet one `swtpm`.
static ONE: Mutex<()> = Mutex::new(());

fn one() -> MutexGuard<'static, ()> {
    ONE.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

struct Swtpm {
    child: Child,
    port: u16,
    control: u16,
    _state: tempfile::TempDir,
}

impl Swtpm {
    fn start() -> Option<Self> {
        let state = tempfile::tempdir().unwrap();
        let [port, control] = [free_port(), free_port()];
        let child = Command::new("swtpm")
            .arg("socket")
            .arg("--tpm2")
            .arg("--tpmstate")
            .arg(format!("dir={}", state.path().display()))
            .arg("--server")
            .arg(format!("type=tcp,port={port},bindaddr=127.0.0.1"))
            .arg("--ctrl")
            .arg(format!("type=tcp,port={control},bindaddr=127.0.0.1"))
            .args(["--flags", "not-need-init,startup-clear"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        let Ok(child) = child else {
            eprintln!("skipped: swtpm is not installed");
            return None;
        };
        Some(Self {
            child,
            port,
            control,
            _state: state,
        })
    }

    fn tpm(&self) -> Tpm<Stream<TcpStream>> {
        let started = Instant::now();
        loop {
            match TcpStream::connect(("127.0.0.1", self.port)) {
                Ok(stream) => {
                    stream
                        .set_read_timeout(Some(Duration::from_secs(10)))
                        .unwrap();
                    return Tpm::new(Stream(stream));
                }
                Err(error) if started.elapsed() > Duration::from_secs(10) => {
                    panic!("swtpm did not start: {error}")
                }
                Err(_) => std::thread::sleep(Duration::from_millis(20)),
            }
        }
    }
}

impl Drop for Swtpm {
    fn drop(&mut self) {
        if let Ok(mut control) = TcpStream::connect(("127.0.0.1", self.control)) {
            let _ = control.write_all(&3u32.to_be_bytes());
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

#[test]
fn w7_a_tpm_key_signs_and_its_public_part_checks_it() {
    let _one = one();
    let Some(swtpm) = Swtpm::start() else { return };
    let mut tpm = swtpm.tpm();
    let key = tpm.create_key().expect("a key");
    let public = key.public_key().expect("its public part");
    let signature = tpm.sign(&key, b"the signed text").expect("signed");
    assert!(public.verifies(b"the signed text", &signature));
    assert!(!public.verifies(b"another text", &signature));
    let other = tpm.create_key().expect("a second key");
    assert_ne!(other.public_key(), Some(public));
}

#[test]
fn w7_the_kept_form_reads_back_and_signs_after_a_new_connection() {
    let _one = one();
    let Some(swtpm) = Swtpm::start() else { return };
    let key = swtpm.tpm().create_key().expect("a key");
    let kept = Wrapped::from_bytes(&key.to_bytes()).expect("the kept form");
    assert!(kept == key);
    let signature = swtpm.tpm().sign(&kept, b"x").expect("signed");
    assert!(kept.public_key().unwrap().verifies(b"x", &signature));
    let mut longer = key.to_bytes();
    longer.push(0);
    assert!(Wrapped::from_bytes(&longer).is_none());
}

#[test]
fn w7_a_key_of_one_tpm_signs_nothing_on_another() {
    let _one = one();
    let (Some(first), Some(second)) = (Swtpm::start(), Swtpm::start()) else {
        return;
    };
    let key = first.tpm().create_key().expect("a key");
    let refused = second.tpm().sign(&key, b"x");
    assert!(matches!(refused, Err(TpmError::Refused(_))), "{refused:?}");
}
