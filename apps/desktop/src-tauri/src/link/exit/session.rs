//! Hold the same TUN routes across exit switches and retries.
use super::{
    Duration, LinkError, Options,
    adapter::{self, Route},
    peer::{Peer, Traffic},
    timeout,
};
use tokio::{
    net::TcpListener,
    sync::{mpsc, oneshot, watch},
    task::JoinHandle,
};

type Replacement = (Peer, oneshot::Sender<()>);

pub(super) struct Session {
    pub options: Options,
    pub samples: watch::Receiver<Option<Traffic>>,
    pub worker: JoinHandle<()>,
    next: mpsc::Sender<Replacement>,
}

struct Adapter {
    route: Route,
    listener: TcpListener,
    kill_switch: bool,
}

impl Adapter {
    async fn open(options: &Options) -> Result<Self, LinkError> {
        let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
            .await
            .map_err(|_| LinkError::Failed)?;
        let port = listener.local_addr().map_err(|_| LinkError::Failed)?.port();
        let route = Route::Managed(
            timeout(Duration::from_secs(120), adapter::acquire(port, options))
                .await
                .map_err(|_| LinkError::NoAnswer)??,
        );
        Ok(Self {
            route,
            listener,
            kill_switch: options.kill_switch,
        })
    }

    // Hold the adapter and reject traffic until a new authenticated peer is ready.
    async fn blocked(&mut self, next: &mut mpsc::Receiver<Replacement>) -> Option<Replacement> {
        loop {
            tokio::select! {
                () = self.route.wait()=>return None,
                incoming=next.recv()=>return incoming,
                stream=self.listener.accept()=>if stream.is_err(){return None;},
            }
        }
    }

    async fn serve(
        mut self,
        mut peer: Peer,
        mut next: mpsc::Receiver<Replacement>,
        samples: watch::Sender<Option<Traffic>>,
    ) {
        loop {
            let replacement = tokio::select! {
                () = self.route.wait()=>break,
                incoming=next.recv()=>incoming,
                ()=peer.run(&self.listener,&samples)=>{
                    samples.send_replace(None);
                    if !self.kill_switch {break;}
                    self.blocked(&mut next).await
                }
            };
            let Some((new, ready)) = replacement else {
                break;
            };
            peer = new;
            samples.send_replace(Some(Traffic::default()));
            let _ = ready.send(());
        }
        drop(peer);
        samples.send_replace(None);
        self.route.release().await;
    }
}

impl Session {
    pub(super) async fn start(peer: Peer, mut options: Options) -> Result<Self, LinkError> {
        let adapter = Adapter::open(&options).await?;
        let (tx, samples) = watch::channel(Some(Traffic::default()));
        let (next, rx) = mpsc::channel(1);
        options.session = uuid::Uuid::now_v7().to_string();
        let worker = tokio::spawn(adapter.serve(peer, rx, tx));
        Ok(Self {
            options,
            samples,
            worker,
            next,
        })
    }

    pub(super) async fn replace(
        &mut self,
        peer: Peer,
        mut options: Options,
    ) -> Result<(), LinkError> {
        let (ready, ack) = oneshot::channel();
        self.next
            .send((peer, ready))
            .await
            .map_err(|_| LinkError::NoAnswer)?;
        ack.await.map_err(|_| LinkError::NoAnswer)?;
        options.session = uuid::Uuid::now_v7().to_string();
        self.options = options;
        Ok(())
    }

    pub(super) async fn stop(self) -> Result<(), LinkError> {
        drop(self.next);
        timeout(Duration::from_secs(10), self.worker)
            .await
            .map_err(|_| LinkError::Busy)?
            .map_err(|_| LinkError::Failed)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Child, Command, Stdio};
    use super::*;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpStream,
    };

    fn process(command: &str) -> Child {
        Command::new("/bin/sh")
            .args(["-c", command])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .unwrap()
    }

    // Stand-ins only. No administrator authorization or route changes in this test.
    #[tokio::test]
    async fn drop_blocks_then_replacement_forwards_on_the_same_socket() {
        timeout(Duration::from_secs(8), scenario()).await.unwrap();
    }

    async fn fixture(kill_switch: bool) -> (Adapter, std::net::SocketAddr) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let adapter = Adapter {
            route: Route::Fixture(process("exec sleep 30")),
            listener,
            kill_switch,
        };
        (adapter, addr)
    }

    #[tokio::test]
    async fn loss_without_kill_switch_releases_listener() {
        let (adapter, addr) = fixture(false).await;
        let (tx, _samples) = watch::channel(Some(Traffic::default()));
        let (_next, rx) = mpsc::channel(1);
        let peer = Peer::fixture(process("exit 0"), 1);
        timeout(Duration::from_secs(5), adapter.serve(peer, rx, tx))
            .await
            .unwrap();
        assert!(TcpStream::connect(addr).await.is_err());
    }

    async fn scenario() {
        let (adapter, addr) = fixture(true).await;
        let (tx, mut samples) = watch::channel(Some(Traffic::default()));
        let (next, rx) = mpsc::channel(1);
        let peer = Peer::fixture(process("exit 0"), 1);
        let worker = tokio::spawn(adapter.serve(peer, rx, tx));
        samples.changed().await.unwrap();
        assert!(samples.borrow().is_none());
        assert_blocked(addr).await;
        let upstream = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let (ready, ack) = oneshot::channel();
        next.send((
            Peer::fixture(
                process("exec /bin/cat"),
                upstream.local_addr().unwrap().port(),
            ),
            ready,
        ))
        .await
        .unwrap();
        ack.await.unwrap();
        samples.changed().await.unwrap();
        assert!(samples.borrow().is_some());
        exchange(addr, upstream).await;
        drop(next);
        worker.await.unwrap();
        assert!(TcpStream::connect(addr).await.is_err());
    }
    async fn assert_blocked(addr: std::net::SocketAddr) {
        let mut denied = TcpStream::connect(addr).await.unwrap();
        assert_eq!(denied.read(&mut [0]).await.unwrap(), 0);
    }

    async fn exchange(addr: std::net::SocketAddr, upstream: TcpListener) {
        let mut client = TcpStream::connect(addr).await.unwrap();
        client.write_all(b"test").await.unwrap();
        let (mut remote, _) = upstream.accept().await.unwrap();
        let mut received = [0; 4];
        remote.read_exact(&mut received).await.unwrap();
        assert_eq!(&received, b"test");
    }
}
