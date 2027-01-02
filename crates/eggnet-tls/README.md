# eggnet-tls

A transport-neutral Rustls configuration crate from Eggstack. Provides server
identity and SNI selection, ALPN, client authentication (including CRLs), and
validated atomic TLS snapshot reload. It does not depend on EggServe's HTTP
runtime or own sockets, HTTP, or QUIC.

## Dependencies

This source is the unpublished 0.2.8 release candidate. After 0.2.8 is
published, use:

```toml
[dependencies]
eggnet-tls = "0.2.8"
# To use the explicit AWS-LC hybrid key-exchange policy:
# eggnet-tls = { version = "0.2.8", features = ["pqc"] }
```

The earlier published 0.2.7 package remains available but does not
contain the category-5 APIs below.

- Rust 1.89 MSRV; Rustls 0.23.49 or later in the 0.23 series.
- No default Cargo features. Existing ring-backed configurations are unchanged.
- The additive `pqc` Cargo feature links AWS-LC; it does not automatically
  select a hybrid policy or change the process-wide Rustls provider.
- Applications can deliberately select hybrid exchange for stock builds. AWS-LC
  may need a native build toolchain; consumers should qualify their artifacts.

## Hybrid TLS policy

- `pqc::prefer_hybrid_provider()` prioritizes X25519MLKEM768 but retains
  classical interoperability. It selects a provider only; callers set trust,
  versions, authentication, transport and session policy.
- `pqc::require_hybrid_client_config(roots, identity)` and
  `pqc::require_hybrid_server_config(...)` require TLS 1.3 and only
  X25519MLKEM768 for each handshake. They disable resumption and early data;
  the client retains certificate and hostname verification against supplied
  roots. The server retains the selected client-auth and CRL policy.
- For SNI-based servers, use `TlsServerConfig::builder().require_hybrid()`
  before adding certificates. Start strict reloads with
  `TlsReloadHandle::from_tls_server_config` and use
  `try_replace_tls_server_config` so classical-only replacements fail closed.
  Existing established connections retain their prior snapshot. Raw updates
  through `try_replace` fail on a strict handle; the legacy infallible
  replacement methods ignore rejected updates. Use the fallible methods
  when the caller needs confirmation of a rotation.

- The 0.2.8 candidate provides `pqc::require_category5_client_config`,
  `pqc::require_category5_server_config` and
  `TlsServerConfig::builder().require_category5()`. They require the RFC
  10024 P384MLKEM1024 group and TLS_AES_256_GCM_SHA384 with TLS 1.3.
  They disable resumption and early data; neither classical-only nor
  X25519MLKEM768-only peers can negotiate them. A validated reload handle
  pins the selected strict profile and rejects a different one.
  The ML-KEM component is category 5; conventional certificates are still
  accepted under the existing trust policy. This is not full category-5
  authentication, FIPS validation, CNSA compliance or QUIC qualification.
  The existing 768 and default policies are not changed. The category-5
  APIs are not in the published 0.2.7 crate.

For a strict client, supply the roots used to verify the remote certificate:

```rust
use eggnet_tls::pqc::require_hybrid_client_config;
use rustls::{ClientConfig, RootCertStore};

fn client_config(roots: RootCertStore) -> Result<ClientConfig, rustls::Error> {
    // Supply an identity instead of None if client authentication is needed.
    require_hybrid_client_config(roots, None)
}
```

Use `rustls = { version = "0.23.49", default-features = false }` alongside
the `pqc` feature in your application. Load the appropriate trust roots
before calling the function; the returned config is for the application's
TLS transport and does not open connections.

These APIs qualify hybrid key exchange, not post-quantum certificate
authentication, FIPS validation or CNSA 2.0 compliance. Applications must
separately qualify the TLS surfaces they terminate or originate and avoid
claiming protection for plaintext or other transport boundaries.

Security reporting: [repository SECURITY.md](https://github.com/eggstack/eggserve/blob/main/SECURITY.md).
Licensed under MIT.
