//! One authenticated Link connection. The adapter's listening socket survives peer loss.
use super::{Child, Command, LinkError, PROGRAM, Stdio, environment, folders};
use serde::{Deserialize, Serialize};
use std::{
    net::{Ipv4Addr, SocketAddrV4},
    time::Instant,
};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines, copy_bidirectional},
    net::{TcpListener, TcpStream},
    process::ChildStdout,
    sync::watch,
    task::JoinSet,
};

#[derive(Clone, Default, Serialize, Deserialize)]
pub(super) struct Traffic {
    #[serde(default)]
    latency: u64,
    download: u64,
    upload: u64,
    address: String,
    #[serde(default)]
    seconds: u64,
}

pub(super) struct Peer {
    child: Child,
    port: u16,
    lines: Lines<BufReader<ChildStdout>>,
}

impl Peer {
    pub(super) async fn start(value: &str, lookup: bool) -> Result<Self, LinkError> {
        if value.is_empty() || value.len() > 16000 || value.contains(['\r', '\n']) {
            return Err(LinkError::Failed);
        }
        let mut command =
            Command::new(crate::carried::program(PROGRAM).ok_or(LinkError::NotCarried)?);
        command
            .env_clear()
            .envs(environment(|key| std::env::var_os(key)))
            .args([
                "exit",
                "-stop-with-stdin",
                "-stats",
                "-listen",
                "127.0.0.1:0",
            ]);
        if lookup {
            command.arg("-public-ip");
        }
        let mut child = command
            .arg("-state")
            .arg(folders()?.device)
            .arg("connect")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .map_err(|_| LinkError::Failed)?;
        let stdin = child.stdin.as_mut().ok_or(LinkError::Failed)?;
        stdin
            .write_all(value.as_bytes())
            .await
            .map_err(|_| LinkError::Failed)?;
        stdin
            .write_all(b"\n")
            .await
            .map_err(|_| LinkError::Failed)?;
        let mut lines = BufReader::new(child.stdout.take().ok_or(LinkError::Failed)?).lines();
        let ready = lines
            .next_line()
            .await
            .map_err(|_| LinkError::Failed)?
            .ok_or(LinkError::NoAnswer)?;
        let port = ready
            .strip_prefix("127.0.0.1:")
            .and_then(|p| p.parse::<u16>().ok())
            .filter(|p| *p != 0)
            .ok_or(LinkError::NoAnswer)?;
        Ok(Self { child, port, lines })
    }

    pub(super) async fn run(
        &mut self,
        listener: &TcpListener,
        samples: &watch::Sender<Option<Traffic>>,
    ) {
        let _lifetime = self.child.stdin.take();
        let mut flows = JoinSet::new();
        let start = Instant::now();
        loop {
            tokio::select! {
                biased;
                _ = self.child.wait()=>return,
                line = self.lines.next_line()=>{
                    let Ok(Some(line))=line else{return};
                    let Ok(mut sample)=serde_json::from_str::<Traffic>(&line) else{return};
                    sample.seconds=start.elapsed().as_secs();
                    samples.send_replace(Some(sample));
                }
                _ = flows.join_next(), if !flows.is_empty()=>{},
                stream=listener.accept()=>{
                    let Ok((mut local,_))=stream else{return};
                    let destination=SocketAddrV4::new(Ipv4Addr::LOCALHOST,self.port);
                    flows.spawn(async move {
                        if let Ok(mut upstream)=TcpStream::connect(destination).await {
                            let _=copy_bidirectional(&mut local,&mut upstream).await;
                        }
                    });
                }
            }
        }
    }
}

#[cfg(test)]
impl Peer {
    pub(super) fn fixture(mut child: Child, port: u16) -> Self {
        let lines = BufReader::new(child.stdout.take().unwrap()).lines();
        Self { child, port, lines }
    }
}

// Use an authenticated Link peer for the timing sample without acquiring a route.
pub(super) async fn measure(offer: zeroize::Zeroizing<String>) -> Result<super::Status, LinkError> {
    super::timeout(super::Duration::from_secs(15), async {
        let mut peer = Peer::start(&offer, false).await?;
        let mut result = super::status(None);
        while let Some(line) = peer
            .lines
            .next_line()
            .await
            .map_err(|_| LinkError::Failed)?
        {
            let sample = serde_json::from_str::<Traffic>(&line).map_err(|_| LinkError::Failed)?;
            if sample.latency > 0 {
                result.traffic = Some(sample);
                return Ok(result);
            }
        }
        Err(LinkError::NoAnswer)
    })
    .await
    .map_err(|_| LinkError::NoAnswer)?
}
