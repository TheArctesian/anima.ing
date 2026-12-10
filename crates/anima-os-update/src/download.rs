mod resume;

use crate::{
    Error, Result,
    feed::{self, Release},
    state,
};
use resume::Plan;
use sha2::{Digest as _, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read as _, Seek as _, SeekFrom, Write},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    process::Stdio,
    time::{Duration, Instant},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    process::Command,
};

/// The partial archive of one signed release; its digest names it, so a different release
/// never continues it.
pub fn archive(release: &Release) -> PathBuf {
    Path::new(state::DIRECTORY).join(format!("download-{}.nar.xz", release.sha256))
}

/// Remove each downloaded archive other than `keep`, including the earlier fixed name.
pub fn discard_except(keep: Option<&Path>) -> Result<()> {
    for listed in fs::read_dir(state::DIRECTORY)? {
        let path = listed?.path();
        let name = path.file_name().and_then(|name| name.to_str());
        if name.is_some_and(|name| name.starts_with("download") && name.ends_with(".nar.xz"))
            && Some(path.as_path()) != keep
        {
            remove(&path)?;
        }
    }
    Ok(())
}

pub fn remove(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

/// Continue the partial archive with a Range request, then check the whole archive's digest.
/// A stalled read fails after its own limit; the next run continues from the kept bytes.
pub async fn fetch(release: &Release) -> Result<()> {
    let path = archive(release);
    discard_except(Some(&path))?;
    let mut output = OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(nix::libc::O_NOFOLLOW)
        .open(&path)?;
    let mut received = kept(&mut output, release.bytes)?;
    if received.count < release.bytes {
        let mut response = feed::response(&feed::client()?, &release.url, received.count).await?;
        let range = response
            .headers()
            .get(reqwest::header::CONTENT_RANGE)
            .and_then(|value| value.to_str().ok());
        match resume::plan(
            received.count,
            release.bytes,
            response.status().as_u16(),
            range,
        ) {
            Plan::Append => {}
            Plan::Restart => received = restart(&mut output)?,
            Plan::Refuse => {
                restart(&mut output)?;
                return Err(Error::Refused(
                    "The update server returned an unexpected part of the update.",
                ));
            }
        }
        receive(&mut response, &mut output, &mut received, release.bytes).await?;
    }
    output.sync_all()?;
    state::progress("verifying", Some(received.count), Some(release.bytes))?;
    if received.count != release.bytes || hex(received.digest) != release.sha256 {
        remove(&path)?;
        return Err(Error::Refused(
            "Downloaded update verification failed; the current system is unchanged.",
        ));
    }
    Ok(())
}

/// The bytes of the archive on disk so far, and their running digest.
struct Received {
    digest: Sha256,
    count: u64,
}

/// Hash the bytes already kept. More bytes than the release has means the file is not its.
fn kept(output: &mut File, total: u64) -> Result<Received> {
    let length = output.metadata()?.len();
    if length > total {
        return restart(output);
    }
    let mut digest = Sha256::new();
    let mut buffer = vec![0; 1024 * 1024];
    output.seek(SeekFrom::Start(0))?;
    loop {
        let read = output.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        digest.update(&buffer[..read]);
    }
    Ok(Received {
        digest,
        count: length,
    })
}

fn restart(output: &mut File) -> Result<Received> {
    output.set_len(0)?;
    output.seek(SeekFrom::Start(0))?;
    Ok(Received {
        digest: Sha256::new(),
        count: 0,
    })
}

async fn receive(
    response: &mut reqwest::Response,
    output: &mut File,
    received: &mut Received,
    total: u64,
) -> Result<()> {
    let mut sampled = Instant::now();
    state::progress("downloading", Some(received.count), Some(total))?;
    while let Some(chunk) = tokio::time::timeout(feed::READ_TIMEOUT, response.chunk())
        .await
        .map_err(|_| Error::Refused("The update download stalled."))??
    {
        received.count = received
            .count
            .checked_add(chunk.len() as u64)
            .filter(|&count| count <= total)
            .ok_or(Error::Refused("The update exceeds its declared size."))?;
        received.digest.update(&chunk);
        output.write_all(&chunk)?;
        if sampled.elapsed() >= Duration::from_millis(250) {
            state::progress("downloading", Some(received.count), Some(total))?;
            sampled = Instant::now();
        }
    }
    Ok(())
}

fn hex(digest: Sha256) -> String {
    digest
        .finalize()
        .iter()
        .fold(String::with_capacity(64), |mut text, byte| {
            use std::fmt::Write as _;
            let _ = write!(text, "{byte:02x}");
            text
        })
}

pub fn space(release: &Release) -> Result<bool> {
    let free = |path: &str| {
        nix::sys::statvfs::statvfs(path)
            .map(|s| s.blocks_available().saturating_mul(s.fragment_size()))
            .map_err(|_| Error::Refused("Available update storage could not be read."))
    };
    let required = release.bytes + release.unpacked_bytes + 2 * 1024_u64.pow(3);
    Ok(free("/nix")? >= required && free("/boot")? >= 512 * 1024_u64.pow(2))
}

pub async fn import(release: &Release) -> Result<()> {
    state::progress("importing", Some(0), Some(release.unpacked_bytes))?;
    let mut unpack = Command::new("xz")
        .args([
            "--decompress",
            "--stdout",
            "--memlimit-decompress=1GiB",
            "--",
        ])
        .arg(archive(release))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()?;
    let mut import = Command::new("nix-store")
        .args(["--import", "--option", "require-sigs", "false"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()?;
    let result = tokio::time::timeout(
        Duration::from_secs(3600),
        pump(&mut unpack, &mut import, release.unpacked_bytes),
    )
    .await
    .unwrap_or(Err(Error::Refused("The verified update import timed out.")));
    if result.is_err() {
        if unpack.try_wait()?.is_none() {
            unpack.kill().await?;
        }
        if import.try_wait()?.is_none() {
            import.kill().await?;
        }
    }
    result?;
    if !Path::new(&release.system).join("init").is_file()
        || !Path::new(&release.system)
            .join("etc/anima-preview")
            .is_file()
    {
        return Err(Error::Refused(
            "The imported system is not an Anima appliance.",
        ));
    }
    Ok(())
}

async fn pump(
    unpack: &mut tokio::process::Child,
    import: &mut tokio::process::Child,
    limit: u64,
) -> Result<()> {
    let mut input = unpack
        .stdout
        .take()
        .ok_or(Error::Refused("The update archive could not be read."))?;
    let mut output = import
        .stdin
        .take()
        .ok_or(Error::Refused("The verified update could not be imported."))?;
    let mut bytes = vec![0; 1024 * 1024];
    let mut total = 0_u64;
    let mut sampled = Instant::now();
    loop {
        let length = input.read(&mut bytes).await?;
        if length == 0 {
            break;
        }
        total += length as u64;
        if total > limit {
            return Err(Error::Refused(
                "The update unpacked beyond its declared limit.",
            ));
        }
        output.write_all(&bytes[..length]).await?;
        if sampled.elapsed() >= Duration::from_millis(250) {
            state::progress("importing", Some(total), Some(limit))?;
            sampled = Instant::now();
        }
    }
    drop(output);
    if !unpack.wait().await?.success() || !import.wait().await?.success() {
        return Err(Error::Refused("The verified system could not be imported."));
    }
    state::progress("importing", Some(total), Some(limit))
}
