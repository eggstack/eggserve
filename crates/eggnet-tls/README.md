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
  Existing established connections retain their prior snapshot. Raw updates
  through `try_replace` fail on a strict handle; the legacy infallible
  replacement methods ignore rejected updates. Use the fallible methods
  when the caller needs confirmation of a rotation.

For a strict client, supply the roots used to verify the remote certificate:

```rust
use eggnet_tls::pqc::require_hybrid_client_config;
use rustls::{ClientConfig, RootCertStore};

fn client_config(roots: RootCertStore) -> Result<ClientConfig, rustls::Error> {
    // Supply an identity instead of None if client authentication is needed.
    require_hybrid_client_config(roots, None)
}
```

Use `rustls = { version = "0.23.46", default-features = false }` alongside
the `pqc` feature in your application. Load the appropriate trust roots
before calling the function; the returned config is for the application's
TLS transport and does not open connections.

These APIs qualify hybrid key exchange, not post-quantum certificate
authentication, FIPS validation or CNSA 2.0 compliance. Applications must
separately qualify the TLS surfaces they terminate or originate and avoid
claiming protection for plaintext or other transport boundaries.

## Experimental draft TCP algorithm and private-trust profile (unreleased)

The source crate also offers the explicit `cnsa2_draft_tcp` module behind
`pqc`. It is not present in the published 0.2.7 release. The profile is
separate from hybrid key exchange: TLS 1.3 uses pure ML-KEM-1024,
AES-256-GCM-SHA384 and ML-DSA-87 exclusively. Both client and server disable
resumption and early data. It does not change any existing defaults.

Construct a client with bounded PEM trust anchors and a nonempty CRL set;
the caller supplies the server name to Rustls when connecting. Credentials
and revocation data remain caller-owned, and the profile never fetches them.

```rust,no_run
use eggnet_tls::cnsa2_draft_tcp::{Cnsa2DraftTcpClientConfig, Cnsa2DraftTrust};
use eggnet_tls::TlsError;

fn private_client(
    roots_pem: &[u8],
    crls_pem: &[u8],
) -> Result<Cnsa2DraftTcpClientConfig, TlsError> {
    let trust = Cnsa2DraftTrust::from_pem(roots_pem, crls_pem)?;
    Cnsa2DraftTcpClientConfig::new(&trust, None, vec![b"http/1.1".to_vec()])
}
```

For a server, load a matching ML-DSA-87 PKCS#8 key and certificate chain
with `Cnsa2DraftIdentity::from_pem`, then build
`Cnsa2DraftTcpServerConfig::new(&identity, client_trust, alpn)`.
Supplying client trust requires client certificates; omitting it does not
request client authentication. The optional client identity uses the same
bounded identity constructor. The typed configurations expose immutable
Rustls snapshots for caller-owned TCP transports; they take no arbitrary
raw configs or reload handles.

WebPKI checks path signatures, appropriate certificate usage, server name,
and chain revocation (CRL expiry and unknown revocation status fail closed).
This is an algorithm-restricted private-trust candidate, not a comprehensive
CNSA PKIX validator. It does not validate every root self-signature,
certificate/CRL profile extension or policy, or CDP/OCSP lifecycle requirement.
The operator must supply suitable certificates and current complete CRLs and
separately validate the full policy. Do not label this as CNSA compliant, FIPS
validated, NSS certified or a QUIC/H3 profile. There is no SNI/reload, CLI,
Python or higher-level runtime integration for this candidate.

## Restricted TCP certificate profile (unreleased)

Enable `cnsa2-pkix` to select the additional, opt-in
`cnsa2_draft_tcp::pkix` API. It implies `pqc`, but does not change the
algorithm-only draft API or the stock hybrid and legacy APIs.

Use `Cnsa2PkixTrust::from_pem`, `Cnsa2PkixIdentity::from_pem`, and
`Cnsa2PkixTcpClientConfig::new` / `Cnsa2PkixTcpServerConfig::new`.
Configuration and both authenticated peer roles require bounded profile
inspection, the same strict draft algorithms, and WebPKI path validation
with supplied CRLs. The accepted subset requires self-signed roots, ordered
offered chains, ML-DSA-87 identifiers with absent parameters, critical key
usage, CA constraints, key identifiers, explicit TLS EKU, and direct URI CRL
distribution points. Client authentication, when requested, remains mandatory.
The parser is not a new cryptographic provider.

This is a deliberately limited, no-certificate-policy subset of the December
2026 certificate-profile draft. It rejects certificate policies and policy
control extensions instead of silently ignoring them, and rejects CA EKU,
indirect distribution points, and OCSP-only status for this subset. The
configuration verifies root self-signatures and CRLs issued by a supplied root;
WebPKI continues to verify selected paths and applicable CRLs, including
unknown/expired/revoked status. It never fetches or publishes revocation
information. Operators must manage ongoing CRL publication and freshness,
issuer key identifier generation, and local credentials. This is not complete
PKIX draft conformance, FIPS validation, NSS certification, or a QUIC profile.

Security reporting: [repository SECURITY.md](https://github.com/eggstack/eggserve/blob/main/SECURITY.md).
Licensed under MIT.
