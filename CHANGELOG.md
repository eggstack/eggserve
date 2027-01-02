# Changelog

## 0.5.5 — published 2027-01-02 (Plans 352–357)

Published on 2027-01-02 by Plan 357 from tag `v0.5.5`. The Rust line is
`eggserve-server`/`static`/`h3`/`core 0.5.5`, `eggserve-primitives`/`bin 0.2.7`,
`eggnet-tls 0.2.8`; the wheel is `0.5.5` with 13 files on 10 platform tags —
ten `cp311-abi3` wheels and the three `cp314-cp314t` free-threaded wheels,
with the GitHub README as the PyPI description byte for byte. The independent
`eggnet-sign 0.1.0` leaf was published separately on the same day and has no
product dependency edge. `eggnet-tls 0.2.8` was published first on 2027-01-02
and was not republished with the product crates; every product floor requires
it. It supersedes the `0.5.4` line (`primitives`/`bin 0.2.6`,
`eggnet-tls 0.2.7`, wheel `0.5.4`), which stays resolvable.

- **The `0.5.5` patch line and independent leaves (Plan 357).** The version
  line moves to `eggserve-server`/`static`/`h3`/`core 0.5.5`,
  `eggserve-primitives`/`bin 0.2.7`, and the `eggserve 0.5.5` wheel; every
  product floor states `eggnet-tls = "0.2.8"`. The neutral leaf
  `eggnet-tls 0.2.8` was published first on 2027-01-02 (checksum
  `f839a542e6701248ff0bf378778b3eded7efb5962c75b44239cb4f214de8a34e`), and
  the standalone `eggnet-sign 0.1.0` leaf was published independently
  (checksum `8d0b2e5db905b602ce863c9c15ffad6d0aac72391f4bb918443df04f31882194`).
  The line carries Plans 352–356: passive Core owner completion, the explicit
  H1 Upgrade denial close, the standardized category-5 TCP key-establishment
  profile, the initial application-signature package, and the stable
  connection-overlap measurement gate. This is an additive patch line: no
  feature-gate default, support-tier, or safe-default change; H3 remains
  experimental and ordinary ring-backed TLS, CLI, and Python defaults are
  unchanged.
- **Passive server completion (Plan 352).** Core embedding callers can
  observe the owner with `ServerHandle::wait_passive(&mut self)` without
  requesting shutdown. Cancelling the wait keeps completion owned by the
  caller; unexpected task termination returns an error. The consuming
  `wait()` still requests graceful shutdown, and forced shutdown includes the
  owner join in its deadline.
- **Explicit HTTP/1.1 Upgrade denial close (Plan 355).** A service can use
  `TunnelCapability::close_after_denial()` and return an ordinary final HTTP
  response; the runtime closes after completing that response, without
  accepting a tunnel or reusing the connection. Dropping the capability
  retains the ordinary HTTP denial behavior.
- **Standardized category-5 key establishment over TCP (Plan 353).**
  `eggnet-tls 0.2.8` adds RFC 10024 P384MLKEM1024 and
  TLS_AES_256_GCM_SHA384 strict TLS 1.3 constructors and validated
  snapshots. The Core `tls-pqc` adapter selects HTTP ALPN, and validated
  SNI reload pins the selected profile. Resumption and early data remain
  disabled. The minimum Rustls version is now 0.23.49; the Rust MSRV
  remains 1.89. The existing X25519MLKEM768 profile and ordinary
  ring-backed TLS/CLI/Python defaults remain unchanged. Conventional
  certificate authentication is unchanged; this is not full CNSA
  compliance, FIPS validation, category-5 signature authentication or
  category-5 QUIC/H3 qualification.
- **Independent application signatures (Plan 354).** `eggnet-sign 0.1.0`
  supplies opt-in ML-DSA-65/87 application-frame signing and explicit policy
  verification, separate from TLS, artifact format migration and trust
  lifecycle. It has no new classical signing API and does not enter any
  EggServe product graph.

## 0.5.4 — published 2026-12-30 (Plans 346–349)

Published on 2026-12-30 by Plan 349 from tag `v0.5.4`. The Rust line is
`server`/`static`/`h3`/`core 0.5.4`, `primitives`/`bin 0.2.6`,
`eggnet-tls 0.2.7`; the wheel is `0.5.4` with 13 files on 10 platform tags —
ten `cp311-abi3` wheels and the three `cp314-cp314t` free-threaded wheels,
with the GitHub README as the PyPI description byte for byte. `eggnet-tls
0.2.7` was published separately on 2026-12-29 from the corrected PR #26
source and was **not** republished with the product crates; every product
floor requires it. It supersedes the `0.5.3` line (`primitives`/`bin 0.2.5`,
`eggnet-tls 0.2.6`, wheel `0.5.3`), which stays resolvable.

- **The `0.5.4` patch line and `eggnet-tls 0.2.7` (Plan 349).** The version
  line moves to `eggserve-server`/`static`/`h3`/`core 0.5.4`,
  `eggserve-primitives`/`bin 0.2.6`, and the `eggserve 0.5.4` wheel; every
  product floor states `eggnet-tls = "0.2.7"`. The corrected leaf
  `eggnet-tls 0.2.7` was published to crates.io on 2026-12-29 from the
  merged Plan 348 source (PR #26), so strict reload results are returned
  rather than ignored during rotation; its checksum is
  `c85f4412835948f2cbead10e8934f59a358d653dc64461e98c012b6cb3e42ac6`. The
  product line carries Plans 346–348: the opt-in static eepsite origin, the
  experimental strict hybrid TCP/H3 adapters, and the strict reload fix.
  This is a patch line: no public API, capability, feature-gate, or
  support-tier change; H3 remains experimental and ordinary TLS, CLI, and
  Python defaults are unchanged.

- **eggnet-tls 0.2.7 (published 2026-12-29).** Adds an
  optional AWS-LC hybrid key-exchange policy, strict TLS 1.3 constructors and
  validated strict SNI reload. Legacy ring-backed defaults are unchanged.
  Hybrid key exchange does not imply post-quantum certificate authentication,
  FIPS validation, or CNSA 2.0 compliance.

- **Experimental Rust hybrid transport adapters (Plan 347).** Explicit
  strict TCP TLS, validated SNI reload and direct H3/QUIC configuration
  use the shared TLS policy; H3 remains experimental and single-identity.
  Validated strict certificate rotations now propagate the actual swap
  result; raw or classical replacements of a strict handle are rejected.
  Ordinary TLS, CLI and Python defaults are unchanged.

- **Opt-in static eepsite origin (Plan 346).** The Rust minimal-fingerprint
  policy now suppresses `Date`; standard defaults are unchanged.
  `StaticEepsite` pairs it with confined static serving without a TCP listener
  and adds an offline HTTP/1 wire privacy regression gate.

## 0.5.3 — published 2026-12-10 (Plans 343–345)

Published on 2026-12-10 by Plan 345 from tag `v0.5.3`. The Rust line is
`server`/`static`/`h3`/`core 0.5.3`, `primitives`/`bin 0.2.5`,
`eggnet-tls 0.2.6`; the wheel is `0.5.3` with 13 files on 10 platform tags —
ten `cp311-abi3` wheels and the three `cp314-cp314t` free-threaded wheels,
with the GitHub README as the PyPI description byte for byte. `eggnet-tls`
was **not** republished on this line: the root `[workspace.package] version`
is its leaf line and the only inheritor of that table, and the published
`0.2.6` already carries the Milestone 324 bounded identity-PEM read. It
supersedes the `0.5.2` line (`primitives`/`bin 0.2.4`, wheel `0.5.2`), which
stays resolvable.

- **Dependency review and compatible dependency refresh (Plan 344).** A
  maintainer-requested review of every dependency before the next release
  line found that **none needs updating for safety or correctness**: no
  advisory attaches to either side of any available transition (OSV), no
  release is yanked, the first-party crates' published versions equal the
  versions this tree declares, and every candidate's published
  `rust_version` is `1.85`, at or below the MSRV `1.89`. The three
  maintained lockfiles were nevertheless refreshed with plain `cargo update`
  — four packages in the workspace closure (`cpufeatures 0.3.1 -> 0.3.2`,
  `hybrid-array 0.4.15 -> 0.4.16`, `hyper-util 0.1.21 -> 0.1.22`,
  `rand 0.10.4 -> 0.10.5`) and `hyper-util 0.1.21 -> 0.1.22` in the wheel
  and fuzz closures — because every affected requirement is a caret range, so
  consumers resolve `hyper-util 0.1.22` regardless, and the tested closure
  must match the resolved one. Shared package identities stay aligned across
  all three lockfiles, the `rustls 0.23.46` floor and MSRV 1.89 are intact,
  and no manifest requirement, product version, public API, capability,
  behavior, or support tier changed. No publication and no version bump.

- **Corrective release procedure, packaging parity, and dependency floors
  (Plan 343).** The five procedure and hygiene findings Milestone 342's
  readiness review left open are discharged. The release procedure now
  names the `publish_target: none` rehearsal, the free-threaded
  contention soak bound to the **publication** run's aggregate — so a
  contention record names the bytes a consumer installs — and the
  ancestor-of-main dispatch gate, which the release workflow's `preflight`
  job now asserts mechanically before any build. The stale CPython 3.15
  prerelease workaround is removed (final 3.15 resolves without it) and
  the workflow guard now fails if the flag returns. Every `eggserve-h3`
  requirement states the h3 crate's published `0.5.2`, guarded by a new
  topology rule. The wheel's PyPI description is now the GitHub README,
  byte for byte, gated by the release preflight. No publication, no
  version bump, and no product-surface change; the description and the
  corrected h3 floor ship with the next release line.

- **The `0.5.3` patch line (Plan 345).** The version line moves to
  `eggserve-server`/`static`/`h3`/`core 0.5.3`,
  `eggserve-primitives`/`bin 0.2.5`, and the `eggserve 0.5.3` wheel;
  `eggnet-tls` stays at `0.2.6` and is **not** republished, because the root
  `[workspace.package] version` is the TLS substrate's leaf line and the only
  inheritor of that table. Every intra-workspace floor states its
  dependency's published version, including the two optional `eggserve-h3`
  requirements that Plan 343 corrected. This line also carries the two
  consequences Milestone 343 left open by construction — the corrected
  `eggserve-h3` floor and the GitHub-README PyPI description — because
  published crate versions and published PyPI file metadata are immutable. It
  was published on 2026-12-10 against the dependency set Milestone 344
  reviewed. No public API, capability, feature-gate, or support-tier change.

## 0.5.2 — published 2026-12-09 (Plans 320–341)

Published on 2026-12-09 by Plan 342. The Rust line is `server`/`static`/`h3`/
`core 0.5.2`, `primitives`/`bin 0.2.4`, `eggnet-tls 0.2.6`; the wheel is
`0.5.2` with 13 files on 10 platform tags — ten `cp311-abi3` wheels and the
three `cp314-cp314t` free-threaded wheels, which the previous PyPI set
(`0.2.5`, ten `cp311-abi3` wheels) did not carry. It supersedes the
corrective `0.5.0` set plus `eggserve-static 0.5.1` and wheel `0.2.5`,
which remain resolvable.

This is a **patch** line: the stable `eggserve-core::primitives` surface, the
capability set, the feature gates, and the support tiers are unchanged.

- **PyPI version marches `eggserve-server` (Plan 339).** The wheel version is
  now `eggserve-server`'s `[package] version` (`0.5.2`) instead of the root
  `[workspace.package] version`. That table value is `eggnet-tls`'s leaf line —
  it is the only member that inherits it — so the release gate was pinning the
  distribution to the TLS substrate (`0.2.x`) while the product advanced to
  `0.5.x`. The metadata gate now reads the product crate and rejects drift in
  either direction, `--print-version` is the workflow's single version source
  (replacing a root-manifest grep), and `scripts/check-release-workflow.py`
  fails if the workflow stops using it. No leaf crate version changes, no
  published artifact is renumbered (PyPI carries no `0.2.6`, so the next
  publication moves `0.2.5` → `0.5.2`), and there is no runtime, HTTP, TLS, or
  Python API change.

- **Compatible dependency refresh (Plan 340).** The root, Python-wheel, and
  fuzz lockfiles resolve the newest semver-compatible set again: 26 updates
  in the workspace closure, 8 in the excluded Python closure, and 8 in the
  fuzz closure, including the direct `rustls 0.23.46 → 0.23.48`,
  `hyper 1.12.0 → 1.13.1`, `http 1.5.0 → 1.6.0`,
  `bytes 1.12.1 → 1.12.2`, and `serde 1.0.229 → 1.0.230`. Shared package
  identities stay aligned across the three lockfiles, the `rustls`
  `0.23.46` caret floor and MSRV 1.89 are intact, and every candidate's
  published `rust_version` is at or below the MSRV. `rustls 0.23.48`
  deprecates the *ring* default provider, so the two production sites and
  the fixtures that install the process default carry a scoped
  `#[allow(deprecated)]` and `docs/dependency-policy.md` states the rule.
  No manifest requirement, product version, public API, capability,
  behavior, or support tier changed, and no release or version bump is
  included.

- **Breaking dependency upgrades (Plan 341).** The four upgrades the earlier
  refresh deferred land as independently revertable packages:
  `pyo3 0.29.3 → 0.30.1` (production, the wheel bridge),
  `phf 0.11 → 0.14.0` (production, the single 55-entry `MIME_MAP` call
  site), `rcgen 0.13.2 → 0.14.12` (dev only, the TLS fixtures), and
  `tokio-tungstenite 0.26.2 → 0.30.0` (dev only, the tunnel-upgrade
  fixture). Three needed no source change; `rcgen 0.14` needed only
  `CertifiedKey::key_pair` → `signing_key`. The
  `#[pymodule(gil_used = false)]` declaration, `abi3-py311`, both wheel
  ABI families, and the byte-identical MIME behavior are preserved, the
  production dependency graph stays ring-only and WebSocket-free, and
  `generic-array` leaves the root closure. No dependency was added or
  removed, and no public API, capability, or support tier changed.

- **Free-threaded CPython 3.14t (Plans 333–334, 332; Stable).** The extension
  now states `#[pymodule(gil_used = false)]` explicitly and ships an additive
  `cp314-cp314t` wheel family on Linux x86_64 (glibc), macOS arm64, and
  Windows x86_64 only. The wheel matrix, release-set validator, release
  metadata gate, and release workflow understand the ABI-family dimension
  (13 required entries on 10 platform tags) and take interpreters from the
  matrix. A separate `python-free-threaded` CI lane builds and tests the
  wheel with `python3.14t`, and `test_free_threaded.py` covers parallel
  callbacks, serialized mode, concurrent stream producers, one-shot body and
  iterator contention, tunnel-receive contention, and restart. The tunnel
  receive path now reports `concurrent Tunnel.recv is not supported` instead
  of a misleading closed state. Milestones 331 and 337 then hardened the
  concurrency contracts the 2026-11-16 audit found: a concurrent `BodySource`
  read now raises a typed `body_in_use` error instead of returning empty
  bytes, the request-body bridge has one shared take/restore lease, the
  compatibility facade has a deterministic close/start race, `AsyncServer.track()`
  is loop-thread-only, and `ServerProcess` has one child with a deterministic
  stop and wait. Milestone 332 supplies the promotion evidence: per-target
  soak records that name the commit, the wheel filename and hash, the host,
  and the interpreter, with the GIL disabled before and after every run.
  The GIL `cp311-abi3` contract is unchanged;
  there is no Rust crate API, HTTP, TLS, or security behavior change, and no
  release is cut. The family is now **Stable**: the originating branch
  promoted it, Milestone 330 reversed that promotion because the soak
  records named no commit, wheel filename, or host and covered one platform,
  and Milestone 332 has now produced the provenance-complete per-target
  evidence that the reversal required.

- **Compatible dependency refresh (Plan 325).** The root, Python-wheel, and
  fuzz lockfiles now resolve the newest semver-compatible dependency set
  available at implementation time, with shared packages aligned. The pinned
  audit tools are `cargo-audit 0.23.0` and `cargo-deny 0.21.0`; the Python
  policy invocation follows cargo-deny's global `--config` option. No manifest
  requirement, public API, capability, behavior, or support tier changed, and
  no release or version bump is included.
- **Advisory floors (Plan 320).** The lockfiles resolve `quinn-proto 0.11.19`
  (RUSTSEC-2026-0523, -0524), `quinn-udp 0.5.16` (RUSTSEC-2026-0538),
  `rustix 1.1.6` (RUSTSEC-2026-0486), and `tokio 1.54.1`
  (RUSTSEC-2026-0386; the floor the guard asserts is `1.53.3`, raised by
  the later dependency refreshes). No dependency was added or removed and the H3
  protocol crates did not move. `scripts/check-advisory-floors.py` is a new
  offline guard (with `--self-test`) wired into `scripts/check-supply-chain.sh`
  and `scripts/verify.sh fast`. H3 remains experimental.
- **Forwarded-metadata trust (Plan 321).** `trusted_proxy.trust_unix` now
  applies only to runtime-owned Unix-domain listeners. A caller-owned peerless
  stream — including one driven with `ConnectionContext::for_unix()` through a
  public connection API — never inherits that trust, because the runtime did
  not accept its peer. TCP/TLS/QUIC peer policy, PROXY preambles, raw peers,
  canonical `Host`, and the request target are unchanged. This is a security
  correction for embedders that relied on the broader behavior; see the
  migration guide.
- **Bounded Python stream producers (Plan 322).** `Response.stream` producer
  threads observe receiver closure before every pull and in the empty-chunk
  branch, and each holds one admission permit for its lifetime. Capacity
  reuses `max_python_callbacks` (default 8) but is independent of the callback
  budget; exhaustion is a sanitized 503 before response start. A Python
  `__next__` that blocks indefinitely still cannot be interrupted.
- **Operator and repository hygiene (Plan 323).** `--public` documentation now
  matches the fail-safe CLI (it acknowledged a wildcard bind and did not
  change the address; Plan 326 later widened the requirement to any
  non-loopback address). `cargo audit` policy moved to `.cargo/audit.toml` (the
  dead root `audit.toml` is gone) and `deny.toml` remains the cargo-deny
  policy. `eggserve-core` no longer enables the unused `tokio/signal` feature in its
  production graph; the six core examples keep a dev-only signal feature.
  `.gitignore` gains credential patterns with a fixture negation. Release
  container images are digest-pinned and `docs/action-pinning.md` matches the
  actual action inventory. The corrupted `docs/threat-model.md` opening
  paragraph is restored. The macOS-only static canonicalization test now
  passes. The release `MANIFEST` is documented as integrity data, not signed
  provenance.
- **Runtime/TLS hardening (Plan 324).** `ServerBuilder` adopts each systemd
  descriptor at most once (a duplicate index or name fails before the fd is
  borrowed). Ambiguous request framing closes the connection in both
  pipelines. Identity certificate/key PEM input is bounded to 1 MiB before
  parsing, for in-memory and file-path loads. No TLS identity/trust/auth
  semantics changed.
- **Public-bind acknowledgment tightening (Plan 326).** Any resolved
  non-loopback address — wildcard, LAN, or routable — now requires `--public`
  on the CLI and `public=True` through the Python lowlevel surface. The flag
  remains acknowledgment-only: it does not select or change the bind address,
  and `--public` alone still binds loopback.
- **TLS configuration is provider-deterministic (Plan 327).** `eggnet-tls` and
  the H3 QUIC assembler build every rustls configuration with the ring
  provider explicitly instead of the process default. A consumer graph that
  also enables `aws-lc-rs` no longer panics on a valid certificate pair, and
  the Python wheel no longer installs a process-global provider as a
  workaround.
- **TLS ALPN is validated against the runtime (Plan 327).** A static
  configuration that advertises `h2` while HTTP/2 is disabled (or the build
  lacks the `http2` feature) is rejected at build/start instead of completing
  the handshake and dropping the connection. Plan 328 extends the same check
  to the reload swap.
- **`--header-timeout` now bounds TLS handshakes (Plan 327).** The CLI maps the
  flag to both `header_read_timeout` and `tls_handshake_timeout`, matching the
  published security policy instead of leaving the handshake at a fixed 10s.
- **The SNI identity ceiling is order-independent (Plan 327).** The optional
  default identity no longer counts toward `MAX_TLS_IDENTITIES`, so 64 named
  identities are accepted whether the default is configured first or last.
- **H3 QUIC bounds are validated and typed (Plan 327).** Out-of-range receive
  windows and idle timeouts are rejected by `Http3Config::validate` with the
  field named, and transport configuration failures no longer surface as
  `invalid private key`.
- **Reload ALPN coherence is enforced at the swap (Plan 328).**
  `ServerHandle::replace_tls_config` / `replace_tls_server_config` reject an
  `h2`-advertising snapshot when the runtime cannot serve HTTP/2, before it
  becomes live, so the previous identity stays in service instead of every h2
  client completing a handshake and being dropped.
- **H3 local send ceilings are bounded (Plan 329).** `Http3Config::validate`
  now bounds `send_window` — quinn's per-connection retained-write memory
  cap — and `max_send_buf_size` to `1..=u32::MAX`, matching
  `http2.max_send_buf_size`. The QUIC VarInt ceiling (`2^62-1`) still applies
  to the wire-encoded receive windows and idle timeout, so the two classes of
  bound stay separate. This closes the low finding recorded in the 327
  closure. Defaults (4 MiB and 256 KiB), field types, and the CLI/Python
  surfaces are unchanged; H3 remains experimental.
- **Advisory remediation and patch-line release preparation (Plan 338).**
  The 2026-12-06 `serde_json` advisories (RUSTSEC-2026-0659, -0649, -0650)
  are fixed in the distributed lockfile closure by resolving `serde_json`
  `1.0.157` instead of `1.0.154`, and the yanked `pin-project-lite` `0.2.17`
  is refreshed to `0.2.19` in all three lockfiles. `serde_json` reaches only
  the dev-dependency closure, so no source, API, or runtime behavior changes.
  The patch line above is applied to the manifests, and the dependent crates
  now require `eggnet-tls = "0.2.6"` so the published `0.2.0` — which
  predates the bounded identity-PEM read — can never be silently resolved.
  Nothing is published, tagged, or released by this change.

## 0.5.1 — `eggserve-static` patch (published 2026-10-23)

The `eggserve-static` crate is republished on its own line. The rest of the
`0.5.0` crates are unchanged and stay at `0.5.0`; no Python wheel release is
included.

- **Windows directory-buffer decoding.** The NT `FILE_ID_BOTH_DIR_INFO`
  layout now has one authority. A hand-rolled FFI struct that had every
  field offset wrong is gone, and the Windows FFI reads the record through
  the same shared offsets the platform-neutral parser uses. The
  file-identity read now returns the stable `FileId` — it previously
  returned the low half of the creation timestamp, which is not stable
  across renames — and the record buffer is sized from the shared header
  constant, so a long-enough name no longer fails the read.
- **Entry budget.** `parse_directory_buffer` with a budget of `0` now
  returns an empty listing, as its documented contract states. It
  previously returned one entry. Every other budget is unchanged.
- **Parser robustness.** The file-name range arithmetic is checked rather
  than computed with an unchecked addition, so a hostile length cannot wrap
  the index on a 32-bit target.
- **Windows qualification.** The Windows-only filesystem code is now
  *exercised* by hosted CI rather than only compiled there, and the NT
  information class the enumeration path depends on is pinned against a
  live kernel.

No public API is removed, renamed, or made private, and no safe default
changes. Published 2026-10-23 as `eggserve-static 0.5.1` only. The exact
checksum, the registry-only consumer proof, and the hosted CI evidence are
in
[the Plan 319 closure evidence](plans/closure/cli-ops-observability/319-static-0-5-1-patch-release-and-doc-sweep.md).

## 0.5.0 — published 2026-10-22

The 0.4.0 line shipped on 2026-09-25 without the defect batch that landed
in the repository immediately afterwards. This line publishes that batch.
It is a **minor** bump of the Rust line because the compatibility
`RuntimeConfig` gains four public fields (source-incompatible for
exhaustive struct literals — the Plan 285 class) and because the batch
changes observable behavior for several request paths.

- **Conditional requests.** `If-Match: *` now requires an ETag
  (RFC 9110 §13.1.1); `If-Modified-Since` is no longer evaluated through
  the date branch when the ETag is suppressed; an unsatisfiable `Range`
  combined with a failed `If-Range` serves `200` full
  (RFC 9110 §13.1.5); `If-Range` with a date uses `<=`; a wildcard `304`
  keeps `Last-Modified`; a second `Range` header joins into
  `MultipleRanges` and serves `200` full (RFC 9110 §5.2); the range unit
  is matched case-insensitively.
- **Header combining.** `Range`, `If-Range`, and date headers use
  first-wins; only `If-Match` and `If-None-Match` comma-join. A second
  `Range` no longer silently overrides the first.
- **Framing and strictness.** A non-numeric `Content-Length` is a `400`
  framing error; the parse is strict `1*DIGIT` (also for `TRACE`); an
  unknown-length stream rejects any declared `Content-Length` and
  duplicates; `Http1Upgrade` requires a protocol (a bare `101` is
  rejected); an opaque `Expect` is `417`; every `Expect` value is
  inspected, not just the first.
- **Error representation.** A `499` collapses to `500` on the
  `ServiceError` wire path; a `HEAD` error response carries the `GET`
  length; a `HEAD`-only `EmptyWithLength` collapses to `Empty` on non-`HEAD`
  so framing and bytes agree; `PrematureEof`/`LengthMismatch` map to
  `IncompleteError`, a transport error is sanitized, and `PathRejected`
  maps to `PermissionError`.
- **Fail-closed negotiation.** `version_to_http` and `from_state` return
  `Result` instead of panicking or silently downgrading a future HTTP
  version.
- **Confinement and durability.** Child path resolution inherits the
  confined backslash policy; fd-relative resolution re-applies the
  platform component checks; a buffer-export failure fails the stream
  instead of truncating it silently; a listener/address pair is carried as
  one value so it cannot be mispaired into a panic; shutdown drain is
  bounded by `graceful_shutdown_timeout`.
- **Host authority.** The Tower adapter requires the authority to agree
  with a mutated `Host`.
- **Python facade.** The synchronous callback permit keeps its documented
  queue-behind-permit contract (the fail-fast shed belongs to the
  separate async task limit); conditional/range lookups are
  case-insensitive; stream chunks are split at 64 KiB against a
  byte-bounded channel; empty header values are accepted and
  `Content-Length` parsing is trimmed.
- **Single authorities (no observable change).** The runtime error
  representation now has one authority in `eggserve-primitives` instead of
  two parallel builders. The HTTP/3 `Alt-Svc` advertisement is single
  sourced in `eggserve-primitives` (additive public API) instead of being
  duplicated in the compatibility path and the H3 adapter. The Plan 253
  connection-overlap ledger is corrected and machine-checked by a drift
  bound.
- **Compatibility configuration.** The compatibility `RuntimeConfig` now
  carries `http1_request_target_mode`, `policy_ownership`,
  `admission_ownership`, and `runtime_rejection_presenter` instead of
  hardcoding the direct crate's defaults. **The defaults are unchanged**,
  so an unconfigured deployment behaves exactly as before; the knobs are
  reachable only from Rust. Adding public fields to `RuntimeConfig` is
  source-incompatible for exhaustive struct literals — see the migration
  guide.

Prepared as `eggserve-primitives 0.2.3`, `eggserve-server`/
`eggserve-static`/`eggserve-h3`/`eggserve-core 0.5.0`, `eggserve-bin 0.2.3`,
wheel `eggserve 0.2.5`. H2/H3 tiers, TLS, static confinement defaults, and
every safe default are unchanged. `eggnet-tls` is not republished (its
published `0.2.0` content still matches the local tree).

## 0.4.0 — published 2026-09-25 (superseded by 0.5.0)

- Published the Rust line as `eggserve-primitives 0.2.2`,
  `eggserve-server`/`eggserve-static`/`eggserve-h3`/`eggserve-core 0.4.0`,
  `eggserve-bin 0.2.2`, and the wheel as `eggserve 0.2.4`. The minor bump
  carries the Plan 296 WP-A feature edge: the `tower` feature no longer
  activates `tower-layer` (the adapter drives `Tower` services but never
  implements the `Layer` contract, so downstream `Layer` authors depend on
  `tower-layer` directly).
- **This published artifact predates the corrective batch.** The `v0.4.0`
  tag points at the bump commit; the B1–B89 defect fixes and the CI fix
  landed after it and are **not** in these crates. Consumers of
  `eggserve-* 0.4.0` are running with the conditional-request, header
  combining, framing-strictness, fail-closed-negotiation, confinement
  inheritance, and Python callback-permit defects enumerated under 0.5.0.
  Move to the 0.5.0 line.
- Publication evidence (per-crate checksums, the exact-SHA hosted CI run,
  registry-only consumer proofs, the tag, the GitHub Release, and the
  wheel set) is recorded in
  `plans/closure/direct-h1-runtime/300-release-0-4-0-publication.md`.

## 0.3.1 — published (Plans 288–291)

- Removed the EggServe hard validation maxima for H1 parser buffer size and
  header count; the 8192-byte Hyper minimum and positive field count remain,
  with defaults unchanged.
- Added direct-H1 ownership controls for the post-parse aggregate request
  header-byte ceiling and successful service-response Date/Server metadata.
  Runtime errors, response framing, and the stripped-header denylist remain
  runtime-owned. Registry-only qualification proves these APIs on the
  published artifact.

Published 2026-09-25 as `eggserve-server 0.3.1` only. The exact checksum,
registry consumers, and hosted CI evidence are in
`release/plan-291-direct-h1-boundary-ownership-publication-closure.md`.

## 0.3.0 — published

- Moved the optional HTTP interop and Tower adapter implementation to
  `eggserve-server` (Plans 276–277), where direct H1 consumers enable
  `http-interop` or `tower` without depending on `eggserve-core`,
  `eggserve-static`, or PHF. Historical core adapter paths remain
  compatibility re-exports. The direct H1 + Tower graph is proven free of
  `eggserve-static`/PHF by registry-only consumers.
- Added the opt-in forward-proxy absolute-form seam (Plans 278–279):
  `OriginOnly` default, static stays origin-only and rejects absolute-form.
- Added explicit external policy/admission ownership (Plans 280–281),
  the narrow `H1ConnectionPolicy` projection (Plan 282), and
  presentation-only typed runtime rejection (Plan 283). Secure defaults
  stay EggServe-owned; `0.3.0` is a minor bump because exhaustive
  `RuntimeConfig` literals and direct service/tunnel semaphore accessors
  are source-incompatible (Plan 285).
- Kept the direct opaque H1 tunnel transport (Plan 284 KEEP, evidence-gated).
- H2/H3 tiers, TLS, static confinement, and Python runtime behavior are
  unchanged. No Python wheel release is included.

Published 2026-09-24 as `eggserve-primitives 0.2.1`,
`eggserve-server`/`eggserve-static`/`eggserve-h3`/`eggserve-core 0.3.0`,
`eggserve-bin 0.2.1`; see [the Plan 286 closure evidence](release/plan-286-embedding-contract-publication-closure.md)
for timestamps, checksums, and the registry-only consumer proof.

## 0.2.3 — folded into 0.3.0, never published alone

- Moved the optional HTTP interop and Tower adapter implementation to
  `eggserve-server`, where direct H1 consumers can enable `http-interop` or
  `tower` without depending on `eggserve-core`, `eggserve-static`, or PHF.
- Kept the historical core adapter paths as compatibility re-exports and
  forwarded core's adapter features to the server. Core remains the
  compatibility/static umbrella and keeps its static-serving dependencies.
- No static-serving, H1 transport, lifecycle, H2/H3, TLS, or Python runtime
  behavior changed. The adapters remain experimental at their existing tier.
- Workspace and Python source metadata are synchronized at 0.2.3; no Python
  wheel release is included.

## 0.2.2 — published

- Repaired the optional `http-interop`/`tower` feature path with a core-owned
  `HttpRequestBody` adapter after the canonical `RequestBody` moved to the
  primitives crate and made the former external-trait/foreign-type
  implementation illegal.
- Preserved canonical `RequestBody` and direct H1 runtime contracts. Adapter
  and server APIs remain experimental; routine CI now covers the advertised
  adapter feature profiles and Axum 0.8 composition.
- Python runtime behavior is unchanged. This synchronized source version does
  not constitute a Python wheel release.

## 0.2.1 — published

- Added `eggserve-server::ServerHandle::into_parts()` with cloneable
  `ServerControl` and typed, cancellation-safe `ServerCompletion` supervision.
- Propagated top-level and escaping runtime-owned connection-task panic or
  cancellation through `ServerError::Terminal`; legacy `wait(self) -> ()`
  remains source-compatible.
- Made `Duration::ZERO` an explicit opt-out for the total connection lifetime.
  The 60-second default and independent timeout, admission, and shutdown
  protections remain unchanged. The existing Python `Server` timeout
  parameter maps zero to the same opt-out; its default is unchanged.
- Added a leaf-crate-only prebound-listener and supervised keep-alive fixture.
- Generalized layered crate package verification to derive release versions
  from Cargo metadata.

Published from implementation candidate
`466cf6301f20c7202f696c495e6eb8d5e74664be`. The registry-only consumer proof
resolves `eggserve-server 0.2.1` and passes the supervised keep-alive smoke;
see [the Plan 272 closure evidence](release/plan-272-downstream-embedding-qualification-closure.md).
