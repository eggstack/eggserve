//! Conventional-certificate fixtures qualify key establishment only.
#![cfg(feature = "pqc")]

use std::{
    io::{Cursor, Read, Write},
    sync::Arc,
    time::Duration,
};

use eggnet_tls::{
    pqc::{require_category5_client_config, require_category5_server_config},
    ClientAuthMode, TlsReloadHandle, TlsServerConfig,
};
use rustls::{
    crypto::{
        aws_lc_rs::{
            self,
            cipher_suite::{TLS13_AES_128_GCM_SHA256, TLS13_AES_256_GCM_SHA384},
            kx_group::{MLKEM1024, SECP384R1, SECP384R1MLKEM1024, X25519MLKEM768},
        },
        CryptoProvider, SupportedKxGroup,
    },
    pki_types::{CertificateDer, PrivatePkcs8KeyDer, ServerName},
    ClientConfig, ClientConnection, Error, HandshakeKind, ProtocolVersion, RootCertStore,
    ServerConfig, ServerConnection, SupportedCipherSuite,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

static GROUP: &dyn SupportedKxGroup = SECP384R1MLKEM1024;

struct Fixture {
    cert: CertificateDer<'static>,
    key: PrivatePkcs8KeyDer<'static>,
}

impl Fixture {
    fn new() -> Self {
        let key = rcgen::KeyPair::generate().unwrap();
        let cert = rcgen::CertificateParams::new(vec!["localhost".into()])
            .unwrap()
            .self_signed(&key)
            .unwrap();
        Self {
            cert: cert.der().clone(),
            key: PrivatePkcs8KeyDer::from(key.serialize_der()),
        }
    }

    fn roots(&self) -> RootCertStore {
        let mut roots = RootCertStore::empty();
        roots.add(self.cert.clone()).unwrap();
        roots
    }

    fn client(&self) -> Arc<ClientConfig> {
        Arc::new(require_category5_client_config(self.roots(), None).unwrap())
    }

    fn server(&self) -> Arc<ServerConfig> {
        Arc::new(
            require_category5_server_config(
                vec![self.cert.clone()],
                self.key.clone_key().into(),
                ClientAuthMode::Disabled,
                &[],
                vec![],
            )
            .unwrap(),
        )
    }

    fn builder(&self) -> eggnet_tls::TlsServerConfigBuilder {
        TlsServerConfig::builder()
            .single_identity(vec![self.cert.clone()], self.key.clone_key().into())
            .unwrap()
    }
}

fn provider(
    group: &'static dyn SupportedKxGroup,
    suite: SupportedCipherSuite,
) -> Arc<CryptoProvider> {
    let mut p = aws_lc_rs::default_provider();
    p.kx_groups = vec![group];
    p.cipher_suites = vec![suite];
    Arc::new(p)
}

fn client_config(
    root: &Fixture,
    group: &'static dyn SupportedKxGroup,
    suite: SupportedCipherSuite,
) -> Arc<ClientConfig> {
    Arc::new(
        ClientConfig::builder_with_provider(provider(group, suite))
            .with_protocol_versions(&[&rustls::version::TLS13])
            .unwrap()
            .with_root_certificates(root.roots())
            .with_no_client_auth(),
    )
}

fn server_config(
    fixture: &Fixture,
    group: &'static dyn SupportedKxGroup,
    suite: SupportedCipherSuite,
) -> Arc<ServerConfig> {
    Arc::new(
        ServerConfig::builder_with_provider(provider(group, suite))
            .with_protocol_versions(&[&rustls::version::TLS13])
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![fixture.cert.clone()], fixture.key.clone_key().into())
            .unwrap(),
    )
}

fn transfer(c: &mut ClientConnection, s: &mut ServerConnection) -> Result<(), Error> {
    // Actual TLS records exchanged over bounded in-memory transport.
    for _ in 0..32 {
        let mut cs = Vec::new();
        for _ in 0..32 {
            if !c.wants_write() {
                break;
            }
            assert!(c.write_tls(&mut cs).unwrap() > 0);
            assert!(cs.len() <= 65_536);
        }
        assert!(!c.wants_write(), "client write bound");
        let mut cur = Cursor::new(&cs);
        while cur.position() < cs.len() as u64 {
            assert!(s.read_tls(&mut cur).unwrap() > 0);
            s.process_new_packets()?;
        }
        let mut sc = Vec::new();
        for _ in 0..32 {
            if !s.wants_write() {
                break;
            }
            assert!(s.write_tls(&mut sc).unwrap() > 0);
            assert!(sc.len() <= 65_536);
        }
        assert!(!s.wants_write(), "server write bound");
        let mut cur = Cursor::new(&sc);
        while cur.position() < sc.len() as u64 {
            assert!(c.read_tls(&mut cur).unwrap() > 0);
            c.process_new_packets()?;
        }
        if !c.is_handshaking() && !s.is_handshaking() && !c.wants_write() && !s.wants_write() {
            return Ok(());
        }
        assert!(!cs.is_empty() || !sc.is_empty(), "handshake stalled");
    }
    panic!("handshake round bound");
}

fn connections(
    client: Arc<ClientConfig>,
    server: Arc<ServerConfig>,
    host: &'static str,
) -> (ClientConnection, ServerConnection) {
    (
        ClientConnection::new(client, ServerName::try_from(host).unwrap()).unwrap(),
        ServerConnection::new(server).unwrap(),
    )
}

fn assert_full(c: &ClientConnection, s: &ServerConnection, group: &dyn SupportedKxGroup) {
    let expected_suite = TLS13_AES_256_GCM_SHA384.suite();
    assert_eq!(c.protocol_version(), Some(ProtocolVersion::TLSv1_3));
    assert_eq!(s.protocol_version(), Some(ProtocolVersion::TLSv1_3));
    assert_eq!(c.negotiated_cipher_suite().unwrap().suite(), expected_suite);
    assert_eq!(s.negotiated_cipher_suite().unwrap().suite(), expected_suite);
    assert_eq!(
        c.negotiated_key_exchange_group().unwrap().name(),
        group.name()
    );
    assert_eq!(
        s.negotiated_key_exchange_group().unwrap().name(),
        group.name()
    );
    assert!(matches!(
        c.handshake_kind(),
        Some(HandshakeKind::Full | HandshakeKind::FullWithHelloRetryRequest)
    ));
    assert!(matches!(
        s.handshake_kind(),
        Some(HandshakeKind::Full | HandshakeKind::FullWithHelloRetryRequest)
    ));
    println!(
        "FULL {:?} {:?} TLSv1_3 (conventional certificate)",
        group.name(),
        expected_suite
    );
}

fn require_refusal(
    client: Arc<ClientConfig>,
    server: Arc<ServerConfig>,
    host: &'static str,
    reason: &str,
    certificate_error: bool,
) {
    let (mut c, mut s) = connections(client, server, host);
    let err = transfer(&mut c, &mut s).expect_err("incompatible handshake unexpectedly succeeded");
    assert!(c.is_handshaking() || s.is_handshaking());
    if certificate_error {
        assert!(matches!(err, Error::InvalidCertificate(_)), "{err:?}");
    } else {
        assert!(matches!(err, Error::PeerIncompatible(_)), "{err:?}");
    }
    println!("REFUSED {reason}: {err:?}");
}

#[test]
fn category5_is_exact_and_fresh() {
    let fixture = Fixture::new();
    let ordinary_c = client_config(&fixture, GROUP, TLS13_AES_256_GCM_SHA384);
    let ordinary_s = server_config(&fixture, GROUP, TLS13_AES_256_GCM_SHA384);
    let (mut c, mut s) = connections(ordinary_c.clone(), ordinary_s.clone(), "localhost");
    transfer(&mut c, &mut s).unwrap();
    assert_full(&c, &s, GROUP);
    let (mut c, mut s) = connections(ordinary_c, ordinary_s, "localhost");
    transfer(&mut c, &mut s).unwrap();
    assert_eq!(c.handshake_kind(), Some(HandshakeKind::Resumed));
    assert_eq!(s.handshake_kind(), Some(HandshakeKind::Resumed));
    for (strict_client, strict_server) in [(true, true), (true, false), (false, true)] {
        let client = if strict_client {
            fixture.client()
        } else {
            client_config(&fixture, GROUP, TLS13_AES_256_GCM_SHA384)
        };
        let server = if strict_server {
            fixture.server()
        } else {
            server_config(&fixture, GROUP, TLS13_AES_256_GCM_SHA384)
        };
        for _ in 0..2 {
            let (mut c, mut s) = connections(client.clone(), server.clone(), "localhost");
            transfer(&mut c, &mut s).unwrap();
            assert_full(&c, &s, GROUP);
            c.writer().write_all(b"request").unwrap();
            transfer(&mut c, &mut s).unwrap();
            let mut data = [0; 7];
            s.reader().read_exact(&mut data).unwrap();
            assert_eq!(&data, b"request");
            s.writer().write_all(b"response").unwrap();
            transfer(&mut c, &mut s).unwrap();
            let mut data = [0; 8];
            c.reader().read_exact(&mut data).unwrap();
            assert_eq!(&data, b"response");
        }
    }
}

#[test]
fn category5_refuses_alternatives_and_bad_trust() {
    let fixture = Fixture::new();
    let unrelated = Fixture::new();
    let strict_c = fixture.client();
    let strict_s = fixture.server();
    for (other, label) in [
        (SECP384R1, "classical-only"),
        (X25519MLKEM768, "hybrid-768-only"),
        (MLKEM1024, "pure draft 1024"),
    ] {
        require_refusal(
            strict_c.clone(),
            server_config(&fixture, other, TLS13_AES_256_GCM_SHA384),
            "localhost",
            label,
            false,
        );
        require_refusal(
            client_config(&fixture, other, TLS13_AES_256_GCM_SHA384),
            strict_s.clone(),
            "localhost",
            label,
            false,
        );
    }
    require_refusal(
        strict_c.clone(),
        server_config(&fixture, GROUP, TLS13_AES_128_GCM_SHA256),
        "localhost",
        "AES-128 suite-only server",
        false,
    );
    require_refusal(
        client_config(&fixture, GROUP, TLS13_AES_128_GCM_SHA256),
        strict_s.clone(),
        "localhost",
        "AES-128 suite-only client",
        false,
    );
    require_refusal(
        unrelated.client(),
        strict_s.clone(),
        "localhost",
        "untrusted certificate",
        true,
    );
    require_refusal(
        strict_c,
        strict_s,
        "wrong.invalid",
        "wrong certificate name",
        true,
    );
}

#[test]
fn category5_required_client_auth_checks_trust() {
    let server = Fixture::new();
    let trusted = Fixture::new();
    let unknown = Fixture::new();
    let config = Arc::new(
        require_category5_server_config(
            vec![server.cert.clone()],
            server.key.clone_key().into(),
            ClientAuthMode::Required,
            std::slice::from_ref(&trusted.cert),
            vec![],
        )
        .unwrap(),
    );
    let client = |fixture: &Fixture| {
        Arc::new(
            require_category5_client_config(
                server.roots(),
                Some((vec![fixture.cert.clone()], fixture.key.clone_key().into())),
            )
            .unwrap(),
        )
    };
    let (mut c, mut s) = connections(client(&trusted), config.clone(), "localhost");
    transfer(&mut c, &mut s).unwrap();
    assert_full(&c, &s, GROUP);
    require_refusal(
        client(&unknown),
        config,
        "localhost",
        "untrusted client certificate",
        true,
    );
}

#[test]
fn category5_reload_never_downgrades() {
    let fixture = Fixture::new();
    let named = || {
        TlsServerConfig::builder()
            .require_category5()
            .require_hybrid()
            .add_identity(
                "localhost",
                vec![fixture.cert.clone()],
                fixture.key.clone_key().into(),
            )
            .unwrap()
            .build()
            .unwrap()
    };
    let initial = named();
    let handle = TlsReloadHandle::from_tls_server_config(&initial);
    let original = handle.current();
    let ordinary = fixture.builder().build().unwrap();
    let hybrid = fixture.builder().require_hybrid().build().unwrap();
    assert!(handle.try_replace_tls_server_config(&ordinary).is_err());
    assert!(handle.try_replace_tls_server_config(&hybrid).is_err());
    assert!(handle.try_replace(fixture.server()).is_err());
    assert!(Arc::ptr_eq(&original, &handle.current()));
    let replacement = named();
    handle.try_replace_tls_server_config(&replacement).unwrap();
    assert!(!Arc::ptr_eq(&original, &handle.current()));
    let (mut c, mut s) = connections(fixture.client(), handle.current(), "localhost");
    transfer(&mut c, &mut s).unwrap();
    assert_full(&c, &s, GROUP);
    let legacy = TlsReloadHandle::from_tls_server_config(&hybrid);
    let before = legacy.current();
    assert!(legacy.try_replace_tls_server_config(&ordinary).is_err());
    assert!(legacy.try_replace_tls_server_config(&replacement).is_err());
    assert!(Arc::ptr_eq(&before, &legacy.current()));
}

#[tokio::test]
async fn category5_real_tcp_mutual_negotiation() {
    let fixture = Fixture::new();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let acceptor = tokio_rustls::TlsAcceptor::from(fixture.server());
    let connector = tokio_rustls::TlsConnector::from(fixture.client());
    let owner = tokio::spawn(async move {
        let (socket, _) = listener.accept().await.unwrap();
        let mut stream = acceptor.accept(socket).await.unwrap();
        let conn = stream.get_ref().1;
        assert_eq!(conn.protocol_version(), Some(ProtocolVersion::TLSv1_3));
        assert_eq!(
            conn.negotiated_key_exchange_group().unwrap().name(),
            GROUP.name()
        );
        assert_eq!(
            conn.negotiated_cipher_suite().unwrap().suite(),
            TLS13_AES_256_GCM_SHA384.suite()
        );
        let mut data = [0; 7];
        stream.read_exact(&mut data).await.unwrap();
        assert_eq!(&data, b"request");
        stream.write_all(b"response").await.unwrap();
        stream.shutdown().await.unwrap();
    });
    tokio::time::timeout(Duration::from_secs(10), async {
        let socket = tokio::net::TcpStream::connect(address).await.unwrap();
        let mut stream = connector
            .connect(ServerName::try_from("localhost").unwrap(), socket)
            .await
            .unwrap();
        let conn = stream.get_ref().1;
        assert_eq!(conn.protocol_version(), Some(ProtocolVersion::TLSv1_3));
        assert_eq!(
            conn.negotiated_key_exchange_group().unwrap().name(),
            GROUP.name()
        );
        assert_eq!(
            conn.negotiated_cipher_suite().unwrap().suite(),
            TLS13_AES_256_GCM_SHA384.suite()
        );
        stream.write_all(b"request").await.unwrap();
        let mut data = [0; 8];
        stream.read_exact(&mut data).await.unwrap();
        assert_eq!(&data, b"response");
        owner.await.unwrap();
    })
    .await
    .unwrap();
}
