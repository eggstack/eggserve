# Public API boundary

This document defines the public API surface of `eggserve-core` and the rules for evolving it.

## Overview

`eggserve-core` exposes a deliberate, narrow public boundary through the
`primitives` module for compatibility over the direct authorities. Plan 214 makes the direct layers
the implementation homes for new consumers: `eggserve-primitives` owns
canonical values,
`eggserve-server` owns generic transport and `Service`, and
`eggserve-static` owns filesystem specialization. The compatibility paths
remain supported during migration; Plan 225 proves the crate is a
compatibility facade (facades, adapters, documented orchestration) with no
second security/protocol authority and a topology-gated module inventory; see
[`architecture/crate-topology.md`](../architecture/crate-topology.md).
For direct H1 + Tower composition, depend on `eggserve-server` and enable its
`tower` feature. Core's static dependency remains unconditional by design.

## Public modules

| Module | Visibility | Stability | Purpose |
|--------|------------|-----------|---------|
| `primitives` | `pub` | Stable (semver-considered) | Core types for embedding: path validation, policy enforcement, rejection taxonomy |
| `primitives::interop` | `pub` | Stable (semver-considered, `http-interop` feature) | Compatibility re-export of `eggserve_server::interop`; native remains authoritative |
| `config` | `pub` | Stable-ish | `ServeConfig`, `ServeState`, `StartupSummary` |
| `limits` | `pub` | Stable-ish | `Limits` (connections, streams, timeouts) |
| `policy` | `pub` | Stable-ish | `StaticPolicy`, `DirectoryListingPolicy`, `SymlinkPolicy`, `DotfilePolicy`, `StaticMetadataPolicy`, `ErrorRepresentationPolicy` |
| `server::service` | `pub` | Experimental | Explicit-context `handle_request` adapter; use `server::Server` for new integrations |
| `server::tower` | `pub` | Experimental (`tower` feature) | Compatibility re-export of server-owned `TowerToEggserve` / `EggserveToTower` adapters |

## Plan 214 direct crates

| Crate | Use when | Dependency boundary |
|-------|----------|---------------------|
| `eggserve-primitives` | Only canonical application values are needed | Transport-neutral `bytes`/`futures-util` only |
| `eggserve-server` | A generic HTTP runtime and `Service` are needed | Primitives plus transport dependencies; no static/core edge |
| `eggserve-static` | Confined static-file serving is needed | Primitives, server, and target-gated filesystem support |

Two supported profiles, no tier change: the direct generic H1 substrate
above, and `eggserve-core::server` for compatibility/multiprotocol
composition (H2, extended TLS/listener/proxy integration, H3 facade).
`eggserve-core` is not deprecated; direct `eggserve-server` does not gain
H2/TLS capability from its accepted inert `http2`/`tls` feature names;
H2/H3 remain experimental; canonical application types remain Hyper-free.

### Direct server supervision and total lifetime

`eggserve-server` keeps the existing `ServerHandle` methods and adds
`into_parts()` for an independent, cloneable `ServerControl` and single-owner
`ServerCompletion`. Critical supervisors should select on the typed
`completion.wait()` result and retain the control half for external shutdown.
The future borrows the completion so it is cancellation-safe in
`tokio::select!`. The legacy `wait(self) -> ()` remains compatible and
intentionally discards terminal details. Dropping an unfinished completion
requests graceful shutdown.

`RuntimeConfig.connection_total_timeout` remains a `Duration` for source
compatibility. Its default stays 60 seconds; explicitly setting
`Duration::ZERO` disables only the total connection lifetime. Header, handler,
body, idle, response-write, admission, request-count, and shutdown limits
remain active. The compatibility configuration builder shares the same
validation and runtime semantics.

### Compatibility runtime configuration reach (Plan 308)

`eggserve_core::server::RuntimeConfig` is a compatibility facade over
`eggserve_server::RuntimeConfig`. It carries the four direct-H1 ownership
knobs instead of projecting hardcoded defaults, so a compatibility consumer
reaches the same opt-ins a direct embedder does:

| Compatibility field | Compatibility builder setter | Direct counterpart |
|---|---|---|
| `http1_request_target_mode` | `http1_request_target_mode(..)` | `eggserve_server::RuntimeConfig::http1_request_target_mode` |
| `policy_ownership` | `policy_ownership(..)` | `eggserve_server::RuntimeConfig::policy_ownership` |
| `admission_ownership` | `admission_ownership(..)` | `eggserve_server::RuntimeConfig::admission_ownership` |
| `runtime_rejection_presenter` | `runtime_rejection_presenter(..)` | `eggserve_server::RuntimeConfig::runtime_rejection_presenter` |

The field types are the direct crate's own types, re-exported at
`eggserve_core::server::config::{AdmissionOwner, AdmissionOwnership,
H1PolicyOwnership, Http1RequestTargetMode, PolicyOwner,
RuntimeErrorPresentation, RuntimeRejection, RuntimeRejectionKind,
RuntimeRejectionPresenter}` — there are no compatibility duplicates.

Defaults are unchanged: `OriginOnly`, all `EggServe`-owned, no presenter. The
CLI grammar (`[OPTIONS] [PORT] [DIRECTORY]`) and the Python public surface are
untouched; no CLI flag and no Python option exposes these knobs, so
CLI/Python servers keep the EggServe-owned defaults.

Two direct-H1 transfers stay unreachable through the compatibility path:
`H1ConnectionPolicy::with_request_header_bytes_owner` and
`H1ConnectionPolicy::with_response_metadata_ownership`. They are
post-projection `H1ConnectionPolicy` methods rather than `RuntimeConfig`
fields, so the compatibility projection has no field to carry them; reaching
them would require a direct-crate public API addition or a switch of the
compatibility H1 path to the policy-based driver entry point (separate plans).
Runtime error metadata, response framing, and the stripped-header denylist
stay runtime-owned under every ownership configuration.

## Static eepsite embedding (experimental)

[`server::StaticEepsite`](deployment.md#opt-in-static-eepsite-origin) is
an opt-in composition of the existing H1 runtime and static service. It
accepts a pinned document root and serves caller-owned byte streams; no
router dependency, listener, or frontend policy change is implied.

## Internal modules (not public API)

`response` and other `pub(crate)` helpers are internal. External callers must not depend on them. Types from these modules are re-exported through `primitives` where appropriate. The former `fs`/`path`/MIME modules live once in `eggserve-static`; their deleted core copies must not return.

## Primitives module

`primitives::ResolvedResource::IoError` reports an operating-system
resolution failure and must not be treated as `NotFound`. The feature-gated
`ResolvedFile` extraction methods (`into_std_file`, `into_parts`, and
`from_parts`) are internal Python-binding bridges, not general Rust APIs; once
a handle is extracted, the confinement guarantee no longer applies.

The `primitives` module re-exports the following types:

### Path validation

- **`ConfinedPath`** — Parsed, validated path component. `RequestTarget::parse()` is the sole HTTP target-form classifier; `ConfinedPath::from_path_component()` applies percent decoding, path normalization, component validation, and platform checks. `parse()` remains the raw-target compatibility adapter. Methods: `parse()`, `from_path_component()`, `as_str()`, `components()`.

- **`PathPolicy`** — Configuration for path validation. Controls dotfile acceptance and backslash rejection during `ConfinedPath` parsing.

- **`PathRejection`** — Single error type for all path validation failures. Every variant maps to a specific security check.

### Policy types

- **`StaticPolicy`** — Composite security policy for static file serving. Defaults to most restrictive settings via `Default::default()` and `safe_default()`.

- **`DirectoryListingPolicy`** — `Disabled` (default) / `Enabled`. Controls directory listing generation.

- **`SymlinkPolicy`** — `Denied` (default) / `Follow`. Controls symlink following during resolution.

- **`DotfilePolicy`** (from `policy`) — `Denied` (default) / `Serve`. Controls whether dotfiles are served in responses.

- **`PathDotfilePolicy`** (from `path`) — `Denied` (default) / `Allow`. Controls whether dotfile paths are accepted during parsing. Distinct from the policy-level `DotfilePolicy`.

- **`StaticMetadataPolicy`** — `standard()` (emit `ETag` + `Last-Modified`) / `minimal_fingerprint()` (suppress both). Owned by `StaticPolicy.static_metadata`; planner `plan_file_response_with_preconditions_and_metadata`.

- **`ErrorRepresentationPolicy`** — `Minimal` (fixed generic bodies) / `Empty` (no bytes for runtime errors; application `Ok` never rewritten). Owned by `ServeConfig.error_policy` and `ResponsePolicy.error_policy`.

`server::response_policy::{ResponsePolicy, DatePolicy}` is experimental (Rust-only
advanced privacy; CLI/Python keep standards defaults). `ResponsePolicy` is the
default `Date`/`Server`/denylist authority with Hyper automatic `Date` disabled.
Direct H1 can explicitly transfer Date/Server ownership for successful service
responses; runtime failures and framing remain runtime-owned.

`ResponseStream` is a stable, Hyper-free one-shot producer boundary. Its
constructors require `Stream<Item = Result<Bytes, ResponseStreamError>> + Send +
'static`; `Sync` is intentionally not required because the connection task
owns and polls the producer exclusively. `Response` and the internal transport
body remain `Send` for spawned connection tasks, while no cross-task concurrent
polling is supported.

The two intentional public Hyper conversion adapters are:

- ~~`RequestHead::try_from_hyper()`~~ — removed in 0.2 (Plan 217); inbound conversion lives in the server transport pipeline. Formerly fallible inbound conversion from a Hyper
  request into canonical request metadata;
- `primitives::to_hyper_response()` — outbound conversion of a canonical
  response at the low-level transport boundary.

The outbound adapter returns a Hyper response with an opaque body type. Its
stable contract is the `http_body::Body<Data = bytes::Bytes,
Error = std::io::Error>` behavior, not `BoxBody` or another concrete erasure
type. The runtime's semaphore-aware conversion helper is internal. Hyper is
otherwise an implementation dependency of the runtime, not a requirement for
canonical consumers or `Service` implementations.

Plan 276 moves optional ecosystem adapter ownership to `eggserve-server`
without leaking Hyper (see
[http-interop.md](http-interop.md)):

- `eggserve_server::interop` (`eggserve-server/http-interop`) — loss-aware `http` metadata
  conversions, `HttpRequestBody` wrapping canonical `RequestBody` with
  trailers, and
  `response_from_http_body` into the canonical pipeline (EggServe stays the
  framing authority);
- `eggserve_server::tower` (`eggserve-server/tower`) — `TowerToEggserve` (per-request Tower
  clones, no shared mutex) and `EggserveToTower` (adapter-local readiness).

The downstream application-server contract is qualified externally by
`crates/eggserve-core/tests/app_server_consumer.rs` (Plan 175), which uses
only `primitives` + `server` plus ordinary downstream dependencies. The
builder-facing rules live in [downstream-app-server.md](downstream-app-server.md).
Plan 199 supersedes deferred Plan 176 with an experimental generic tunnel:
one-shot `TunnelCapability` via `Service::call_with_tunnel` (0.1 `take_tunnel()` removed in 0.2); H1
`Upgrade`, `CONNECT`, H2/H3 Extended `CONNECT`; H3 generic `:protocol`
blocked by `h3` 0.0.8) plus `accept` returning the validated handshake
`Response` (`101` H1 / `200` otherwise, runtime owns framing, no raw
socket) and bounded single-owner `TunnelIo`; denial stays ordinary HTTP
and WebSocket framing stays downstream. Plan 197
stabilizes this deliberately: `RequestContext` (`connection` + `lifecycle`
plus the Plan 198 bounded `interim()` sender and the Plan 199 one-shot
`tunnel()` capability) is the
single attachment point rather than ad hoc `Request` fields, and the
7-stage commitment/cancellation contract plus `Send + Sync` (no
`poll_ready`) sharing model are normative in
[downstream-app-server.md](downstream-app-server.md) and
`architecture/runtime.md`. The minimal native demonstration is
`crates/eggserve-core/examples/application_service.rs`, and the
Hyper-free contract fixture is
`crates/eggserve-core/tests/application_service_contract.rs`.

## Invariants

Every type in the public API enforces safety invariants at construction time:

1. **No unchecked path exists.** `ConfinedPath` is only representable after passing through the full validation pipeline.

2. **Safe defaults are enforced.** `StaticPolicy::default()` denies all optional behaviors. Callers must explicitly opt in.

3. **Single error type.** `PathRejection` is the only error type for path validation. No stringly-typed errors.

4. **No information leakage.** Rejected paths never reveal filesystem content or structure.

5. **Policy separation.** The path policy (`PathPolicy`) controls request-target acceptance during parsing. The static policy (`StaticPolicy`) controls whether a resolved resource may be served. A custom path policy that permits dotfile paths does not override a static policy that denies dotfile serving.

## Versioning policy

Before 1.0:
- **Patch releases preserve stable source compatibility.**
- **Intentional breaking changes to stable Rust APIs require an explicit minor
  transition**, such as `0.1.x` → `0.2.0`, with release notes and migration
  guidance.
- **Experimental APIs** may change in any non-patch release under their
  separately documented policy.
- Adding public fields to the compatibility `RuntimeConfig` is source-incompatible
  for exhaustive struct-literal construction (the Plan 285 class) and therefore
  requires the minor transition, not a patch release.

After 1.0:
- Follows semver strictly.
- New re-exports in `primitives` are non-breaking additions.
- Removal or renaming of types requires a major version bump.

## Migration guide

Historical type removals/renames and their replacements (for example
`ReadOnlyMethod` → `Method`, `response_write_timeout` → `connection_total_timeout`)
are catalogued in [the migration guide](migration-guide.md).

When a type is removed or renamed:
1. Check `docs/release-process.md` for the release timeline.
2. Use the new type name or re-export path.
3. Run `cargo clippy` — deprecated items emit warnings.
