use super::Error;
use des::cipher::{BlockCipherEncrypt as _, KeyInit as _};
use std::time::Duration;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use zeroize::Zeroizing;

pub(super) async fn ready(child: &mut tokio::process::Child, password: &str) -> Result<(), Error> {
    let end = tokio::time::Instant::now() + Duration::from_secs(10);
    loop {
        if child.try_wait().map_err(|_| Error::Host)?.is_some() {
            return Err(Error::Host);
        }
        if owns_listener(child.id())
            && tokio::time::timeout(Duration::from_secs(1), authenticate(password))
                .await
                .is_ok_and(|result| result.is_ok())
        {
            if child.try_wait().map_err(|_| Error::Host)?.is_none() && owns_listener(child.id()) {
                return Ok(());
            }
            return Err(Error::Host);
        }
        if tokio::time::Instant::now() >= end {
            return Err(Error::Host);
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

async fn authenticate(password: &str) -> std::io::Result<()> {
    let mut stream = tokio::net::TcpStream::connect((std::net::Ipv4Addr::LOCALHOST, 5900)).await?;
    let mut banner = [0; 12];
    stream.read_exact(&mut banner).await?;
    if &banner != b"RFB 003.008\n" {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    stream.write_all(b"RFB 003.008\n").await?;
    let count = stream.read_u8().await?;
    let mut methods = vec![0; usize::from(count)];
    stream.read_exact(&mut methods).await?;
    // Pinned neatvnc advertises authenticated RSA-AES and Apple methods too; choose DES, never None.
    if !methods.contains(&2)
        || methods
            .iter()
            .any(|method| !matches!(method, 2 | 5 | 30 | 129))
    {
        return Err(std::io::ErrorKind::PermissionDenied.into());
    }
    stream.write_u8(2).await?;
    let mut challenge = [0; 16];
    stream.read_exact(&mut challenge).await?;
    stream.write_all(&answer(challenge, password)).await?;
    if stream.read_u32().await? != 0 {
        return Err(std::io::ErrorKind::PermissionDenied.into());
    }
    Ok(())
}

fn answer(mut challenge: [u8; 16], password: &str) -> [u8; 16] {
    let mut key = Zeroizing::new([0u8; 8]);
    for (slot, byte) in key.iter_mut().zip(password.bytes()) {
        *slot = byte.reverse_bits();
    }
    let cipher = des::Des::new(&(*key).into());
    let (blocks, _) = challenge.as_chunks_mut::<8>();
    for block in blocks {
        cipher.encrypt_block(block.into());
    }
    challenge
}

fn owns_listener(pid: Option<u32>) -> bool {
    let Some(pid) = pid else { return false };
    let Ok(table) = std::fs::read_to_string(format!("/proc/{pid}/net/tcp")) else {
        return false;
    };
    let inode = table.lines().find_map(|line| {
        let fields: Vec<_> = line.split_whitespace().collect();
        (fields.get(1) == Some(&"0100007F:170C") && fields.get(3) == Some(&"0A"))
            .then(|| fields.get(9).copied())
            .flatten()
    });
    let Some(inode) = inode else { return false };
    let Ok(entries) = std::fs::read_dir(format!("/proc/{pid}/fd")) else {
        return false;
    };
    let target = format!("socket:[{inode}]");
    entries.filter_map(Result::ok).any(|entry| {
        std::fs::read_link(entry.path()).is_ok_and(|path| path.as_os_str() == target.as_str())
    })
}
