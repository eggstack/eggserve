//! Strict hybrid policy through the actual EggServe H3 adapter.
#![cfg(feature = "pqc")]

use std::{sync::Arc, time::Duration};

use eggserve_h3::{h3, h3_quinn, quinn, Http3Config};
use eggserve_primitives::canonical::{Response, ResponseBody, StatusCode};
use eggserve_server::{ops::OpsContext, service::service_fn_head, RuntimeConfig};
use rustls::pki_types::{CertificateDer, PrivatePkcs8KeyDer};
use tokio::sync::{broadcast, Semaphore};

fn client_config(mut tls: rustls::ClientConfig) -> quinn::ClientConfig {
    tls.alpn_protocols = vec![b"h3".to_vec()];
    let crypto = quinn::crypto::rustls::QuicClientConfig::try_from(tls).unwrap();
    quinn::ClientConfig::new(Arc::new(crypto))
}

#[tokio::test]
async fn strict_hybrid_serves_h3_and_rejects_classical_or_untrusted_clients() {
    tokio::time::timeout(Duration::from_secs(20), async {
        let id = rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
        let cert: CertificateDer<'static> = id.cert.into();
        let key = PrivatePkcs8KeyDer::from(id.signing_key.serialize_der()).into();
        let cfg = Arc::new(Http3Config::default());
        let strict = eggserve_h3::quic::require_hybrid_quic_config(vec![cert.clone()], key, &cfg)
            .expect("strict server config");
        let endpoint =
            eggserve_h3::server_endpoint(strict, "127.0.0.1:0".parse().unwrap()).unwrap();
        let addr = endpoint.local_addr().unwrap();
        let (stop, shutdown) = broadcast::channel(1);
        let permit = || Arc::new(Semaphore::new(8));
        let server = tokio::spawn(eggserve_h3::accept_loop(
            endpoint,
            addr,
            Arc::new(RuntimeConfig::default()),
            cfg,
            OpsContext::default(),
            permit(),
            permit(),
            permit(),
            permit(),
            shutdown,
            service_fn_head(|_| {
                Box::pin(async {
                    Ok(Response::builder()
                        .status(StatusCode::OK)
                        .body(ResponseBody::Bytes(b"ok".to_vec()))
                        .unwrap())
                })
            }),
        ));
        let client = quinn::Endpoint::client("127.0.0.1:0".parse().unwrap()).unwrap();
        let mut roots = rustls::RootCertStore::empty();
        roots.add(cert).unwrap();
        let tls = eggnet_tls::pqc::require_hybrid_client_config(roots.clone(), None).unwrap();
        let conn = client
            .connect_with(client_config(tls), addr, "localhost")
            .unwrap()
            .await
            .unwrap();
        let (mut driver, mut send) = h3::client::new(h3_quinn::Connection::new(conn.clone()))
            .await
            .unwrap();
        let h3_driver =
            tokio::spawn(async move { std::future::poll_fn(|cx| driver.poll_close(cx)).await });
        let mut stream = send
            .send_request(
                hyper::Request::builder()
                    .uri("https://localhost/")
                    .body(())
                    .unwrap(),
            )
            .await
            .unwrap();
        stream.finish().await.unwrap();
        assert_eq!(stream.recv_response().await.unwrap().status(), 200);
        assert!(stream.recv_data().await.unwrap().is_some());
        conn.close(0u32.into(), b"fixture complete");
        h3_driver.abort();

        #[allow(deprecated)]
        let mut classical = rustls::crypto::ring::default_provider();
        classical
            .kx_groups
            .retain(|g| g.name() == rustls::NamedGroup::X25519);
        let tls = rustls::ClientConfig::builder_with_provider(Arc::new(classical))
            .with_protocol_versions(&[&rustls::version::TLS13])
            .unwrap()
            .with_root_certificates(roots)
            .with_no_client_auth();
        assert!(client
            .connect_with(client_config(tls), addr, "localhost")
            .unwrap()
            .await
            .is_err());
        let tls =
            eggnet_tls::pqc::require_hybrid_client_config(rustls::RootCertStore::empty(), None)
                .unwrap();
        assert!(client
            .connect_with(client_config(tls), addr, "localhost")
            .unwrap()
            .await
            .is_err());
        stop.send(()).unwrap();
        server.await.unwrap();
    })
    .await
    .expect("H3 test must terminate");
}
