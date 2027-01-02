# API Stability Inventory

This document classifies every exported Rust and Python item by stability tier: **stable**, **experimental**, or **internal**. It is the authoritative reference for the release contract.

See [release-contract.md](release-contract.md) for the overall product surface and behavioral guarantees.

## Stability Tiers

| Tier | Meaning |
|------|---------|
| **stable** | Intentional public API. Patch releases preserve stable source compatibility. Before 1.0, an intentional breaking stable Rust API change requires an explicit minor-version transition (for example `0.1.x` → `0.2.0`), release notes, and migration guidance. Semantic behavior identified in the release contract is covered by conformance tests. Unspecified formatting, debug output, log text, and internal implementation details are not stable unless explicitly documented. |
| **experimental** | May change in any non-patch release. Consumers should pin versions. Functionality is tested but the interface is not frozen. Experimental APIs may be omitted from language parity. |
| **internal** | Unavailable or unsupported for downstream use. No compatibility guarantee. Internal Python names are not exported through `__all__`. Internal Rust features do not become accidental default features. May be removed without notice. |

## Stability Rules

### Enum variant exhaustiveness

Stable enum variants are exhaustive unless documented otherwise. Adding a new variant to a stable enum is a breaking change.

### Thread safety (Send/Sync)

All stable canonical request types (`Method`, non-exhaustive `HttpVersion`, `Authority`, `HeaderBlock`, `HeaderName`, `HeaderValue`, `HeaderValueTextError`, `HeaderField`, `RequestTarget`, `RequestHead`, `ConnectionInfo`, `Scheme`, `TlsInfo`, `SocketEndpoints`, `StatusCode`, `ReadOnlyMethod`) implement `Send + Sync`. This means they can be safely shared between threads and sent across thread boundaries. This is a compile-time guarantee enforced by the selected-type assertions in `public_api_consumers`; response values have the separate `Send` guarantee described below.

Error types (`MethodError`, `HttpVersionError`, `AuthorityError`, `HeaderError`, `DuplicateHeaderError`, `RequestTargetError`, `RequestHeadError`, `ResponseConstructionError`, `RequestValidationError`) implement `Send` but not necessarily `Sync`, as they may contain `String` payloads.

`ResponseBody` and `Response` implement `Send`; file-backed bodies carry an
already-opened file capability rather than a path to reopen.

Python wrapper types (`#[pyclass(frozen)]`) are frozen/immutable but are not `Send`/`Sync` in the Rust sense. On GIL-enabled builds Python's GIL serializes access; on free-threaded 3.14t builds the same types stay one-shot/single-consumer and raise typed contention errors rather than becoming thread-safe.

One-shot and single-consumer surfaces fail **typed** under contention on both wheel families, and never return a silently empty or short body: a concurrent request-body read raises `RequestBodyConsumedError`, a concurrent `BodyChunkIterator.__next__` raises PyO3's borrow `RuntimeError`, and a concurrent `Tunnel.recv` raises `RuntimeError("concurrent Tunnel.recv is not supported")`. A concurrent `BodySource.read_all()`/`read_range()` raises `BodySourceError` instead of returning empty bytes. Sequential re-reads keep working exactly as before.

### Exception classes, fields, and messages

Python exception classes and their field names are stable. Exception message strings are not stable and may change between releases.

### Header ordering and duplicate preservation

Rust `HeaderMapPlan` and canonical Python `HeaderBlock` preserve insertion order and duplicate headers. This behavior is stable. Legacy Python response dictionaries are not part of the current compatibility façade.

### Denial/error taxonomy variants

`PathRejection`, `RequestValidationError`, and `ResourceDeniedReason` variants are stable. Adding a new variant is a breaking change.

### Serialization and repr output

`Debug` output, `Display` formatting, and Python `repr()` output are not stable unless explicitly documented as a contract.

### Deprecation

Deprecated stable items must remain functional for at least one minor release after deprecation is announced. Removal requires explicit release notes and migration guidance.

The canonical primitive types and older planning types listed below remain
functional.

## Rust API — `eggserve-core`

### Crate Root Modules

| Module | Visibility | Tier | Notes |
|--------|-----------|------|-------|
| `config` | pub | stable | `ServeConfig`, `StartupSummary`, `ServeState` |
| `limits` | pub | stable | `Limits` resource-limit configuration |
| `policy` | pub | stable | `StaticPolicy`, policy enums |
| `server` | pub | experimental | `Server`, `Service` trait, `StaticService`, lifecycle state machine, connection tracking |
| `server/lifecycle` | pub | experimental | `LifecycleState` — lifecycle state machine |
| `primitives` | pub | stable | Public facade for embedding consumers |
| `error` | pub(crate) | internal | Not externally visible |
| `fs` | pub(crate) | internal | Not externally visible |
| `mime` | pub(crate) | internal | Not externally visible |
| `path` | pub(crate) | internal | Not externally visible |
| `response` | pub(crate) | internal | Not externally visible |
| `ops` | pub | experimental | Structured logging, event model, counters |

### Experimental (eggserve-core::server)

- `LifecycleState` — lifecycle state enum
- `Server` — runtime server
- `ServerBuilder` — server builder
- `ServerHandle` — control handle
- `ShutdownResult` — shutdown outcome
- `Service` trait — custom service abstraction
- `service_fn` — closure-based service
- `StaticService` / `StaticServiceBuilder` — static file service

### Request body primitives (experimental)

| Type | Status | Notes |
|------|--------|-------|
| `RequestBodyPolicy` | Experimental | Body acceptance policy (Reject/Buffer/Stream) |
| `RequestBody` | Experimental | One-shot, bounded request body (shares Plan 174 lifecycle) |
| `RequestBody::from_incoming()` | Internal | `pub(crate)` — not public API |
| `RequestBody::shared()` | Internal | `pub(crate)` — not public API |
| `RequestBody::was_fully_consumed()` | Internal | `pub(crate)` — not public API |
| `BodyState` | Experimental | Body consumption state machine |
| `RequestLifecycle` | Experimental | Cloneable disconnect/cancel observer (Plan 174): `cancelled()`, `is_cancelled()`, `cancellation_reason()`, plus `is_body_complete()` / `is_body_active()` body-boundary observers |
| `RequestCancellationReason` | Experimental, `#[non_exhaustive]` | Best-effort cancel reason (4 variants: `PeerDisconnected`, `ServerShutdown`, `ConnectionTimeout`, `TransportFailure`; first wins; match with wildcard — Plan 197 Track F) |
| `Request::lifecycle()`, `lifecycle_clone()`, `into_parts_with_lifecycle()` | Experimental | Additive lifecycle access; `into_parts` arity preserved |
| `RequestContext` | Experimental | Typed request context / capability container (Plan 197 Track B, extended by Plans 198–199): `connection()` + `lifecycle()` + bounded `interim()` + validated intent `tunnel_request()` (0.1 `take_tunnel()` removed in 0.2); cheap clone never clones the one-shot body; no generic type map, no raw transport handles |
| `Request::context()`, `new_with_context()`, `into_parts_with_context()` | Experimental | Forward-compatible context access/construction; `connection()` / `lifecycle()` / `into_parts()` / `into_parts_with_lifecycle()` forward to the context and preserve the Plan 175 common path |
| `RequestBody::lifecycle()` | Experimental | Cloneable observer sharing the body lifecycle allocation |
| `RequestBodyError` | Experimental, `#[non_exhaustive]` | Typed body error taxonomy (match with wildcard — Plan 197 Track F) |
| `Request` | Experimental | Canonical request envelope |
| `Service::call(Request)` | Experimental | Updated to accept Request envelope |
| `RuntimeConfig::max_request_body_bytes` | Experimental | Hard body size ceiling |
| `Service::request_body_policy(&RequestHead)` | Experimental | Service-declared body policy, bounded by the runtime ceiling |
| `IncompleteBodyPolicy` | Experimental | Public marker for the close-on-incomplete-body behavior; the runtime does not expose a configuration field |

### `server` Module

**All server module items are experimental.** API is subject to change without notice.

The `server` module remains experimental for the initial release. Plan 129
qualified clean external static and custom-service consumers over TCP, and
Plan 133 verified the packaged crate graph, but the runtime API and
`RuntimeConfig` field set may still evolve before 1.0. The Python compatibility
facade uses this runtime through the native bridge; its public surface is
documented separately in `docs/python-api.md`.

| Item | Tier | Notes |
|------|------|-------|
| `Server` | experimental | Main entry point; `Server::builder()` returns `ServerBuilder` |
| `ServerBuilder` | experimental | Configured builder; `.runtime()`, `.serve_config()`, `.static_service()`, `.start()`, `.bind()`, `.from_listener()`, `.from_std_listener()`, `.from_unix_listener()`, `.from_std_unix_listener()`, `.from_systemd_index()`, `.from_systemd_name()`, `.http3_socket()` |
| `ServerHandle` | experimental | Control handle: `local_addr()` (panics on Unix-only servers; prefer `tcp_local_addr()`/`endpoints()` there), `shutdown()`, `wait()` (actively requests graceful shutdown), `wait_passive(&mut self)` (0.5.5 candidate; cancellation-safe passive owner completion), `ready()`, `force_shutdown()`, `state()` |
| `RuntimeConfig` | experimental | Transport-level config: bind, limits, timeouts, body ceiling, optional TLS |
| `Http2Config` | experimental (`http2`) | Explicit bounded H2 stream/header/frame/flow-control/reset/keepalive limits; Rust only; Plans 186/190/191 keep H2 experimental (see the Plan 191 closure record) |
| `RuntimeConfigBuilder` | experimental | Builder for RuntimeConfig |
| `Service` trait | experimental | `call(Request) -> Result<Response, ServiceError>` (updated from `RequestHead`); `Send + Sync`, no `poll_ready`, no `ServiceOutcome` (Plan 197 Tracks C/E); commitment/cancellation normative in `docs/downstream-app-server.md` |
| `service_fn` | experimental | Create a Service from a closure |
| `StaticService` | experimental | Hardened static file service |
| `StaticServiceBuilder` | experimental | Builder for StaticService |
| `ServiceError` | experimental | Per-request errors: Internal, Rejected (`200..=599` preserved; `1xx`/out-of-range → 500; truthful central body, no detail leak), Panic, Timeout. Struct with private kind (Plan 197 Track F): inspect via `message()` / `is_panic()` / `is_timeout` |
| `ServerError` | experimental, `#[non_exhaustive]` | Startup/lifecycle errors: Bind, Config, AlreadyStarted, NotStarted, Accept, TlsSetup, Transport, ShutdownTimeout, Startup, Terminal (match with wildcard — Plan 197 Track F) |
| `LifecycleState` | experimental | Lifecycle state machine: Created, Starting, Running, Draining, Stopped, Failed |
| `ShutdownResult` | experimental | Returned by shutdown operations, carries final LifecycleState |
| `ConnectionContext` | experimental | Transport-neutral context for strict H1, feature-gated H1/H2, and H3 drivers: `for_tcp()`, `for_quic()`, `for_non_socket()` |
| `ConnectionShutdown` | experimental | Level-triggered idempotent shutdown token; `cancelled()` observes pre-signaled shutdown; clone for select |
| `ConnectionOutcome` | experimental, `#[non_exhaustive]` | Connection result: `Normal`, `ClientError`, `HeaderTimeout`, `IdleTimeout`, `WriteTimeout`, `TotalTimeout`, `Shutdown`, or `Internal` (match with wildcard — Plan 197 Track F) |
| `serve_http1_connection` | experimental | Transport-neutral HTTP/1 driver over any `AsyncRead + AsyncWrite` |
| `serve_http1_connection_with_id` | experimental | Same as above with explicit connection ID for log correlation |
| `serve_http_connection` | experimental (`http2`) | H1/H2 caller-owned driver; cleartext uses bounded prior-knowledge detection; see the Plan 190 corrective qualification record |
| `serve_http_connection_with_id` | experimental (`http2`) | H1/H2 caller-owned driver with explicit connection ID |
| `RuntimeState` | experimental | Shared admission pool; `new(&config)` is public, `new_for_testing` is hidden |
| `Trailers` / `TrailerLimits` | experimental | One terminal trailer block (Plan 198): request `trailers()` / `read_all_with_trailers()` after completion, response `ResponseStream::with_trailers`; denylist + count/byte bounds; `InvalidTrailers` on failure |
| `InterimSender` / `InterimLimits` / `InterimError` | experimental | Bounded request-scoped 1xx sender via `RequestContext::interim()` (Plan 198): 1xx only, no 101/body/trailers, no post-commit, HTTP/1.0 suppressed, single 100 |
| `TunnelRequest` / `TunnelKind` / `ProtocolName` / `TunnelCapability` / `TunnelIo` / `TunnelError` | experimental, `TunnelError` `#[non_exhaustive]` | Generic tunnel handoff (Plan 199, superseding deferred Plan 176; Plan 216 authority: neutral vocabulary in `eggserve-primitives`, execution in `eggserve-server`): one-shot `Service::call_with_tunnel` (single contract, Plan 217), `accept` stages the handshake (`101` H1 / `200` otherwise, runtime owns framing, no raw socket, observed out-of-band); handlers own only `TunnelIo`; dropping the capability retains ordinary HTTP denial; `close_after_denial` explicitly closes after a normal H1 Upgrade denial response, without handing off a tunnel; WebSocket framing stays downstream |
| `TrustedProxyConfig` / `IpPrefix` / `ProxyProtocolConfig` / `ForwardedConfig` / `ProxySourceKind` | experimental | Explicit trusted-proxy policy (Plan 202): explicit peers/CIDRs, no DNS/implicit loopback; PROXY disabled by default with 5s timeout; forwarded disabled by default with 4 KiB/16-element budgets; H3 ignores |
| `tls::TlsServerConfig` / `TlsServerConfigBuilder` / `TlsReloadHandle` / `ClientAuthMode` | experimental | Plan 203/212 neutral `eggnet-tls` identity policy re-exported by EggServe: SNI exact + single-level wildcard + optional default, WebPKI mTLS, atomic reload for new handshakes; the 0.5.5 candidate adds strict category-5 TCP key establishment via `require_category5_tcp_config` and validated snapshots; CLI/Python stay single-identity; H3 keeps a separate QUIC identity |
| `eggserve_server::interop` (`http-interop`) / `eggserve_server::tower` (`tower`) | experimental (`http-interop` / `tower`) | Optional server-owned ecosystem adapters (Plans 200/276); core's historical module paths re-export them; loss-aware conversions + per-request Tower clones; never in default builds |
| `eggserve.lowlevel.AsyncServer` / `AsyncRequest` / `AsyncResponse` / `Tunnel` (Python) | experimental | Async Python substrate (Plan 204, H1-only): manual asyncio bridge, bounded 16-queues, `max_async_tasks` admission; ASGI fixture in tests only, not a product |
| `Http3Config` | experimental (`http3`) | Bounded QUIC/H3 stream, window, handshake, field-section, idle, retry, and send-buffer policy; deterministic corrective qualification passed under Plan 190, early-error stream scoping added under Plan 192, per-stream producer timeout added under Plan 194 and correctively qualified under Plan 195, while direct H3 remains experimental (`BLOCKED` readiness + Plan 193 retained tier) |

### `config` Module

| Item | Tier | Notes |
|------|------|-------|
| `ServeConfig` | stable | All fields public: `bind`, `root`, `limits`, `static_policy` |
| `ServeConfig::default()` | stable | Binds to `127.0.0.1:8000`, serves `.` |
| `StartupSummary` | stable | Read-only summary after startup |
| `ServeState` | stable | Pinned static-root state; it does not own transport admission |

### `limits` Module

| Item | Tier | Notes |
|------|------|-------|
| `Limits` | stable | `max_connections`, `max_file_streams`, `header_read_timeout`, `tls_handshake_timeout`, `connection_total_timeout`, `graceful_shutdown_timeout`, and static metadata caps are pub; `max_request_body_bytes` is pub(crate) |
| `Limits::default()` | stable | Safe defaults |

### `policy` Module

| Item | Tier | Notes |
|------|------|-------|
| `DirectoryListingPolicy` | stable | Enum: `Disabled`, `Enabled` |
| `SymlinkPolicy` | stable | Enum: `Denied`, `Follow` |
| `DotfilePolicy` | stable | Enum: `Denied`, `Serve` |
| `StaticPolicy` | stable | All fields public |

### `primitives` Module — Path Types

| Item | Tier | Notes |
|------|------|-------|
| `ConfinedPath` | stable | Validated path component; `parse()` is the raw-target compatibility adapter and `from_path_component()` is the canonical path-security handoff |
| `PathDotfilePolicy` | stable | Alias for `path::DotfilePolicy` |
| `PathPolicy` | stable | Parse-time dotfile/backslash policy |
| `PathRejection` | stable | 17-variant rejection taxonomy |

### `primitives` Module — Policy Types (re-exported)

| Item | Tier | Notes |
|------|------|-------|
| `DirectoryListingPolicy` | stable | Re-export from `policy` |
| `DotfilePolicy` | stable | Re-export from `policy` |
| `StaticPolicy` | stable | Re-export from `policy` |
| `SymlinkPolicy` | stable | Re-export from `policy` |

### `primitives` Module — Secure Root

| Item | Tier | Notes |
|------|------|-------|
| `SecureRoot` | stable | Primary entry point for filesystem resolution |
| `ResolvedResource` | stable | Capability object — file, directory, not-found, denied |
| `ResolvedFile` | stable | File handle under policy. No public constructor |
| `ResolvedDirectory` | stable | Directory listing and child resolution |
| `ResourceDeniedReason` | stable | SymlinkDenied, DotfileDenied, RootEscapeDenied, PolicyDenied |
| `resolve_and_plan()` | stable | Combined resolve + plan convenience function |
| `ResolveAndPlanError` | stable | Error taxonomy for resolve_and_plan |

### `primitives` Module — HTTP Validation

| Item | Tier | Notes |
|------|------|-------|
| `ReadOnlyMethod` | stable | GET, HEAD only (legacy, prefer `Method`) |
| `RequestValidationError` | stable | 6-variant HTTP validation error |
| `validate_method()` | stable | Method string → ReadOnlyMethod (legacy) |
| `validate_request_body()` | stable | Body metadata validation |
| `validate_request_target()` | stable | Target string validation (legacy) |

### `primitives` Module — Canonical HTTP Request Types

**All canonical request types are stable** and covered by the conformance corpus.

| Item | Tier | Notes |
|------|------|-------|
| `Method` | stable | Validated HTTP method; standard + extension support |
| `MethodError` | stable | Empty, InvalidToken |
| `HttpVersion` | stable | Non-exhaustive HTTP/1.0, HTTP/1.1, HTTP/2, HTTP/3 metadata; H2 wire support is experimental and feature-gated |
| `HttpVersionError` | stable | Unsupported version |
| `Authority` | stable | Validated effective authority, independent of protocol-specific header spelling |
| `AuthorityError` | stable | Invalid or conflicting authority metadata |
| `HeaderBlock` | stable | Duplicate-preserving ordered header collection; `push_bytes(..)` for opaque values |
| `HeaderName` | stable | Validated header name (token) |
| `HeaderValue` | stable | Octet-preserving validated field value (`from_bytes`/`from_static_bytes`/`as_bytes()`; fallible `to_str()`; `OWS` stripped; matches `http::HeaderValue` domain) |
| `HeaderValueTextError` | stable | Returned by `HeaderValue::to_str()` on non-UTF-8 octets |
| `HeaderError` | stable | InvalidName, InvalidValue, NameTooLong |
| `DuplicateHeaderError` | stable | Returned by get_unique() on duplicates |
| `HeaderField` | stable | `pub name: HeaderName`, `pub value: HeaderValue` |
| `RequestTarget` | stable | Validated origin-form target (path + query; `raw_bytes()`/`path_bytes()`/`query_bytes()`; empty query canonicalizes to `None`) |
| `RequestTargetError` | stable | 6-variant target validation error |
| `RequestHead` | stable | Canonical request head: method, target, version, headers, and optional validated authority |
| `RequestHeadError` | stable | Conversion error from Hyper, including invalid or conflicting authority |
| `ConnectionInfo` | stable | Transport metadata: optional local/remote addrs (`Option<SocketAddr>`), scheme, TLS. Use `socket_endpoints()` / `has_socket_endpoints()` for socket-aware access |
| `Scheme` | stable | Http, Https |
| `TlsInfo` | stable | Protocol version, server name |
| `SocketEndpoints` | stable | `pub local: SocketAddr`, `pub remote: SocketAddr` — pair of socket endpoints |

### `primitives` Module — Response Planning

| Item | Tier | Notes |
|------|------|-------|
| `plan_file_response()` | stable | Full response plan for a file |
| `evaluate_conditional_headers()` | stable | If-None-Match / If-Modified-Since |
| `evaluate_if_none_match()` | stable | ETag comparison |
| `evaluate_range_header()` | stable | Range parsing |
| `evaluate_if_range()` | stable | If-Range evaluation |
| `generate_etag()` | stable | ETag from metadata |
| `plan_directory_listing()` | stable | Directory listing plan |

### `primitives` Module — Response Types

| Item | Tier | Notes |
|------|------|-------|
| `ResponseStatus` | stable | Newtype u16 with associated constants |
| `ResponseHeader` | stable | `pub name: String`, `pub value: String` |
| `HeaderMapPlan` | stable | Ordered Vec of ResponseHeader; preserves duplicates |
| `FileRange` | stable | `pub start: u64`, `pub end_inclusive: u64` |
| `BodyPlan` | stable | Enum: Empty, FullBytes, FileFull, FileRange |
| `StaticResponsePlan` | stable | Status + headers + body plan |
| `ConditionalRequestOutcome` | stable | NotModified, FullResponse, Malformed |
| `RangeRequestOutcome` | stable | Satisfiable, NotSatisfiable, MalformedOrUnsupported, MultipleRanges |

### `primitives` Module — Canonical Response Types

**All canonical response types are stable** and covered by the conformance corpus.

| Item | Tier | Notes |
|------|------|-------|
| `StatusCode` | stable | Validated HTTP status code (100–599, three-digit only) |
| `ResponseHead` | stable | Status + `HeaderBlock`; transport-independent response metadata |
| `ResponseBody` | stable | Body representation: Empty, Bytes, File, Stream, EmptyWithLength |
| `Response` | stable | Complete response: head + body; one-shot consumption |
| `ResponseBuilder` | stable | Validated builder for Response |
| `NormalizeRequest` | stable | Context for response normalization (is_head flag) |
| `ResponseConstructionError` | stable | InvalidStatus, InvalidHeader, ForbiddenFramingHeader, BodyAlreadyConsumed, ContentLengthMismatch |
| `BodyLength` | stable | Known(u64) vs Unknown representation length; Unknown never becomes Content-Length: 0 |
| `ResponseStream` / `ResponseStreamError` | stable | Transport-independent one-shot byte stream with optional known length; producer is `Send` but need not be `Sync`; Hyper-free |
| `normalize_response()` | stable | Applies HEAD suppression, body-forbidden enforcement, hop-by-hop stripping, content-length computation (Known sets, Unknown omits for chunked) |
| `normalize_metadata()` | stable | Shared metadata normalization: Transfer-Encoding stripping, Content-Length computation |
| `to_hyper_response()` | stable | Explicit low-level outbound transport adapter; callers use the returned Hyper response/body by inference or its `http_body::Body` behavior, never a concrete erased body type |

### `primitives` Module — Body Types

| Item | Tier | Notes |
|------|------|-------|
| `BodySource` | stable | Owned body: Empty, Bytes, FileFull, FileRange |
| `BodyKind` | stable | Discriminant for BodySource |
| `BodySourceError` | stable | InvalidRange, AlreadyConsumed |

### Internal transport adapters

`to_hyper_response_with_file_stream_semaphore()` is runtime-internal and is
not part of the supported stable surface. It was public in the 0.1.x API shape
but is internalized with the outbound response conversion transition described
in [the migration guide](migration-guide.md#plan-171-outbound-response-conversion-boundary).

## Python API — current contract

The historical Python stability tables are retained below only for migration
context. The supported public façade is intentionally small:

| Module | Public names | Tier |
|--------|--------------|------|
| `eggserve.server` | `HTTPServer`, `ThreadingHTTPServer`, `HTTPSServer`, `ThreadingHTTPSServer`, `BaseHTTPRequestHandler`, `SimpleHTTPRequestHandler` | experimental |
| `eggserve` | the six server classes above, `serve_directory`, `__version__` | experimental/stable as individually documented |
| `eggserve.lowlevel` | advanced Rust-backed primitives | experimental |
| `eggserve.subprocess` | `ServeConfig`, `ServerProcess`, `StaticPolicy`, `serve_directory` | experimental |

`eggserve.subprocess` is the canonical owner of the subprocess convenience
implementation. `eggserve.server` re-exports those names for compatibility
without expanding its six-class `__all__`; `lowlevel.RuntimeConfig` projects
to native kwargs through the single `_native_kwargs()` helper.

<details>
<summary>Historical Python API tables (superseded; retained only for migration history)</summary>

### `eggserve.__init__` — Always Available

| Item | Tier | Notes |
|------|------|-------|
| `__version__` | stable | Version string |
| `ServeConfig` | stable | Server configuration dataclass |
| `ServerProcess` | stable | Subprocess lifecycle manager |
| `serve_directory()` | stable | Blocking convenience function |
| `ResponsePlan` | stable | Namedtuple for response plan |
| `NATIVE_AVAILABLE` | stable | Whether native module loaded |

### `eggserve.server` — `__all__`

| Item | Tier | Notes |
|------|------|-------|
| `StaticPolicy` | stable | Policy dataclass (directory_listing, follow_symlinks, allow_dotfiles) |
| `ServeConfig` | stable | Config dataclass |
| `ServerProcess` | stable | Subprocess lifecycle |
| `serve_directory()` | stable | Blocking server |

### `eggserve._native` — Primitives (when NATIVE_AVAILABLE)

| Item | Tier | Notes |
|------|------|-------|
| `EggserveError` | stable | Base exception |
| `PathPolicyError` | stable | Child of EggserveError |
| `RequestTargetError` | stable | Child of EggserveError |
| `RequestValidationError` | stable | Child of EggserveError |
| `SecureRootError` | stable | Child of EggserveError |
| `BodySourceError` | stable | Child of EggserveError |
| `LifecycleError` | stable | Raised on lifecycle violations (double start, stop before start) |
| `ResponseConstructionError` | stable | Raised when handler returns an invalid Response object |
| `MethodError` | stable | Invalid HTTP method |
| `HttpVersionError` | stable | Unsupported HTTP version |
| `HeaderError` | stable | Invalid header name or value |
| `DuplicateHeaderError` | stable | Duplicate header on unique access |
| `PathPolicy` | stable | Frozen, mirrors Rust PathPolicy |
| `StaticPolicy` | stable | Frozen, mirrors Rust StaticPolicy |
| `RequestTarget` | stable | Frozen, mirrors ConfinedPath |
| `SecureRoot` | stable | Resolution entry point |
| `ResolvedResource` | stable | Capability object |
| `ResolvedFile` | stable | File metadata + plan_response/body_for_plan |
| `ResolvedDirectory` | stable | list() + resolve_child() |
| `BodySource` | stable | Body read access |
| `validate_method()` | stable | Method validation |
| `validate_request_body()` | stable | Body validation |
| `validate_request_target()` | stable | Target validation |
| `generate_etag()` | stable | ETag generation |
| `parse_method()` | stable | Create validated Method |
| `parse_http_version()` | stable | Create validated HttpVersion |
| `Method` | stable | Canonical HTTP method |
| `HttpVersion` | stable | Canonical HTTP version |
| `HeaderBlock` | stable | Duplicate-preserving headers |
| `ConnectionInfo` | stable | Transport metadata |
| `CanonicalRequest` | stable | Canonical request head |

### `eggserve._native` — Server Types (when NATIVE_AVAILABLE)

| Item | Tier | Notes |
|------|------|-------|
| `Request` | stable | Frozen request object |
| `Response` | stable | Frozen response builder |
| `StaticResponder` | stable | Static file responder |
| `StaticPolicyWrapper` | stable | Frozen policy wrapper |
| `ServerSecureRoot` | stable | Frozen secure root |
| `ServerBodySource` | stable | Body read + to_response |
| `ServerRequestError` | stable | Raised as ValueError |
| `Server` | stable | Rust-owned HTTP server |

### `eggserve._native` — Request Body Types (when NATIVE_AVAILABLE)

**All request body types are experimental.** The interface may change in any release.

| Item | Tier | Notes |
|------|------|-------|
| `RequestBody` | experimental | One-shot, bounded request body; `read()`, `iter_chunks()` |
| `BodyChunkIterator` | experimental | Synchronous iterator over body chunks |
| `RequestBodyError` | experimental | Base body error (child of `EggserveError`) |
| `RequestBodyRejectedError` | experimental | Body rejected by policy (child of `RequestBodyError`) |
| `RequestBodyTooLargeError` | experimental | Body exceeds byte limit (child of `RequestBodyError`) |
| `RequestBodyTimeoutError` | experimental | Body read timed out (child of `RequestBodyError`) |
| `RequestBodyDisconnectedError` | experimental | Client disconnected (child of `RequestBodyError`) |
| `RequestBodyIncompleteError` | experimental | Body incomplete (child of `RequestBodyError`) |
| `RequestBodyConsumedError` | experimental | Body already consumed (child of `RequestBodyError`) |
| `RequestBodyCancelledError` | experimental | Body consumption cancelled (child of `RequestBodyError`) |

### `eggserve.__init__` — Body Type Re-exports

| Item | Tier | Notes |
|------|------|-------|
| `RequestBody` | experimental | Re-exported from `_native` |
| `BodyChunkIterator` | experimental | Re-exported from `_native` |
| `RequestBodyError` | experimental | Re-exported from `_native` |
| `RequestBodyRejectedError` | experimental | Re-exported from `_native` |
| `RequestBodyTooLargeError` | experimental | Re-exported from `_native` |
| `RequestBodyTimeoutError` | experimental | Re-exported from `_native` |
| `RequestBodyDisconnectedError` | experimental | Re-exported from `_native` |
| `RequestBodyIncompleteError` | experimental | Re-exported from `_native` |
| `RequestBodyConsumedError` | experimental | Re-exported from `_native` |
| `RequestBodyCancelledError` | experimental | Re-exported from `_native` |

### Internal Names (not in `__all__`)

| Name | Location | Tier |
|------|----------|------|
| `main()` | `_bin.py` | internal |
| `_parse_bind()` | `subprocess.py` (re-exported from `server.py` for compatibility) | internal |
| `_config_to_argv()` | `subprocess.py` (re-exported from `server.py` for compatibility) | internal |
| `_VALID_LOG_FORMATS` | `subprocess.py` | internal |

</details>

## Internal Bridge APIs

The `python-bindings-internal` feature gate enables:

| Rust Item | Gate | Tier |
|-----------|------|------|
| `ResolvedFile::into_std_file()` | `python-bindings-internal` | internal |
| `ResolvedFile::into_parts()` | `python-bindings-internal` | internal |
| `ResolvedFile::from_parts()` | `python-bindings-internal` | internal |

These methods:
- Are disabled by default
- Are not documented as a user feature
- Are used only by the Python crate
- Do not appear in default Rust docs or package examples
- Are unavailable under the `default` feature build

## Production Profile API Classification

Every production claim must name a profile. The production profiles are documented in README.md and validated by contract consistency tests.

### Scope boundary

- eggserve is a hardened, read-only HTTP/1.1 static file server plus a low-level canonical HTTP/runtime substrate.
- Separate downstream projects may build ASGI/WSGI/CGI/FastCGI adapters and application servers outside the repository; the currently qualified EggServe path is HTTP-only.
- Those downstream projects are not release deliverables or supported application-serving modes of eggserve.
- The downstream HTTP bridge contract is qualified from outside the crate by `crates/eggserve-core/tests/app_server_consumer.rs` (Plan 175): bounded full-duplex bridging, deferred body ownership, lifecycle cancellation, admission split, and TCP/TLS/caller-owned parity using only `primitives` + `server`. See `docs/downstream-app-server.md`.
- Qualification proves the sufficiency of the seam; all `server` module types remain experimental and are not promoted to stable or promised as a 1.0 application-server API.
- Plan 199 supersedes deferred Plan 176 with an experimental generic tunnel handoff (`TunnelRequest`/`TunnelCapability`/`TunnelIo` on `RequestContext`; denial stays ordinary HTTP; WebSocket framing stays downstream). `Service` still returns `Response` only; only `accept` stages a handshake (observed out-of-band by the pipeline; Plan 216, no response-carried token).
- No public API promises application-server cancellation semantics beyond documented generic server behavior.
- No ASGI/WSGI/CGI/FastCGI vocabulary enters public types. No routing or middleware abstractions are added.
- Canonical application-facing types, `Service`, and the caller-owned connection API remain Hyper-free for downstream consumers. The explicitly documented `to_hyper_response()` outbound adapter may mention Hyper (inbound Hyper conversion lives in the server transport pipeline); internal runtime implementation use is expected. Tokio channel, PyO3, and platform FFI implementation types remain absent from stable application-facing signatures.

### API tier summary

| Category | Tier | Description |
|----------|------|-------------|
| Path confinement/primitives | stable | SecureRoot, ConfinedPath, StaticPolicy, PathPolicy, etc. |
| Canonical HTTP value types | stable | Method, HttpVersion, HeaderBlock, RequestTarget, StatusCode, Response, etc. |
| Response planning | stable | plan_file_response, evaluate_conditional_headers, generate_etag, etc. |
| Static server config | stable | ServeConfig, Limits, StaticPolicy |
| Static server lifecycle | experimental | Server, ServerBuilder, ServerHandle, Service trait, LifecycleState |
| Request body primitives | experimental | RequestBody, RequestBodyPolicy, RequestBodyError |
| Internal transport | internal | fs, path, response, mime, error modules |

## Key Design Decisions

### Header Representation

- **Rust**: `HeaderMapPlan` is an ordered `Vec<ResponseHeader>`. Duplicates are preserved.
- **Python**: canonical `HeaderBlock` is an ordered list of validated fields and preserves duplicates.
  - **Decision**: Rust and the canonical Python low-level surface preserve duplicates. Legacy flat-dictionary response APIs are historical and are not part of the current façade.

### Response Contract

- Python handlers must return a `Response` object (or duck-typed equivalent).
- Invalid returns produce 500 without leaking tracebacks.
- HEAD is not special-cased in the Python handler path.
- Informational statuses and 204/205/304 are body-forbidden and are normalized
  to empty responses.
- Hop-by-hop headers are rejected at the Python boundary and stripped from
  canonical metadata where the runtime owns them.
- File-backed responses retain their Rust-owned capability and stream without an eager Python-memory copy.
