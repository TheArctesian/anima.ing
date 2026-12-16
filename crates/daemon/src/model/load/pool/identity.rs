//! Only the reciprocal boot certificate is trusted. Require TLS 1.3 on both legs.
use super::{Lease, NAME};
use rustls::{
    RootCertStore, ServerConfig,
    pki_types::{CertificateDer, PrivateKeyDer},
};
use std::{io, sync::Arc};
use tokio_rustls::TlsAcceptor;

pub(super) struct Identity {
    pub der: Vec<u8>,
    key: rcgen::KeyPair,
}

fn roots(lease: &Lease) -> io::Result<RootCertStore> {
    let mut roots = RootCertStore::empty();
    roots
        .add(CertificateDer::from(lease.certificate.clone()))
        .map_err(io::Error::other)?;
    Ok(roots)
}
impl Identity {
    pub fn new() -> Option<Self> {
        let pair = rcgen::generate_simple_self_signed(vec![NAME.into()]).ok()?;
        Some(Self {
            der: pair.cert.der().to_vec(),
            key: pair.signing_key,
        })
    }
    fn key(&self) -> PrivateKeyDer<'static> {
        PrivateKeyDer::Pkcs8(self.key.serialize_der().into())
    }
    pub fn server(&self, lease: &Lease) -> io::Result<TlsAcceptor> {
        // Other dependencies may enable both rustls providers. A cold worker
        // must be able to pair before any other TLS client in this process.
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let verifier = rustls::server::WebPkiClientVerifier::builder_with_provider(
            Arc::new(roots(lease)?),
            provider.clone(),
        )
        .build()
        .map_err(io::Error::other)?;
        let cfg = ServerConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(io::Error::other)?
            .with_client_cert_verifier(verifier)
            .with_single_cert(vec![self.der.clone().into()], self.key())
            .map_err(io::Error::other)?;
        Ok(TlsAcceptor::from(Arc::new(cfg)))
    }

    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    pub fn client(&self, lease: &Lease) -> io::Result<tokio_rustls::TlsConnector> {
        let cfg = rustls::ClientConfig::builder_with_provider(Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(io::Error::other)?
        .with_root_certificates(roots(lease)?)
        .with_client_auth_cert(vec![self.der.clone().into()], self.key())
        .map_err(io::Error::other)?;
        Ok(tokio_rustls::TlsConnector::from(Arc::new(cfg)))
    }
}

#[cfg(test)]
#[test]
fn worker_tls_does_not_depend_on_an_earlier_https_request() {
    let peer = Identity::new().unwrap();
    let lease = Lease {
        certificate: peer.der,
        peer: uuid::Uuid::now_v7(),
        share: 50,
        endpoint: None,
    };
    let worker = Identity::new().unwrap();
    assert!(worker.server(&lease).is_ok());
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    assert!(worker.client(&lease).is_ok());
}
