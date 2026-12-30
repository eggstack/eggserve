//! Dedicated disposable private-trust TCP wire qualification.
#![cfg(feature = "pqc")]
mod tests {
    use eggnet_tls::cnsa2_draft_tcp::{
        Cnsa2DraftIdentity, Cnsa2DraftTcpClientConfig, Cnsa2DraftTcpServerConfig, Cnsa2DraftTrust,
    };
    use rustls::client::WebPkiServerVerifier;
    use rustls::crypto::aws_lc_rs::{cipher_suite, kx_group};
    use rustls::crypto::{aws_lc_rs, CryptoProvider, WebPkiSupportedAlgorithms};
    use rustls::pki_types::{
        pem::PemObject, CertificateDer, CertificateRevocationListDer, PrivateKeyDer, ServerName,
    };
    use rustls::{
        CipherSuite, ClientConfig, ClientConnection, NamedGroup, ProtocolVersion, RootCertStore,
        ServerConfig, ServerConnection, SignatureScheme,
    };
    use std::io::{self, Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::sync::Arc;
    use std::time::Duration;

    fn fixture(file: &str) -> Vec<u8> {
        let dir = std::env::var_os("EGGNET_TLS_CNSA_FIXTURE_DIR").expect("fixture directory");
        std::fs::read(std::path::Path::new(&dir).join(file)).unwrap()
    }
    fn cert(file: &str) -> CertificateDer<'static> {
        CertificateDer::from_pem_slice(&fixture(file)).unwrap()
    }
    fn key(file: &str) -> PrivateKeyDer<'static> {
        PrivateKeyDer::from_pem_slice(&fixture(file)).unwrap()
    }
    fn crl(file: &str) -> CertificateRevocationListDer<'static> {
        CertificateRevocationListDer::from_pem_slice(&fixture(file)).unwrap()
    }
    fn roots(file: &str) -> Arc<RootCertStore> {
        let mut roots = RootCertStore::empty();
        roots.add(cert(file)).unwrap();
        Arc::new(roots)
    }
    fn provider() -> CryptoProvider {
        let mut p = aws_lc_rs::default_provider();
        p.kx_groups = vec![kx_group::MLKEM1024];
        p.cipher_suites = vec![cipher_suite::TLS13_AES_256_GCM_SHA384];
        let entries = p.signature_verification_algorithms.mapping;
        let entry = entries
            .iter()
            .find(|(scheme, _)| *scheme == SignatureScheme::ML_DSA_87)
            .unwrap();
        assert_eq!(entry.1.len(), 1);
        p.signature_verification_algorithms = WebPkiSupportedAlgorithms {
            all: entry.1,
            mapping: std::slice::from_ref(entry),
        };
        p
    }
    fn identity(certfile: &str, keyfile: &str) -> Cnsa2DraftIdentity {
        Cnsa2DraftIdentity::from_pem(&fixture(certfile), &fixture(keyfile)).unwrap()
    }
    fn trust(cafile: &str, crlfile: &str) -> Cnsa2DraftTrust {
        Cnsa2DraftTrust::from_pem(&fixture(cafile), &fixture(crlfile)).unwrap()
    }
    fn server(certfile: &str, keyfile: &str, require_client: bool) -> Arc<ServerConfig> {
        let id = identity(certfile, keyfile);
        let trust = require_client.then(|| trust("ca.pem", "good.crl.pem"));
        Cnsa2DraftTcpServerConfig::new(&id, trust.as_ref(), Vec::new())
            .unwrap()
            .server_config()
            .clone()
    }
    fn strict_client(cafile: &str, crlfile: &str, require_identity: bool) -> Arc<ClientConfig> {
        let trust = trust(cafile, crlfile);
        let id = require_identity.then(|| identity("client.pem", "client.key"));
        Cnsa2DraftTcpClientConfig::new(&trust, id.as_ref(), Vec::new())
            .unwrap()
            .client_config()
            .clone()
    }
    fn incompatible_client(
        p: CryptoProvider,
        cafile: &str,
        crls: &[&str],
        identity: bool,
        tls12: bool,
    ) -> Result<Arc<ClientConfig>, rustls::Error> {
        if crls.is_empty() {
            return Err(rustls::Error::General(
                "strict profile requires CRLs".into(),
            ));
        }
        let p = Arc::new(p);
        let verifier = WebPkiServerVerifier::builder_with_provider(roots(cafile), Arc::clone(&p))
            .with_crls(crls.iter().map(|file| crl(file)).collect::<Vec<_>>())
            .enforce_revocation_expiration()
            .build()
            .map_err(|e| rustls::Error::General(e.to_string()))?;
        let versions = if tls12 {
            &[&rustls::version::TLS12]
        } else {
            &[&rustls::version::TLS13]
        };
        let builder = ClientConfig::builder_with_provider(p)
            .with_protocol_versions(versions)?
            .dangerous()
            .with_custom_certificate_verifier(verifier);
        let mut conf = if identity {
            builder.with_client_auth_cert(vec![cert("client.pem")], key("client.key"))?
        } else {
            builder.with_no_client_auth()
        };
        conf.enable_early_data = false;
        conf.resumption = rustls::client::Resumption::disabled();
        Ok(Arc::new(conf))
    }

    fn set_timeout(sock: &TcpStream) {
        sock.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        sock.set_write_timeout(Some(Duration::from_secs(5)))
            .unwrap();
    }
    fn exchange(
        server_conf: Arc<ServerConfig>,
        client_conf: Arc<ClientConfig>,
        name: &'static str,
    ) -> (io::Result<()>, io::Result<()>) {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        let server_task = std::thread::spawn(move || -> io::Result<()> {
            let (mut sock, peer) = listener.accept()?;
            assert!(peer.ip().is_loopback());
            set_timeout(&sock);
            let mut conn = ServerConnection::new(server_conf).unwrap();
            while conn.is_handshaking() {
                conn.complete_io(&mut sock)?;
            }
            assert_eq!(conn.protocol_version(), Some(ProtocolVersion::TLSv1_3));
            assert_eq!(
                conn.negotiated_cipher_suite().unwrap().suite(),
                CipherSuite::TLS13_AES_256_GCM_SHA384
            );
            assert_eq!(
                conn.negotiated_key_exchange_group().unwrap().name(),
                NamedGroup::MLKEM1024
            );
            let mut stream = rustls::StreamOwned::new(conn, sock);
            let mut b = [0u8; 4];
            stream.read_exact(&mut b)?;
            assert_eq!(&b, b"ping");
            stream.write_all(b"pong")?;
            stream.flush()?;
            Ok(())
        });
        let client_result = (|| -> io::Result<()> {
            let mut sock = TcpStream::connect_timeout(&addr, Duration::from_secs(5))?;
            set_timeout(&sock);
            let mut conn =
                ClientConnection::new(client_conf, ServerName::try_from(name).unwrap()).unwrap();
            while conn.is_handshaking() {
                conn.complete_io(&mut sock)?;
            }
            assert_eq!(conn.protocol_version(), Some(ProtocolVersion::TLSv1_3));
            assert_eq!(
                conn.negotiated_cipher_suite().unwrap().suite(),
                CipherSuite::TLS13_AES_256_GCM_SHA384
            );
            assert_eq!(
                conn.negotiated_key_exchange_group().unwrap().name(),
                NamedGroup::MLKEM1024
            );
            let mut stream = rustls::StreamOwned::new(conn, sock);
            stream.write_all(b"ping")?;
            stream.flush()?;
            let mut b = [0u8; 4];
            stream.read_exact(&mut b)?;
            assert_eq!(&b, b"pong");
            Ok(())
        })();
        (server_task.join().unwrap(), client_result)
    }
    fn tls_error(r: &io::Result<()>) -> Option<&rustls::Error> {
        r.as_ref().err()?.get_ref()?.downcast_ref::<rustls::Error>()
    }
    fn assert_negative(
        name: &str,
        s: Arc<ServerConfig>,
        c: Arc<ClientConfig>,
        hostname: &'static str,
    ) {
        let (server, client) = exchange(s, c, hostname);
        let server_tls = tls_error(&server);
        let client_tls = tls_error(&client);
        eprintln!("{name}: server TLS={server_tls:?}; client TLS={client_tls:?}");
        assert!(
            server.is_err() && client.is_err(),
            "{name}: {server:?} {client:?}"
        );
        assert!(
            server_tls.is_some() || client_tls.is_some(),
            "expected typed rustls rejection: {server:?} {client:?}"
        );
    }
    fn good_server() -> Arc<ServerConfig> {
        server("server.pem", "server.key", false)
    }
    fn good_client() -> Arc<ClientConfig> {
        strict_client("ca.pem", "good.crl.pem", false)
    }
    fn bad_client(p: CryptoProvider) -> Arc<ClientConfig> {
        incompatible_client(p, "ca.pem", &["good.crl.pem"], false, false).unwrap()
    }

    #[test]
    #[ignore = "requires disposable ML-DSA-87 certificates and CRLs from the dedicated TCP CI lane"]
    fn exact_provider_and_key_pair() {
        let conf = good_client();
        let p = conf.crypto_provider();
        assert!(!conf.enable_early_data);
        let sconf = good_server();
        assert_eq!(sconf.max_early_data_size, 0);
        assert_eq!(sconf.send_tls13_tickets, 0);
        assert!(!sconf.send_half_rtt_data);
        assert_eq!(
            p.kx_groups.iter().map(|g| g.name()).collect::<Vec<_>>(),
            [NamedGroup::MLKEM1024]
        );
        assert_eq!(
            p.cipher_suites
                .iter()
                .map(|c| c.suite())
                .collect::<Vec<_>>(),
            [CipherSuite::TLS13_AES_256_GCM_SHA384]
        );
        assert_eq!(
            p.signature_verification_algorithms.supported_schemes(),
            [SignatureScheme::ML_DSA_87]
        );
        assert_eq!(p.signature_verification_algorithms.all.len(), 1);
        let _ = identity("server.pem", "server.key");
        assert!(
            Cnsa2DraftIdentity::from_pem(&fixture("server.pem"), &fixture("other.key")).is_err()
        );
        assert!(Cnsa2DraftIdentity::from_pem(&fixture("rsa.pem"), &fixture("rsa.key")).is_err());
        let legacy = eggnet_tls::parse_identity_pem(&fixture("server.pem"), &fixture("server.key"));
        assert!(
            legacy.is_err(),
            "legacy ring parser must not silently accept ML-DSA"
        );
        eprintln!("exact MLDSA87 PKCS#8 key parsed and matched; mismatched/classical keys refused; legacy parser rejected MLDSA");
    }

    #[test]
    #[ignore = "requires disposable ML-DSA-87 certificates and CRLs from the dedicated TCP CI lane"]
    fn positive_tcp_and_mutual_tls() {
        let (s, c) = exchange(good_server(), good_client(), "localhost");
        assert!(s.is_ok() && c.is_ok(), "{s:?} {c:?}");
        let s = server("server.pem", "server.key", true);
        let c = strict_client("ca.pem", "good.crl.pem", true);
        let (s, c) = exchange(s, c, "localhost");
        assert!(s.is_ok() && c.is_ok(), "{s:?} {c:?}");
        eprintln!("TLS13 + AES256_GCM_SHA384 + pure MLKEM1024, singleton ML_DSA87 verifier/signer, authenticated TCP ping-pong and required mTLS pass");
    }

    #[test]
    #[ignore = "requires disposable ML-DSA-87 certificates and CRLs from the dedicated TCP CI lane"]
    fn negative_protocol_and_algorithms() {
        let mut p = provider();
        p.kx_groups = vec![kx_group::X25519MLKEM768];
        assert_negative(
            "wrong hybrid group",
            good_server(),
            bad_client(p),
            "localhost",
        );
        let mut p = provider();
        p.kx_groups = vec![kx_group::X25519];
        assert_negative(
            "wrong classical group",
            good_server(),
            bad_client(p),
            "localhost",
        );
        let mut p = provider();
        p.cipher_suites = vec![cipher_suite::TLS13_AES_128_GCM_SHA256];
        assert_negative(
            "wrong AES128 suite",
            good_server(),
            bad_client(p),
            "localhost",
        );
        let mut p = provider();
        let mapping = aws_lc_rs::default_provider()
            .signature_verification_algorithms
            .mapping;
        let e = mapping
            .iter()
            .find(|(s, _)| *s == SignatureScheme::RSA_PSS_SHA384)
            .unwrap();
        p.signature_verification_algorithms = WebPkiSupportedAlgorithms {
            all: e.1,
            mapping: std::slice::from_ref(e),
        };
        assert_negative(
            "wrong classical signature offer",
            good_server(),
            bad_client(p),
            "localhost",
        );
        let mut p = aws_lc_rs::default_provider();
        p.kx_groups = vec![kx_group::SECP384R1];
        p.cipher_suites = vec![cipher_suite::TLS_ECDHE_ECDSA_WITH_AES_256_GCM_SHA384];
        let c = incompatible_client(p, "ca.pem", &["good.crl.pem"], false, true).unwrap();
        assert_negative("TLS12-only peer", good_server(), c, "localhost");
    }

    #[test]
    #[ignore = "requires disposable ML-DSA-87 certificates and CRLs from the dedicated TCP CI lane"]
    fn negative_identity_trust_and_revocation() {
        assert_negative(
            "wrong hostname",
            good_server(),
            good_client(),
            "wrong.localhost",
        );
        let c = strict_client("other.pem", "other.crl.pem", false);
        assert_negative("wrong trust root", good_server(), c, "localhost");
        let c = strict_client("ca.pem", "revoked.crl.pem", false);
        assert_negative("revoked server", good_server(), c, "localhost");
        let c = strict_client("ca.pem", "expired.crl.pem", false);
        assert_negative("expired CRL", good_server(), c, "localhost");
        assert!(Cnsa2DraftTrust::from_pem(&fixture("ca.pem"), b"").is_err());
        let c = strict_client("ca.pem", "other.crl.pem", false);
        assert_negative("missing issuer CRL", good_server(), c, "localhost");
        let c = strict_client("classical-ca.pem", "classical.crl.pem", false);
        let s = server("classical-signed.pem", "server.key", false);
        assert_negative("classically signed MLDSA leaf", s, c, "localhost");
        let s = server("server.pem", "server.key", true);
        assert_negative("missing mTLS identity", s, good_client(), "localhost");
    }
}
