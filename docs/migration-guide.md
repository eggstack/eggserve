# Migration Guide

This document covers migration paths for superseded APIs in eggserve. It is
intended for downstream consumers upgrading to releases that include canonical
HTTP types (Plans 047–049).

## Legacy → Canonical Type Mapping

### ReadOnlyMethod → Method

`ReadOnlyMethod` (GET/HEAD only) remains stable. `Method` (standard +
extension) is the canonical type for new code.

| Legacy | Canonical | Change |
|--------|-----------|--------|
| `ReadOnlyMethod::Get` | `Method::get()` | Same value, richer API |
| `ReadOnlyMethod::Head` | `Method::head()` | Same value, richer API |
| `validate_method("GET")?` | `Method::new("GET")?` | Unified constructor |

**Migration**: Replace `ReadOnlyMethod` with `Method` in new code. Existing
`ReadOnlyMethod` usage continues to work. `Method` supports extension methods
(e.g. `PURGE`) and provides `is_safe()`, `is_idempotent()`,
`permits_static_resolution()`.

### validate_request_target() → RequestTarget::parse()

| Legacy | Canonical | Change |
|--------|-----------|--------|
| `validate_request_target("/path")?` | `RequestTarget::parse("/path")?` | Typed errors, query support |

**Migration**: `RequestTarget::parse()` returns a typed `RequestTarget` with
`.path()` and `.query()` accessors. Error variants are more specific (Empty,
AbsoluteUri, AuthorityForm, AsteriskForm, ContainsWhitespace, NotOriginForm).

### Response planning types

The existing response planning types (`StaticResponsePlan`, `BodyPlan`,
`HeaderMapPlan`, `ResponseStatus`) remain stable. Canonical response types
(`StatusCode`, `Response`, `normalize_response`) are a parallel API for
constructing transport-independent responses.

| Use Case | Existing | Canonical |
|----------|----------|-----------|
| File response planning | `plan_file_response()` | N/A (planner is stable) |
| Custom response construction | `ResponsePlan` namedtuple (Python) | `Response::builder()` (Rust) |
| Status code | `ResponseStatus` (u16 newtype) | `StatusCode` (validated, classified) |

### Python header representation

| Legacy | Canonical | Limitation |
|--------|-----------|------------|
| `Response.headers: HashMap` | `HeaderBlock: Vec<HeaderField>` | HashMap loses duplicates |

**Migration**: Python handlers using `Response(headers={"Set-Cookie": "a=1"})`
cannot represent duplicate headers. For duplicate headers, use the
static-responder path which preserves duplicates through `HeaderMapPlan`.

## StatusCode Range Change

`StatusCode` now only accepts values in the 100–599 range (standard three-digit
HTTP status codes). Values below 100 and above 599 are no longer valid.

| Before | After | Impact |
|--------|-------|--------|
| `StatusCode` accepted 1–999 | `StatusCode` accepts 100–599 | `StatusCode::new(0)` through `StatusCode::new(99)` and `StatusCode::new(600)` through `StatusCode::new(999)` now return `Err(InvalidStatus)` |

This aligns with HTTP/1.1 syntax requirements: status codes are always
three-digit integers. Values below 100 are not defined by HTTP/1.1 and have no
semantic meaning in eggserve's response pipeline.

**Migration**: If you were using status codes below 100, replace them with
appropriate three-digit codes. The `normalize_metadata()` function enforces this
range for all response producers.

## Deprecation Policy

Deprecated stable items remain functional for at least one minor release after
deprecation is announced. Removal requires explicit release notes and migration
guidance.

### Currently Deprecated

None. All legacy APIs remain stable and functional.

### Internally Retained (not for downstream use)

| Item | Location | Reason |
|------|----------|--------|
| `ResolvedFile::into_std_file()` | `primitives::secure_root` | Python bindings only; behind `python-bindings-internal` feature |
| `ResolvedFile::into_parts()` | `primitives::secure_root` | Python bindings only; behind `python-bindings-internal` feature |
| `ResolvedFile::from_parts()` | `primitives::secure_root` | Python bindings only; behind `python-bindings-internal` feature |

These methods are disabled by default and are not part of the public contract.

## Plan 087: Structured Logging

### --log-format json behavior change

`--log-format json` now emits valid JSON Lines (one JSON object per line on stderr). Previous versions emitted a placeholder format that was not guaranteed to be parseable.

**Migration**: Any tooling parsing `--log-format json` output must accept standard JSON Lines. The schema includes `schema_version`, `severity`, `event`, `timestamp`, `message`, `connection_id`, `request_seq`, and `fields`.

### Operational events

All operational events (connection lifecycle, request handling, listener errors, shutdown) now emit structured log events via the `ops` module. Previously, many of these events were not logged or used ad-hoc `eprintln!` output.

### Connection IDs

Connections are now assigned a unique 64-bit connection ID at accept time. This ID is included in all connection-scoped and request-scoped log events.

### Listener error backoff

Backoff for transient listener errors now resets on successful accepts. Previously, backoff accumulated without reset.

### Fatal accept errors

Fatal accept errors (unknown `io::ErrorKind` variants) now terminate the accept loop immediately. Previously, the loop retried these errors with backoff, which was incorrect for truly fatal conditions.

## Plan 077: Runtime Timeout Semantics and Structured Shutdown

### response_write_timeout → connection_total_timeout

The `response_write_timeout` field has been renamed to `connection_total_timeout` to accurately reflect its behavior. The field wraps the entire Hyper connection future (total connection lifetime), not individual response writes.

| Before | After | Change |
|--------|-------|--------|
| `Limits::response_write_timeout` | `Limits::connection_total_timeout` | Renamed; same default (60s) |
| `RuntimeConfig::response_write_timeout` | `RuntimeConfig::connection_total_timeout` | Renamed; same default (60s) |
| `RuntimeConfigBuilder::response_write_timeout()` | `RuntimeConfigBuilder::connection_total_timeout()` | Renamed; same default (60s) |
| `--response-write-timeout` (CLI) | `--connection-total-timeout` (CLI) | Renamed; same default (60s) |
| `response_write_timeout_secs` (Python) | `connection_total_timeout_secs` (Python) | Renamed; same default (60s) |

**Migration**: Replace all references to `response_write_timeout` with `connection_total_timeout`. The behavior is unchanged — it remains a total connection lifetime limit. If you were relying on this timeout to close stalled writes, note that it still functions as a hard deadline for the entire connection.

> **Plan 164 update**: the `response_write_timeout` name now exists again with
> different, no-progress semantics (close after 30s default with zero forward
> socket progress while a response is outstanding; steady progress never
> trips it). It is unrelated to the pre-077 total-lifetime field above. The
> old name was reused deliberately and documented in
> [the timeout reference](timeout-reference.md#6-connection-total-timeout).
> A progress-aware write timeout (inactivity-based) is implemented.

### Zero-duration timeout validation

`RuntimeConfigBuilder::build()` rejects zero-duration values for all timeout fields except `connection_total_timeout`, where zero explicitly disables the total lifetime ceiling.

| Field | Minimum | Default | Error on zero |
|-------|---------|---------|---------------|
| `header_read_timeout` | > 0 | 10s | Yes |
| `connection_total_timeout` | > 0, or zero to disable total lifetime | 60s | No (zero is an explicit policy sentinel) |
| `handler_timeout` | > 0 | 30s | Yes |
| `body_read_timeout` | > 0 | 30s | Yes |
| `graceful_shutdown_timeout` | > 0 | 10s | Yes |

**Migration**: Zero remains invalid for every timeout except `connection_total_timeout`. All other timeout fields require a positive value.

### Additive direct-server embedding in 0.2.1

The 0.2.1 Rust patch adds `ServerHandle::into_parts()` in
`eggserve-server`, yielding a cloneable shutdown control and a typed,
cancellation-safe completion authority. Use the typed path when unexpected
runtime termination must be observed; the existing `ServerHandle::wait(self)
-> ()` remains source-compatible and discards terminal detail. The new
`RuntimeConfigBuilder::disable_connection_total_timeout()` convenience sets
the existing duration field to zero. Its 60-second default is unchanged and
all independent request, idle, write, admission, and shutdown bounds remain.
The leaf-only combined example is tested in
`crates/eggserve-server/tests/downstream_embedding.rs`.

### Shutdown observability

The `ShutdownComplete` operational event now includes the abort count (`aborted=N`) when tasks are forcibly terminated. The `ForcedShutdownStarted` event is now emitted before `tasks.abort_all()` when the grace deadline expires.

**Migration**: If you are parsing operational log output, update parsers to handle the new `(aborted=N)` suffix in `ShutdownComplete` messages and the new `ForcedShutdownStarted` event type.

## Plan 078: Custom-Service Ownership and Connection Metadata

### Removed: `ServerBuilder::build_with_service()`

The `build_with_service()` method accepted a service value but silently discarded it. The service had to be supplied again at `start_with_service()`. This method has been removed.

| Before | After | Change |
|--------|-------|--------|
| `ServerBuilder::build_with_service(svc)` | `ServerBuilder::build()` + `.start_with_service(svc)` | Removed; use `start_with_service()` |

**Migration**: Replace `server.build_with_service(svc)` with `server.build()` and pass the service to `start_with_service()`.

### Python: `Request.local_addr` and `Request.scheme`

The Python `Request` object now includes `local_addr` (the server's local socket address) and `scheme` (`"http"` or `"https"`). The `remote_addr` field is now populated from the actual transport peer instead of being `None`.

| Field | Before | After |
|-------|--------|-------|
| `Request.remote_addr` | `None` (always) | Real peer socket address string (e.g., `"127.0.0.1:54321"`) |
| `Request.local_addr` | Not present | Real local socket address string (e.g., `"127.0.0.1:8000"`) |
| `Request.scheme` | Not present | `"http"` or `"https"` |

**Migration**: No action required for existing code. The new fields are additive. If you were working around `remote_addr` being `None`, the workaround is no longer needed.

### Connection metadata reflects transport peer

Connection metadata (`remote_addr`, `local_addr`, `scheme`) reflects the transport-level peer, not the end-client identity. When eggserve is behind a reverse proxy, `remote_addr` will be the proxy's address. End-client identity requires explicit proxy-header validation (see `docs/deployment.md`).

## Plan 163: Transport-neutral connection driver and ConnectionInfo evolution

### ConnectionInfo fields are now Optional

`ConnectionInfo` fields `local_addr` and `remote_addr` are now `Option<SocketAddr>` instead of mandatory `SocketAddr`. TCP transports provide `Some(addr)`; non-socket transports (e.g., memory channels, piped I/O) expose `None`. Scheme and TLS remain caller-asserted.

| Before | After | Change |
|--------|-------|--------|
| `ConnectionInfo.local_addr: SocketAddr` | `ConnectionInfo.local_addr: Option<SocketAddr>` | TCP = `Some`, non-socket = `None` |
| `ConnectionInfo.remote_addr: SocketAddr` | `ConnectionInfo.remote_addr: Option<SocketAddr>` | TCP = `Some`, non-socket = `None` |

New helpers: `with_socket_addrs()`, `without_socket_addrs()`, `socket_endpoints()` → `Option<SocketEndpoints>`, `has_socket_endpoints()` → `bool`. `SocketEndpoints` is a struct with `local`/`remote: SocketAddr`.

**Migration**: Wrap existing addr access in `.unwrap()` or `?` for TCP-only code. Use `socket_endpoints()` when both must be present, or `has_socket_endpoints()` as a guard.

### Transport-neutral connection driver

`eggserve-core::server::connection` now exposes a transport-neutral driver:

- `serve_http1_connection(io, service, config, context, runtime_state, shutdown)` — canonical HTTP/1 driver over any `AsyncRead + AsyncWrite`.
- `serve_http1_connection_with_id(..., conn_id)` — same, with explicit connection ID for log correlation.
- `ConnectionContext::for_tcp(local_addr, remote_addr, tls_info)` — TCP context.
- `ConnectionContext::for_non_socket(scheme, tls_info)` — non-socket context (no addresses).
- `ConnectionShutdown::new()` — shutdown token; clone for select.
- `ConnectionOutcome` — return type: `Normal`, `ClientError`, `HeaderTimeout`, `IdleTimeout`, `WriteTimeout`, `TotalTimeout`, `Shutdown`, or `Internal`.
- `RuntimeState::new(&config)` — shared admission pool; construct once, `Arc::clone` per connection. `new_for_testing` is hidden.

Raw Hyper `serve_connection` is now crate-private. TCP `Server` shares the same pipeline via `serve_http1_connection_with_id`.

### Python: ConnectionInfo local/remote are Optional

Python `ConnectionInfo` `local_addr` and `remote_addr` are now `Optional[str]` (default `None`). Existing positional string construction still works. Callers must check for `None` instead of assuming present.

## Plan 165: Response privacy policy and `server_header` migration

`RuntimeConfig::server_header: Option<String>` is replaced by
`RuntimeConfig::response_policy: ResponsePolicy` (experimental; `server` module
may change pre-1.0). `StaticPolicy` gains `static_metadata: StaticMetadataPolicy`;
`ServeConfig` gains `error_policy: ErrorRepresentationPolicy`.

| Before | After | Change |
|--------|-------|--------|
| `config.server_header` | `config.response_policy.server_identification` / `config.server_header_value()` | Field moved into policy |
| `RuntimeConfigBuilder::server_header(..)` | same method (still exists) | Now sets `response_policy.server_identification` |
| `plan_file_response_with_preconditions(..)` | same + `plan_file_response_with_preconditions_and_metadata(.., StaticMetadataPolicy)` | Old function preserves defaults (emit both) |
| `StaticPolicy { directory_listing, symlinks, dotfiles }` | add `static_metadata: StaticMetadataPolicy::standard()` or `..Default` | New field, additive |
| `ServeConfig { .. }` without `error_policy` | add `error_policy: Minimal` or `..ServeConfig::default()` | New field, additive |

**Migration**: Replace `config.server_header` reads with
`config.server_header_value()` or `config.response_policy.server_identification`.
Builder `.server_header(..)` keeps working. For struct literals, add
`..Default::default()` / `..ServeConfig::default()` or the new fields
explicitly. Hyper automatic `Date` is now disabled (`auto_date_header(false)`);
EggServe `DatePolicy` (`SystemClock` default, `Custom(provider)`, `Suppress`)
is the runtime authority by default. Direct H1 callers can explicitly
transfer successful service-response Date/Server ownership through
`H1ConnectionPolicy`. `ResponsePolicy::minimal_fingerprint()` +
`StaticMetadataPolicy::minimal_fingerprint()` is the generic
minimal-fingerprint profile (minimizes signals, does not claim
un-fingerprintability).

## Plan 346: opt-in static eepsite origin

`ResponsePolicy::minimal_fingerprint()` now omits `Date`; standard runtime
defaults are unchanged. Existing callers that intentionally emit `Date` with
the minimal preset must set `DatePolicy::SystemClock` or a trusted
`DatePolicy::Custom` explicitly. Use
[`StaticEepsite`](deployment.md#opt-in-static-eepsite-origin) for the
caller-owned, static-only HTTP/1 profile.

## Plan 173: octet-preserving canonical HTTP metadata

`HeaderValue` is now byte-preserving. `as_str() -> &str` (infallible) is
removed; use `as_bytes() -> &[u8]` for forwarding and `to_str() ->
Result<&str, HeaderValueTextError>` for checked text interpretation.

| Before | After | Change |
|--------|-------|--------|
| `HeaderValue::new("text")?.as_str()` | `HeaderValue::new("text")?.to_str()?` | Fallible text access |
| `block.get_first("x")?.as_str()` | `block.get_first("x")?.to_str()?` | Fallible at interpretation |
| `HeaderValue::new(s)` only | `HeaderValue::from_bytes(b)` / `from_static_bytes(b)` + `push_bytes(..)` | Opaque obs-text without UTF-8 coercion |
| `value.as_str().is_empty()` | `value.is_empty()` / `value.as_bytes().is_empty()` | Byte-length checks |

Validation matches `http::HeaderValue::from_bytes` (`HTAB`, `SP`–`~`,
obs-text `0x80`–`0xFF`; rejects `CR`/`LF`/`NUL`/`DEL`/`CTL`s). Leading/trailing
`SP`/`HTAB` are still stripped as a deliberate `OWS` invariant (RFC 9110
field-line parsing), for both text and byte constructors. Inbound conversion
(server transport pipeline) and outbound conversion
(`to_hyper_response`) preserve exact octets; protocol headers (`Content-Length`,
`Connection` tokens, conditionals/range) perform checked `to_str()` at the
point of interpretation. `Display` for `HeaderValue`/`HeaderBlock` is lossy
diagnostic only — never use it for wire conversion.

`RequestTarget` gains truthful byte accessors (`raw_bytes()`, `path_bytes()`,
`query_bytes()`) over the accepted origin-form bytes. `/path` and `/path?`
deliberately canonicalize identically (`query() == None`).

Python stdlib-shaped surfaces remain text-only: opaque request headers are
omitted from `Request.headers`/`header_items` and `HeaderBlock` getters/iteration
rather than lossily coerced. Rust canonical primitives are byte-correct;
Python facades enforce the text subset.

**Migration**: replace `as_str()` on `HeaderValue` with `to_str()?` (or
`as_bytes()` for forwarding). Add `HeaderValueTextError` to imports where the
error type is named. No `Hyper` types enter the canonical API; the remaining adapter is `to_hyper_response()` (inbound `RequestHead::try_from_hyper()` removed in 0.2, Plan 217).

## Plan 174: deferred request-body ownership and request lifecycle

Additive only; no source break for conventional handlers.

- `Request` gains `lifecycle()` / `lifecycle_clone()` /
  `into_parts_with_lifecycle()`; existing `into_parts()` tuple arity is
  preserved. `RequestBody::lifecycle()` exposes the same shared allocation.
- `RequestLifecycle` (`cancelled()`, `is_cancelled()`,
  `cancellation_reason()`, plus `is_body_complete()` / `is_body_active()`)
  with reasons `PeerDisconnected` / `ServerShutdown` / `ConnectionTimeout`
  / `TransportFailure` (first wins, best-effort classification).
- Ownership-derived delegation: moving `RequestBody` into a task keeps it
  `Active` past `Service::call` return; dropping an incomplete
  network-backed body marks `Abandoned` and forces safe close.
  Reuse waits for body `Complete`; abandonment never parses trailing bytes
  as a request. In-memory bodies never force close.
- Timeout split is compatibility-preserving: Stream `Service::call` still
  runs under `min(body_read_timeout, handler_timeout)` during the call
  (disambiguated via lifecycle state); after response-start with an `Active`
  body the remaining `body_read_timeout` continues via watchdog.
  `handler_timeout` bounds response-start only. `max_in_flight_requests`
  bounds pre-response `Service::call` only; downstream app-task budgets are
  downstream-owned. See [timeout-reference.md](timeout-reference.md) and
  [downstream-app-server.md](downstream-app-server.md).

## Plan 197: application-service contract stabilization (experimental, additive)

Additive only; the Plan 175 common path is preserved.

- `Request` gains `context()` / `new_with_context()` /
  `into_parts_with_context()` backed by the new `RequestContext`
  (`connection()` + `lifecycle()` today; interim/tunnel capabilities attach
  there in Plans 198-199). Existing `connection()` / `lifecycle()` /
  `into_parts()` / `into_parts_with_lifecycle()` forward to the context and
  keep working. `Request::new()` / `new_with_lifecycle()` signatures are
  unchanged.
- No `ServiceOutcome` was introduced: `Service::call(Request) ->
  Result<Response, ServiceError>` stays the final return. If a future plan
  adds an outcome, it will provide `From<Response>` so ordinary services
  keep compiling.
- `RequestBodyError`, `ServerError`, `RequestCancellationReason`, and
  `ConnectionOutcome` are now `#[non_exhaustive]`. Add a wildcard arm
  (`_ => ...`) to matches; in-crate exhaustive matches keep compiling, but
  downstream exhaustive matches without a wildcard fail with a
  non-exhaustive-pattern error. `ServiceError` stays a struct with a private
  kind — no match migration needed.

## Plan 171: outbound response conversion boundary


### Release note for the `0.2.0` minor transition (historical)

Plan 169 changed the implementation of `primitives::to_hyper_response()` to
support the stable one-owner `ResponseStream` contract: producers are `Send`
but need not be `Sync`, and the internal body uses unsynchronized erasure.
The public function now returns a Hyper response with an opaque
`http_body::Body<Data = bytes::Bytes, Error = std::io::Error>` body instead of
promising the concrete `http_body_util::combinators::BoxBody` type.

The source-compatibility check covered four realistic consumers. Inference-only
calls and generic consumers constrained only by `http_body::Body` compile on
both the 0.1.x API shape and current `main`; an explicit
`hyper::Response<BoxBody<...>>` annotation and a helper returning that named
type compile on the 0.1.x API shape but fail on current `main`. This is an
intentional pre-1.0 breaking transition, not a patch-compatible change.

Migration:

```rust,no_run
use bytes::Bytes;
use eggserve_core::primitives::{to_hyper_response, Response};

fn send_response<B>(response: hyper::Response<B>)
where
    B: http_body::Body<Data = Bytes, Error = std::io::Error>,
{
    // Pass the response to the downstream transport/application server.
    let _ = response;
}

fn convert(response: Response) -> Result<(), Box<dyn std::error::Error>> {
    send_response(to_hyper_response(response)?);
    Ok(())
}
```

Do not name `BoxBody`, `UnsyncBoxBody`, or another concrete erased body type.
The `ResponseStream` producer remains one-shot and `Send + 'static`; `Sync`
is not required and concurrent polling is unsupported. The former public
`to_hyper_response_with_file_stream_semaphore()` helper is now runtime-internal
and is not a supported downstream API.

## Plan 179: canonical runtime limit authority (experimental, additive)

Shared runtime defaults/validation are owned once by the crate-private
`eggserve_core::runtime_limits` kernel. No public field, default, or accepted
range changed; error text remains field-identifying and is joined with `"; "`
when several constraints fail.

Two additive, experimental API points guard hand-constructed configs (fields
are public, so builder checks alone are insufficient):

- `RuntimeConfig::validate()` — full check (shared kernel + `ResponsePolicy`).
- `RuntimeState::try_new()` — validated constructor (preferred);
  `RuntimeState::new()` now validates and panics with context instead of
  reaching semaphore/Hyper panics.

`ServerBuilder::build()` / `static_service()`,
`Server::start_with_service()`, and the caller-owned
`serve_http1_connection(_with_id)` entry enforce the same validation
(caller-owned invalid configs log and return `ConnectionOutcome::Internal`).
`try_from_serve_config()` projects through the single
`RuntimeConfig::from_shared_runtime` helper; static listing/extra-header
budgets stay service-owned.

Migration: replace `RuntimeState::new(&config)` with
`RuntimeState::try_new(&config)?` where the config is hand-built or
untrusted. Valid default/builder configurations require no change.

## Plan 215: direct embeddable H1 runtime (experimental, pre-1.0 moves)

`eggserve-server` is now the implementation home of the mature H1 runtime.
`eggserve_core::{ops, policy, runtime_limits}` and
`eggserve_core::server::{errors, response_policy}` are compatibility
re-exports of the direct modules; the shared limit authority moved from the
crate-private `eggserve_core::runtime_limits` kernel to public
`eggserve_server::runtime_limits` (messages unchanged). Direct primitives
widen the runtime-adapter surface (`RequestShared`,
`BodyLifecycleState`, `WireTrailerSlot`/`new_wire_slot`, body-sharing
constructors/observers, `ResponseStream::into_parts`,
`runtime_error_with_policy`).

| Before | After | Change |
|--------|-------|--------|
| `eggserve_server::service_fn(f)` returns `F` | returns `ServiceFn<F>` | Both implement `Service`; `start_with_service(service_fn(..))` keeps compiling. New: `service_fn_head`, `service_fn_with_policy` |
| `ServiceError::rejected(status)` | `ServiceError::rejected(status, message)` | Message-bearing rejection (matches compatibility shape); update static/custom services with a short reason |
| `eggserve_server::{RuntimeConfig, ServerError, Server, ServerBuilder, ServerHandle}` (minimal) | mature shapes (`config::RuntimeConfig` H1 field set, 10-variant `errors::ServerError`, listener/prebound `Server` with `wait()`/`ops_snapshot()`) | Direct embedders adopt the new fields/builders; nothing in-repo outside the crate used the old shapes |
| `primitives::to_hyper_response()` (compat) | `eggserve_server::adapters::to_hyper_response()` for direct use | Compat path delegates to the single authority over identical types (Plan 217); behavior parity covered by `direct_h1_parity` plus `direct_service_convergence` |

Plan 217 finishes service/request convergence (see
`crates/eggserve-core/tests/direct_service_convergence.rs`): the direct
driver follows the ordinary HTTP path for upgrade/CONNECT intent (denial
stays ordinary HTTP), and compatibility H1/H2 dispatch through the same
canonical `Service` contract. See `release/plan-215-direct-runtime-parity.md`.

## Plan 216: direct generic tunnel/upgrade parity (experimental, pre-1.0 moves)

Tunnel ownership moves toward the direct crates with no new service model:

- Neutral intent vocabulary (`TunnelKind`, `ProtocolName`, `TunnelRequest`,
  `TunnelError`, bounds, H1/`:protocol` classifiers, handshake validator)
  is owned once by `eggserve-primitives::tunnel` (Hyper/Tokio-free).
  `eggserve_core::primitives::{tunnel, header_block, authority}` re-export
  the direct implementations, so existing import paths keep resolving with
  identical APIs.
- Transport execution (`TunnelCapability`, `TunnelIo`, acceptance state,
  H1 detection, bounded bridging) is owned once by
  `eggserve-server::tunnel`. Compatibility H1/H2 validate through the
  shared neutral helpers and run the shared `run_tunnel` future — the
  duplicate H1 parser/state machine/bridge is deleted
  (`server/connection/tunnel.rs` is gone).
- Compatibility `RequestContext::take_tunnel()` was preserved through Plan
  216: it yielded the thin compatibility capability (same method names), whose
  `accept` delegated to the direct authority and converted only the handshake
  response shape. Ordinary services (no tunnel use) required no change.
- Direct services use the additive `Service::call_with_tunnel`
  (or `service_fn_with_tunnel`); the default drops the capability so
  existing `Service::call` implementations deny with ordinary HTTP
  unchanged. Validated intent is visible cloneably via
  `RequestContext::tunnel_request()` on both stacks.

## Plan 217: direct service/request convergence (experimental, pre-1.0 moves)

Canonical request/service types converge on the direct crates; `eggserve-core`
keeps facades plus H2 transport glue (no second envelope, taxonomy,
normalization, or state machine):

- `eggserve_primitives::Request`, `RequestContext`, body/lifecycle, response,
  authority, header, and tunnel vocabulary are the canonical types. Core
  `primitives::{method, request_target, trailers, proxy, connection_info,
  body, http, incomplete_body_policy, interim, request_body_error,
  request_body_policy, request, request_body, request_lifecycle,
  request_context, request_head, version, response, response_stream,
  canonical, tunnel}` are facades (`pub use eggserve_primitives::...`).
- `eggserve_server::Service` is the single contract for direct H1 and
  compatibility H2. Core `server::service` re-exports it
  (`service_fn`, `service_fn_head`, `service_fn_with_policy`,
  `service_fn_with_tunnel`, `ServiceFn`, `TunnelServiceFn`, `ServiceFuture`
  included); H2 dispatches via `call_with_tunnel` with the shared
  `run_tunnel` future.
- Compatibility `primitives::to_hyper_response()` delegates to
  `eggserve_server::adapters::to_hyper_response()` over identical types.
- Removed in the 0.2 line (use the replacement):
  - `RequestContext::with_tunnel` / `take_tunnel` / `tunnel_shared` /
    `tunnel_sidecar` → `RequestContext::with_tunnel_request` (intent) +
    `Service::call_with_tunnel` (acceptance). Tunnel-aware services migrate
    from `service_fn(|req| { req.context().take_tunnel() })` to
    `service_fn_with_tunnel(|req, tunnel| { ... })`.
  - `RequestHead::try_from_hyper` → server transport pipeline (canonical
    types stay Hyper-free; build heads via `new`/`new_with_authority`).
  - `HttpVersion: TryFrom<hyper::Version>` → server pipeline version mapping.

Migration (tunnel services only; all other services keep compiling):

```rust,no_run
// Before (0.1):
let svc = service_fn(|req: Request| async move {
    let Some(tunnel) = req.context().take_tunnel() else {
        return Ok(ordinary_response());
    };
    tunnel.accept(headers, handler)
});
// After (0.2):
let svc = service_fn_with_tunnel(|req: Request, tunnel| async move {
    let Some(tunnel) = tunnel else {
        return Ok(ordinary_response());
    };
    tunnel.accept(headers, handler)
});
```

| Before | After | Change |
|--------|-------|--------|
| Tunnel handler `\|io: TunnelIo, lifecycle: RequestLifecycle\|` | `\|io: TunnelIo\|` + captured lifecycle | Handlers own only IO; capture `req.lifecycle_clone()` (or the context lifecycle) in the closure when cancellation is needed. Applies to direct (`eggserve_server`), compatibility (`eggserve_core`), H3, and Python-bridge handlers |
| `Response::is_tunnel()` (compat) | Always `false` | Handoff is observed out-of-band by the pipeline (sidecar), never inside the value. `with_tunnel_acceptance` / `take_tunnel_acceptance` are removed; ordinary responses cannot forge handshakes either way |
| `eggserve_core::server::connection::tunnel` | Removed | H1/H2 run the shared `eggserve_server::tunnel::run_tunnel` future; H3 keeps its stream bridging under Plan 213 |

Migration (tunnel handlers only; all other services keep compiling):

```rust,no_run
// Before:
let handler = |mut io: TunnelIo, lifecycle: RequestLifecycle| async move {
    tokio::select! {
        _ = lifecycle.cancelled() => {}
        // ... codec ...
    }
};
// After:
let lifecycle = req.lifecycle_clone();
let handler = |mut io: TunnelIo| async move {
    tokio::select! {
        _ = lifecycle.cancelled() => {}
        // ... codec ...
    }
};
```

## Plan 225: compatibility-facade closure (no migration required)

Plan 225 closes the 217–224 program by proving `eggserve-core` is a
compatibility facade rather than an implementation authority. No public
import path changes and no behavior changes follow from it:

- The deleted `primitives/canonical/` submodule copy was unreferenced dead
  code next to the `canonical.rs` facade; all `eggserve_core::primitives::`
  paths resolve to the same direct types as before.
- The removed `phf` dependency was a leftover manifest edge; the MIME table
  lives once in `eggserve-static` and no public API changes.
- New Rust consumers should depend directly on the smallest leaf crate they
  need (`eggserve-primitives`, `eggserve-server`, `eggserve-static`,
  `eggserve-h3`); the leaves are reachable through
  `eggserve_core::layers` during the 0.2 compatibility window.

`eggserve-core` itself is not deprecated by this plan: the extended server
orchestration (`ServeConfig`/`try_from_serve_config`, full TLS/H2/H3
`Server`, full `StaticService`, listing budgets, handle lifecycle) stays
supported for 0.x. Any future deprecation or removal of the compatibility
crate requires a separate explicit migration plan with release notes (see
`release/plan-225-compatibility-facade-closure.md`).

## Plan 226: 0.2.0 version transition (metadata only, no code migration)

Plan 226 moves the synchronized package version from `0.1.2` to `0.2.0`
and the workspace MSRV from Rust 1.88 to 1.89. The version move is
release metadata for the breaking stable-Rust API changes already
documented above (direct-crate ownership convergence, outbound
`to_hyper_response` opaque-body transition, tunnel/service-shape moves);
compatibility paths are retained where documented, and the H2/H3
experimental tiers are unchanged.

No user-facing code migration follows from Plan 226 alone beyond the
guidance already in this document. Do not publish the `0.2.0` line as a
`0.1.x` patch; fix forward on `0.2.x`.

## Plan 305: 0.5.0 corrective line (behavior changes from the published 0.4.0)

The `0.4.0` line published on 2026-09-25 predates the defect batch that
landed in the repository immediately after the `v0.4.0` tag. The `0.5.0`
line publishes that batch. Consumers who pinned `eggserve-core = "0.4"`
must widen the requirement to `"0.5"` to receive it; nothing already
published is yanked or altered.

The following request-path behaviors change. Everything not listed here is
unchanged, including the safe defaults (loopback bind, no symlinks, no
dotfiles, no directory listing), the static confinement boundary, and the
H2/H3 experimental tiers.

| Area | 0.4.0 behavior | 0.5.0 behavior |
|---|---|---|
| `If-Match: *` | Succeeds when the file exists, even without an ETag | Requires an ETag (RFC 9110 §13.1.1) |
| `If-Modified-Since` | Evaluated through the date branch when the ETag is suppressed | Not evaluated that way |
| `Range` + `If-Range` | Unsatisfiable range with a failed `If-Range` serves `200` full | Same `200` full, per RFC 9110 §13.1.5, but the precondition is evaluated consistently |
| `If-Range` with a date | — | Uses `<=` |
| Multiple `Range` headers | Second header silently overrides | Joined into `MultipleRanges`, served as `200` full (RFC 9110 §5.2) |
| Header combining | Last-wins for `Range`/`If-Range`/dates | First-wins for `Range`/`If-Range`/dates; comma-join only for `If-Match`/`If-None-Match` |
| `Content-Length` parse | Lenient | Strict `1*DIGIT`; a non-numeric value is a `400` framing error (also for `TRACE`) |
| Unknown-length stream | Accepted with a declared `Content-Length` | Rejects any declared `Content-Length` and duplicates |
| `Http1Upgrade` | Accepts a bare `101` | Requires a protocol |
| `Expect` | Only the first value inspected | Every value inspected; an opaque `Expect` is `417` |
| `ServiceError` wire status | `499` | `500` (the lifecycle still drives the close) |
| `HEAD` error response | Body length collapsed to empty | Carries the `GET` length |
| HEAD-only `EmptyWithLength` | Framing and bytes disagree on non-`HEAD` | Collapsed to `Empty` |
| Body read failure | — | `PrematureEof`/`LengthMismatch` map to `IncompleteError`; a transport error is sanitized; `PathRejected` maps to `PermissionError` |
| HTTP version negotiation | `version_to_http`/`from_state` could panic or silently downgrade | Both return `Result` and fail closed |
| Child path resolution | Did not inherit the confined backslash policy | Inherits it |
| fd-relative resolution | Did not re-apply platform component checks | Re-applies them |
| Buffer export failure | Truncated the stream silently | Fails the stream |
| Listener/address pairing | Could be mispaired and panic | Carried as one value; cannot be mispaired |
| Shutdown drain | Not bounded by `graceful_shutdown_timeout` | Bounded (abort + timeout) |
| Tower adapter `Host` | Did not require the authority to agree with a mutated `Host` | Requires agreement |
| Python sync callback permit | Shed with `503` instead of queueing | Keeps the documented queue-behind-permit contract; the fail-fast shed stays on the separate async task limit |
| Python conditional/range lookup | Case-sensitive | Case-insensitive |
| Python stream chunks | Unbounded chunk size | Split at 64 KiB against a byte-bounded channel |
| Python header values | Empty values rejected; `Content-Length` parse untrimmed | Empty values accepted; parse trimmed |

The 0.5.0 line also carries three internal consolidations with **no
observable change**: the runtime error representation has one authority
(`eggserve-primitives::canonical::runtime_error_with_policy`), the HTTP/3
`Alt-Svc` advertisement is single-sourced in `eggserve-primitives`, and the
compatibility `RuntimeConfig` carries four direct-H1 ownership values with
unchanged defaults (see the Plan 308 section below for the source-level
impact of those four added fields).

## Plan 308: compatibility configuration projection parity (experimental; minor transition)

The compatibility `eggserve_core::server::RuntimeConfig` used to project the
direct-H1 defaults onto the direct H1 driver, so a compatibility consumer
could never select anything else. Plan 308 makes the projection carry the
configured values instead.

Four public fields are added to the compatibility `RuntimeConfig`, with the
direct crate's own types and defaults:

| Field | Type | Default |
|---|---|---|
| `http1_request_target_mode` | `Http1RequestTargetMode` | `OriginOnly` |
| `policy_ownership` | `H1PolicyOwnership` | all `EggServe` |
| `admission_ownership` | `AdmissionOwnership` | all `EggServe` |
| `runtime_rejection_presenter` | `Option<Arc<dyn RuntimeRejectionPresenter>>` | `None` |

The matching builder setters (`http1_request_target_mode(..)`,
`policy_ownership(..)`, `admission_ownership(..)`,
`runtime_rejection_presenter(..)`) are additive. The types are re-exported at
`eggserve_core::server::config::{AdmissionOwner, AdmissionOwnership,
H1PolicyOwnership, Http1RequestTargetMode, PolicyOwner,
RuntimeErrorPresentation, RuntimeRejection, RuntimeRejectionKind,
RuntimeRejectionPresenter}`.

**Behavior with no configuration is unchanged.** Every default equals the
previous hardcoded value, so an unconfigured server still rejects
absolute-form request targets, keeps `Date`/`Server` runtime-owned, keeps
admission EggServe-owned, and renders its own runtime rejections. The CLI
grammar (`[OPTIONS] [PORT] [DIRECTORY]`) and the Python public surface are
untouched: no CLI flag and no Python option exposes these knobs.

**Semver classification — minor transition required (the Plan 285 class).**
The compatibility `RuntimeConfig` has public fields, so adding fields is
source-incompatible for consumers that construct it with an exhaustive struct
literal:

```rust
// Before 0.5.0 — compiles on 0.4.x, fails on 0.5.0
let config = eggserve_core::server::RuntimeConfig {
    max_connections: 8,
    max_file_streams: 4,
    ..Default::default()   // OK, but an exhaustive literal is not
};
```

Migration options:

1. Keep the functional-update syntax (`..RuntimeConfig::default()`) — such
   call sites keep compiling unchanged.
2. Replace exhaustive literals with `RuntimeConfig::builder()..build()?` (the
   recommended form; it also applies builder validation).
3. Add the four new fields explicitly when constructing exhaustively.

Exhaustive literals are the only affected pattern. Field reads, the builder
API, the CLI, and the Python facade are unaffected.

The compatibility builder now delegates every shared setter to
`eggserve_server::RuntimeConfigBuilder`; the setter names, semantics,
validation, clamping, and `Option`/`None` handling are unchanged.

## Plan 309: accept-error classification parity (experimental; additive)

The direct runtime's accept loop and the compatibility accept loop now share
**one** classification authority, `eggserve_server::accept_error`. The
compatibility loop's observable behavior is unchanged; the direct loop's is
not.

### What changed in the direct runtime

- Accept errors are now classified by `io::ErrorKind` into transient,
  resource-exhaustion, and persistent categories, with a meaningful severity
  and event kind. Previously every accept error produced one undifferentiated
  `Debug` / `ListenerTransientError` event.
- The backoff is the shared ramp `[1, 2, 4, 8, 50, 100, 250, 500]` ms,
  saturating at 500 ms and resetting after a successful accept. Previously it
  was a flat 10 ms.
- A **fatal** accept error (an `ErrorKind::Other` that is not descriptor
  exhaustion) now ends the accept loop through the server's existing shutdown
  path. Previously it was retried forever.

### What a direct embedder should check

If you read `listener_errors` or match on the accept-error event kind, review
`docs/ops-logging.md` — the severity and event kind for an accept error now
carry the classification. If you relied on the direct server retrying a
persistent accept error indefinitely, that behavior is gone by design.

The compatibility crate's surface is unchanged. The CLI and the Python facade
are unchanged.

## Plan 311: one directory-listing renderer (Python byte change)

The Python facade no longer renders directory listings itself. It now calls the
`eggserve-static` authority (`render_directory_listing`), so the Python and
Rust surfaces emit byte-identical listing HTML and enforce the same
denial-of-service bound.

### What changed

- **Listing bytes (Python clients).** The Python listing body now uses the
  Rust surface's HTML wrapper: `<head>`, `<meta charset="utf-8">`,
  `<title>`, `</head>`, `<body>`, and `<h1>` are separated by newlines instead
  of being concatenated. The listing grows by exactly five bytes (`\n`) for
  any directory; the per-entry `<li>` links and the closing
  `</ul>\n</body>\n</html>\n` are unchanged. Clients that byte-compare a
  listing body must be updated; clients that parse the HTML are unaffected.
- **Listing byte ceiling (Python clients).** A rendered listing larger than
  1 MiB is now refused instead of served. Previously the Python path bounded
  only the entry count (4096) and could emit an arbitrarily large body. The
  refusal is a clean failure: the native `StaticResponder.respond()` raises
  `RuntimeError` (`directory listing failed: directory listing exceeds
  configured bound`), and the HTTP facade converts it into the same generic
  500 it produces for any other handler failure. The listing is never
  truncated and no partial body is emitted.
- The Rust surface's listing bytes are unchanged.

### What a Python embedder should check

- If you compare a listing body byte-for-byte (or snapshot it), update the
  expectation to the Rust surface's format.
- If you serve directories whose rendered listing can exceed 1 MiB (roughly
  2000 long-named entries), expect a generic 500 instead of a large 200
  response. Reduce the entry count or split the directory.
- No constructor signature, default, or public symbol changed; the listing
  response is still `200` with `Content-Type: text/html; charset=utf-8`, and
  listings remain opt-in.

`eggserve-static` gained two additive public items (`render_directory_listing`,
`DEFAULT_MAX_LISTING_ENTRIES`, `DEFAULT_MAX_LISTING_RESPONSE_BYTES`);
`eggserve_core::limits::DEFAULT_MAX_LISTING_ENTRIES` is now a re-export of
the static authority's constant (same value, 4096).

## Plan 316: Windows directory-buffer layout (patch-level behavior fix)

`eggserve-static` owns the NT `FILE_ID_BOTH_DIR_INFO` record layout. Plan 316
made that layout a single authority: the platform-neutral parser's constants
were already correct, and the second definition — a hand-rolled FFI struct in
`fs/windows.rs` — was wrong on every offset. The struct was deleted rather
than realigned, and the two defects it had caused in `get_file_id` were fixed
with it.

### What changed

- **`parse_directory_buffer(buf, 0)` now returns an empty vector.** It
  previously returned one entry, because the entry budget was checked after
  the first push. The budget is now honored as an upper bound on the number
  of entries returned. For every `max_entries >= 1` the behavior is
  bit-for-bit unchanged.
- The public API shape is unchanged: `parse_directory_buffer`,
  `DirectoryEntryRecord`, `DirectoryEntryKind`, and `DirBufParseError` keep
  their signatures, variants, and meanings.
- `get_file_id` now returns the stable 8-byte `FileId` instead of the low
  half of `CreationTime`, and its buffer is sized from the real 104-byte
  header. It has no production caller today, so no consumer sees a change
  today — but it is now correct, and it is no longer a latent trap for the
  first caller.

### What is explicitly not a change

- The Windows directory-listing path was **already** decoding real kernel
  buffers correctly: `NtQueryDirectoryFile` feeds the platform-neutral parser
  directly, and the parser's offsets were right. The committed fuzz corpus
  was wrong, not the parser, which is why the corpus looked like it was
  rejecting real listings.
- The confinement boundary, the listing semantics, the dotfile and reparse
  policies, and the response format are unchanged.

This is a **patch** release event for `eggserve-static`.

## Plans 313 and 315: lint policy and dependency consolidation (no migration required)

Neither milestone changes observable behavior.

- **Plan 313** enables `missing_docs` and `clippy::undocumented_unsafe_blocks`
  in the root lint table and adds the doc comments and `SAFETY:` comments
  they require. The doc comments are visible on docs.rs — a consumer reading
  the published documentation sees more, not less. No public item was
  removed, renamed, or made private, and no `unsafe` block's logic changed.
- **Plan 315** moves shared dependency versions into a root
  `[workspace.dependencies]` table. The published crates materialize the same
  dependency requirements and the same feature sets, and all three lockfiles
  are byte-identical before and after. A consumer's build is unchanged, and
  the `rustls` `0.23.45` security floor (RUSTSEC-2026-0285) remains in force
  in every constraining manifest.
- **Plan 318** raises the manifest `rustls` floor from `0.23.45` to
  `0.23.46`. The resolution does not move: every lockfile in this repository
  already resolved `rustls 0.23.46`, and all three lockfiles and the
  resolved feature sets are byte-identical before and after. What changes is
  what these crates *accept*: a consumer that pins `rustls = "=0.23.45"` in
  their own manifest can no longer unify to that release alongside these
  crates, which is the point — `0.23.45` carries RUSTSEC-2026-0346, -0347,
  -0348, and -0349. A consumer pinned to `=0.23.45` must move to `0.23.46`
  or later. The floor is now protected by a gate rule
  (`check_plan318_rustls_floor`) that fails when any constraining manifest,
  including the excluded Python crate, declares a lower floor.

## Plan 321: forwarded-metadata trust follows the transport (security correction)

`trusted_proxy.trust_unix` previously meant "any connection with no socket
peer address is trusted", which included caller-owned byte streams driven
through `serve_http1_connection` / `serve_http_connection`. It now means what
its documentation always said: a runtime-owned Unix-domain listener is
trusted for `Forwarded` / `X-Forwarded-*` metadata. The trust decision uses an
internal transport kind recorded by the accepting owner.

| Transport | `trust_unix = true` | Behavior |
|---|---|---|
| Runtime-owned Unix listener (direct or compatibility accept loop, including systemd-adopted listeners) | yes | trusted (unchanged) |
| Runtime-owned TCP/TLS/QUIC listener | yes | peer/CIDR policy only (unchanged) |
| Caller-owned stream via any public driver, including `ConnectionContext::for_unix()` | yes | **ignored** (corrected) |

**Migration.** An embedder that relied on `trust_unix` to adopt forwarding
metadata on a caller-owned stream loses that implicit trust. This is a
security correction: the runtime did not accept that peer and cannot know who
is on the other end. There is no replacement implicit opt-in. If the outer
transport genuinely controls the peer, terminate the forwarding metadata
there, or expose the trusted identity through your own service state. Raw
peers, canonical `Host`, and the request target were never rewritten and are
unchanged.

The Python facade's `trust_unix_local` passes through to the same native
policy; runtimes that own a Unix listener keep working, and no Python
signature changed.

## Breaking Change Policy

Patch releases preserve stable source compatibility. Before 1.0, intentional
breaking changes to stable Rust APIs require an explicit minor-version
transition (for example `0.1.x` → `0.2.0`), release notes, and migration
guidance. Experimental APIs may change under their separately documented
policy. Enum variant additions to stable enums are breaking changes.
