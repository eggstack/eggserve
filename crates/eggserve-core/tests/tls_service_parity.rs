//! Parity between the plaintext and TLS service paths.
//!
//! Runs the same custom-service and static-service requests over plaintext
//! and over TLS and checks that the observable responses match.

#![cfg(feature = "tls")]

use std::sync::Arc;
use std::time::Duration;

use eggserve_core::config::ServeConfig;
use eggserve_core::primitives::canonical::{Response, ResponseBody, StatusCode};
use eggserve_core::server::config::RuntimeConfig;
use eggserve_core::server::{service_fn, service_fn_head, Server, Service, ShutdownResult};
use tempfile::TempDir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

fn init_tls() {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(|| {
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
    });
}

struct TlsContext {
    server_config: Arc<rustls::ServerConfig>,
    client_config: Arc<rustls::ClientConfig>,
}

use rustls::pki_types::PrivatePkcs8KeyDer;

fn make_tls_context() -> TlsContext {
    init_tls();
    let key_pair = rcgen::KeyPair::generate().expect("generate key pair");
    let params =
        rcgen::CertificateParams::new(vec!["localhost".to_string()]).expect("create params");
    let cert = params.self_signed(&key_pair).expect("self-sign cert");
    let cert_der: rustls::pki_types::CertificateDer<'static> = cert.into();
    let key_der = PrivatePkcs8KeyDer::from(key_pair.serialize_der());

    let provider = rustls::crypto::CryptoProvider::get_default()
        .expect("fixture provider installed")
        .clone();
    let server_config = rustls::ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![cert_der.clone()], key_der.into())
        .expect("server TLS config");

    let mut root_store = rustls::RootCertStore::empty();
    root_store.add(cert_der).unwrap();
    let provider = rustls::crypto::CryptoProvider::get_default()
        .expect("fixture provider installed")
        .clone();
    let client_config = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(root_store)
        .with_no_client_auth();

    TlsContext {
        server_config: Arc::new(server_config),
        client_config: Arc::new(client_config),
    }
}

fn make_serve_config(tmp: &TempDir) -> Arc<ServeConfig> {
    Arc::new(ServeConfig {
        root: tmp.path().to_path_buf(),
        ..ServeConfig::default()
    })
}

fn simple_service() -> impl Service {
    service_fn_head(|_req| {
        Box::pin(async {
            Ok(Response::builder()
                .status(StatusCode::OK)
                .body(ResponseBody::Bytes(b"ok".to_vec()))
                .unwrap())
        })
    })
}

fn slow_service(delay: Duration) -> impl Service {
    service_fn_head(move |_req| {
        Box::pin(async move {
            tokio::time::sleep(delay).await;
            Ok(Response::builder()
                .status(StatusCode::OK)
                .body(ResponseBody::Bytes(b"slow".to_vec()))
                .unwrap())
        })
    })
}

const GET_REQUEST: &str = "GET /test HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n";

fn config_for_tls(addr: &str, ctx: &TlsContext) -> RuntimeConfig {
    RuntimeConfig::builder()
        .bind(addr.parse().unwrap())
        .tls_config(ctx.server_config.clone())
        .build()
        .unwrap()
}

async fn raw_request(addr: std::net::SocketAddr, request: &str) -> Vec<u8> {
    let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut buf = Vec::new();
    let _ = stream.read_to_end(&mut buf).await;
    buf
}

async fn raw_tls_request(addr: std::net::SocketAddr, request: &str, ctx: &TlsContext) -> Vec<u8> {
    let tcp = tokio::net::TcpStream::connect(addr).await.unwrap();
    let connector = tokio_rustls::TlsConnector::from(ctx.client_config.clone());
    let domain = "localhost".try_into().unwrap();
    let tls_stream = connector.connect(domain, tcp).await.unwrap();
    let (mut reader, mut writer) = tokio::io::split(tls_stream);
    writer.write_all(request.as_bytes()).await.unwrap();
    let mut buf = Vec::new();
    let _ = reader.read_to_end(&mut buf).await;
    buf
}

#[tokio::test]
async fn custom_service_fn_over_plaintext() {
    let tmp = TempDir::new().unwrap();
    let config = RuntimeConfig::builder()
        .bind("127.0.0.1:0".parse().unwrap())
        .build()
        .unwrap();
    let server = Server::builder()
        .runtime(config)
        .serve_config(make_serve_config(&tmp))
        .build()
        .unwrap();
    let handle = server.start_with_service(simple_service()).await.unwrap();

    let addr = handle.local_addr();
    let resp = raw_request(addr, GET_REQUEST).await;
    let response = String::from_utf8_lossy(&resp);
    assert!(
        response.starts_with("HTTP/1.1 200"),
        "plaintext: {response}"
    );

    handle.shutdown();
    let _ = handle.wait().await;
}

#[tokio::test]
async fn custom_service_fn_over_tls() {
    let tmp = TempDir::new().unwrap();
    let ctx = make_tls_context();
    let config = config_for_tls("127.0.0.1:0", &ctx);
    let server = Server::builder()
        .runtime(config)
        .serve_config(make_serve_config(&tmp))
        .build()
        .unwrap();
    let handle = server.start_with_service(simple_service()).await.unwrap();

    let addr = handle.local_addr();
    let resp = raw_tls_request(addr, GET_REQUEST, &ctx).await;
    let response = String::from_utf8_lossy(&resp);
    assert!(response.starts_with("HTTP/1.1 200"), "TLS: {response}");

    handle.shutdown();
    let _ = handle.wait().await;
}

#[tokio::test]
async fn static_service_over_plaintext() {
    let tmp = TempDir::new().unwrap();
    std::fs::write(tmp.path().join("hello.txt"), "hello world").unwrap();

    let config = RuntimeConfig::builder()
        .bind("127.0.0.1:0".parse().unwrap())
        .build()
        .unwrap();
    let server = Server::builder()
        .runtime(config)
        .serve_config(make_serve_config(&tmp))
        .build()
        .unwrap();
    let handle = server.start().await.unwrap();

    let addr = handle.local_addr();
    let resp = raw_request(
        addr,
        "GET /hello.txt HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    )
    .await;
    let response = String::from_utf8_lossy(&resp);
    assert!(
        response.starts_with("HTTP/1.1 200"),
        "plaintext static: {response}"
    );
    assert!(response.contains("hello world"), "body: {response}");

    handle.shutdown();
    let _ = handle.wait().await;
}

#[tokio::test]
async fn static_service_over_tls() {
    let tmp = TempDir::new().unwrap();
    std::fs::write(tmp.path().join("hello.txt"), "hello world").unwrap();

    let ctx = make_tls_context();
    let config = config_for_tls("127.0.0.1:0", &ctx);
    let server = Server::builder()
        .runtime(config)
        .serve_config(make_serve_config(&tmp))
        .build()
        .unwrap();
    let handle = server.start().await.unwrap();

    let addr = handle.local_addr();
    let resp = raw_tls_request(
        addr,
        "GET /hello.txt HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        &ctx,
    )
    .await;
    let response = String::from_utf8_lossy(&resp);
    assert!(
        response.starts_with("HTTP/1.1 200"),
        "TLS static: {response}"
    );
    assert!(response.contains("hello world"), "body: {response}");

    handle.shutdown();
    let _ = handle.wait().await;
}

#[tokio::test]
async fn tls_handshake_failure_does_not_invoke_service() {
    let tmp = TempDir::new().unwrap();
    let service_called = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let service_called_clone = service_called.clone();

    let svc = service_fn(move |_req| {
        service_called_clone.store(true, std::sync::atomic::Ordering::SeqCst);
        Box::pin(async {
            Ok(Response::builder()
                .status(StatusCode::OK)
                .body(ResponseBody::Bytes(b"should not reach".to_vec()))
                .unwrap())
        })
    });

    let ctx = make_tls_context();
    let config = config_for_tls("127.0.0.1:0", &ctx);
    let server = Server::builder()
        .runtime(config)
        .serve_config(make_serve_config(&tmp))
        .build()
        .unwrap();
    let handle = server.start_with_service(svc).await.unwrap();
    let addr = handle.local_addr();

    // Connect with a plain TCP stream (no TLS handshake) — the server should
    // reject the connection during TLS handshake without invoking the service.
    let result = tokio::time::timeout(Duration::from_secs(2), async {
        let mut stream = tokio::net::TcpStream::connect(addr).await.ok()?;
        let _ = stream
            .write_all(b"GET /test HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .await;
        let mut buf = Vec::new();
        let _ = stream.read_to_end(&mut buf).await;
        Some(buf)
    })
    .await;

    match result {
        Ok(Some(buf)) => {
            let s = String::from_utf8_lossy(&buf);
            assert!(
                !s.starts_with("HTTP/1.1 200"),
                "service should not be invoked on TLS handshake failure: {s}"
            );
        }
        Ok(None) => {}
        Err(_) => {}
    }

    assert!(
        !service_called.load(std::sync::atomic::Ordering::SeqCst),
        "service must not be called on TLS handshake failure"
    );

    handle.shutdown();
    let _ = handle.wait().await;
}

#[tokio::test]
async fn tls_handshake_timeout_does_not_hang() {
    let tmp = TempDir::new().unwrap();
    let ctx = make_tls_context();
    let config = RuntimeConfig::builder()
        .bind("127.0.0.1:0".parse().unwrap())
        .header_read_timeout(Duration::from_secs(1))
        .tls_config(ctx.server_config.clone())
        .build()
        .unwrap();
    let server = Server::builder()
        .runtime(config)
        .serve_config(make_serve_config(&tmp))
        .build()
        .unwrap();
    let handle = server.start_with_service(simple_service()).await.unwrap();
    let addr = handle.local_addr();

    let start = std::time::Instant::now();
    let result = tokio::time::timeout(Duration::from_secs(5), async {
        let mut stream = tokio::net::TcpStream::connect(addr).await.ok()?;
        let _ = stream
            .write_all(b"GET /test HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .await;
        let mut buf = Vec::new();
        let _ = stream.read_to_end(&mut buf).await;
        Some(buf)
    })
    .await;

    let elapsed = start.elapsed();
    assert!(
        elapsed < Duration::from_secs(4),
        "TLS handshake timeout should not hang: {elapsed:?}"
    );
    assert!(result.is_ok(), "should complete within deadline");

    handle.shutdown();
    let _ = handle.wait().await;
}

#[tokio::test]
async fn graceful_shutdown_works_during_tls_connections() {
    let tmp = TempDir::new().unwrap();
    let response_received = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let response_received_clone = response_received.clone();

    let svc = service_fn(move |_req| {
        let rr = response_received_clone.clone();
        Box::pin(async move {
            tokio::time::sleep(Duration::from_millis(200)).await;
            rr.store(true, std::sync::atomic::Ordering::SeqCst);
            Ok(Response::builder()
                .status(StatusCode::OK)
                .body(ResponseBody::Bytes(b"slow tls".to_vec()))
                .unwrap())
        })
    });

    let ctx = make_tls_context();
    let config = config_for_tls("127.0.0.1:0", &ctx);
    let server = Server::builder()
        .runtime(config)
        .serve_config(make_serve_config(&tmp))
        .build()
        .unwrap();
    let handle = server.start_with_service(svc).await.unwrap();

    let addr = handle.local_addr();
    let tcp = tokio::net::TcpStream::connect(addr).await.unwrap();
    let connector = tokio_rustls::TlsConnector::from(ctx.client_config.clone());
    let domain = "localhost".try_into().unwrap();
    let tls_stream = connector.connect(domain, tcp).await.unwrap();
    let (mut reader, mut writer) = tokio::io::split(tls_stream);
    writer.write_all(GET_REQUEST.as_bytes()).await.unwrap();

    tokio::time::sleep(Duration::from_millis(100)).await;
    handle.shutdown();

    let mut buf = Vec::new();
    let _ = reader.read_to_end(&mut buf).await;
    let response = String::from_utf8_lossy(&buf);
    assert!(
        response.starts_with("HTTP/1.1 200"),
        "inflight TLS request should complete: {response}"
    );
    assert!(response_received.load(std::sync::atomic::Ordering::SeqCst));
}

#[tokio::test]
async fn forced_shutdown_works_during_tls_connections() {
    let tmp = TempDir::new().unwrap();
    let ctx = make_tls_context();
    let config = RuntimeConfig::builder()
        .bind("127.0.0.1:0".parse().unwrap())
        .graceful_shutdown_timeout(Duration::from_millis(100))
        .tls_config(ctx.server_config.clone())
        .build()
        .unwrap();
    let server = Server::builder()
        .runtime(config)
        .serve_config(make_serve_config(&tmp))
        .build()
        .unwrap();
    let handle = server
        .start_with_service(slow_service(Duration::from_secs(60)))
        .await
        .unwrap();

    let addr = handle.local_addr();
    let tcp = tokio::net::TcpStream::connect(addr).await.unwrap();
    let connector = tokio_rustls::TlsConnector::from(ctx.client_config.clone());
    let domain = "localhost".try_into().unwrap();
    let tls_stream = connector.connect(domain, tcp).await.unwrap();
    let (_reader, mut writer) = tokio::io::split(tls_stream);
    writer.write_all(GET_REQUEST.as_bytes()).await.unwrap();

    tokio::time::sleep(Duration::from_millis(50)).await;

    let result = handle
        .force_shutdown(Duration::from_millis(50))
        .await
        .unwrap();
    assert_eq!(result, ShutdownResult::Forced);
}

#[tokio::test]
async fn tls_and_plaintext_same_service_dispatch_path() {
    let tmp = TempDir::new().unwrap();
    let ctx = make_tls_context();
    let call_count = Arc::new(std::sync::atomic::AtomicUsize::new(0));

    for use_tls in [false, true] {
        let cc = call_count.clone();
        let svc = service_fn(move |_req| {
            cc.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Box::pin(async {
                Ok(Response::builder()
                    .status(StatusCode::OK)
                    .body(ResponseBody::Bytes(b"dispatched".to_vec()))
                    .unwrap())
            })
        });

        let config = if use_tls {
            config_for_tls("127.0.0.1:0", &ctx)
        } else {
            RuntimeConfig::builder()
                .bind("127.0.0.1:0".parse().unwrap())
                .build()
                .unwrap()
        };

        let server = Server::builder()
            .runtime(config)
            .serve_config(make_serve_config(&tmp))
            .build()
            .unwrap();
        let handle = server.start_with_service(svc).await.unwrap();
        let addr = handle.local_addr();

        let resp = if use_tls {
            raw_tls_request(addr, GET_REQUEST, &ctx).await
        } else {
            raw_request(addr, GET_REQUEST).await
        };
        let response = String::from_utf8_lossy(&resp);
        assert!(
            response.starts_with("HTTP/1.1 200"),
            "{}: {}",
            if use_tls { "TLS" } else { "plaintext" },
            response
        );

        handle.shutdown();
        let _ = handle.wait().await;
    }

    assert!(
        call_count.load(std::sync::atomic::Ordering::SeqCst) >= 2,
        "both plaintext and TLS should have invoked the service"
    );
}

#[cfg(feature = "tls-pqc")]
#[tokio::test]
async fn strict_hybrid_tcp_serves_http_and_refuses_classical_only() {
    strict_tcp_serves_http(false).await;
}

#[cfg(feature = "tls-pqc")]
#[tokio::test]
async fn strict_category5_tcp_serves_http_and_refuses_768_only() {
    strict_tcp_serves_http(true).await;
}

#[cfg(feature = "tls-pqc")]
async fn strict_tcp_serves_http(category5: bool) {
    use eggserve_core::tls::{
        pqc, require_category5_tcp_config, require_hybrid_tcp_config, ClientAuthMode,
    };

    use rustls::pki_types::{CertificateDer, ServerName};
    use rustls::{NamedGroup, ProtocolVersion};
    use tokio::net::TcpStream;
    use tokio_rustls::TlsConnector;

    // The application already has an ambient ring provider; the new
    // listener must still negotiate the policy of its explicit config.
    init_tls();
    let key_pair = rcgen::KeyPair::generate().unwrap();
    let params = rcgen::CertificateParams::new(vec!["localhost".into()]).unwrap();
    let cert: CertificateDer<'static> = params.self_signed(&key_pair).unwrap().into();
    let mut roots = rustls::RootCertStore::empty();
    roots.add(cert.clone()).unwrap();
    let configure = if category5 {
        require_category5_tcp_config
    } else {
        require_hybrid_tcp_config
    };
    if category5 && !cfg!(feature = "http2") {
        assert!(matches!(
            configure(
                vec![cert.clone()],
                PrivatePkcs8KeyDer::from(key_pair.serialize_der()).into(),
                ClientAuthMode::Disabled,
                &[],
                vec![],
                true,
            ),
            Err(eggserve_core::tls::TlsError::InvalidTransportConfig(reason))
                if reason == "HTTP/2 requires the EggServe http2 feature"
        ));
    }
    let tls = configure(
        vec![cert],
        PrivatePkcs8KeyDer::from(key_pair.serialize_der()).into(),
        ClientAuthMode::Disabled,
        &[],
        vec![],
        false,
    )
    .expect("strict EggServe TCP config");
    let tmp = TempDir::new().unwrap();
    let runtime = RuntimeConfig::builder()
        .bind("127.0.0.1:0".parse().unwrap())
        .tls_config(tls)
        .build()
        .unwrap();
    let server = Server::builder()
        .runtime(runtime)
        .serve_config(make_serve_config(&tmp))
        .build()
        .unwrap();
    let handle = server.start_with_service(simple_service()).await.unwrap();
    let addr = handle.local_addr();
    let budget = Duration::from_secs(10);

    let mut client = if category5 {
        pqc::require_category5_client_config(roots.clone(), None).unwrap()
    } else {
        pqc::require_hybrid_client_config(roots.clone(), None).unwrap()
    };
    client.alpn_protocols = vec![b"http/1.1".to_vec()];
    let connector = TlsConnector::from(Arc::new(client));
    let mut tls = tokio::time::timeout(budget, async {
        connector
            .connect(
                ServerName::try_from("localhost").unwrap(),
                TcpStream::connect(addr).await.unwrap(),
            )
            .await
    })
    .await
    .expect("hybrid handshake budget")
    .expect("hybrid handshake");
    let negotiated = tls.get_ref().1;
    assert_eq!(
        negotiated.protocol_version(),
        Some(ProtocolVersion::TLSv1_3)
    );
    assert_eq!(negotiated.alpn_protocol(), Some(b"http/1.1".as_slice()));
    assert_eq!(
        negotiated.negotiated_key_exchange_group().unwrap().name(),
        if category5 {
            NamedGroup::secp384r1MLKEM1024
        } else {
            NamedGroup::X25519MLKEM768
        },
    );
    if category5 {
        assert_eq!(
            negotiated.negotiated_cipher_suite().unwrap().suite(),
            rustls::CipherSuite::TLS13_AES_256_GCM_SHA384
        );
    }
    let mut response = Vec::new();
    tokio::time::timeout(budget, async {
        tls.write_all(GET_REQUEST.as_bytes()).await.unwrap();
        tls.read_to_end(&mut response).await.unwrap();
    })
    .await
    .expect("HTTP response budget");
    assert!(response.starts_with(b"HTTP/1.1 200 "));
    assert!(response.ends_with(b"\r\n\r\nok"));

    let incompatible = if category5 {
        pqc::require_hybrid_client_config(roots, None).unwrap()
    } else {
        #[allow(deprecated)]
        let mut classical = rustls::crypto::ring::default_provider();
        classical
            .kx_groups
            .retain(|group| group.name() == NamedGroup::X25519);
        assert_eq!(classical.kx_groups.len(), 1);
        rustls::ClientConfig::builder_with_provider(Arc::new(classical))
            .with_protocol_versions(&[&rustls::version::TLS13])
            .unwrap()
            .with_root_certificates(roots)
            .with_no_client_auth()
    };
    let rejected = tokio::time::timeout(budget, async {
        TlsConnector::from(Arc::new(incompatible))
            .connect(
                ServerName::try_from("localhost").unwrap(),
                TcpStream::connect(addr).await.unwrap(),
            )
            .await
    })
    .await
    .expect("incompatible-only handshake must terminate rather than time out");
    assert!(
        rejected.is_err(),
        "incompatible-only TLS must not be accepted"
    );

    handle.shutdown();
    let _ = tokio::time::timeout(budget, handle.wait())
        .await
        .expect("shutdown budget");
}

#[cfg(feature = "tls-pqc")]
#[tokio::test]
async fn actual_tls_listener_rotates_strict_sni_identity_without_downgrade() {
    strict_sni_rotation(false).await;
}

#[cfg(feature = "tls-pqc")]
#[tokio::test]
async fn actual_tls_listener_rotates_category5_sni_identity_without_downgrade() {
    strict_sni_rotation(true).await;
}

#[cfg(feature = "tls-pqc")]
async fn strict_sni_rotation(category5: bool) {
    use eggserve_core::tls::{pqc, TlsReloadHandle, TlsServerConfig};
    use rustls::pki_types::{CertificateDer, ServerName};
    use rustls::{NamedGroup, RootCertStore};
    use tokio::net::TcpStream;
    use tokio_rustls::TlsConnector;

    // None denotes the unchanged classical policy; Some(false) is 768,
    // Some(true) is category-5. Reuse the same real listener/rotation fixture.
    fn fixture(category5: Option<bool>) -> (CertificateDer<'static>, TlsServerConfig) {
        let pair = rcgen::KeyPair::generate().unwrap();
        let params = rcgen::CertificateParams::new(vec!["localhost".into()]).unwrap();
        let cert: CertificateDer<'static> = params.self_signed(&pair).unwrap().into();
        let mut builder = TlsServerConfig::builder().http2(false);
        builder = match category5 {
            Some(true) => builder.require_category5(),
            Some(false) => builder.require_hybrid(),
            None => builder,
        };
        let snapshot = builder
            .add_identity(
                "localhost",
                vec![cert.clone()],
                PrivatePkcs8KeyDer::from(pair.serialize_der()).into(),
            )
            .unwrap()
            .build()
            .unwrap();
        (cert, snapshot)
    }

    tokio::time::timeout(Duration::from_secs(15), async {
        init_tls();
        let (old_cert, old) = fixture(Some(category5));
        let (new_cert, new) = fixture(Some(category5));
        let (_, classical) = fixture(None);
        let (_, other_strict) = fixture(Some(!category5));
        let reload = TlsReloadHandle::from_tls_server_config(&old);
        let tmp = TempDir::new().unwrap();
        let runtime = RuntimeConfig::builder()
            .bind("127.0.0.1:0".parse().unwrap())
            .tls_reload_handle(reload.clone())
            .build()
            .unwrap();
        let server = Server::builder()
            .runtime(runtime)
            .serve_config(make_serve_config(&tmp))
            .build()
            .unwrap()
            .start_with_service(simple_service())
            .await
            .unwrap();
        let mut roots = RootCertStore::empty();
        roots.add(old_cert.clone()).unwrap();
        roots.add(new_cert.clone()).unwrap();
        let mut client = if category5 {
            pqc::require_category5_client_config(roots, None).unwrap()
        } else {
            pqc::require_hybrid_client_config(roots, None).unwrap()
        };
        if category5 {
            client.alpn_protocols = vec![b"http/1.1".to_vec()];
        }
        let connector = TlsConnector::from(Arc::new(client));
        let connect = || async {
            connector
                .connect(
                    ServerName::try_from("localhost").unwrap(),
                    TcpStream::connect(server.local_addr()).await.unwrap(),
                )
                .await
                .unwrap()
        };
        let mut before = connect().await;
        assert!(reload.try_replace_tls_server_config(&classical).is_err());
        assert!(reload.try_replace_tls_server_config(&other_strict).is_err());
        reload.replace(classical.into_server_config());
        let unchanged = connect().await;
        assert_eq!(
            unchanged.get_ref().1.peer_certificates().unwrap()[0],
            old_cert
        );
        drop(unchanged);
        server.replace_tls_server_config(&new).unwrap();
        let mut after = connect().await;
        assert_eq!(after.get_ref().1.peer_certificates().unwrap()[0], new_cert);
        assert!(server.replace_tls_server_config(&classical).is_err());
        assert!(server.replace_tls_server_config(&other_strict).is_err());
        assert!(server
            .replace_tls_config(classical.into_server_config())
            .is_err());
        assert!(server.replace_tls_config(new.into_server_config()).is_err());
        let still_strict = connect().await;
        assert_eq!(
            still_strict.get_ref().1.peer_certificates().unwrap()[0],
            new_cert
        );
        drop(still_strict);
        for (stream, cert) in [(&mut before, old_cert), (&mut after, new_cert)] {
            let state = stream.get_ref().1;
            assert_eq!(state.peer_certificates().unwrap()[0], cert);
            assert_eq!(
                state.negotiated_key_exchange_group().unwrap().name(),
                if category5 {
                    NamedGroup::secp384r1MLKEM1024
                } else {
                    NamedGroup::X25519MLKEM768
                }
            );
            if category5 {
                assert_eq!(
                    state.protocol_version(),
                    Some(rustls::ProtocolVersion::TLSv1_3)
                );
                assert_eq!(state.alpn_protocol(), Some(b"http/1.1".as_slice()));
                assert_eq!(
                    state.negotiated_cipher_suite().unwrap().suite(),
                    rustls::CipherSuite::TLS13_AES_256_GCM_SHA384
                );
            }
            stream.write_all(GET_REQUEST.as_bytes()).await.unwrap();
            let mut bytes = Vec::new();
            let _ = stream.read_to_end(&mut bytes).await;
            assert!(bytes.starts_with(b"HTTP/1.1 200 "));
            assert!(bytes.ends_with(b"\r\n\r\nok"));
        }
        server.shutdown();
        let _ = server.wait().await;
    })
    .await
    .expect("real TCP/SNI test budget");
}
