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

async fn raw_handshake(
    client: Arc<ClientConfig>,
    server: Arc<ServerConfig>,
) -> (
    std::io::Result<tokio_rustls::client::TlsStream<tokio::io::DuplexStream>>,
    std::io::Result<tokio_rustls::server::TlsStream<tokio::io::DuplexStream>>,
) {
    let (c, s) = tokio::io::duplex(64 * 1024);
    let connector = TlsConnector::from(client);
    let acceptor = TlsAcceptor::from(server);
    let name = ServerName::try_from("provider.test").expect("fixture name");
    tokio::time::timeout(Duration::from_secs(5), async {
        tokio::join!(connector.connect(name, c), acceptor.accept(s))
    })
    .await
    .expect("fixture handshake budget")
}

#[tokio::test]
async fn require_hybrid_rejects_classical_and_repeats_full_tls13_handshakes() {
    use eggnet_tls::pqc::{require_hybrid_client_config, require_hybrid_server_config};
    use eggnet_tls::ClientAuthMode;
    use rustls::{HandshakeKind, PeerIncompatible, ProtocolVersion};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let key_pair = rcgen::KeyPair::generate().expect("key pair");
    let params =
        rcgen::CertificateParams::new(vec!["provider.test".into()]).expect("certificate params");
    let cert: CertificateDer<'static> = params.self_signed(&key_pair).expect("certificate").into();
    let mut roots = RootCertStore::empty();
    roots.add(cert.clone()).expect("trust test certificate");
    let client = Arc::new(
        require_hybrid_client_config(roots.clone(), None).expect("strict client configuration"),
    );
    let server = Arc::new(
        require_hybrid_server_config(
            vec![cert],
            PrivatePkcs8KeyDer::from(key_pair.serialize_der()).into(),
            ClientAuthMode::Disabled,
            &[],
            vec![],
        )
        .expect("strict server configuration"),
    );
    assert!(!client.enable_early_data);
    assert_eq!(server.send_tls13_tickets, 0);
    assert_eq!(server.max_early_data_size, 0);
    for _ in 0..2 {
        let (c, s) = raw_handshake(Arc::clone(&client), Arc::clone(&server)).await;
        let mut c = c.expect("strict client handshake");
        let mut s = s.expect("strict server handshake");
        let client_conn = c.get_ref().1;
        assert_eq!(
            client_conn.protocol_version(),
            Some(ProtocolVersion::TLSv1_3)
        );
        assert_eq!(client_conn.handshake_kind(), Some(HandshakeKind::Full));
        assert_eq!(s.get_ref().1.handshake_kind(), Some(HandshakeKind::Full));
        assert_eq!(
            client_conn.negotiated_key_exchange_group().unwrap().name(),
            NamedGroup::X25519MLKEM768,
        );
        // Read application data so any post-handshake verification messages
        // have a chance to be processed before reusing the same configs.
        s.write_all(b"x").await.expect("write fixture");
        let mut payload = [0u8];
        tokio::time::timeout(Duration::from_secs(5), c.read_exact(&mut payload))
            .await
            .expect("fixture response budget")
            .expect("read fixture");
        assert_eq!(payload, *b"x");
    }

    #[allow(deprecated)]
    let mut classical = ring::default_provider();
    classical
        .kx_groups
        .retain(|group| group.name() == NamedGroup::X25519);
    assert_eq!(classical.kx_groups.len(), 1);
    let classical_client = Arc::new(
        ClientConfig::builder_with_provider(Arc::new(classical))
            .with_protocol_versions(&[&rustls::version::TLS13])
            .expect("classical fixture protocol")
            .with_root_certificates(roots)
            .with_no_client_auth(),
    );
    let (c, s) = raw_handshake(classical_client, server).await;
    assert!(c.is_err(), "classical-only handshake must be rejected");
    let server_error = match s {
        Err(error) => error,
        Ok(_) => panic!("strict server accepted classical groups"),
    };
    assert!(
        matches!(
            server_error
                .get_ref()
                .and_then(|error| error.downcast_ref::<rustls::Error>()),
            Some(rustls::Error::PeerIncompatible(
                PeerIncompatible::NoKxGroupsInCommon
            ))
        ),
        "expected an explicit no-common-group refusal: {server_error:?}",
    );
}

#[tokio::test]
async fn strict_hybrid_sni_reload_preserves_policy() {
    use eggnet_tls::{TlsError, TlsReloadHandle, TlsServerConfig};

    let build = |strict: bool| {
        let pair = rcgen::KeyPair::generate().unwrap();
        let params = rcgen::CertificateParams::new(vec!["provider.test".into()]).unwrap();
        let cert: CertificateDer<'static> = params.self_signed(&pair).unwrap().into();
        let builder = TlsServerConfig::builder();
        let builder = if strict {
            builder.require_hybrid()
        } else {
            builder
        };
        let snapshot = builder
            .add_identity(
                "provider.test",
                vec![cert.clone()],
                PrivatePkcs8KeyDer::from(pair.serialize_der()).into(),
            )
            .unwrap()
            .build()
            .unwrap();
        (cert, snapshot)
    };
    let (old_cert, old_config) = build(true);
    let (new_cert, new_config) = build(true);
    let (_, classical) = build(false);
    let reload = TlsReloadHandle::from_tls_server_config(&old_config);
    let old = reload.current();
    assert!(matches!(
        reload.try_replace_tls_server_config(&classical),
        Err(TlsError::InvalidTransportConfig(_))
    ));
    assert!(matches!(
        reload.try_replace(classical.into_server_config()),
        Err(TlsError::InvalidTransportConfig(_))
    ));
    assert!(matches!(
        reload.try_replace(new_config.into_server_config()),
        Err(TlsError::InvalidTransportConfig(_))
    ));
    reload.replace(classical.into_server_config());
    assert!(Arc::ptr_eq(&reload.current(), &old));
    reload.try_replace_tls_server_config(&new_config).unwrap();
    let current = reload.current();
    assert!(!Arc::ptr_eq(&old, &current));

    let mut roots = RootCertStore::empty();
    roots.add(old_cert.clone()).unwrap();
    roots.add(new_cert.clone()).unwrap();
    let client = Arc::new(eggnet_tls::pqc::require_hybrid_client_config(roots, None).unwrap());
    for (snapshot, expected) in [(old, old_cert), (current, new_cert)] {
        let (c, s) = raw_handshake(Arc::clone(&client), snapshot).await;
        let c = c.expect("client handshake");
        let s = s.expect("server handshake");
        let cc = c.get_ref().1;
        assert_eq!(cc.peer_certificates().unwrap()[0], expected);
        assert_eq!(
            cc.negotiated_key_exchange_group().unwrap().name(),
            NamedGroup::X25519MLKEM768
        );
        assert_eq!(
            s.get_ref().1.handshake_kind(),
            Some(rustls::HandshakeKind::Full)
        );
    }
}
