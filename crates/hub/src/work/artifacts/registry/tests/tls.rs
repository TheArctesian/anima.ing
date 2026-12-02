use std::{collections::BTreeMap, fs, path::Path};

use hyper_util::{rt::TokioIo, service::TowerToHyperService};
use rcgen::{BasicConstraints, CertificateParams, IsCa, Issuer, KeyPair};
use rustls::{
    ServerConfig,
    crypto::ring,
    pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer},
};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;

use super::{super::Publisher, BEARER, Error, Registry, app, archive};
use std::sync::{Arc, Mutex};

#[tokio::test]
async fn an_internal_registry_requires_its_configured_ca_before_publishing() {
    let directory = tempfile::tempdir().unwrap();
    let (root, tls) = certificate();
    let ca_file = directory.path().join("registry-ca.pem");
    fs::write(&ca_file, root).unwrap();
    fs::write(directory.path().join("authorization"), BEARER).unwrap();
    let (origin, registry) = listen(tls).await;
    let (image, plan) = archive();
    let untrusted = publisher(directory.path(), &origin, None);
    assert!(matches!(
        untrusted.push(image.reopen().unwrap(), &plan).await,
        Err(Error::Registry)
    ));
    assert_eq!(registry.lock().unwrap().writes, Vec::<&str>::new());

    publisher(directory.path(), &origin, Some(&ca_file))
        .push(image.reopen().unwrap(), &plan)
        .await
        .unwrap();
    assert_eq!(registry.lock().unwrap().writes, ["blob", "manifest"]);
}

fn publisher(directory: &Path, origin: &str, root: Option<&Path>) -> Publisher {
    let mut env = BTreeMap::from([
        (
            "ANIMA_ARTIFACTS_DIR".to_owned(),
            directory.display().to_string(),
        ),
        ("ANIMA_ARTIFACTS_QUOTA_BYTES".into(), "10000".into()),
        ("ANIMA_ARTIFACTS_RESERVE_BYTES".into(), "1".into()),
        ("ANIMA_ARTIFACT_REGISTRY_ORIGIN".into(), origin.to_owned()),
        (
            "ANIMA_ARTIFACT_REGISTRY_REPOSITORY".into(),
            "builds/private".into(),
        ),
        (
            "ANIMA_ARTIFACT_REGISTRY_AUTHORIZATION_FILE".into(),
            directory.join("authorization").display().to_string(),
        ),
    ]);
    if let Some(root) = root {
        env.insert(
            "ANIMA_ARTIFACT_REGISTRY_CA_FILE".into(),
            root.display().to_string(),
        );
    }
    let registry = crate::config::from_env(&env)
        .unwrap()
        .artifact_storage
        .unwrap()
        .registry
        .unwrap();
    Publisher::open(&registry).unwrap()
}

fn certificate() -> (String, TlsAcceptor) {
    let mut params = CertificateParams::new(Vec::new()).unwrap();
    params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    let issuer_key = KeyPair::generate().unwrap();
    let root = params.self_signed(&issuer_key).unwrap();
    let issuer = Issuer::new(params, issuer_key);
    let key = KeyPair::generate().unwrap();
    let leaf = CertificateParams::new(vec!["127.0.0.1".to_owned()])
        .unwrap()
        .signed_by(&key, &issuer)
        .unwrap();
    let key = PrivateKeyDer::from(PrivatePkcs8KeyDer::from(key.serialize_der()));
    let config = ServerConfig::builder_with_provider(Arc::new(ring::default_provider()))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![leaf.der().clone()], key)
        .unwrap();
    (root.pem(), TlsAcceptor::from(Arc::new(config)))
}

async fn listen(tls: TlsAcceptor) -> (String, Arc<Mutex<Registry>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("https://{}/", listener.local_addr().unwrap());
    let registry = Arc::new(Mutex::new(Registry::default()));
    let routes = app(registry.clone());
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let tls = tls.clone();
            let service = TowerToHyperService::new(routes.clone());
            tokio::spawn(async move {
                if let Ok(stream) = tls.accept(stream).await {
                    let _ = hyper::server::conn::http1::Builder::new()
                        .serve_connection(TokioIo::new(stream), service)
                        .await;
                }
            });
        }
    });
    (origin, registry)
}
