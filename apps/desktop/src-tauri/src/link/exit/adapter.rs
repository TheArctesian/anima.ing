#[cfg(unix)]
use super::install::{channel, install, installed, replaceable};
use super::{Duration, LinkError, Options, timeout};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
#[cfg(unix)]
use tokio::net::UnixStream as Channel;
#[cfg(windows)]
use tokio::net::windows::named_pipe::{ClientOptions, NamedPipeClient as Channel};

#[cfg(windows)]
fn installed() -> bool {
    std::path::Path::new(r"C:\Program Files\Anima Exit\router.exe").is_file()
}

#[cfg(windows)]
fn replaceable() -> bool {
    false
}

#[cfg(windows)]
async fn install() -> Result<(), LinkError> {
    Err(LinkError::NotCarried)
}

#[cfg(windows)]
async fn channel() -> Result<Channel, LinkError> {
    ClientOptions::new()
        .open(r"\\.\pipe\ing.anima.exit.v1")
        .map_err(|_| LinkError::NoAnswer)
}

async fn call(value: serde_json::Value) -> Result<(String, Channel), LinkError> {
    let mut stream = channel().await?;
    stream
        .write_all(format!("{value}\n").as_bytes())
        .await
        .map_err(|_| LinkError::NoAnswer)?;
    let mut bytes = Vec::new();
    loop {
        let byte = stream.read_u8().await.map_err(|_| LinkError::NoAnswer)?;
        if byte == b'\n' {
            break;
        }
        if bytes.len() >= 16 {
            return Err(LinkError::Failed);
        }
        bytes.push(byte);
    }
    Ok((
        String::from_utf8(bytes).map_err(|_| LinkError::Failed)?,
        stream,
    ))
}

pub(super) async fn control(action: &str) -> Result<String, LinkError> {
    if !installed() {
        return Ok("absent".into());
    }
    let (answer, _) = timeout(
        Duration::from_secs(7),
        call(serde_json::json!({"action":action})),
    )
    .await
    .map_err(|_| LinkError::NoAnswer)??;
    Ok(answer)
}

const REVISION: &str = include_str!("../../../../../../link/cmd/exit-router/revision.txt");

// A service from before revisions refuses the question.
fn outdated(answer: &str) -> bool {
    let number = |text: &str| text.trim().parse::<u32>().unwrap_or(0);
    number(answer) < number(REVISION)
}

pub(super) async fn current() -> bool {
    installed()
        && control("revision")
            .await
            .is_ok_and(|answer| !outdated(&answer))
}

// Only an idle service is replaced: a held adapter keeps its kill switch.
async fn prepare() -> Result<(), LinkError> {
    if !installed() || (replaceable() && control("status").await? == "idle" && !current().await) {
        install().await?;
    }
    Ok(())
}

pub(super) async fn acquire(port: u16, options: &Options) -> Result<Channel, LinkError> {
    prepare().await?;
    let (reply, mut stream) = call(serde_json::json!({
        "action":"attach",
        "scope":[options.hub, options.caller],
        "port":port,
        "dns":options.dns,
        "apps":options.apps,
        "killSwitch":options.kill_switch,
        "bypass":options.bypass,
    }))
    .await?;
    if reply != "ready" {
        return Err(LinkError::Busy);
    }
    for _ in 0..50 {
        if super::routing::routed().await {
            return Ok(stream);
        }
        tokio::select! {
            _=stream.read_u8()=>return Err(LinkError::Failed),
            ()=tokio::time::sleep(Duration::from_millis(150))=>{}
        }
    }
    let _ = stream.write_all(b"!").await;
    Err(LinkError::NoAnswer)
}

pub(super) enum Route {
    Managed(Channel),
    #[cfg(test)]
    Fixture(super::Child),
}
impl Route {
    pub async fn wait(&mut self) {
        match self {
            Self::Managed(stream) => {
                let _ = stream.read_u8().await;
            }
            #[cfg(test)]
            Self::Fixture(child) => {
                let _ = child.wait().await;
            }
        }
    }
    pub async fn release(&mut self) {
        match self {
            Self::Managed(stream) => {
                let _ = stream.write_all(b"!").await;
            }
            #[cfg(test)]
            Self::Fixture(child) => {
                let _ = child.kill().await;
                return;
            }
        }
        self.wait().await;
    }
}

#[cfg(test)]
mod tests {
    use super::{REVISION, outdated};

    #[test]
    fn a_service_older_than_the_carried_one_is_outdated() {
        assert!(outdated("error"));
        assert!(outdated("1"));
        assert!(!outdated(REVISION));
        assert!(!outdated("4000000000"));
    }
}
