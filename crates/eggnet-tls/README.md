# eggnet-tls

A transport-neutral Rustls configuration crate from Eggstack. Provides server
identity and SNI selection, ALPN, client authentication (including CRLs), and
validated atomic TLS snapshot reload. It does not depend on EggServe's HTTP
runtime or own sockets, HTTP, or QUIC.

## Dependencies

```toml
[dependencies]
eggnet-tls = "0.2.7"
# To use the explicit AWS-LC hybrid key-exchange policy:
# eggnet-tls = { version = "0.2.7", features = ["pqc"] }
```

- Rust 1.89 MSRV; Rustls 0.23.46 or later in the 0.23 series.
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
  Existing established connections retain their prior snapshot.

These APIs qualify hybrid key exchange, not post-quantum certificate
authentication, FIPS validation or CNSA 2.0 compliance. Applications must
separately qualify the TLS surfaces they terminate or originate and avoid
claiming protection for plaintext or other transport boundaries.

Security reporting: [repository SECURITY.md](https://github.com/eggstack/eggserve/blob/main/SECURITY.md).
Licensed under MIT.
