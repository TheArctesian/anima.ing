//! Read-only Android eligibility evidence from one exact local USB transport.

use std::{
    num::NonZeroU64,
    os::unix::fs::{FileTypeExt as _, MetadataExt as _},
    path::{Path, PathBuf},
    time::Duration,
};

use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    net::UnixStream,
    time::timeout,
};

use super::PhoneError;
use zeroize::Zeroizing;

const MAX_OUTPUT: usize = 128 * 1024;
const STEP: Duration = Duration::from_secs(3);
const SOCKET: &str = "android-adb.sock";

pub(super) struct Adb {
    socket: PathBuf,
    uid: u32,
}

impl Adb {
    pub(super) fn at(state: &Path) -> Result<Self, PhoneError> {
        let uid = crate::config::private_file::running_user().map_err(|_| PhoneError::Sdk)?;
        if !state.is_absolute()
            || !crate::config::private_file::folder_private(state).unwrap_or_default()
        {
            return Err(PhoneError::Sdk);
        }
        Ok(Self {
            socket: state.join(SOCKET),
            uid,
        })
    }

    pub(super) async fn inspect(
        &self,
        serial: &str,
        expected: Option<&Transport>,
    ) -> Result<Transport, PhoneError> {
        timeout(STEP, self.inspect_now(serial, expected))
            .await
            .map_err(|_| PhoneError::Sdk)?
    }

    async fn inspect_now(
        &self,
        serial: &str,
        expected: Option<&Transport>,
    ) -> Result<Transport, PhoneError> {
        let server = self.server()?;
        let transport = exact_transport(&self.devices().await?, serial, server)?;
        if expected.is_some_and(|expected| *expected != transport) {
            return Err(PhoneError::Ineligible);
        }
        let mut stream = self.connect().await?;
        transport.bind(&mut stream).await?;
        request(
            &mut stream,
            "shell,v2,raw:getprop ro.adb.secure && dumpsys -t 1 trust",
        )
        .await?;
        let evidence = shell_output(&mut stream).await?;
        let (secure, trust) = evidence.split_once('\n').ok_or(PhoneError::Ineligible)?;
        if secure.trim() != "1" || !unlocked_current_user(trust) {
            return Err(PhoneError::Ineligible);
        }
        let still = exact_transport(&self.devices().await?, serial, self.server()?)?;
        if transport != still {
            return Err(PhoneError::Ineligible);
        }
        Ok(transport)
    }

    fn server(&self) -> Result<(u64, u64), PhoneError> {
        let metadata = std::fs::symlink_metadata(&self.socket).map_err(|_| PhoneError::Sdk)?;
        if !metadata.file_type().is_socket() || metadata.uid() != self.uid {
            return Err(PhoneError::Sdk);
        }
        Ok((metadata.dev(), metadata.ino()))
    }

    async fn connect(&self) -> Result<UnixStream, PhoneError> {
        let stream = UnixStream::connect(&self.socket)
            .await
            .map_err(|_| PhoneError::Sdk)?;
        if !stream.peer_cred().is_ok_and(|peer| peer.uid() == self.uid) {
            return Err(PhoneError::Sdk);
        }
        Ok(stream)
    }

    async fn devices(&self) -> Result<Zeroizing<String>, PhoneError> {
        let mut stream = self.connect().await?;
        request(&mut stream, "host:devices-l").await?;
        let mut header = [0; 4];
        stream
            .read_exact(&mut header)
            .await
            .map_err(|_| PhoneError::Sdk)?;
        let hex = std::str::from_utf8(&header).map_err(|_| PhoneError::Sdk)?;
        let size = usize::from_str_radix(hex, 16).map_err(|_| PhoneError::Sdk)?;
        let mut output = Zeroizing::new(vec![0; size]);
        stream
            .read_exact(&mut output)
            .await
            .map_err(|_| PhoneError::Sdk)?;
        String::from_utf8(std::mem::take(&mut *output))
            .map(Zeroizing::new)
            .map_err(|_| PhoneError::Sdk)
    }
}

async fn request(stream: &mut UnixStream, command: &str) -> Result<(), PhoneError> {
    stream
        .write_all(format!("{:04x}{command}", command.len()).as_bytes())
        .await
        .map_err(|_| PhoneError::Sdk)?;
    let mut status = [0; 4];
    stream
        .read_exact(&mut status)
        .await
        .map_err(|_| PhoneError::Sdk)?;
    if &status != b"OKAY" {
        return Err(PhoneError::Sdk);
    }
    Ok(())
}

async fn shell_output(stream: &mut UnixStream) -> Result<Zeroizing<String>, PhoneError> {
    let mut output = Zeroizing::new(Vec::with_capacity(MAX_OUTPUT));
    loop {
        // Android shell-v2 reports stdout packet 1 and one-byte exit status packet 3.
        let kind = stream.read_u8().await.map_err(|_| PhoneError::Sdk)?;
        let size = stream.read_u32_le().await.map_err(|_| PhoneError::Sdk)? as usize;
        match kind {
            1 if size > 0 && size <= MAX_OUTPUT - output.len() => {
                let start = output.len();
                output.resize(start + size, 0);
                stream
                    .read_exact(&mut output[start..])
                    .await
                    .map_err(|_| PhoneError::Sdk)?;
            }
            3 if size == 1 && stream.read_u8().await.is_ok_and(|status| status == 0) => {
                return String::from_utf8(std::mem::take(&mut *output))
                    .map(Zeroizing::new)
                    .map_err(|_| PhoneError::Sdk);
            }
            _ => return Err(PhoneError::Sdk),
        }
    }
}

#[derive(PartialEq, Eq)]
pub(super) struct Transport {
    id: NonZeroU64,
    server: (u64, u64),
    usb: Option<String>,
}

impl Transport {
    async fn bind(&self, stream: &mut UnixStream) -> Result<(), PhoneError> {
        if self.usb.is_some() {
            return request(stream, &format!("host:transport-id:{}", self.id)).await;
        }
        // With libusb the long listing can omit the USB path. ADB can still prove the
        // exact transport by binding the only USB device and returning its native ID.
        request(stream, "host:tport:usb").await?;
        let mut id = [0; 8];
        stream
            .read_exact(&mut id)
            .await
            .map_err(|_| PhoneError::Sdk)?;
        if u64::from_ne_bytes(id) != self.id.get() {
            return Err(PhoneError::Ineligible);
        }
        Ok(())
    }
}

fn exact_transport(
    output: &str,
    serial: &str,
    server: (u64, u64),
) -> Result<Transport, PhoneError> {
    let mut selected = output
        .lines()
        .map(str::split_ascii_whitespace)
        .filter_map(|mut row| (row.next() == Some(serial)).then_some(row));
    let mut row = selected.next().ok_or(PhoneError::Ineligible)?;
    if selected.next().is_some() || row.next() != Some("device") {
        return Err(PhoneError::Ineligible);
    }
    let fields: Vec<_> = row.collect();
    let mut usb_paths = fields.iter().filter_map(|field| field.strip_prefix("usb:"));
    let usb = usb_paths.next();
    if usb == Some("") || usb_paths.next().is_some() {
        return Err(PhoneError::Ineligible);
    }
    let id = unique_prefix(&fields, "transport_id:")
        .and_then(|id| id.parse().ok())
        .ok_or(PhoneError::Ineligible)?;
    Ok(Transport {
        id,
        server,
        usb: usb.map(str::to_owned),
    })
}

fn unlocked_current_user(trust: &str) -> bool {
    const CURRENT: &str = ") (current): ";
    let mut matches = trust.match_indices(CURRENT);
    let Some((position, _)) = matches.next() else {
        return false;
    };
    // A user-set display name can contain punctuation or newlines. The genuine current
    // marker is appended outside that name, so a forged marker must make this ambiguous.
    if matches.next().is_some() {
        return false;
    }
    let prefix = trust[..position]
        .rsplit('\n')
        .next()
        .unwrap_or_default()
        .trim_start();
    let Some((_, metadata)) = prefix
        .strip_prefix("User \"")
        .and_then(|header| header.rsplit_once("\" (id="))
    else {
        return false;
    };
    let Some((id, flags)) = metadata.split_once(", flags=0x") else {
        return false;
    };
    if id.parse::<u32>().is_err() || u32::from_str_radix(flags, 16).is_err() {
        return false;
    }
    let state = trust[position + CURRENT.len()..]
        .lines()
        .next()
        .unwrap_or_default();
    let fields: Vec<_> = state.split(", ").collect();
    unique_prefix(&fields, "deviceLocked=") == Some("0")
}

fn unique_prefix<'a>(fields: &[&'a str], prefix: &str) -> Option<&'a str> {
    let mut matching = fields.iter().filter_map(|field| field.strip_prefix(prefix));
    let value = matching.next()?;
    matching.next().is_none().then_some(value)
}
