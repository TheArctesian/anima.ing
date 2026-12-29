use std::io::Write as _;
use std::path::Path;
use std::time::Instant;

use anima_daemon::model::cycle::Node;
use anima_daemon::model::supervise::Shared;
use daemon_core::model_work::folders::Folders;
use daemon_core::model_work::machine::MachineSettings;
use daemon_core::model_work::names::{Backend, Runtime};
use daemon_core::model_work::releases::{Release, SourceEntry, Sources};
use daemon_core::wire::{WorkArchitecture, WorkOs};
use uuid::Uuid;

/// Its `setsid` child writes its id to `child` at once, so a check that ends the tree early
/// still leaves the id for the test.
pub const FAKE_RUNTIME: &str = r#"#!/usr/bin/perl
use strict;
use IO::Socket::INET;
use POSIX ();
use File::Basename;
my $dir = dirname($0);
my $port = 0;
for my $i (0 .. $#ARGV - 1) { $port = $ARGV[$i + 1] if $ARGV[$i] eq '--port'; }
open(my $m, '<', "$dir/mode"); my $mode = <$m> // 'loopback'; close($m); chomp $mode;
open(my $e, '>', "$dir/env"); print $e join("\n", sort keys %ENV); close($e);
exit 1 if $mode eq 'exit';
pipe(my $ready_read, my $ready_write) or die "pipe";
my $kid = fork();
if (defined $kid && $kid == 0) {
    close($ready_read);
    POSIX::setsid();
    open(my $k, '>', "$dir/child"); print $k $$; close($k);
    syswrite($ready_write, "1"); close($ready_write);
    if ($mode eq 'escape') {
        my $o = IO::Socket::INET->new(LocalAddr => '0.0.0.0', LocalPort => 0, Listen => 5) or exit 3;
        while (1) { my $c = $o->accept(); close($c) if $c; }
    }
    sleep 100000; exit 0;
}
close($ready_write);
sysread($ready_read, my $ready, 1) == 1 or die "child did not start"; close($ready_read);
select(undef, undef, undef, 0.3) if $mode eq 'escape';
my $host = $mode eq 'any' ? '0.0.0.0' : '127.0.0.1';
my $s = IO::Socket::INET->new(LocalAddr => $host, LocalPort => $port, Listen => 5, ReuseAddr => 1) or exit 2;
my $copy = "";
while (1) {
    my $c = $s->accept() or next;
    if ($mode eq 'serve') {
        my $line = <$c> // "";
        my $length = 0;
        while (my $h = <$c>) { last if $h eq "\r\n"; $length = $1 if $h =~ /^content-length: (\d+)/i; }
        read($c, my $request, $length);
        $copy = $1 if $line =~ /^POST / && $request =~ /"model":"([a-f0-9-]+)"/;
        $copy = "" if $line =~ /unload/;
        my $body = $copy ? '{"data":[{"id":"'.$copy.'","source":"preset","status":{"value":"loaded","failed":false}}]}' : '{"data":[]}';
        $body = "llamacpp:requests_processing 0\nllamacpp:n_decode_total 0\n" if $line =~ /metrics/;
        $body = '{"choices":[{"message":{"content":"5"}}]}' if $line =~ /chat/;
        print $c "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: ".length($body)."\r\n\r\n".$body;
    }
    close($c);
}
"#;

/// On Linux a server is contained only when the daemon's cgroup v2 is delegated to this user.
#[cfg_attr(
    not(target_os = "linux"),
    expect(
        clippy::unnecessary_wraps,
        reason = "only Linux can refuse a server here"
    )
)]
pub fn contained() -> Option<std::fs::File> {
    let lock = containment_lock();
    #[cfg(target_os = "linux")]
    {
        if anima_daemon::model::tree::launcher::is_used() {
            eprintln!(
                "skipped: AppArmor restricts user namespaces here, so a start needs the root model launcher and a signed runtime (L1-6c; its human check)"
            );
            return None;
        }
        let probe = format!("probe-{}", std::process::id());
        if let Ok(path) = anima_daemon::model::tree::linux::make(&probe) {
            anima_daemon::model::tree::linux::end_cgroup(&path);
            Some(lock)
        } else {
            eprintln!(
                "skipped: no cgroup v2 delegated by systemd here (run in `systemd-run --user --scope -p Delegate=yes`); HT-119 covers pop-os"
            );
            None
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        Some(lock)
    }
}

/// Tests share the runner's delegated cgroup; an orphan sweep must not end another test.
pub fn containment_lock() -> std::fs::File {
    use std::os::unix::fs::{MetadataExt as _, OpenOptionsExt as _};
    let uid = rustix::process::geteuid().as_raw();
    let path = std::env::temp_dir().join(format!("anima-model-tests-{uid}.lock"));
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed())
        .open(path)
        .expect("private test lock");
    let metadata = file.metadata().expect("lock metadata");
    assert!(
        metadata.is_file() && metadata.uid() == uid,
        "owned plain lock"
    );
    file.lock().expect("isolate cgroup fixtures");
    file
}

pub const PROGRAM: &str = "bin/llama-server";

/// Path, mode and bytes; `None` bytes make a link to `/etc/passwd`.
pub type Entry<'a> = (&'a str, u32, Option<&'a [u8]>);

pub fn archive(entries: &[Entry<'_>]) -> std::fs::File {
    linked_archive(&[], entries)
}

pub fn linked_archive(links: &[(&str, &str)], entries: &[Entry<'_>]) -> std::fs::File {
    let links = links.iter().map(|(path, to)| (*path, 0o777, None, *to));
    let entries = entries
        .iter()
        .map(|(path, mode, bytes)| (*path, *mode, *bytes, "/etc/passwd"));
    let mut file = tempfile::tempfile().expect("a file");
    {
        let gz = flate2::write::GzEncoder::new(&mut file, flate2::Compression::fast());
        let mut tar = tar::Builder::new(gz);
        for (path, mode, bytes, to) in links.chain(entries) {
            // Raw bytes let a test make a name that the `tar` crate's builder would refuse.
            let mut header = tar::Header::new_old();
            header.as_old_mut().name[..path.len()].copy_from_slice(path.as_bytes());
            header.set_mode(mode);
            let data = bytes.unwrap_or_default();
            header.set_size(data.len() as u64);
            if bytes.is_some() {
                header.set_entry_type(tar::EntryType::Regular);
            } else {
                header.set_entry_type(tar::EntryType::Symlink);
                header.as_old_mut().linkname[..to.len()].copy_from_slice(to.as_bytes());
            }
            header.set_cksum();
            tar.append(&header, data).expect("an entry");
        }
        tar.into_inner()
            .expect("tar")
            .finish()
            .expect("gz")
            .flush()
            .expect("flush");
    }
    std::io::Seek::rewind(&mut file).expect("rewind");
    file
}

pub fn folders(root: &Path) -> Folders {
    Folders {
        runtimes: root.join("runtimes"),
        models: root.join("models"),
        state: root.join("model-state"),
    }
}

pub fn target(folders: &Folders, reserve: u64) -> anima_daemon::model::install::Target {
    anima_daemon::model::install::Target {
        folders: folders.clone(),
        release: release(),
        entry: entry(),
        reserve,
    }
}

pub fn release() -> Release {
    Release {
        runtime: Runtime::LlamaServer,
        version: "b8200".to_owned(),
        backend: Backend::Cpu,
    }
}

pub const OS: (WorkOs, &str) = if cfg!(target_os = "macos") {
    (WorkOs::Macos, "macos")
} else {
    (WorkOs::Linux, "linux")
};
pub const ARCH: (WorkArchitecture, &str) = if cfg!(target_arch = "aarch64") {
    (WorkArchitecture::Aarch64, "aarch64")
} else {
    (WorkArchitecture::X86_64, "x86_64")
};

pub fn entry() -> SourceEntry {
    SourceEntry {
        runtime: "llama_server".to_owned(),
        version: "b8200".to_owned(),
        os: OS.1.to_owned(),
        architecture: ARCH.1.to_owned(),
        backend: "cpu".to_owned(),
        address: "https://github.com/example/none.tar.gz".to_owned(),
        sha256: "0".repeat(64),
        size_bytes: 1 << 20,
        program: PROGRAM.to_owned(),
        bundle: None,
    }
}

/// Each test that starts a server has its own port range: the tests run in parallel processes.
pub fn node(root: &Path) -> Node {
    node_on(root, 41_000..=41_999)
}

pub fn node_on(root: &Path, ports: std::ops::RangeInclusive<u16>) -> Node {
    Node {
        device: Uuid::nil(),
        os: OS.0,
        architecture: ARCH.0,
        folders: folders(root),
        sources: Sources {
            sources: vec![entry()],
        },
        settings: MachineSettings::default(),
        servers: Shared::default(),
        loads: std::sync::Arc::new(anima_daemon::model::load::Shared::open(folders(root))),
        switch_on: true,
        started: Instant::now(),
        reserve: 0,
        launcher: std::path::PathBuf::from(env!("CARGO_BIN_EXE_anima-daemon")),
        ports,
        tool_folders: Vec::new(),
        report_every: anima_daemon::model::pull::watch::EVERY,
    }
}

/// The reports of one attempt, from its claim: each change is one that the hub permits (K10
/// Section 7, `WorkState::may_become`, which the hub checks), the last one is final, and its
/// outcome is the word of its final state.
pub fn assert_k10_states<'a>(bodies: impl IntoIterator<Item = &'a serde_json::Value>) {
    use daemon_core::wire::WorkState;
    let mut from = WorkState::Claimed;
    let mut last = &serde_json::Value::Null;
    for body in bodies {
        let to: WorkState =
            serde_json::from_value(body["state"].clone()).expect("a state of K10 Section 7");
        assert!(from.may_become(to), "{from:?} to {to:?}: {body}");
        (from, last) = (to, body);
    }
    let outcome = match from {
        WorkState::Done => "succeeded",
        WorkState::Refused => "refused",
        WorkState::Stopped => "stopped",
        WorkState::Failed => "failed",
        other => panic!("the attempt ends in {other:?}, not a final state"),
    };
    assert_eq!(
        last["result"]["outcome"],
        serde_json::json!(outcome),
        "{last}"
    );
}
