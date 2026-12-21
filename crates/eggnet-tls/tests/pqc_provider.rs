//! Native handshake contract for the shared hybrid provider.

#![cfg(feature = "pqc")]

use std::sync::Arc;
use std::time::Duration;

use eggnet_tls::pqc::prefer_hybrid_provider;
use rustls::crypto::{ring, CryptoProvider};
use rustls::pki_types::{CertificateDer, PrivatePkcs8KeyDer, ServerName};
use rustls::{ClientConfig, NamedGroup, RootCertStore, ServerConfig};
use tokio_rustls::{TlsAcceptor, TlsConnector};

async fn negotiate(
    client_provider: Arc<CryptoProvider>,
    server_provider: Arc<CryptoProvider>,
) -> (NamedGroup, NamedGroup) {
    let key_pair = rcgen::KeyPair::generate().expect("key pair");
    let params =
        rcgen::CertificateParams::new(vec!["provider.test".into()]).expect("certificate params");
    let cert = params.self_signed(&key_pair).expect("certificate");
    let cert_der: CertificateDer<'static> = cert.into();

    let mut roots = RootCertStore::empty();
    roots.add(cert_der.clone()).expect("trust test certificate");
    let client = ClientConfig::builder_with_provider(client_provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .expect("client protocol version")
        .with_root_certificates(roots)
        .with_no_client_auth();
    let server = ServerConfig::builder_with_provider(server_provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .expect("server protocol version")
        .with_no_client_auth()
        .with_single_cert(
            vec![cert_der],
            PrivatePkcs8KeyDer::from(key_pair.serialize_der()).into(),
        )
        .expect("identity");
    let connector = TlsConnector::from(Arc::new(client));
    let acceptor = TlsAcceptor::from(Arc::new(server));
    let (c, s) = tokio::io::duplex(64 * 1024);
    let name = ServerName::try_from("provider.test").expect("fixture DNS name");
    let (client, server) = tokio::time::timeout(Duration::from_secs(5), async {
        tokio::join!(connector.connect(name, c), acceptor.accept(s))
    })
    .await
    .expect("loopback handshake budget");
    let client = client.expect("client handshake");
    let server = server.expect("server handshake");
    (
        client
            .get_ref()
            .1
            .negotiated_key_exchange_group()
            .expect("client negotiated a group")
            .name(),
        server
            .get_ref()
            .1
            .negotiated_key_exchange_group()
            .expect("server negotiated a group")
            .name(),
    )
}

#[tokio::test]
async fn ambient_ring_does_not_override_hybrid_or_prevent_classical_interop() {
    // Pin the classical peer's single offered group so the test verifies
    // actual interoperability without assuming ring/AWS-LC preference order.
    #[allow(deprecated)]
    let mut classical = ring::default_provider();
    classical
        .kx_groups
        .retain(|group| group.name() == NamedGroup::X25519);
    assert_eq!(classical.kx_groups.len(), 1);
    classical
        .install_default()
        .expect("isolated test binary sets ambient ring");
    let ambient = CryptoProvider::get_default().expect("ambient ring").clone();

    assert_eq!(
        negotiate(prefer_hybrid_provider(), prefer_hybrid_provider()).await,
        (NamedGroup::X25519MLKEM768, NamedGroup::X25519MLKEM768)
    );
    assert_eq!(
        negotiate(prefer_hybrid_provider(), ambient.clone()).await,
        (NamedGroup::X25519, NamedGroup::X25519)
    );
    assert_eq!(
        negotiate(ambient.clone(), prefer_hybrid_provider()).await,
        (NamedGroup::X25519, NamedGroup::X25519)
    );
    assert!(Arc::ptr_eq(
        CryptoProvider::get_default().expect("ambient provider"),
        &ambient
    ));
}
