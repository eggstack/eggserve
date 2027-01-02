# TLS Support

eggserve supports optional native TLS termination via [rustls](https://docs.rs/rustls). TLS is behind a feature flag and is **not** included in the default build. Ordinary TLS configurations explicitly select rustls's ring provider; the experimental opt-in hybrid policies below select AWS-LC. Neither relies on a process-default `CryptoProvider`, even if both providers are compiled. The reusable identity, trust, client-authentication, and reload substrate is the neutral [`eggnet-tls`](../architecture/eggnet-tls.md) crate; EggServe re-exports it through `eggserve_core::tls` while retaining only transport and HTTP/3-specific assembly.

## When to use native TLS

Native TLS is suitable for:

- Simple local development with HTTPS
- Lab or testing environments
- Controlled internal networks where a reverse proxy is not practical
- Rust embedders needing SNI multi-identity and optional mTLS without a separate terminator (Plan 203)

For public-facing production deployments, a mature TLS terminator (Caddy, nginx, Traefik, cloud load balancer) is usually preferred. See [deployment.md](deployment.md) for deployment patterns.

## Production profile

Native TLS maps to the `unix-direct-https` production profile (status: candidate). It is supported as a limited static-server deployment, not an edge platform. The default `tls` build is HTTP/1.1-only; an experimental `http2,tls` Rust build negotiates `h2` before `http/1.1`. Plans 186, 190, and 191 keep native H2 experimental: deterministic tests, two-family interop, and Linux wire checks pass, while browser/platform evidence, trailer-scope determinism, and a public safe per-stream reset hook remain open. Plan 203 adds SNI multi-identity, WebPKI mTLS, verified metadata, and atomic reload to the Rust substrate, but does not imply ACME or edge parity. The profile remains candidate until its applicable release gates pass.

For production deployments, the `unix-reverse-proxy` profile (Caddy/nginx/Traefik termination) is preferred. Production profiles are documented in README.md and `docs/deployment.md`.

## Building with TLS

```sh
cargo install --path crates/eggserve-bin --features tls
# Experimental Rust H1/H2 + TLS build:
cargo install --path crates/eggserve-bin --features http2,tls
```

Or when building from the workspace root:

```sh
cargo build -p eggserve-bin --features tls
```

### TLS feature compiled, no TLS flags

When eggserve is built with the `tls` feature but invoked without TLS flags, the
binary runs as plain HTTP. The TLS feature only adds the capability to
terminate TLS; it does not force TLS.

## Experimental Rust hybrid key exchange

The EggServe 0.5.5 artifacts expose the following opt-in APIs through
`eggnet-tls 0.2.8` (published 2027-01-02); the earlier 0.5.4 artifacts
exposed the X25519MLKEM768 adapters through `eggnet-tls 0.2.7` (published
2026-12-29), and the earlier 0.5.3 artifacts do not include these adapters.
Enabling a Cargo feature alone
does not require hybrid negotiation, and there is no CLI or Python PQC switch.

- For TCP, build `eggserve-core` with `tls-pqc` (also enables `tls`).
  Use `eggserve_core::tls::require_hybrid_tcp_config(chain, key, client_auth,
  client_roots, client_crls, http2)` for one identity and pass the result to
  `RuntimeConfig::builder().tls_config(...)`. Request HTTP/2 only when
  the separate `http2` feature and runtime H2 configuration are enabled.
- For SNI and reload, build a fresh validated
  `TlsServerConfig::builder().require_hybrid()` snapshot, initialize
  `TlsReloadHandle::from_tls_server_config(&initial)`, and pass the handle
  to the runtime. Use `ServerHandle::replace_tls_server_config(&next)` so
  the pinned hybrid policy and runtime ALPN are both checked. The raw
  replacement API cannot replace a strict handle.
- For the experimental direct H3 adapter, build `eggserve-h3` with its
  separate `pqc` feature and use
  `eggserve_h3::quic::require_hybrid_quic_config(certs, key, &http3_config)`.
  This is a single-identity QUIC configuration with `h3` ALPN, no mTLS,
  no application 0-RTT, and no live SNI reload. The ordinary core
  `http3` feature and PEM-path loader do not automatically select it.

The published 0.5.4 and 0.5.5 hybrid constructors require TLS 1.3 with
X25519MLKEM768 and disable resumption and early data. They retain certificate authentication and the
configured trust policy; they do not provide post-quantum signatures, FIPS
validation, or CNSA 2.0 compliance. Classical-only peers cannot connect to
a strict listener. Plain TLS/H3 behavior and existing support tiers are
unchanged. For provider-preference versus strict policy, see the
[eggnet-tls guide](../crates/eggnet-tls/README.md).

### RFC 10024 category-5 TCP key establishment (0.5.5)

With `tls-pqc`, the published 0.5.5 artifacts and `eggnet-tls 0.2.8`
provide `eggserve_core::tls::require_category5_tcp_config(..., http2)` for a single
identity, and the validated builder supports
`TlsServerConfig::builder().require_category5()` for SNI and reload.
Select the profile before adding identities; use `.http2(false)` for an
HTTP/1.1-only endpoint. For HTTP/2, the separate `http2` feature and runtime
H2 configuration are required as with the X25519MLKEM768 adapter.

The profile requires TLS 1.3, P384MLKEM1024 (RFC 10024) and
TLS_AES_256_GCM_SHA384. It disables resumption and early data. Use
`TlsReloadHandle::from_tls_server_config` and
`ServerHandle::replace_tls_server_config` to rotate a validated snapshot;
a category-5 handle cannot be replaced by a classical or 768-policy
snapshot or through the raw replacement API. The existing 768-policy
adapter and ordinary TLS defaults are unchanged.

Category 5 refers to the ML-KEM component of key establishment. Certificate
signatures and trust still follow the configured certificate policy; this
does not establish category-5 authentication, full CNSA compliance, FIPS
validation, or a category-5 HTTP/3/QUIC profile. It does not add a CLI or
Python PQC switch; the profile first appears in the published 0.5.5
artifacts and is not in 0.5.4.

## CLI usage (single identity)

```sh
eggserve --tls-cert cert.pem                 # combined cert/key PEM
eggserve --tls-cert cert.pem --tls-key key.pem
eggserve --tls-cert cert.pem --tls-key key.pem --port 8443
```

`--tls-cert` is required for TLS. If `--tls-key` is omitted, the certificate
path is also used as the private-key path, allowing a combined PEM file. A
key-only configuration remains invalid. The CLI remains single-identity;
multi-identity/SNI and mTLS are Rust `TlsServerConfig` APIs (below), not CLI flags.

Identity inputs are size-bounded before parsing (Plan 324): certificate and key
PEM blobs — in-memory or file-loaded — are limited to
`MAX_IDENTITY_PEM_BYTES` (1 MiB). `parse_identity_pem` rejects an oversized
blob with `CertReadError`/`KeyReadError`, and `load_identity` reads through
`take(MAX + 1)` so a file that grows after `open` is still rejected without
relying on metadata. The single-key rule and the 8-certificate chain cap still
apply after parsing; trust roots and CRLs already use the same 1 MiB bound.

## Rust production identity (Plan 203)

`eggnet_tls::TlsServerConfigBuilder` (re-exported as
`eggserve_core::tls::TlsServerConfigBuilder`) builds an immutable, validated
identity from in-memory PEM/DER or loaded paths, using maintained rustls
mechanisms (`ResolvesServerCert` SNI resolution, WebPKI client verification).
No ACME, secret storage, KMS signing, discovery, filesystem watcher, or Python
verification callback is added; operators supply material and decide when to reload.

```rust,no_run
use eggserve_core::tls::{ClientAuthMode, TlsServerConfig};
use rustls_pki_types::{CertificateDer, PrivateKeyDer};

// `certs`/`key` from PEM files, embedded bytes, or a secret manager (operator-owned).
fn build(certs: Vec<CertificateDer<'static>>, key: PrivateKeyDer<'static>)
    -> Result<TlsServerConfig, eggserve_core::tls::TlsError>
{
    TlsServerConfig::builder()
        .add_identity("example.com", certs.clone(), key.clone_key())?
        .add_identity("*.example.com", certs.clone(), key.clone_key())?
        .default_identity(certs, key)?
        .build()
}
```

SNI rules:

- Exact DNS names (lowercased, max 253 chars, validated) take priority.
- `*.suffix` wildcards are single-level only (`foo.example.com` matches, bare
  `example.com` and `a.b.example.com` do not) and require a dotted suffix
  (e.g. `*.example.com`, never `*.com`).
- Optional default identity serves no-SNI/no-match clients; without a default,
  the handshake fails.
- Selection performs no blocking filesystem/network IO; SNI is bounded before
  observability use; key/cert bytes are never logged.

Neutral ALPN hook (Plan 222):

- `TlsServerConfigBuilder::http2(bool)` / `http_alpn_protocols(..)` are the
  HTTP-only convenience (`h2` before `http/1.1`, else `http/1.1` only).
- Non-HTTP transports use `alpn_protocols(..)` (builder) or
  `load_tls_config_with_alpn(..)` (PEM files) to advertise their own
  protocol identifiers; an empty list advertises no ALPN. Entries are
  bounded (16 protocols × 255 bytes, `TlsError::InvalidAlpn` on violation)
  and validated before identity loading, never at the first handshake.
  Explicit ALPN overrides `http2` with last-call-wins precedence.
- Protocol-specific ALPN choices stay consumer-owned: EggServe's H2/H3
  selection and any downstream proxy transports keep their own lists on top
  of this hook. See the [neutral TLS architecture](../architecture/eggnet-tls.md)
  for the eggress/eggfetch cross-repository contract.

Client authentication:

- `Disabled` (default, backwards compatible), `Optional(trust roots)`, or
  `Required(trust roots)` via `client_auth_disabled()` / `client_auth_optional()` /
  `client_auth_required()`, with optional explicit CRLs via `with_crls()`.
- Built-in WebPKI verification; custom verifier injection stays Rust-only
  experimental and never becomes a Python handshake callback.
- `Required` fails the handshake with no acceptable cert; `Optional` allows
  unauthenticated clients while exposing verified metadata for authenticated ones.
- Trust roots/CRLs are bounded (256 roots, 16 CRLs, 1 MiB PEM) and validated at
  build; without CRLs no revocation checking is implied.
- Services receive only verified metadata (`TlsInfo`); raw DER chain exposure is
  opt-in and bounded (see below).

Verified metadata (`ConnectionInfo.tls` / `Request.connection()`):

- `protocol_version`, `server_name` (bounded SNI), `alpn` (`h2`/`http/1.1`/`h3`),
  `client_authenticated` / `peer_certificates_present` (present implies verified),
  and opt-in `peer_certificate_chain` (max 8 × 64 KiB, else `None`).
- Enable the chain with `RuntimeConfigBuilder::tls_expose_peer_chain(true)`
  (default `false`); presence flags are always populated.
- Caller-owned transports assert via `ConnectionContext`; distinguish
  caller-asserted from EggServe-terminated where provenance matters.

Handshake and admission:

- Order: accept permit → optional PROXY preamble (Plan 202) → TLS handshake
  deadline (`tls_handshake_timeout`, default 10s) → ALPN selection → HTTP.
- Slow clients cannot occupy unlimited tasks (connection semaphore + per-handshake
  deadline; permits released exactly once). Selection/verification performs no
  unbounded blocking work. Errors use fixed sanitized categories and never echo
  rustls internals to clients. A TLS configuration that advertises `h2` must
  agree with `RuntimeConfig.http2.enabled` (and with the compiled `http2`
  feature); the runtime rejects a contradictory static configuration at
  build/start and rejects a contradictory snapshot when the server handle swaps
  it in, instead of completing the handshake and dropping the connection. H3
  uses a separate TLS 1.3/`h3` QUIC config (see below).

Atomic reload:

```rust,no_run
use eggserve_core::tls::{TlsReloadHandle, TlsServerConfig};
// Initial:
let initial = TlsServerConfig::builder().single_identity(certs, key)?.build()?;
let reload = TlsReloadHandle::from_tls_server_config(&initial);
let config = eggserve_core::server::RuntimeConfig::builder()
    .bind("127.0.0.1:8443".parse()?)
    .tls_reload_handle(reload.clone())
    .build()?;
let server = eggserve_core::server::Server::builder().runtime(config).build()?;
let handle = server.start_with_service(svc).await?;
// Later (operator decides when files changed):
let next = TlsServerConfig::builder().single_identity(new_certs, new_key)?.build()?;
handle.replace_tls_server_config(&next)?; // new handshakes only; established keep session
# Ok::<(), Box<dyn std::error::Error>>(())
```

- Immutable validated objects + atomic snapshot read by new handshakes; failed
  builds never touch live state. `ServerHandle::replace_tls_config` /
  `replace_tls_server_config` additionally reject a snapshot whose ALPN the
  runtime cannot serve, leaving the previous identity live. Replacing through
  the raw `TlsReloadHandle` returned by `ServerHandle::tls_reload_handle`
  bypasses that check. No filesystem watcher. H3 rotation requires endpoint
  replacement/drain (Quinn `set_server_config` handoff); TCP reload does not
  atomically rotate H3 — see “H3 coherence”.

Session resumption and 0-RTT:

- Conservative defaults preserved: `max_early_data_size = 0` explicitly (no
  application 0-RTT on TCP or QUIC/H3), rustls default ticket policy (no stateful
  tickets / `NeverProducesTickets`). No distributed ticket-key system. H3/QUIC
  0-RTT remains disabled unless a separate replay-safety decision enables it.

H3 coherence:

- H3 uses a separate TLS 1.3-only QUIC config with `h3` ALPN and 0-RTT disabled,
  built from `ServerBuilder::http3_identity` PEM paths. TCP SNI/mTLS reload does
  not atomically rotate the QUIC endpoint; rotate H3 via endpoint replacement and
  drain. Documented here so operators do not assume cross-transport atomicity.

Python projection:

- `eggserve.server.HTTPSServer` / `ThreadingHTTPSServer` remain simple
  single-identity (source-compatible). Advanced SNI/mTLS/reload belongs in
  `eggserve.lowlevel`/downstream Rust first; no Python verification callback is
  exposed. Material crosses via paths/bytes copied into native validated state,
  never as retained mutable buffers.

## Handshake timeout

TLS handshakes are bounded by `tls_handshake_timeout` (CLI `--header-timeout`, default 10 seconds; Rust callers also set `RuntimeConfig.tls_handshake_timeout` directly). The CLI flag sets both `header_read_timeout` and `tls_handshake_timeout`, so one documented window covers both phases. A client that opens a TCP connection but never completes the TLS handshake will hold a connection permit for at most that duration; after timeout the connection is dropped silently. The connection-permit semaphore prevents an unbounded number of pending handshakes, and the per-handshake timeout prevents a single slow client from holding a permit indefinitely. Permits recover after timeout; new handshakes succeed.

## Certificate requirements

- **Format:** PEM-encoded certificate chain and PEM-encoded private key
- **Certificates:** At least one certificate must be present (max 8 per identity)
- **Key:** Exactly one private key must be present (PKCS#1, PKCS#8, or SEC1)
- **Pairing:** Validated before readiness (`keys_match`); mismatches fail fast, never on first hostile connection
- **Encrypted keys:** Not supported (eggserve will error with a clear message)
- **Key file:** Must not be empty or contain non-PEM content
- **SNI names:** Max 64 identities, exact or single-level `*.suffix`, max 253 chars
- **Trust roots/CRLs:** Max 256 roots, 16 CRLs, 1 MiB PEM; validated at build

## Startup output

With TLS enabled:

```
eggserve 0.2.2
Serving root: ./public
Listening: https://127.0.0.1:8000
TLS: enabled, certificate: cert.pem
```

Without TLS:

```
eggserve 0.2.2
Serving root: ./public
Listening: http://127.0.0.1:8000
```

## Published binaries and wheels

The `tls` feature in `eggserve-bin` is **non-default**. The Python extension
uses the same Rust TLS loader for `HTTPSServer` and `ThreadingHTTPSServer`.
This means:

- **`cargo install --path crates/eggserve-bin`** installs a plaintext-only binary unless you pass `--features tls`.
- **Published PyPI wheels** can provide Python HTTPS classes and the
  extension-backed CLI; both are built with the Python crate's enabled `tls`
  feature.
- To obtain a TLS-capable binary, build from source with `--features tls` or use a reverse proxy in front of the plaintext server.

Release gates validate TLS functionality by explicitly enabling the feature during CI. TLS tests (`clippy` and `cargo test` with `--features tls`) cover TLS correctness; they are not satisfied by a default (non-TLS) build. Plan 203 qualification lives in `crates/eggserve-core/tests/tls_identity.rs` (SNI, mTLS, reload, timeout recovery, PROXY→TLS ordering, ALPN parity, log hygiene, metadata provenance).

## Limitations

eggserve's TLS support is intentionally narrow (no PKI framework):

- No ACME / Let's Encrypt automation
- No certificate renewal or discovery
- No secret manager / KMS signing
- No OCSP stapling (and no implied revocation without explicit CRLs)
- No filesystem watcher (operators decide when to reload)
- No Python verification callback
- CLI remains single-identity (multi-identity is Rust `TlsServerConfig`)
- HTTP/2 is not advertised by the default `tls` build; the experimental
  `http2,tls` Rust build advertises `h2`, then `http/1.1`, and selects the
  matching Hyper driver. Python HTTPS remains HTTP/1.1-only.
- H3 uses a separate QUIC identity; TCP reload does not atomically rotate H3.

If you need ACME, PKI automation, or edge termination features beyond this substrate, use a reverse proxy or a dedicated TLS-terminating load balancer.
