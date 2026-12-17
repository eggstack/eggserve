//! Offline static-origin wire privacy comparison.
use eggserve_core::primitives::connection_info::Scheme;
use eggserve_core::server::connection::{
    serve_http1_connection, ConnectionContext, ConnectionShutdown,
};
use eggserve_core::server::{
    response_policy::{DatePolicy, ResponsePolicy},
    service_fn, Request, RuntimeConfig, RuntimeState, Service, ServiceError, StaticEepsite,
    StaticService,
};
use std::{
    fs::{File, FileTimes},
    sync::Arc,
    time::{Duration, UNIX_EPOCH},
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

fn fixture(prefix: &str, seconds: u64) -> tempfile::TempDir {
    let dir = tempfile::Builder::new().prefix(prefix).tempdir().unwrap();
    std::fs::create_dir(dir.path().join("sub")).unwrap();
    std::fs::create_dir(dir.path().join("no-index")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("f.txt", dir.path().join("link.txt")).unwrap();
    for name in ["f.txt", "sub/index.html", ".hidden"] {
        let file_path = dir.path().join(name);
        std::fs::write(&file_path, b"hello world").unwrap();
        File::open(&file_path)
            .unwrap()
            .set_times(FileTimes::new().set_modified(UNIX_EPOCH + Duration::from_secs(seconds)))
            .unwrap();
        assert_eq!(
            std::fs::metadata(file_path).unwrap().modified().unwrap(),
            UNIX_EPOCH + Duration::from_secs(seconds)
        );
    }
    dir
}

async fn exchange(
    host: &str,
    request: &str,
    headers: &str,
    drive: impl FnOnce(
        tokio::io::DuplexStream,
    ) -> tokio::task::JoinHandle<eggserve_core::server::ConnectionOutcome>,
) -> Vec<u8> {
    let (mut client, server) = tokio::io::duplex(65536);
    let driver = drive(server);
    client
        .write_all(
            format!("{request} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n{headers}\r\n")
                .as_bytes(),
        )
        .await
        .unwrap();
    let mut out = Vec::new();
    tokio::time::timeout(Duration::from_secs(5), client.read_to_end(&mut out))
        .await
        .unwrap()
        .unwrap();
    driver.await.unwrap();
    out
}

async fn wire(svc: impl Service, cfg: &Arc<RuntimeConfig>, request: &str) -> Vec<u8> {
    let cfg = Arc::clone(cfg);
    exchange("fixed.invalid", request, "", |server| {
        tokio::spawn(async move {
            let rt = Arc::new(RuntimeState::new(&cfg));
            serve_http1_connection(
                server,
                svc,
                cfg,
                ConnectionContext::for_non_socket(Scheme::Http, None),
                rt,
                &ConnectionShutdown::new(),
            )
            .await
        })
    })
    .await
}

async fn site_wire(site: &StaticEepsite, host: &str, request: &str, headers: &str) -> Vec<u8> {
    let site = site.clone();
    exchange(host, request, headers, |stream| {
        tokio::spawn(async move { site.serve(stream, &ConnectionShutdown::new()).await })
    })
    .await
}

fn check(raw: &[u8], label: &str, status: &str) {
    let raw = std::str::from_utf8(raw).unwrap();
    assert!(
        raw.starts_with(&format!("HTTP/1.1 {status} ")),
        "{label}: {raw}"
    );
    let (headers, _) = raw.split_once("\r\n\r\n").unwrap();
    for name in [
        "date:",
        "server:",
        "etag:",
        "last-modified:",
        "x-powered-by:",
        "via:",
    ] {
        assert!(
            !headers
                .lines()
                .any(|line| line.to_ascii_lowercase().starts_with(name)),
            "{label}: {raw}"
        );
    }
    for marker in [
        "identity-a",
        "identity-b",
        "local-root-a",
        "local-root-b",
        "eggserve",
        "hyper",
    ] {
        assert!(!raw.to_ascii_lowercase().contains(marker), "{label}: {raw}");
    }
}

#[tokio::test]
async fn strict_origin_wire_comparison() {
    let root_a = fixture("local-root-a", 1_600_000_000);
    let root_b = fixture("local-root-b", 1_800_000_000);
    let a = StaticEepsite::new(root_a.path()).unwrap();
    let b = StaticEepsite::new(root_b.path()).unwrap();
    for (label, req, hdrs, status) in [
        ("file", "GET /f.txt", "", "200"),
        ("head", "HEAD /f.txt", "", "200"),
        ("redirect", "GET /sub?q=1", "", "301"),
        ("index", "GET /sub/", "", "200"),
        ("no directory listing", "GET /no-index/", "", "403"),
        #[cfg(unix)]
        ("no symlink following", "GET /link.txt", "", "403"),
        (
            "static absolute target rejected",
            "GET http://synthetic.invalid/f.txt",
            "",
            "400",
        ),
        ("missing", "GET /missing", "", "404"),
        ("head missing", "HEAD /missing", "", "404"),
        ("hidden path", "GET /.hidden", "", "403"),
        ("unsupported", "POST /f.txt", "Content-Length: 0\r\n", "405"),
        (
            "request exceeds configured body limit",
            "POST /f.txt",
            "Content-Length: 1\r\n",
            "413",
        ),
        ("range", "GET /f.txt", "Range: bytes=1-3\r\n", "206"),
        (
            "range out of bounds",
            "GET /f.txt",
            "Range: bytes=99-101\r\n",
            "416",
        ),
        (
            "modified since",
            "GET /f.txt",
            "If-Modified-Since: Tue, 14 Nov 2023 22:13:20 GMT\r\n",
            "200",
        ),
        (
            "unmodified since",
            "GET /f.txt",
            "If-Unmodified-Since: Tue, 14 Nov 2023 22:13:20 GMT\r\n",
            "200",
        ),
        (
            "date-conditioned range",
            "GET /f.txt",
            "Range: bytes=1-3\r\nIf-Range: Tue, 14 Nov 2023 22:13:20 GMT\r\n",
            "200",
        ),
        (
            "wildcard cache condition",
            "GET /f.txt",
            "If-None-Match: *\r\n",
            "304",
        ),
        (
            "specific precondition",
            "GET /f.txt",
            "If-Match: \"synthetic\"\r\n",
            "412",
        ),
    ] {
        let aa = site_wire(&a, "identity-a.invalid", req, hdrs).await;
        let ba = site_wire(&b, "identity-a.invalid", req, hdrs).await;
        let bb = site_wire(&b, "identity-b.invalid", req, hdrs).await;
        check(&aa, label, status);
        assert_eq!(aa, ba, "{label}: deployment dependence");
        assert_eq!(aa, bb, "{label}: Host dependence");
        if label == "redirect" {
            assert!(std::str::from_utf8(&aa)
                .unwrap()
                .contains("location: /sub/?q=1\r\n"));
        }
    }
}

#[tokio::test]
async fn minimal_policy_does_not_disclose_internal_error_details() {
    let cfg = Arc::new(
        RuntimeConfig::builder()
            .response_policy(ResponsePolicy::minimal_fingerprint())
            .build()
            .unwrap(),
    );
    async fn failure(cfg: &Arc<RuntimeConfig>, id: &'static str) -> Vec<u8> {
        wire(
            service_fn(move |_: Request| async move { Err(ServiceError::internal(id.to_owned())) }),
            cfg,
            "GET /",
        )
        .await
    }
    let aa = failure(&cfg, "local-root-a/identity-a").await;
    let bb = failure(&cfg, "local-root-b/identity-b").await;
    check(&aa, "runtime internal error", "500");
    assert_eq!(aa, bb);
}

#[tokio::test]
async fn standard_policy_positive_controls() {
    let root_a = fixture("local-root-a", 1_600_000_000);
    let root_b = fixture("local-root-b", 1_800_000_000);
    let a = StaticService::builder(root_a.path()).build().unwrap();
    let b = StaticService::builder(root_b.path()).build().unwrap();
    let cfg = |time| {
        Arc::new(
            RuntimeConfig::builder()
                .response_policy(ResponsePolicy::minimal_fingerprint())
                .date_policy(DatePolicy::Custom(Arc::new(move || {
                    UNIX_EPOCH + Duration::from_secs(time)
                })))
                .build()
                .unwrap(),
        )
    };
    let a_wire = wire(a.clone(), &cfg(1_900_000_000), "GET /f.txt").await;
    let b_wire = wire(b, &cfg(1_900_000_000), "GET /f.txt").await;
    let other_clock = wire(a, &cfg(1_900_001_000), "GET /f.txt").await;
    let header = |bytes: Vec<u8>, name: &str| {
        String::from_utf8(bytes)
            .unwrap()
            .lines()
            .find(|line| line.starts_with(name))
            .unwrap()
            .to_owned()
    };
    for name in ["last-modified:", "etag:"] {
        assert_ne!(header(a_wire.clone(), name), header(b_wire.clone(), name));
    }
    assert_ne!(header(a_wire, "date:"), header(other_clock, "date:"));
}
