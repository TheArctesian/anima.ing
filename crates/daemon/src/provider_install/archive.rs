//! Stream to a private file. No redirects, archive paths, metadata or scripts are trusted.
use super::Package;
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{self, Read as _, Seek as _, Write as _},
    path::Path,
    time::Duration,
};

const MAX: u64 = 256 * 1024 * 1024;
pub(super) async fn download(package: &Package, dir: &Path) -> Option<File> {
    let mut file = tempfile::tempfile_in(dir).ok()?;
    let client = reqwest::Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(300))
        .build()
        .ok()?;
    let mut reply = client
        .get(&package.source)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?;
    let mut hash = Sha256::new();
    let mut left = MAX;
    while let Some(chunk) = reply.chunk().await.ok()? {
        left = left.checked_sub(chunk.len() as u64)?;
        hash.update(&chunk);
        file.write_all(&chunk).ok()?;
    }
    if hex(hash) != package.sha256 {
        return None;
    }
    file.rewind().ok()?;
    Some(file)
}

pub(super) fn digest(mut file: File) -> io::Result<String> {
    let mut hash = Sha256::new();
    let mut block = vec![0; 65536];
    loop {
        let n = file.read(&mut block)?;
        if n == 0 {
            break;
        }
        hash.update(&block[..n]);
    }
    Ok(hex(hash))
}

pub(super) fn unpack(package: &Package, file: File, stage: &Path) -> io::Result<()> {
    let reader = flate2::read::GzDecoder::new(file).take(1024 * 1024 * 1024);
    let mut tar = tar::Archive::new(reader);
    let mut count = 0;
    for entry in tar.entries()? {
        let mut item = entry?;
        let Some((name, sha)) = package
            .files
            .iter()
            .find(|(name, _)| name.as_bytes() == item.path_bytes().as_ref())
        else {
            continue;
        };
        if !item.header().entry_type().is_file() {
            return Err(io::ErrorKind::InvalidData.into());
        }
        // Derive every destination from the compiled manifest, never the tar header.
        let relative = if let Some(path) = name.strip_prefix("package/vendor/") {
            path.split_once('/').ok_or(io::ErrorKind::InvalidData)?.1
        } else {
            name.strip_prefix("package/")
                .ok_or(io::ErrorKind::InvalidData)?
        };
        let dest = stage.join(relative);
        std::fs::create_dir_all(dest.parent().ok_or(io::ErrorKind::InvalidData)?)?;
        let mut out = File::create_new(&dest)?;
        io::copy(&mut item, &mut out)?;
        out.sync_all()?;
        drop(out);
        if digest(File::open(&dest)?)? != *sha {
            return Err(io::ErrorKind::InvalidData.into());
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            std::fs::set_permissions(dest, std::fs::Permissions::from_mode(0o700))?;
        }
        count += 1;
    }
    if count != package.files.len() || count == 0 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(())
}

fn hex(hash: Sha256) -> String {
    use std::fmt::Write as _;
    let mut text = String::with_capacity(64);
    for byte in hash.finalize() {
        let _ = write!(text, "{byte:02x}");
    }
    text
}
