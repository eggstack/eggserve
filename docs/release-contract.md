# Release Contract

This document defines the exact product surface, behavioral guarantees, and compatibility commitments for eggserve's first public release. It is the normative reference for what eggserve ships, what is stable, what is experimental, and what is internal.

Published baseline: the 0.5.4 patch line was published on 2026-12-30 (Plan
349): `eggserve-server`/`eggserve-static`/`eggserve-h3`/`eggserve-core 0.5.4`,
`eggserve-primitives`/`eggserve-bin 0.2.6`, `eggnet-tls 0.2.7`, and wheel
`eggserve 0.5.4`. The neutral leaf `eggnet-tls 0.2.7` was published separately
on 2026-12-29 and was not republished with the product crates; it is
independently versioned, and every product floor requires `^0.2.7`. The
previous `0.5.3` line (`eggnet-tls 0.2.6`, published 2026-12-10) and earlier
versions remain resolvable. The wheel version follows `eggserve-server`, not
the root workspace version. Do not publish changed product source under
existing versions or describe the development source as a released artifact.

Proposed release candidate (not published): `eggserve-server`/`static`/
`h3`/`core 0.5.5`, `eggserve-primitives`/`bin 0.2.7`, and wheel
`eggserve 0.5.5`. The independent `eggnet-tls 0.2.8` leaf is the new
TCP TLS dependency floor and must precede publication of the product
crates. `eggnet-sign 0.1.0` is a separate unpublished leaf with no
product dependency edge. See [release process](release-process.md) and
[changelog](../CHANGELOG.md); the published baseline above is unchanged.

Stable Rust API changes follow the pre-1.0 rule in
[api-stability.md](api-stability.md): patch releases preserve source
compatibility; an intentional breaking change requires an explicit minor
transition, release notes, and migration guidance. The candidate source
is ahead of the published `0.5.4` patch tree. The `0.5.0` line, dated 2026-10-22, carries the post-`0.4.0`
fix batch; the outbound response-conversion
transition (Plan 171) shipped in the `0.2.0` line. It is not a patch-level
compatibility promise for `0.1.x`.

Request-body behavior is service-owned. The built-in static service rejects
body-bearing requests, while custom services may declare buffering or streaming
for the actual method. The runtime owns one server-wide file-stream admission
pool and closes incomplete streamed requests.

The Python wheel compatibility declaration is GIL-enabled CPython 3.11–3.15
with abi3 stable ABI (`>=3.11`, one `cp311-abi3` wheel per platform, proven
by a build-once/test-many ABI proof) on Linux, macOS, and Windows. A second,
additive family ships `cp314-cp314t` wheels for free-threaded CPython 3.14t
on Linux x86_64 (glibc), macOS arm64, and Windows x86_64 as **Stable**
(the family is built and qualified, and the published PyPI `0.5.4` set
carries the three `cp314-cp314t` wheels (as did `0.5.3`); the earlier PyPI
`0.2.5` set carried only the `cp311-abi3` family)
(Plan 333); it is built and smoked with a free-threaded interpreter and keeps
the extension's GIL-free declaration explicit. The wheels contain the
matching platform-native extension and its extension-backed CLI entry point.
PyPy, free-threaded CPython 3.13t/3.15t, `abi3t`, ARMv7, Windows arm64, and
musl free-threaded builds are not supported.

## Release Artifacts

| Artifact | Description | Distribution |
|----------|-------------|--------------|
| `eggserve` binary | CLI static file server | `cargo install` |
| `eggserve-core` crate | Rust compatibility/composition umbrella over the direct primitives, runtime, static-serving, TLS, and optional protocol adapters | crates.io (published `0.5.4`, Plan 349, 2026-12-30) |
| Python wheel `eggserve` | Python package containing the native extension, CLI entry point, and Rust primitives | PyPI (published `0.5.4`, thirteen wheels on ten platform tags — ten `cp311-abi3` and the three Stable `cp314-cp314t` wheels; the previous `0.2.5` set carried only the `cp311-abi3` family, because the wheel version now marches `eggserve-server`) |

The Python wheel's PyPI description is the repository README, byte for
byte: `crates/eggserve-python/README.md` is a copy of the root `README.md`,
and `scripts/check-python-release-metadata.py` fails the release preflight
if the two ever diverge (Plan 343). The published `eggserve 0.5.4` file
carries that full description — PyPI does not allow a released file's
metadata to be edited, so the earlier `0.5.2` set keeps the short
description; the `0.5.3` and `0.5.4` lines ship the README.

### Release manifest provenance

The aggregated release artifact set includes a `MANIFEST` produced by the
release workflow itself: source SHA, version, wheel-matrix digest, and one
SHA-256 digest per wheel. Those digests are **integrity-comparison data, not
independently signed provenance**: they are generated in the same workflow run
that uploads the wheels, so a compromise of that run could produce a matching
manifest. Do not treat the `MANIFEST` as an independent attestation. Adding
SLSA/provenance attestation is a separate milestone (it needs `id-token` and
`attestations` permissions plus verification steps); this contract only
records the limitation of the current manifest.

### Feature Gates

| Feature | Default | Enables |
|---------|---------|---------|
| (none) | Yes | Core server + primitives |
| `python-bindings-internal` | No | `ResolvedFile` extraction methods for Python bindings only |
| `tls-pqc` (core), `pqc` (neutral TLS and direct H3) | No | Experimental explicit hybrid exchange APIs. The published `0.5.4`/`eggnet-tls 0.2.7` strict profile requires TLS 1.3 X25519MLKEM768; the unpublished `0.5.5`/`eggnet-tls 0.2.8` candidate adds the TCP P384MLKEM1024/AES-256-GCM/SHA-384 profile. No resumption or early data on strict profiles; ordinary TLS, CLI/Python defaults, H3 tier and certificate authentication unchanged. No category-5 QUIC or full CNSA claim. See [TLS](tls.md). |
| `http2` | No | Experimental bounded native Rust HTTP/2 runtime; Plans 186, 190, and 191 close qualification at the experimental tier (191 adds two-family interop, h2spec classification, and flow-control/load evidence; browser/platform evidence, trailer-scope determinism, and safe stream-reset/wire-progress remain open); not enabled by the Python compatibility facade |
| `http3` | No | Experimental bounded native Rust HTTP/3/QUIC runtime; Plans 188, 190, 192, 193, 194, 195, and 213 close at the experimental tier — Plan 213 isolates the direct H3/QUIC package boundary and records deterministic, manual, and blocked qualification evidence; Plan 192 is `BLOCKED` on the latest released stack (`h3` 0.0.8 / `h3-quinn` 0.0.10 / Quinn 0.11.11) with upstream `hyperium/h3#338` unfixed and the `#262` stream-drop remainder open, plus incomplete independent-client, adversarial-wire, and cross-platform runtime evidence; Plan 193 (2026-09-10) closed at preflight without entering promotion qualification (unmet Plan 192 prerequisite) after re-checking the unchanged candidate and inventorying missing evidence; Plan 194 bounds the H3 response-producer wait with an absolute no-progress deadline (empty chunks are not progress) without changing the tier; Plan 195 correctively qualifies that bound (shutdown-race and observability regressions) without changing the tier; not enabled by the Python compatibility facade |

## Runtime Service Boundary (Experimental)

**Stability**: All `server` module types are **experimental**. The interface may change in any release.

The `server` module provides a reusable, transport-owning HTTP runtime for embedding. It owns the TCP accept loop, connection management, optional TLS (feature-gated), and HTTP/1 connection handling by default. With the experimental `http2` feature, native Rust callers may also use bounded H2 prior knowledge and TLS ALPN through the same canonical service pipeline. Downstream projects implement the `Service` trait and provide it to `Server`; the runtime handles transport concerns. Plans 186, 190, and 191 close H2 qualification as experimental; see the [promotion-attempt record](../release/plan-191-http2-supported-tier-qualification.md) for the current evidence boundary.

### Exposed Types

| Type | Description |
|------|-------------|
| `Server` | Main entry point; creates via `Server::builder()` |
| `ServerBuilder` | Configured builder for `Server`; supports `.bind()`, `.from_listener()` / `.from_std_listener()`, Unix `.from_unix_listener()` / `.from_std_unix_listener()`, systemd `.from_systemd_index()` / `.from_systemd_name()`, and H3 `.http3_socket()` for existing listeners |
| `ServerHandle` | Control handle: `local_addr()` (panics on Unix-only servers; prefer `tcp_local_addr()`/`endpoints()` there), `shutdown()`, `wait()`, `ready()`, `force_shutdown()`, `state()` |
| `RuntimeConfig` | Transport-level configuration (bind, limits, timeouts, body ceiling, optional TLS) |
| `Service` trait | Receives `Request` (envelope: `RequestHead` + `RequestBody` + `ConnectionInfo` + `RequestLifecycle`), returns `Result<Response, ServiceError>` |
| `service_fn` | Create a `Service` from a closure |
| `StaticService` | Hardened static file service implementing `Service` |
| `ServiceError` | Per-request errors: Internal, Rejected, Panic, Timeout |
| `ServerError` | Startup/lifecycle errors: Bind, Config, AlreadyStarted, NotStarted, Accept, TlsSetup, Transport, ShutdownTimeout, Startup, Terminal |
| `LifecycleState` | Lifecycle state machine: Created → Starting → Running → Draining → Stopped/Failed |
| `ShutdownResult` | Returned by shutdown operations, carries final `LifecycleState` |

### Guarantees

- Canonical `Request` envelope (containing `RequestHead`, `RequestBody`, `ConnectionInfo`, `RequestLifecycle`) is passed to services
- Canonical `Response` is returned by services; the runtime normalizes and sends it
- Hop-by-hop header stripping and content-length computation are runtime-owned
- Handler panics are caught at the tokio task boundary and map to `ServiceError::Panic`
- Handler timeouts map to `ServiceError::Timeout`
- Filesystem policy (symlinks, dotfiles, listing) belongs to the service, not the runtime
- `StaticService` provides all the security properties of the built-in static handler
- Lifecycle state transitions are race-safe: `shutdown()` and `force_shutdown()` are idempotent
- No permit leakage: all connection semaphore permits are released on connection drop or shutdown
- `ready()` resolves once the server is accepting connections (no false positives)

### Lifecycle guarantees

- Lifecycle state transitions are race-safe (atomic CAS)
- State transitions: `Created → Starting → Running → Draining → Stopped`, with `Created → Failed` and `Starting → Failed` on errors
- Double-start returns `ServerError::AlreadyStarted`
- Shutdown before start is a no-op
- Multiple shutdown calls are idempotent
- Dropping `ServerHandle` triggers graceful shutdown
- `ready().await` returns immediately if already running
- `ready().await` returns error if server failed during startup
- `force_shutdown(deadline)` returns `ShutdownResult::Forced` on deadline exceeded

### Request Body Primitives (Experimental)

**Stability**: All request body types are **experimental**. The interface may change in any release.

  **Framing strictness**: a lone `Content-Length` alongside `Transfer-Encoding` is discarded by Hyper 1.11 during parsing (`Transfer-Encoding` wins per RFC 9112 §6.1) and reaches the service as chunked framing. Duplicate Content-Length values are rejected with 400 at the HTTP/1 wire level before service invocation. This behavior applies uniformly to both built-in static service and custom services.

| Type | Description |
|------|-------------|
| `RequestBodyPolicy` | Body acceptance policy: `Reject`, `Buffer { max_bytes }`, `Stream { max_bytes }` |
| `RequestBody` | One-shot, bounded request body with `read_all` and streaming (shares lifecycle; Active→Complete/Abandoned/Failed) |
| `BodyState` | Body consumption state machine: Unread, Streaming, Complete, Error |
| `RequestLifecycle` | Cloneable disconnect/cancel observer; `RequestCancellationReason` (4 variants, first wins) |
| `RequestBodyError` | Typed body error taxonomy (policy, limit, timeout, disconnect, consumption state) |
| `Request` | Canonical request envelope: `RequestHead` + `RequestBody` + `ConnectionInfo` + `RequestLifecycle` (`lifecycle()`, `into_parts_with_lifecycle()` additive) |
| `Service::call(Request)` | Service trait now accepts `Request` instead of `RequestHead` |
| `RuntimeConfig::max_request_body_bytes` | Hard body size ceiling (default 0) |
| `Service::request_body_policy(&RequestHead)` | Service-declared body policy, bounded by the runtime ceiling |
| `IncompleteBodyPolicy` | Public marker for the close-on-incomplete-body behavior; no runtime configuration field |

Body acceptance plumbing (Hyper Incoming → RequestBody) is implemented in the
connection pipeline. The runtime default remains body rejection, while custom
services may opt into bounded buffering or streaming under the configured hard
ceiling.

### Python Body Parity (Milestone 4C)

**Stability**: All Python request body types are **experimental**. The interface may change in any release.

The Python body surface projects the Rust `RequestBody` contract through PyO3:

| Python Type | Description |
|-------------|-------------|
| `RequestBody` | One-shot, bounded request body; `read()` returns `bytes`, `iter_chunks()` yields `bytes` chunks |
| `BodyChunkIterator` | Synchronous iterator over body chunks |
| `RequestBodyError` | Base body error (child of `EggserveError`) |
| `RequestBodyRejectedError` | Body rejected by policy |
| `RequestBodyTooLargeError` | Body exceeds byte limit |
| `RequestBodyTimeoutError` | Body read timed out |
| `RequestBodyDisconnectedError` | Client disconnected during body read |
| `RequestBodyIncompleteError` | Body incomplete |
| `RequestBodyConsumedError` | Body already consumed (one-shot enforcement) |
| `RequestBodyCancelledError` | Body consumption cancelled |

Key properties:
- Default body policy is `reject` (backward-compatible with Milestone 3).
- `read()` and `iter_chunks()` are mutually exclusive; mixing raises `RequestBodyConsumedError`.
- All byte limits and timeouts are enforced by the Rust runtime, not Python.
- Python methods detach from the interpreter during Rust-owned I/O waits.
  On a GIL-enabled build that releases the GIL so other Python threads can
  run; on a free-threaded build there is no GIL, and the detachment is a
  thread-state operation instead.
- Static service remains bodyless (`RequestBodyPolicy::Reject`).
- Callback timeout does not cancel arbitrary Python code; timed-out callbacks still count against concurrency until they return.

## Structured Logging

**Stability**: The `ops` module is **experimental**. Event schema and counter semantics may evolve.

- **Event schema version**: 1. All emitted events include `schema_version: 1`.
- **JSON Lines format**: Each event is one valid JSON object per line on stderr. No array wrapping, no trailing commas.
- **Text sanitization**: Control characters, bidi controls, and escape sequences are stripped from text output. Long fields are truncated.
- **Counter semantics**: `OpsCounters` uses atomic increments with relaxed ordering. Counter values are approximate under concurrent access (no snapshot consistency guarantee).
- **Correlation ID uniqueness**: Connection IDs are unique per-process 64-bit identifiers. Request sequence numbers are monotonically increasing within a connection.

## Supported Protocol

- **Default/Python wire contract** — HTTP/1.1 only. The separate experimental
  Rust `http2` feature adds bounded native H2 but is not enabled by default and
  is not a release-support declaration; HTTP/3 is likewise experimental and
  not enabled by the Python compatibility facade.
- **Read-only methods**: GET and HEAD. All other methods return 405.
- **Request target**: origin-form only (`/path?query`). Authority-form and absolute-form are rejected.
- **Static request bodies**: the built-in static service rejects body-bearing
  requests before method dispatch. Custom services may accept bodies through
  their declared policy; TRACE content remains rejected globally.
- **Conditional requests**: `If-None-Match`, `If-Modified-Since`, `If-Range` are supported.
- **Range requests**: `Range` header with single byte ranges. Multi-range returns the full response.
- **HEAD parity**: HEAD responses include the same headers as GET with an empty body.

## Wire-level framing rules

These rules are enforced at the raw HTTP/1.1 socket boundary and are regression-tested in `crates/eggserve-core/tests/http_wire_correctness.rs`.

### Request rejection rules (eggserve policy)

- Non-GET/HEAD methods → 405 with `Allow: GET, HEAD`.
- Absolute-form (`http://host/path`) → 400.
- Authority-form (`host:port`), asterisk-form (`*`) → 405 (method check fires before target-form check).
- Empty or missing path → 400.
- Paths containing NUL bytes, backslashes, or encoded separators (`%2f`, `%5c`) → 400.
- Path traversal beyond root (`/../`) → 400 or 403 (path confinement denial).
- Percent-encoded dot-dot traversal (`%2e%2e`, `%252e%252e`) → 400 or 403.
- Root path (`/`) with directory listing disabled → 403.
- Semicolons in paths are literal characters (not path separators) → 404 if no matching file.
- Positive content on the static service → 413.
- Invalid `Content-Length` (non-numeric, negative, overflow) → 400 or connection close.
- `Transfer-Encoding` on the static service → 413 (body policy rejects any signaled body).
- Both `Content-Length` and `Transfer-Encoding` present → lone `Content-Length` discarded by Hyper 1.11 (`Transfer-Encoding` wins); static service answers 413 via body policy.
- Duplicate `Content-Length` with conflicting values → 400.
- Duplicate `Content-Length` with identical values → treated as single `Content-Length`.
- Comma-joined `Content-Length` values (e.g. `Content-Length: 0, 10`) → 400.
- Request body bytes present without framing headers → connection closed (premature EOF).
- Truncated body mid-stream → connection closed, no response sent.
- Malformed chunk encoding → 400 or connection close.
- Body limit exceeded mid-stream → 413 or connection close.
- Body read timeout → 408 or connection close.

### Parser-level behavior (hyper)

These behaviors are determined by hyper's HTTP/1.1 parser, not eggserve policy:

- HTTP/1.0 requests are accepted (hyper accepts any `HTTP/x.y` version line).
- Bare LF (without CR) in header values is accepted by hyper's parser.
- CR+LF in header values is parsed as a header separator by hyper, resulting in two separate headers.
- Malformed header names or values that hyper cannot parse result in connection closure.
- Requests with invalid byte sequences in header names result in connection closure.

### Response guarantees (wire-tested)

- `Accept-Ranges: bytes` present on all file responses (200, 206, 416).
- `Content-Length` matches actual body bytes for all responses.
- HEAD responses include all headers but suppress body transfer.
- 304 responses include `ETag` and `Last-Modified` (when available), no body.
- 416 responses include `Content-Range: bytes */TOTAL` and `Content-Length: 0`.
- `X-Content-Type-Options: nosniff` present on all file responses.
- 405 responses include `Allow: GET, HEAD`.

## Behavioral Guarantees

### Safe Defaults (enforced at library level)

- Loopback bind (`127.0.0.1`) by default; any non-loopback bind requires `--public`
  acknowledgment (the flag does not change the bind address)
- Symlinks denied unless `--follow-symlinks` is passed
- Dotfiles denied unless `--allow-dotfiles` is passed
- Directory listing disabled unless `--directory-listing` is passed
- Unknown MIME types served as `application/octet-stream`
- Malformed request targets rejected

### Path Confinement

- No file is served outside the configured root directory.
- Path traversal, NUL bytes, ambiguous separators, Windows prefixes, reserved names, and ADS syntax are rejected.
- On Unix with safe defaults (symlinks denied): descriptor-relative traversal via `statat(AT_SYMLINK_NOFOLLOW)` + `openat(O_NOFOLLOW)`. A symlink swapped between check and open is refused rather than followed.
- With `--follow-symlinks`: component-wise `symlink_metadata` checks. Weaker than descriptor-relative; explicitly outside the hardening guarantee.
- On Windows: parser-level checks plus handle-relative child resolution and directory enumeration. `ResolvedDirectory` retains an owned handle for child resolution; `RootGuard::resolve_child` uses handle-relative traversal. Directory enumeration uses `NtQueryDirectoryFile` on the retained handle. Windows remains trusted/local-content only because two open-descendant root-rename cases are rejected by NTFS path-rename semantics; see `docs/toolchain-support.md`.

### Resource Limits

| Limit | Default | Enforcement |
|-------|---------|-------------|
| Concurrent connections | 64 | Tokio semaphore |
| Concurrent file streams | 32 | Tokio semaphore |
| Request body size | 0 (rejected) | Header validation |
| Header read timeout | 10s | `tokio::time::timeout` |
| Connection total timeout | 60s | `tokio::time::timeout` |
| Graceful shutdown | 10s | Drain after SIGTERM |
| Stream chunk size | 128 KiB | `Limits::stream_chunk_size` (64 B–1 MiB), selected by Plan 229 |
| Directory listing entries | 4096 | `Limits::max_listing_entries` |
| Directory listing response | 1 MiB | `Limits::max_listing_response_bytes` |

### Callback Server (Python `Server` with handler)

- Handler receives a `Request` object and must return a `Response` object.
- Coroutine handlers (functions returning a coroutine object) are rejected with a 500 response.
- Invalid return types produce a generic 500 Internal Server Error.
- Invalid status codes (outside 100–599, non-three-digit) produce 500.
- Invalid header names (empty) or values (containing NUL, CR, LF) produce 500.
- Handler exceptions produce 500 without leaking tracebacks.
- Handler timeout (`handler_timeout_secs`, default 30s): Python callbacks use the actual Rust runtime's handler timeout mechanism. The timeout is enforced at the transport level by the Rust server, not by a Python-side timer.
- Callback concurrency is bounded (default: 8 concurrent handler calls).
- File-backed responses retain their Rust-owned file capability and stream without copying the file through Python memory.
- HEAD requests still invoke the handler, but the runtime suppresses the body before acquiring file-stream resources.
- Graceful shutdown deadline (`graceful_shutdown_timeout_secs`, default 10s) controls drain time.

## Canonical HTTP Request Types

**Stability**: All canonical request types are **stable** and covered by the
conformance corpus.

The canonical request types provide transport-independent, Hyper-independent value types for inspecting HTTP requests. They are defined in `eggserve_core::primitives` and projected to Python through `eggserve._native`.

### Rust Types

| Type | Module | Description |
|------|--------|-------------|
| `Method` | `primitives::method` | Validated HTTP method (standard + extension). Case-sensitive. |
| `HttpVersion` | `primitives::version` | Non-exhaustive HTTP/1.0, HTTP/1.1, HTTP/2, and HTTP/3 metadata; default/Python listeners are H1-only, while experimental Rust `http2` and `http3` features enable bounded H2 and H3 respectively. |
| `HeaderBlock` | `primitives::header_block` | Ordered, duplicate-preserving header collection. |
| `HeaderName` | `primitives::header_block` | Validated header name (RFC 9110 token). |
| `HeaderValue` | `primitives::header_block` | Validated header value (no CR/LF/NUL). |
| `RequestTarget` | `primitives::request_target` | Validated origin-form target (path + query). |
| `RequestHead` | `primitives::request_head` | Canonical request head: method, target, version, headers. |
| `ConnectionInfo` | `primitives::connection_info` | Transport metadata: local/remote addrs, scheme, TLS. |

**Conversion**: `RequestHead::try_from_hyper()` converts a `hyper::Request<B>` into a canonical `RequestHead`. The conversion is fallible and typed — malformed or unsupported input is rejected before handlers. The resulting `RequestHead` contains no Hyper types.

**Legacy**: `ReadOnlyMethod` (GET/HEAD only) remains stable for existing consumers. `Method` is the canonical type for new code.

### Python Types

| Type | Module | Description |
|------|--------|-------------|
| `Method` | `eggserve._native` | Canonical HTTP method. Frozen. |
| `HttpVersion` | `eggserve._native` | Canonical HTTP version. Frozen. |
| `HeaderBlock` | `eggserve._native` | Duplicate-preserving headers. Frozen. |
| `ConnectionInfo` | `eggserve._native` | Transport metadata. Frozen. |
| `CanonicalRequest` | `eggserve._native` | Canonical request head. Frozen. |

**Functions**: `parse_method(value)`, `parse_http_version(value)` — standalone constructors with typed errors.

**Exceptions**: `MethodError`, `HttpVersionError`, `HeaderError`, `DuplicateHeaderError` — child classes of `EggserveError`.

## Canonical Response Types

**Stability**: All canonical response types are **stable** and covered by the
conformance corpus.

The canonical response types provide transport-independent, Hyper-independent value types for constructing HTTP responses. They are defined in `eggserve_core::primitives::canonical` and enforce response normalization rules at construction and before transport conversion.

### Rust Types

| Type | Module | Description |
|------|--------|-------------|
| `StatusCode` | `primitives::canonical` | Validated HTTP status code (100–599, three-digit only). |
| `ResponseHead` | `primitives::canonical` | Status + validated `HeaderBlock`. |
| `ResponseBody` | `primitives::canonical` | Body representation: `Empty`, `Bytes`, `File`, `Stream`, and `EmptyWithLength`. |
| `Response` | `primitives::canonical` | Complete response: head + body. One-shot consumption. |
| `ResponseBuilder` | `primitives::canonical` | Validated builder for `Response`. |
| `NormalizeRequest` | `primitives::canonical` | Context for response normalization. |
| `ResponseConstructionError` | `primitives::canonical` | Error taxonomy for response construction. |

**Normalization functions**:

- `normalize_response(response, request)` applies the following rules before transport conversion (idempotent; `Response::is_normalized`):
  1. HEAD suppression — body (including streams, dropped without polling) discarded, representation headers preserved (known length kept, unknown omits `Content-Length`).
  2. Body-forbidden statuses — 1xx, 204, 205, and 304 bodies (including streams, dropped without polling) discarded.
  3. Hop-by-hop header stripping — `Transfer-Encoding` (runtime-owned) removed.
  4. Content-Length computation — `Known` sets `Content-Length`, `Unknown` (streaming) omits it for chunked framing; unknown never becomes `0`.
  5. Duplicate end-to-end headers preserved.

- `normalize_metadata(status, headers, body_length)` is the shared normalization entry point for in-memory, file-backed, and streaming producers. It applies the same framing rules without consuming a `Response` value. File-streaming producers call this directly; callers pass the would-have-been-sent representation length (`Known`/`Unknown`) for HEAD responses.

**Conversion**: `to_hyper_response(response)` converts a normalized canonical
`Response` into the explicit Hyper transport boundary. Its erased body type is
an internal implementation detail; callers should use type inference or the
`http_body::Body<Data = bytes::Bytes, Error = std::io::Error>` behavior and
never name `BoxBody` or another concrete erasure type. The response-stream
producer remains one-owner `Send` without a `Sync` requirement. The
semaphore-aware conversion helper is runtime-internal.

### Unified Response Architecture

All response producers converge on `normalize_metadata()` for metadata normalization. This function is the shared normalization entry point for both in-memory and file-backed response producers. It applies:

1. Strip runtime-owned `Transfer-Encoding` — always removed regardless of status.
2. HEAD responses: retain the known equivalent-GET length (including zero); omit `Content-Length` when unknown.
3. Body-forbidden statuses (1xx, 204, 205, 304): suppress `Content-Length` (except matching 304 representation length).
4. Normal payloads: `Known` sets `Content-Length`, `Unknown` omits it (chunked).
5. Preserve all other headers (including duplicates).

File, byte, and streaming responses share the same framing policy: `Transfer-Encoding` is always stripped, and `Content-Length` is runtime-computed (`Known`) or omitted (`Unknown`). Handler-provided framing is overwritten/removed.

`normalize_metadata()` is called by `normalize_response()` (for complete `Response` values) and directly by file-streaming producers (for file-backed responses that bypass the canonical `Response` type).

### Response Normalization Algorithm

The normalization algorithm is the single final path for all response producers. It is documented as normative behavior:

**Inputs**: request method/version, response status, response headers, response body metadata, connection policy.

**Rules** (applied in order):
1. HEAD transmits no body bytes while preserving representation headers.
2. 1xx, 204, and 304 transmit no payload body.
3. `Transfer-Encoding` is runtime-owned; handler-supplied values are removed.
4. `Content-Length` is computed by the runtime.
5. Duplicate end-to-end headers are preserved.
6. Error responses do not leak handler tracebacks or internals.

**Fail-versus-strip policy**: The normalization function strips runtime-owned headers (`Transfer-Encoding`) rather than rejecting, because these headers are commonly set by frameworks and rejection would break compatibility. Handler-provided `Content-Length` is overwritten with the computed value.

### Header Representation

#### Response Headers (`HeaderMapPlan`)

- `Vec<ResponseHeader>` — ordered list of `(name, value)` pairs.
- Duplicates are preserved. `get()` returns the first match (case-insensitive).
- No code path currently generates duplicate headers internally.

#### Canonical Request Headers (`HeaderBlock`)

- `Vec<HeaderField>` — ordered list of `(HeaderName, HeaderValue)` pairs.
- Duplicates are preserved. Original field-name casing is preserved.
- Case-insensitive lookup by field name.
- `get_first(name)` returns the first value. `get_all(name)` returns all values. `get_unique(name)` returns an error if duplicates exist.
- Rejects empty names, names exceeding 256 bytes, and values containing CR, LF, or NUL bytes.

#### Python Server (`Response.headers`)

- `HashMap<String, String>` — keys are unique, case-sensitive.
- Duplicate header names (e.g. multiple `Set-Cookie`) are **not representable** — only the last value for a given key survives.
- Request headers are also `HashMap<String, String>` — same limitation on the inbound side.

#### Implication

Python handlers cannot emit duplicate response headers. If a handler needs multiple `Set-Cookie` headers, the handler must combine them into a single value or use the static-responder path which preserves duplicates through `HeaderMapPlan`.

## Conformance Corpus

The conformance corpus defines canonical HTTP type behavior. It contains:

- **Request type conformance**: Method, HttpVersion, HeaderBlock, RequestTarget, RequestHead, and ConnectionInfo parsing and validation rules.
- **Response type conformance**: StatusCode, ResponseHead, ResponseBody, Response construction, and normalization rules.
- **Rust/Python parity tests**: Tests exercising identical behavior across Rust and Python bindings.
- **Normalization conformance**: normalize_response() rules (HEAD suppression, body-forbidden enforcement, hop-by-hop stripping, content-length computation).

The corpus is run by:
- `tests/canonical_conformance.rs` (Rust side)
- `crates/eggserve-python/tests/test_canonical_conformance.py` (Python side)

## API Stability Tiers

Every exported Rust and Python item is classified into one of three tiers:

### Stable

Patch releases preserve stable source compatibility. Before 1.0, intentional
breaking changes to stable Rust APIs require an explicit minor-version
transition (for example `0.1.x` → `0.2.0`), release notes, and migration
guidance. Stable names and signatures are intentionally supported within that
rule. Semantic behavior identified in this release contract is covered by
conformance tests. Unspecified formatting, debug output, log text, and
internal implementation details are not stable unless explicitly documented.

### Experimental

May change in any non-patch release. Consumers should pin versions. Functionality is tested but the interface is not frozen. Experimental APIs may be omitted from language parity.

### Internal

Not part of the public contract. Used only for cross-crate communication (e.g. Python bindings). Internal Python names are not exported through `__all__`. Internal Rust features do not become accidental default features. May be removed without notice.

### Compatibility Rules

- **Enum variants** — Stable enum variants are exhaustive unless documented otherwise. Adding a new variant to a stable enum is a breaking change.
- **Exception classes** — Python exception classes and field names are stable. Message strings are not stable.
- **Header ordering** — Rust `HeaderMapPlan` preserves order and duplicates (stable). Python `Response.headers` uses `HashMap` and does not preserve duplicates (known limitation).
- **Error taxonomy** — `PathRejection`, `RequestValidationError`, and `ResourceDeniedReason` variants are stable.
- **Serialization** — `Debug`, `Display`, and Python `repr()` output are not stable unless documented.
- **Deprecation** — Deprecated stable items remain functional for at least one minor release after announcement.

## Platforms

| Platform | Status | CI | Security Level |
|----------|--------|-----|---------------|
| Linux x86_64 (glibc) | Supported | Routine CI | Full (descriptor-relative) |
| Linux aarch64 (glibc) | Supported | Release matrix | Full (descriptor-relative) |
| Linux armv7 (glibc) | Supported | Release matrix | Full (descriptor-relative) |
| Linux x86_64 (musl) | Supported | Release matrix | Full (descriptor-relative) |
| Linux aarch64 (musl) | Supported | Release matrix | Full (descriptor-relative) |
| Linux armv7 (musl) | Supported | Release matrix (QEMU runtime) | Full (descriptor-relative) |
| macOS arm64 | Supported | Release matrix | Full (descriptor-relative) |
| macOS x86_64 | Supported | Release matrix | Full (descriptor-relative) |
| Windows x86_64 | Supported | Release matrix | Partial (handle-relative child resolution + directory enumeration are qualified; two open-descendant root-rename cases are skipped by NTFS path-rename semantics) |
| Windows arm64 | Supported | Release matrix (native hosted execution) | Partial (same as Windows x86_64; cross-built, natively executed) |

## Deployment Status

eggserve defines production readiness through explicit profiles rather than one undifferentiated claim. Every production claim must name a profile. Production profiles are maintained by the maintainers and documented in README.md and `docs/deployment.md`.

| Profile | Status | Description |
|---------|--------|-------------|
| unix-reverse-proxy | functional; qualification pending | Linux/macOS behind Caddy/nginx/Traefik (preferred public deployment; external qualification pending) |
| unix-direct-https | functional; qualification pending | Linux/macOS with native rustls (limited HTTP/1.1, not an edge platform; external qualification pending) |
| embedded-anonymity-sensitive | functional; qualification pending | Linux/macOS caller-owned-stream or loopback origin with strict bounds + minimal-fingerprint policy; requires a separate WAF/rate-limiting layer (architectural precondition, see `docs/threat-model.md`); no un-fingerprintability claim |
| windows-reverse-proxy | functional | Windows behind reverse proxy; trusted/local content only because two open-descendant root-rename cases are rejected by NTFS path-rename semantics |
| windows-direct-https | functional | Windows with native rustls (parser-level security only) |
| local-development | supported-hardened | Any platform, loopback, safe defaults |
| windows-functional | functional | Windows SMB/non-NTFS/cloud filesystems |
| link-following-compat | functional | Any platform with --follow-symlinks (weaker guarantee) |

Production profile status is maintained by the project maintainers and documented in README.md. No profile has achieved hardened status in this release contract version. This release contract only defines hardened status criteria.

- Reverse-proxy origin (Caddy, nginx, Traefik) is the preferred public deployment.
- Native TLS is limited and does not imply ACME/PKI automation, public edge
  HTTP/2 policy, or edge parity; Rust SNI/mTLS/reload substrate (Plan 203) does
  not change CLI single-identity scope. The opt-in native Rust H2 path remains
  experimental after Plans 186, 190, and 191.
- Windows hardening is an active roadmap item, not a permanent non-goal.
- Public plaintext HTTP without TLS termination is an unsupported production configuration.

## What This Document Does NOT Cover

- Framework abstractions, routing, middleware, ASGI/WSGI/CGI/FastCGI adapters — these are in-tree non-goals. Downstream projects may build them on eggserve primitives, but they are not release deliverables.
- Compatibility with `python -m http.server` beyond practical equivalence — see [compatibility.md](compatibility.md).
- Version freeze — this is a pre-release contract. The API surface may change before 1.0.
