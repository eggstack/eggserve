# Crate topology

Plans 211–253 establish dependency layers while preserving the historical
`eggserve-core` 0.x source contract. Plan 214 moves the qualified canonical
and static implementations into their direct crates; Plan 215 moves the
mature generic H1 connection runtime into `eggserve-server` with a
direct-vs-compatibility parity suite; Plan 216 moves tunnel authority to the
direct crates; Plan 217 finishes service/request convergence with a single
`Service` contract and canonical request types plus a downstream fixture;
Plan 219 collapses the remaining static/path/filesystem duplication onto
`eggserve-static`, leaving `eggserve-core` with compatibility facades only;
Plan 220 moves the H3/QUIC transport adapter into `eggserve-h3`, leaving
`eggserve-core` with a thin facade only. Plan 221 migrates the first-party
frontends (`eggserve-bin`, `eggserve-python`) onto those leaf crates for
every neutral path, leaving `eggserve-core` for the extended server
orchestration until Plan 225 closes the facade. Plan 224 closes as NO-GO:
no capability-filesystem crate is created and `eggserve-static` remains the
single confinement authority (see
`release/plan-224-capability-filesystem-evaluation.md`).
Protocol-specific compatibility glue
(H2 wire mechanics, extended listener/proxy/TLS paths) remains in
core as explicit transport glue, with topology-gate ownership rules marking the
boundary (see `release/plan-215-direct-runtime-parity.md`).

Plans 243–247 finish the next authority/maintainability pass. The direct
server's shutdown state is durable and its accept loop owns and drains accepted
connection tasks. Core H1 entry points project configuration and shared runtime
state into the direct H1 driver; core remains the owner of H2/TLS/proxy
composition. Plan 249 completes the single-H1-authority corrective: normal
compatibility `Auto` classification resolves before any Hyper service exists
and every H1 path (cleartext, PROXY-replayed, Unix, TLS ALPN) delegates the
replayable stream to `eggserve-server`; core constructs no Hyper H1
connection and drives H2 only. Per-connection shutdown is structured under
the connection task (`run_with_connection_shutdown`) with no detached
forwarder. The direct static crate now also owns `StaticService` request
planning and rendering, while core's `StaticService` is a compatibility wrapper.
The Python wheel carries maintained stubs and `py.typed`, and native PyO3
registration is isolated from implementation modules. The topology checker
walks production Rust module reachability, rejects orphan sources, and asserts
that accepted direct-crate compatibility features remain inert. Plans 288–291
publish the additive direct-H1 ownership/range API as `eggserve-server 0.3.1`;
the core `0.3.0` dependency resolves this compatible patch without a
synchronized republish.

Plan 248 closes the Plans 243–247 maintainability convergence with no API,
ownership, or tier change (see
`release/plan-248-maintainability-convergence-closure.md`). Plan 250 closes
the post-closure corrective: Plan 249 routes every compatibility `Auto` H1
path to the direct driver and structures per-connection shutdown under the
connection task with no detached forwarder, superseding two Plan 248 claims
(see `release/plan-250-h1-authority-lifetime-corrective-closure.md` and
`plans/249-core-auto-h1-authority-and-shutdown-forwarder-corrective.md`).
Plans 251–252 and 254–258 continue as an API-preserving
maintenance/interop/async-lifetime campaign — Python stub fidelity, the
connection-overlap classification ledger below (Plan 253), import/topology-gate cleanup
with direct-vs-compatibility consumption profiles, and bounded async
first-pull plus suppressed-body permit lifetimes — with no public API,
capability, or tier change (see
`release/plan-256-post-convergence-maintenance-interop-closure.md` and
`release/plan-258-async-suppressed-body-lifetime-corrective-closure.md`).

Plans 270–286 continue through publication and embedding: Plan 272 publishes
the additive `0.2.1` Rust patch (Plan 273 records downstream smoke);
Plans 274–275 repair the Tower body boundary and publish the core-only
`0.2.2`; Plan 277's standalone `0.2.3` folds into the Plan 286
embedding-contract publication with the compatible Tower API in `server
0.3.0`; Plans 278–279 add the opt-in absolute-form seam; Plans 280–286 run
the embedding program (external ownership, typed rejection, tunnel
decision, registry fixtures).

```text
eggnet-sign            (standalone signature policy; AWS-LC only)
eggnet-tls             (neutral rustls identity/trust/reload substrate)

eggserve-primitives   (canonical values; transport-neutral dependencies)
          │
          ▼
eggserve-server       (generic HTTP runtime; Hyper/Tokio)
          │
          ▼
eggserve-static       (filesystem and static specialization)

eggserve-h3           (experimental Quinn/H3/H3-Quinn dependency boundary)

eggserve-core         (compatibility/composition umbrella and protocol glue)
   ├── eggserve-primitives
   ├── eggserve-server
   ├── eggserve-static
   ├── eggnet-tls (optional `tls` feature)
   └── eggserve-h3 (optional `http3` feature)
```

## Ownership

`eggnet-sign` is a neutral signature policy foundation. Version 0.1.0 was
published independently to crates.io on 2027-01-02 (Plans 354 and 357). No
existing product depends on it. Its only dependency is AWS-LC's stable
signature provider; it owns bounded raw-key/signature types and canonical
application domain framing, not transport, PKI or key storage.

`eggserve-primitives` is the leaf crate. It owns the extracted canonical
request, response, header, method/version, lifecycle, generic policy, limits,
proxy provenance, and tunnel-intent values. Its small `bytes`/`futures-util` dependencies are
transport-neutral; it must not acquire Hyper, Hyper-util, Tokio, TLS, QUIC, or
filesystem dependencies.

`eggserve-server` owns the mature generic H1 connection runtime: per-runtime
observability (`ops`), the `ServerError` taxonomy, response privacy policy,
the shared runtime-limit authority, the single service contract (`Service`
with additive `call_with_tunnel`), connection
vocabulary (`ConnectionContext`/`ConnectionShutdown`/`ConnectionOutcome`),
H1 configuration/state, the H1 connection driver (request conversion, body
policy, admission, panic containment, timeouts, normalization, Hyper
conversion), the listener/prebound TCP `Server`, and the
generic tunnel/upgrade execution (`tunnel`: one-shot capability, bounded
`TunnelIo`, H1 detection, shared `run_tunnel` future). It also exposes the
small shared kernel the H3 adapter needs (`select_body_policy`,
`contain_service_panic`, `invoke_canonical_service`,
`finalize_canonical_response`, lifecycle registry) without gaining QUIC
types. Its direct path
preserves one-shot request bodies, response streams, opened-file streaming,
normalization, and bounded request timeouts. It may depend on the primitives
crate and transport dependencies, but never on `eggserve-core` or
`eggserve-static`. H2 dispatches through the same canonical contract as
explicit transport glue; H3 mechanics live once in `eggserve-h3` (Plan 220).

`eggserve-static` is the sole implementation owner of static path parsing
(`path`: `ConfinedPath`/`PathPolicy`/`PathRejection`/decode/platform),
the pinned root, Unix descriptor-relative and Windows handle-relative
traversal (`fs`, crate-internal), symlink/reparse/dotfile enforcement,
resolved file/directory capabilities (`SecureRoot`/`ResolvedFile`/
`ResolvedDirectory`/`ResolvedResource`), MIME selection, conditional/range
planning (`planner`), and directory listing construction. It depends on the
two lower layers. Static policy and confinement do not belong
in the generic server crate. The `python-bindings-internal` feature carries
the narrow capability bridge (`ResolvedFile::from_parts`/`into_parts`/
`into_std_file`), which moves the already-opened handle without
reconstructing provenance.

Plan 224 evaluated extracting the platform confinement machinery
(`PinnedRoot`/`RootGuard`/fd-relative/handle-relative traversal/child
open/listing) into a neutral `eggserve-capfs`/`eggcapfs` crate and closed
NO-GO: the resolver consumes `ConfinedPath`/`StaticPolicy`, returns
`BodySource` with MIME planning, intentionally duplicates parse-level
validation as defense in depth, already isolates production unsafe to
`fs/windows.rs`, and has no second consumer — so a new crate would leak
eggserve policy, mostly re-export internal types, and split the audited
validation without reducing complexity (see
`release/plan-224-capability-filesystem-evaluation.md`).

`eggserve-core` is the compatibility and composition umbrella for EggServe's
direct primitives, runtime, static-serving, TLS, and optional protocol
adapters. Plan 226 executes the `0.2.0` version transition and the Rust
1.89 MSRV move with no ownership change; Plans 272–291 leave the line at
`eggserve-server 0.3.1`, other `0.3.0` leaves / `0.2.1` bin / `0.2.3` wheel,
Plan 300 moved the line to `server`/`static`/`h3`/`core 0.4.0`,
`primitives 0.2.2`, `bin 0.2.2`, wheel `0.2.4`, and Plan 305 published the
corrective line `server`/`static`/`h3`/`core 0.5.0`, `primitives 0.2.3`,
`bin 0.2.3`, wheel `0.2.5`. Plan 338 prepared the `0.5.2` patch line and
Plan 342 published it; Plan 345 published the next patch line
`server`/`static`/`h3`/`core 0.5.3`, `primitives`/`bin 0.2.5`,
`eggnet-tls 0.2.6` (unchanged, not republished), wheel `0.5.3`; and Plan
349 published the `0.5.4` patch line `server`/`static`/`h3`/`core 0.5.4`,
`primitives`/`bin 0.2.6`, `eggnet-tls 0.2.7` (published separately
2026-12-29, not republished), wheel `0.5.4`; and Plan 357 published the
`0.5.5` patch line `server`/`static`/`h3`/`core 0.5.5`,
`primitives`/`bin 0.2.7`, `eggnet-tls 0.2.8` (published separately
2027-01-02, not republished), wheel `0.5.5`, alongside the independent
`eggnet-sign 0.1.0` leaf.
Existing top-level paths retain compatibility glue for Python, H2/H3, TLS,
and legacy configuration; request/service/tunnel/canonical types are facades
over the direct authorities — the canonical request/response vocabulary has
one envelope, one taxonomy, and one normalization
(`eggserve-primitives::canonical::normalize_response`), the runtime-error
representation has one authority
(`eggserve-primitives::canonical::runtime_error_with_policy`), and there is
no second request/response state machine outside the eight classified
connection pairs listed under
[Connection overlap classification (Plan 253)](#connection-overlap-classification-plan-253).
Those eight pairs are classified parallel implementations with an enforced
drift bound, not shared kernels. Static/path/filesystem types are facades over the
`eggserve-static` authority (no second parser, resolver, planner, or MIME
table; `src/fs`, `src/path`, and `src/mime.rs` are deleted and the
topology gate rejects their return). The current published product line is
`eggserve-server`/`static`/`h3`/`core 0.5.5` / `primitives`/`bin 0.2.7` /
`eggnet-tls 0.2.8` / wheel `0.5.5` (Plan 357); the independent
`eggnet-sign 0.1.0` leaf was published separately and has no product edge.
The previous published product line is
`eggserve-server`/`static`/`h3`/`core 0.5.4` / `primitives 0.2.6` /
`bin 0.2.6` / `eggnet-tls 0.2.7` / wheel `0.5.4` patch line (Plan 349);
before it `eggserve-server`/`static`/`h3`/`core 0.5.3` /
`primitives`/`bin 0.2.5` / `eggnet-tls 0.2.6` / wheel `0.5.3` (Plan 345;
Plan 342 published the `0.5.2` line, Plan 305 published the superseded
`0.5.0` line, Plan 300 published the superseded `0.4.0` line, and Plan 226
executed the original `0.2.0` transition; never publish this line as
`0.1.x`). H2 dispatches through the single contract as transport glue,
and `server/connection/tunnel.rs` stays deleted. The `eggserve_core::layers` module exposes
the direct crates for migration; new consumers should name the direct leaf
crate they need. The downstream fixture
(`crates/eggserve-core/tests/direct_service_convergence.rs`) proves one
direct `Service` drives direct H1 and compatibility H2, and the authority
fixture (`crates/eggserve-core/tests/static_authority_conformance.rs`)
proves core static paths resolve to the static implementation.

Plan 225 closes the 217–224 program by proving `eggserve-core` is a
compatibility facade rather than an implementation authority. The closure
removes the last duplicated implementation (the unreferenced
`primitives/canonical/` response-vocabulary copy next to the `canonical.rs`
facade) and the last leftover implementation dependency (`phf`, whose MIME
table lives once in `eggserve-static`). What remains in core besides
facades and adapters is documented compatibility orchestration, not a
second security/protocol authority: `ServeConfig`/`ServeState`/`Limits`
bridges, the full TLS/H2/H3 `Server`/`ServerHandle`/`RuntimeConfig`
runtime, the static-service compatibility wrapper with extra-header/error-policy
composition, and the H2/listener/proxy/TLS transport glue. Every
production module is in the classified inventory enforced by the
topology gate; new modules fail until explicitly classified, and any core
removal/deprecation requires a separate explicit migration plan (see
`release/plan-225-compatibility-facade-closure.md`).

Plan 221 makes the first-party frontends prove the direct architecture.
`eggserve-bin` names `eggserve-primitives` (policy), `eggserve-server`
(observability, shared limits), `eggserve-static` (direct H1 tests), and
`eggnet-tls` (neutral loading) directly; its unit tests drive the leaf
`Server` + leaf `StaticService` with no compatibility import.
`eggserve-python` names the same leaves plus `eggserve-bin` (the
extension-backed CLI via `run_cli`, confirmed used and retained): neutral
policy/primitives, ops, service, response policy, shared-limit validation
(`SharedRuntimeValues`, one Rust authority), static planning/capabilities
(`eggserve-static`, including the `python-bindings-internal` capability
bridge), neutral tunnel execution (`eggserve-server::tunnel`), and neutral
TLS loading (`eggnet-tls`). The narrow remaining compatibility uses are
explicit blockers for Plan 225, not second implementations: the extended
`Server`/`ServerHandle`/`RuntimeConfig` with TLS, `LifecycleState`,
`ServeConfig` + `validate_static_metadata`, and static listing budgets
(`DEFAULT_MAX_LISTING_ENTRIES`). The Python bridge keeps those uses confined
to `runtime.rs`, `static_responder.rs`, `lifecycle.rs`, and one listing call;
all other bridge modules are core-free in code.

`eggnet-tls` is the neutral TLS security substrate. It depends only on
`rustls` and `rustls-pki-types` at runtime and owns bounded PEM parsing, SNI
identity selection, explicit WebPKI client authentication, trust/CRL bounds,
neutral ALPN hooks (`alpn_protocols` for non-HTTP transports alongside the
HTTP-only `http2` convenience), and atomic reload snapshots. It must not acquire EggServe, Eggress, EggFetch,
HTTP, proxy, tracing, Tokio, or QUIC dependencies. EggServe keeps only the
HTTP/3-specific QUIC configuration assembly in its compatibility facade and
re-exports the neutral API from `eggserve_core::tls`.

Plan 223 draws the complementary CONNECT boundary without adding a crate:
eggserve owns only inbound server-side `CONNECT`/tunnel acceptance
(neutral intent in `eggserve-primitives::tunnel`, execution in
`eggserve-server::tunnel`, compatibility H1/H2 delegation, H3 bridging in
`eggserve-h3`). The shared outbound H1 CONNECT wire primitive for
eggfetch/eggress (caller-owned-stream authority/request-head encode,
bounded response-head parse, read-ahead preservation; dialing, DNS, TLS,
timeout/retry, routing, lifecycle caller-owned) lives outside this
workspace. Eggserve must never depend on that neutral crate, on an HTTP
client stack, or on eggfetch/eggress as products; eggress inbound
`handle_connect`/auth/forwarding/relay stays locally owned there. See
`plans/223-http-connect-cross-repo-consolidation.md`.

`eggserve-h3` owns the experimental H3/QUIC transport adapter and the
coordinated direct production dependencies on `h3`, `h3-quinn`, and Quinn.
It depends downward on `eggserve-primitives`, `eggserve-server`, and
`eggnet-tls` (canonical types, shared kernel, identity parsing); those
crates never depend upward. Its narrow public surface is the adapter entry
(`accept_loop`), H3-owned config (`Http3Config`), QUIC endpoint helpers,
and the version record; Quinn/H3 transport types stay crate-internal or
doc-hidden. `eggserve-core` consumes it only behind `http3`, so the default and
HTTP/1/H2 core graphs do not compile the QUIC stack. The compatibility
`server::http3` path is a thin facade projecting core config/state into the
adapter with no second state machine.

## Connection overlap classification (Plan 253)

Executable H1 authority is single-owned by `eggserve-server` (Plan 249), but
both crates keep eight similarly named connection modules because core still
owns H2 execution and multiprotocol composition. Every overlap ends in one
of four states; no overlapping production module is unclassified.

**All eight pairs are classified parallel implementations, not shared
kernels.** The two copies of each pair are independent implementations with
no shared connection kernel: six of the eight core copies (`transport`,
`deferred_body`, `lifecycle`, `request`, `response`, `activity`) contain
**zero** `eggserve_server::` references, and the seventh (`driver`) has
exactly one — inside a doc comment. The eighth (`pipeline`) calls only the
direct tunnel **execution** authority
(`eggserve_server::tunnel::{TunnelCapability, TunnelShared, TunnelAcceptance,
run_tunnel}`, Plan 223), which is a deliberately shared neutral authority
rather than a shared connection kernel. Nothing in this table is a shared
kernel; the duplication is bounded, classified, and drift-checked.

### Measured drift baseline (Plan 307)

The drift bound is measured on **normalized** content, not bytes, so a
comment-only edit, an import-prefix edit, or a reformat never trips the
gate. The normalization is:

1. strip Rust comments (block and line), honouring string, raw-string, and
   char literals so `//` inside a literal is never read as a comment;
2. drop blank lines and collapse every internal whitespace run to one space;
3. rewrite crate paths to their canonical owner — `PRIM::` for
   `eggserve_primitives::` and core's `crate::primitives::` / `crate::policy::`,
   `SRV::` for `eggserve_server::`, the direct copy's `crate::`, and core's
   `crate::server::` / `crate::ops::` / `crate::response::`;
4. compare the resulting line sequences by maximum exact in-order matching
   (longest common subsequence), using a bounded dynamic-programming row.

Two metrics are recorded per pair: `similarity = 2M / (len(A) + len(B))`
(equal empty sequences score 1), and `changed lines = len(A) + len(B) - 2M`,
where `M` is the maximum number of identical lines in the same relative
order. The gate rejects inputs exceeding 4,096 normalized lines per
sequence or 8,000,000 comparison cells rather than skipping the check.
`diff -u` line counts remain the raw byte-level measurement.

The previous greedy contiguous-block comparison was unstable: a single
H1-specific statement could split an anchor and cause the matcher to
choose a crossing, unrelated block, losing many otherwise identical
ordered lines. Plan 356 corrects the metric without increasing the
allowance over the exact accepted baseline
`659d012ab233a2422cc29890ebcc2e4a33205dbb`: for each pair, subtract
the old measured changed-line count minus the new measured count from
the ceiling; add the new measured similarity minus the old measured
similarity to the floor (round upward to six decimals). Thus existing
zero-divergence requirements and each pair's remaining margin are
preserved or tightened. This is a normalized textual overlap measure,
not an equivalence proof for Rust behavior.

| Pair | `diff -u` lines (direct/core) | Normalized lines (direct/core) | Similarity | Changed lines | Recorded ceiling (similarity floor / changed-line ceiling) |
|---|---|---|---|---|---|
| `connection/transport.rs` | 0 (100/100) | 78/78 | 1.000000 | 0 | 0.995000 / 0 |
| `connection/deferred_body.rs` | 40 (127/122) | 88/88 | 1.000000 | 0 | 0.995000 / 0 |
| `connection/lifecycle.rs` | 76 (232/224) | 164/164 | 0.969512 | 10 | 0.940000 / 14 |
| `connection/request.rs` | 290 (581/537) | 449/413 | 0.928074 | 62 | 0.890000 / 75 |
| `connection/response.rs` | 994 (815/481) | 673/353 | 0.426901 | 588 | 0.399494 / 619 |
| `connection/pipeline.rs` | 1473 (1433/1409) | 1155/1126 | 0.725997 | 625 | 0.701754 / 646 |
| `connection/activity.rs` | 348 (513/582) | 363/426 | 0.864385 | 107 | 0.840000 / 113 |
| `connection/driver.rs` | 661 (514/729) | 383/582 | 0.630052 | 357 | 0.602073 / 375 |

The gate fails a pair when its similarity falls below the recorded floor or
its changed-line count rises above the recorded ceiling. The two bounds are
complementary: the similarity floor catches an edit on either side, and the
changed-line ceiling catches one-sided growth that the ratio alone absorbs.
The two pairs that are classified as *identical* carry a `0` changed-line
ceiling, so any normalized divergence in them is a deliberate, ledger-visible
event.

### Per-pair classification

| Pair | What is actually shared | What actually differs | Classification | Drift guard |
|---|---|---|---|---|
| `connection/transport.rs` | Nothing: the two copies are byte-identical (`diff -u` reports 0 lines) and normalize to the same 78 lines. | Nothing measurable. | accepted bounded duplication (sharing needs a new public Tokio transport type: mandatory DEFER) | `check_plan253_overlap` pair presence + crate-private + drift bound + direct-vs-compatibility H1 parity suite |
| `connection/deferred_body.rs` | The deferred-body watchdog and terminal-state tracker. | Only the primitives import prefix (`eggserve_primitives::` vs core's `crate::primitives::`) and one doc note the core copy omits (the B57 "untracked by the server `JoinSet`" caveat); after normalization the two copies are identical (1.0000 / 0 changed lines). | accepted bounded duplication (same DEFER reason) | same as above |
| `connection/lifecycle.rs` | The `LifecycleDisposition` vocabulary and the per-connection request registry; the direct copy additionally shares the registry with the H3 adapter. | Visibility (`pub` vs `pub(crate)`) and doc wording. The three disposition accessors that had no caller were removed from **both** copies in Plan 307. | accepted bounded duplication (same DEFER reason) | same as above + drift bound |
| `connection/request.rs` | The canonical request conversion, body-policy selection, and Hyper body bridge. | **The Plan 278 absolute-form seam is direct-only**: the direct copy carries `Http1RequestTargetMode`, `RequestTarget::from_absolute_components`, `select_body_policy_with_ceiling`, and `Option<usize>` ceilings; the core copy has none of them and rejects absolute-form unconditionally. `expected_scheme` is the shared H2 hook, but it is not the only difference. | accepted bounded duplication (same DEFER reason) | same as above + H1/H2 canonical conversion tests + drift bound |
| `connection/response.rs` | The response finalization *shape*: normalization, panic containment, body-error mapping, and the final-boundary privacy pass. | **Classified parallel implementation, not a shared kernel.** The direct copy implements the Plan 289 metadata-ownership model (`ResponseProvenance`, `PolicyOwner`), so a *successful* service response can carry its own `Date`/`Server` when the operator opts in; the compatibility copy has no provenance concept and unconditionally removes `Date` (`crates/eggserve-core/src/server/connection/response.rs:206`). The direct copy also carries the typed runtime-rejection taxonomy (`present_runtime_rejection`) and the canonical finalizer (`finalize_canonical_response`) that the compatibility copy lacks. Measured body-level comparison: of the seven production functions the two copies share, `apply_http1_disposition`, `body_error_disposition`, and `contain_service_panic` are byte-identical, while `body_error_to_response`, `service_error_to_response`, `normalize_then_convert_with_h1_trailer_head`, and `finalize_runtime_response` differ. | classified parallel implementation (the direct-vs-compat `Date`/`Server` split is documented and intentional; merging the kernels or making the compatibility path adopt provenance is out of scope) | `check_plan253_overlap` drift bound + response-policy vectors + `core/tests/alt_svc_advertisement.rs` |
| `connection/pipeline.rs` | The service-dispatch and response-commitment shape. | **The configuration shapes differ**: the direct copy takes `Arc<H1ConnectionPolicy>` with `Option<Arc<Semaphore>>` service/tunnel semaphores, while the core copy takes `Arc<RuntimeConfig>` with mandatory `&Arc<Semaphore>` semaphores (the `Option<usize>` body ceilings are a direct `request.rs` difference, recorded in that row). The function sets differ too: `finish_invocation_response` is direct-only, and the core copy defines a local H2-aware `classify_tunnel` (which also takes an `h2_protocol_raw` parameter) where the direct copy calls the HTTP/1-only `eggserve_server::tunnel::classify_tunnel`. The core copy also carries the H2 classifier/`is_h2` branches, `is_end_stream`, and inline tunnel spawn. | classified parallel implementation (H2 transport glue over the shared dispatch shape; kernel merge is DEFER) | `direct_h1_parity`, `direct_service_convergence`, `cross_protocol_conformance` + drift bound |
| `connection/activity.rs` | The counters, admission guard, and tunnel-drain shape. | The core copy adds H2 producer-stall state and request drain. | core H2-specific delta (shared-core extraction is DEFER) | H2 response-progress tests + parity suite + drift bound |
| `connection/driver.rs` | The connection-task skeleton. | Intentionally split: the direct copy drives Hyper H1, the core copy drives Hyper H2 plus the `Auto`/replay classifier. | single direct authority (H1) / core H2-specific (H2) | Plan 249 no-core-H1 assertions + parity suites + drift bound |

### Dead compatibility machinery

Track C result: the removable dead compatibility machinery inside the
classified pairs has been removed, and what remains is deliberate. Plan 307
deleted the `#[allow(dead_code)]` helpers that had no caller in any build:
`normalize_then_convert` (core), `wrap_incoming_body` (core), and
`normalize_then_convert_with_provenance` (direct); the three dead
`LifecycleDisposition` accessors were deleted from **both** lifecycle copies.
No new `#[allow(dead_code)]` was introduced. The `H2-only` modules remain
`#[cfg(feature = "http2")]`-gated, so default builds compile only the
delegating facade plus classifier/replay composition.

One dead helper remains outside the Plan 307 file scope and is reported
rather than removed here: `crates/eggserve-server/src/connection/request.rs`
still carries an `#[allow(dead_code)]` `wrap_incoming_body` with no caller.
It is the direct-side twin of the core helper Plan 307 removed, and removing
it needs the same zero-caller verification in the direct crate.

### Alt-Svc advertisement authority (Plan 307)

The runtime-owned `Alt-Svc` advertisement has a single transport-neutral
authority: `eggserve_primitives::canonical` owns
`ALT_SVC_HEADER_NAME`, `ALT_SVC_MAX_AGE` (the advertisement window),
`alt_svc_advertisement_value` (the decision), and
`apply_alt_svc_advertisement` (remove-then-decide-and-insert for the
canonical header block). The compatibility H2/H3 path
(`crates/eggserve-core/src/server/connection/response.rs`) and the H3
adapter (`crates/eggserve-h3/src/adapter.rs::apply_alt_svc`) both call it;
only the header-container mechanics stay with each caller. The advertisement
window literal exists exactly once in the workspace — in the constant — and
both paths are proven byte-identical by
`crates/eggserve-core/tests/alt_svc_advertisement.rs`.

## Enforcement

Run `python3 scripts/check-crate-topology.py` to inspect Cargo metadata. The
check rejects forbidden direct dependencies in the primitives leaf and neutral
TLS crate, rejects
core/static edges from the generic server, and requires static to consume
primitives plus server. The Plan 215 rules additionally assert direct
ownership of the H1 runtime vocabulary (ops/errors/policy/authority/service/
driver markers), compatibility re-export facades, single-contract shape, and
no upward source references. The Plan 216 rules assert neutral
tunnel vocabulary (no Hyper/Tokio/H2/H3/QUIC in primitives tunnel code),
direct tunnel execution ownership, deletion of the compatibility H1 tunnel
transport, core tunnel facades, and a dev-only WebSocket codec. The Plan 217
rules assert canonical request/service facades, Hyper/TLS/QUIC-free
primitives, single `Service` re-export, H1/H2 `call_with_tunnel` dispatch
with the shared `run_tunnel` future, and the downstream convergence fixture.
The Plan 219 rules assert the single static/path/filesystem authority:
`src/fs`, `src/path`, and `src/mime.rs` absent from core, core
secure-root/planner modules as `eggserve_static` re-exports, the static
authority exposing `ConfinedPath`/`SecureRoot`/planner/`resolve_and_plan`
surface, no `rustix::fs` use (or `fs` feature) in core, and the authority
conformance fixture. The Plan 220 rules assert the single H3/QUIC adapter
authority: `server/http3/` absent from core, core `http3.rs` delegating to
`eggserve_h3::accept_loop`, `Http3Config` and QUIC assembly owned once in
`eggserve-h3` with core facades, H3 endpoint assembly via H3-owned helpers,
no second canonical helpers in core, and downward-only H3 deps. The Plan 221
rules assert first-party leaf consumption: frontend manifests name the leaf
crates directly, binary neutral paths (policy, ops, TLS, direct H1 tests)
use the leaf, Python neutral bridge modules are core-free in code outside
the documented extended-orchestration blockers, the extension CLI stays via
`eggserve_bin::run_cli`, and Python validation projects through canonical
`SharedRuntimeValues`. The Plan 225 rules close the facade: no
`primitives/canonical/` second implementation, no leftover `phf` MIME
dependency in core, a classified production-module inventory that rejects
unclassified new modules, and facade discipline (`pub use eggserve_...`)
for every `primitives/*.rs` compatibility file except the documented Plan
200 `http-interop` adapters. It is part of the Rust CI preflight and
`scripts/verify.sh fast`. The Plan 224 rule is a narrow NO-GO guard: the
resolved workspace graph must contain no `eggserve-capfs`/`eggcapfs`/`capfs`
crate, so a future split requires an explicit plan and gate update.

The check also verifies that the mature static resolver is present and the old
pathname-based topology fixture is absent. It is a dependency/source-ownership
boundary, not a line-count rule; remaining core compatibility glue must not
become a new implementation of the direct contracts.

Plan 276 adds a resolved-graph check for the optional direct-server Tower
profile: `eggserve-server --features tower` must not resolve core, static,
PHF, or the PHF support crates, and the default server profile must not enable
Tower traits/layers. The sole interop and Tower implementations live in
`eggserve-server`; core's historical `primitives::interop` and
`server::tower` source paths are checked as re-export-only facades. Core keeps
its unconditional static dependency by design.

The Plan 243–247 rules additionally require durable direct-server shutdown and
runtime-owned task draining, direct delegation at compatibility H1 entry points,
direct static-service ownership with no core renderer, wheel typing artifacts
plus a decomposed registration module, zero orphan production Rust sources, and
inert accepted `http2`/`tls`/`http-interop` feature declarations where those
direct leaves are intentionally H1/transport-neutral. The Plan 249 rules close
the single-H1-authority gap the 244 gate missed: core must contain no Hyper H1
builder/connection/driver machinery (`fn hyper_builder`, `http1::Connection` /
`UpgradeableConnection` execution, a resolved `WireProtocol::Http1` Hyper
branch, a second `serve_http1_connection`, or the removed H1 driver helpers),
and the accept path must contain no detached per-connection shutdown forwarder
(`tokio::spawn` / `forwarder_*` state; `run_with_connection_shutdown` owns the
receiver inline). Allowed: H2 Hyper ownership, the bounded H2 prior-knowledge
classifier, `PrefixedIo` replay composition, and direct calls into
`eggserve_server::connection::*`. The Plan 253 rules classify the remaining
parallel connection helpers instead of deleting them: every pair must still
exist, core parallels stay crate-private, the direct H3-shared re-export set
is fixed, H2-only core modules stay feature-gated, and each pair's normalized
drift must stay within its recorded ceiling (see the classification ledger
above).
