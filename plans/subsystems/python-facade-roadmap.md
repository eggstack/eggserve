# Python Facade Roadmap

Status: active (311, 322, and 331–337 closed; 330 closed as the adoption record; 339 closed)

Long-term references:

- `plans/000-long-term-specification.md#2` (Python `http.server`-shaped facade; handler-only `lowlevel` substrate)
- `plans/001-terminology-and-domain-model.md` (`Request`, `Response`, `RequestBody`, `Service`)
- `plans/002-long-term-roadmap.md` (phase 4)

Related ADRs:

- none yet (no accepted ADR governs the Python bridge boundary)

## 1. Purpose and ownership boundary

Owns the Python-visible surface of EggServe: the `http.server`-shaped
compatibility classes, the handler-only `eggserve.lowlevel` runtime
substrate, the PyO3 native bridge, the typed stubs, the wheel packaging, and
the Python-visible contracts in `docs/python-api.md` and
`docs/python-http-server-compatibility.md`.

Owns: `crates/eggserve-python/` (Rust bridge, `python/eggserve/*.py`,
`*.pyi`, `py.typed`), the `eggserve` wheel metadata, and the Python half of
the conformance/behavioral parity suites.

Consumes: `eggserve-core` (compatibility umbrella), `eggserve-primitives`,
`eggserve-static` (planning values only), `eggserve-server` (indirectly
through core). Never owns path/filesystem decisions, HTTP framing, or the
H1 runtime — those stay in `eggserve-static` / `eggserve-server`.

Checked by `scripts/check-crate-topology.py` (core usage in the Python crate
is restricted to the documented blocker files) and
`scripts/check-python-release-metadata.py` (wheel version equals
`eggserve-server`'s `[package] version`).

## 2. Work classification

### Invariants

- The Python facade is a *facade*: it must not re-implement static
  planning, path validation, HTTP framing, or response normalization.
- `RequestBody` stays one-shot on the Python side; `read()` and
  `iter_chunks()` are mutually exclusive.
- `#[pyclass(frozen)]` on public Python value types; no `println!`/
  `eprintln!` in bridge code.
- The shipped `.pyi` stubs must describe the runtime that is actually
  built; `py.typed` stays present.
- The wheel version equals `eggserve-server`'s `[package] version`; the
  Python crate `Cargo.toml` and `pyproject.toml` restate it. The root
  `[workspace.package] version` is the `eggnet-tls` leaf line, not a packaging
  surface.
- Python builds remain HTTP/1.1-only unless a separately scoped plan says
  otherwise; `http2` is not enabled in compatibility builds.
- TLS stays single-identity on the CLI and `HTTPSServer` surfaces.

### Capabilities

- Six-class `http.server` shape: `HTTPServer`, `ThreadingHTTPServer`,
  `HTTPSServer`, `ThreadingHTTPSServer`, `BaseHTTPRequestHandler`,
  `SimpleHTTPRequestHandler`.
- `serve_directory` convenience in `eggserve.subprocess` (re-exported at
  the top level).
- `eggserve.lowlevel`: bounded runtime/service substrate plus the
  experimental `AsyncServer`/`AsyncRequest`/`AsyncResponse`/`AsyncBody`/
  `AsyncTunnel` bridge.
- `eggserve.native` bridge types exposed through the `lowlevel` substrate.

### Infrastructure

- PyO3 bridge modules: `body_bridge`, `request_bridge`, `response_bridge`,
  `sync_handler`, `async_handler`, `tunnel_bridge`, `static_responder`,
  `errors`, `lifecycle`, `runtime`.
- Typed stubs (`_native.pyi`, `lowlevel.pyi`, `server.pyi`, `subprocess.pyi`,
  `__init__.pyi`) and `py.typed`.
- Python conformance/parity suites under `crates/eggserve-python/tests/`.

### Polish

- Packaging smoke tests under `crates/eggserve-python/packaging-tests/`.
- Stub/registry fidelity checks.

## 3. Non-goals

- No in-tree ASGI/WSGI server, lifespan, workers, reload, or router
  (`docs/non-goals.md`).
- No second native runtime: the async bridge reuses the shared native
  runtime and conversion helpers; it must not add a second accept loop or
  duplicate conversion logic.
- No WebSocket framing in-tree; tunnel handoff only.
- No filesystem policy, MIME table, path validation, or response
  normalization inside the bridge.
- No HTTP/2 or HTTP/3 in Python compatibility builds.
- No change to the `docs/non-goals.md` boundary without a same-PR update.

## 4. Current state

The Python surface is the most complete and most heavily tested part of the
repository.

- `crates/eggserve-python/src/` is roughly 6,000 lines of Rust across 13
  files; `crates/eggserve-python/python/eggserve/` holds the Python
  package, stubs, and `py.typed`.
- `crates/eggserve-python/tests/` holds 21 Python test files (roughly 15,500
  lines) plus 5 packaging smoke files; there are no Rust `#[cfg(test)]`
  modules in the crate, which is the correct shape for a PyO3 crate whose
  behavior is exercised from Python.
- Stub fidelity is currently exact: the `_native.pyi` exception set (20
  names) and `pyclass` surface (47 names) match the Rust runtime with no
  missing or extra entries. This must be preserved by any change that adds,
  removes, or renames a bridged type.
- `eggserve.lowlevel` implements the Plan 204 async substrate
  (`AsyncBody`, `AsyncTunnel`, `AsyncTunnelCapability`, `AsyncRequest`,
  `AsyncResponse`, `AsyncServer`) over the shared native runtime;
  `crates/eggserve-python/src/server/async_handler.rs` is an 11-line
  pointer that deliberately owns no conversion logic.
- The bridge is an adapter, not a reimplementation: it consumes
  `eggserve_core::server::config::RuntimeConfig`, `LifecycleState`,
  `validate_static_metadata`, `ServeConfig`, and
  `DEFAULT_MAX_LISTING_ENTRIES`.

Known gaps at the baseline:

- The bridge carries its **own directory-listing renderer**
  (`crates/eggserve-python/src/server/static_responder.rs`) instead of
  using the `eggserve-static` renderer. It reproduces the HTML and the
  escaper but omits the configured response-byte ceiling, and its HTML
  preamble differs from the static authority's. **Closed by Milestone 311**:
  the bridge now calls `eggserve_static::render_directory_listing`, the two
  surfaces emit byte-identical HTML, and the 1 MiB ceiling applies to both.
- The Python bridge's listing entry-count bound comes from
  `eggserve_core::limits::DEFAULT_MAX_LISTING_ENTRIES` rather than from the
  static authority's configurable `max_listing_entries` /
  `max_listing_response_bytes`, so the two surfaces can diverge on both
  bounds. **Closed by Milestone 311**: both bounds now come from
  `eggserve-static` (`DEFAULT_MAX_LISTING_ENTRIES` and
  `DEFAULT_MAX_LISTING_RESPONSE_BYTES`), and the compatibility constant is a
  re-export of the authority's.
- The `python-bindings-internal` feature is never enabled in CI or in
  `scripts/verify.sh`, so the Python-only internal code path is never
  clippy-linted. Tracked by the `cli-ops-observability` subsystem, not here.
- Plan 238 (async producer redesign) is deferred; the current async bridge
  is a bounded `asyncio.to_thread` + 16-chunk queue bridge and stays
  experimental.
- The extension declared free-threading support implicitly: PyO3 >= 0.28
  emits `Py_MOD_GIL_NOT_USED` for a `#[pymodule]` without `gil_used`, so a
  source build on free-threaded CPython 3.14 already runs GIL-free while the
  support contract says free-threaded is unsupported. The 2026-11-28 audit
  confirmed this on 3.14.5t (GIL disabled after import; 856 tests pass) and
  found Plan 267's "loads GIL-required" rationale inverted. **Tracked by
  Milestone 330**: the declaration becomes explicit, the branch records are
  renumbered, and the family lands as **Beta**. Milestone 331 hardens the
  concurrency contracts the audit found; Milestone 332 owns the per-target
  contention evidence and the only Beta→Stable decision. That adoption
  landed on 2026-11-28: the branch records are 333/334 and the family is
  **Beta**. The 2026-12-06 post-merge audit confirmed Beta, strengthened 331's
  lifecycle and GIL-probe work packages, and added 335 (release lane), 336
  (record consistency), and 337 (residual robustness); 332 remains the only
  promotion owner and now names 331/335/336/337 as hard prerequisites. All
  four closed on 2026-12-06, and Milestone 332 then promoted the family to
  **Stable** on the strength of provenance-complete per-target soak records.

## 5. Target architecture

The bridge remains a thin adapter over the core compatibility runtime and
the static authority. Every static-serving decision (listing HTML, listing
bounds, MIME, conditional/range planning) is taken once, by
`eggserve-static`, and projected into Python. The Python bridge converts
canonical values into Python objects and nothing more.

## 6. Dependency graph

```text
core compatibility runtime + static authority (closed)
    |
    +--> Milestone 311 (listing renderer consolidation)
    +--> Milestone 322 (streamed-response producer bounds)
    +--> Milestone 333 (free-threaded 3.14t staged support, closed; renumbered 326)
    +--> Milestone 334 (3.14t qualification and tier decision, closed at Beta; renumbered 327)
    `--> Milestone 330 (free-threaded 3.14t adoption, Beta)
             |
             +--> Milestone 331 (concurrency contract hardening, closed)
             +--> Milestone 335 (post-publish release lane, closed)
             +--> Milestone 336 (record and tier consistency, closed)
             +--> Milestone 337 (residual robustness, closed)
             `--> Milestone 332 (contention evidence + tier promotion, closed: Stable)
```

Milestone 311 has no hard dependency on other open milestones; it depends
on the closed `eggserve-static` authority and on the closed core runtime
projection. Milestone 322 is an independent post-audit corrective over the
same closed bridge; it does not reopen the static-listing authority.
Milestone 330 integrated the adjacent free-threaded branch and renumbered its
records to 333/334, which stay closed as the originating capability and
qualification records. Milestone 331 depends on 330 for the landed declaration
and test module; Milestone 332 depends on 330 for the wheel family and treats
331's fixes, 335's release lane, 336's record reconciliation, and 337's
residual Medium findings as hard promotion prerequisites (criterion 5 covers
337). Milestone 337 remains an independent corrective over the same bridge;
its own hard dependency is 330.

## 7. Milestones

### Milestone 311 — Directory-listing renderer consolidation

Class: invariant

Objective: remove the bridge's second directory-listing renderer so the
Python facade cannot emit a listing that differs from the `eggserve-static`
authority in HTML, escaping, or response-size bounds.

Dependencies: `eggserve-static` listing authority (hard, closed); core
compatibility runtime projection (hard, closed).

Deliverable boundary: one renderer; identical bytes for the same listing
entries; the configured response-byte ceiling enforced on the Python path;
no change to `eggserve-static`'s existing behavior.

User or operator value: Python and Rust clients receive the same listing
bytes and the same size guarantee; the response ceiling cannot be exceeded
through the Python facade.

Exit conditions: byte-identical listing output across surfaces; a Python
test proves a listing that would exceed the byte ceiling is refused rather
than emitted; no duplicate renderer or escaper remains.

### Milestone 322 — Streamed-response producer lifecycle and admission bounds

Class: invariant

Objective: make every streamed-response producer observe response and
connection teardown, and bound concurrent producer threads with an explicit
admission budget, so a handler that returns a blocking or endless iterator
cannot accumulate detached threads per request.

Dependencies: Plan 166 low-level sync substrate (hard, closed); Plan 254
async-streaming parity as the interface precedent (interface, closed).
Independent of Milestone 311: this milestone touches the sync body bridge,
not the listing renderer.

Deliverable boundary: a closed-receiver check before each pull and on empty
yields; a producer admission permit held for the thread's lifetime; a
sanitized 503 on budget exhaustion before response start; documentation of
the blocking-`__next__` limitation. No attempt to kill Python code, no
change to the 16-chunk bridge or backpressure, no async-producer change.

User or operator value: a client can no longer accumulate an unbounded
number of producer threads by repeatedly requesting a route whose iterator
never terminates; a disconnecting client releases its producer at the next
observation point.

Exit conditions: a non-terminating `b""` iterator stops advancing after the
client disconnects; concurrent producers never exceed the budget and
exhaustion is a 503, not a hang; normal streaming, trailers, HEAD/body
suppression, and truncation behavior are unchanged; the residual blocking
limitation is documented.

### Milestone 330 — Free-threaded CPython 3.14t branch adoption (Beta)

Class: capability

Objective: integrate the adjacent free-threaded branch onto `main` as an
additive `cp314-cp314t` family for CPython 3.14t on Linux x86_64 (glibc),
macOS arm64, and Windows x86_64, with an explicit `gil_used = false`
declaration, a free-threaded CI lane, the concurrency tests, and corrected
documentation — at **Beta**, not Stable.

Dependencies: the adjacent branch `feat/auto-20261116-7cc8b1dc` tip
`6e3003f` (hard, code-complete); PyO3 0.29 opt-out declaration semantics
(hard, resolved); Plan 267 Track A (interface, closed as DEFERRED and
superseded for this slice).

Deliverable boundary: one additive wheel family; the branch's records
renumbered to 333/334; Beta tier in the classifier and every touched doc;
one declaration/tier guard. No publication, no new platform, no GIL-family
change, no concurrency-contract fix beyond what the branch carries.

User or operator value: 3.14t users get an installable, documented Beta wheel
instead of an unqualified source build, and the documentation no longer
claims something the binary contradicts.

Exit conditions: the merge lands with no plan-number collision; every tier
surface says Beta; the GIL family is unchanged; the 3.14t and GIL suites pass;
the declaration guard fails when the attribute or tier drifts.

### Milestone 331 — Free-threading concurrency contract hardening

Class: invariant

Objective: remove silent wrong-data races from the Python-visible concurrency
contracts now that the GIL can be absent: the `BodySource` take/restore lost
read, the request-body bridge's restore consistency, untested single-consumer
contracts, the facade's close/serve race, and the async bridge's loop
affinity.

Dependencies: Milestone 330 (hard; supplies the explicit declaration, the
free-threaded test module, and the tunnel `recv` guard this milestone must
not duplicate).

Audit refresh (2026-12-06): work package D owns double construction and
the shared `_serve_done` event; work package F adds an in-handler GIL probe.

Deliverable boundary: one shared take/restore helper with a typed
concurrent-entry error; regression tests for each contract; no public API
removal, no worker-count knob, no admission/default change.

User or operator value: concurrent misuse fails loudly with a stable error
instead of returning plausible but wrong data.

Exit conditions: a concurrent `BodySource` read returns the bytes once or
raises; sequential re-reads are unchanged; the facade close/serve race is
deterministic; the suite passes on both wheel families.

### Milestone 332 — Free-threaded contention evidence and Beta→Stable promotion (closed: Stable)

Class: infrastructure

Objective: make the free-threaded claim repeatable — provenance-complete
soak records on all three targets against the actual `-ft` wheels, a bounded
contention subset in the free-threaded CI job, and a `publish_target: none`
aggregate — then decide Beta→Stable from that evidence.

Dependencies: Milestone 330 (hard; wheel family, CI lane, soak script);
Milestones 331, 335, 336, and 337 (hard; the concurrency contract, the
post-publish release lane, the record reconciliation, and the residual
Medium findings are promotion criteria 5, 9, and 10). All four closed on
2026-12-06.

Deliverable boundary: qualification scripts, CI, records, and the tier
statement. No product behavior, no publication, no new target, no timing
gate.

User or operator value: the documented support tier is backed by a run that
can be reproduced from a commit and a wheel filename, on every claimed
platform.

Exit conditions: every promotion criterion is met and the classifier/doc
change lands with the evidence, or Beta is retained with the failed
prerequisite and evidence gap named.

Outcome: every criterion met on 2026-12-06; the family is **Stable**.
Closure: `plans/closure/python-facade/332-free-threaded-contention-evidence-and-promotion.md`.

### Milestone 333 — Free-threaded CPython 3.14t staged support (closed; renumbered from 326)

Class: capability

Objective: publish `cp314-cp314t` wheels for free-threaded CPython 3.14 on
Linux x86_64 glibc, macOS arm64, and Windows x86_64, and record the support
level as Beta until the promotion gate, without changing the GIL
`cp311-abi3` contract.

Dependencies: PyO3 free-threading declaration semantics and the resolved
0.29.3 (hard, closed); maturin 1.14.1 pipeline pin (hard, closed); Plan 267
Track A (interface, closed as DEFERRED; superseded for this slice by this
milestone); Plan 322 producer bounds (hard, closed).

Deliverable boundary: one additive wheel family; an explicit
`#[pymodule(gil_used = false)]` declaration; a free-threaded CI lane;
family-aware wheel-matrix/release validators; free-threaded concurrency
tests; documentation and classifier. No Rust-crate API change, no HTTP,
TLS, or security change, no `abi3t`, no 3.13t/3.15t, and no platform outside
the three targets.

User or operator value: 3.14t users get an installable binary wheel instead
of an unqualified source build, and the documented support level matches the
evidence.

Exit conditions: the family builds and installs on all three targets; the
suite and the new concurrency tests pass with the GIL disabled; the GIL
family is unchanged; the validators enforce exactly the declared family; the
docs state Beta for the three targets only.

Outcome: closed on the originating branch at `6e3003f` and merged by
Milestone 330 on 2026-11-28 with the Beta statement intact. Evidence: CI run
45277923657 (`python-free-threaded` green, 861 tests on CPython 3.14.10t,
GIL stays disabled) and release run 45283657891 (exact 13-pair aggregate with
the three `-ft` wheels; 5/5 ABI-proof lanes).

### Milestone 334 — Free-threaded 3.14t qualification evidence and tier decision (closed; renumbered from 327)

Class: infrastructure

Objective: produce the two conditions named by Milestone 333's conditional
closure (a green PR CI run including the free-threaded lane, and a
`publish_target: none` three-target release aggregate), close 333, then make
one recorded Beta/Stable decision using 333's promotion gate and a bounded
contention soak as the TSan substitute.

Dependencies: Milestone 333 implementation (hard, closed); repository write
access and the existing CI/release workflows (operational); owner
confirmation of the aggregate-as-release reading for promotion (interface).
No publication is in scope.

Deliverable boundary: commit/PR/CI evidence, one release-workflow aggregate
with the three `-ft` wheels, the 333 closure update, a stdlib-only soak
script and three records, the TSan assessment, and either the Stable
classifier/doc change or a recorded retain-Beta decision. No behavior, API,
dependency, platform, or publication change.

Exit conditions: CI green with `python-free-threaded`; aggregate green with
the exact 13 platform/family pairs; 333 closed with both run URLs; soak
self-test plus three zero-error records; the promotion gate evaluated and a
decision recorded.

Outcome: closed on the originating branch at `6e3003f` with a Stable
promotion. The 2026-11-28 audit found the three soak records name no commit,
wheel filename, or host and were all taken on one macOS arm64 host, so the
claim is not reproducible from the record and does not meet the milestone's
own "wheel filenames are the authority" standard. Milestone 330 therefore
reversed the promotion to **Beta**; Milestone 332 owns the per-target
evidence and the decision.


### Milestone 335 — Free-threaded post-publish release lane and wheel-tag guard

Class: infrastructure

Objective: make the release-process contract true after publication: the
post-publish lane installs and imports a `cp314-cp314t` wheel with the
GIL-free assertion, and the cheap metadata gate requires the declared wheel
family instead of accepting any family token.

Dependencies: Milestone 330 (hard; supplies the family and release gates);
supports Milestone 332 criterion 9.

Deliverable boundary: `.github/workflows/release.yml`, the metadata gate and
its self-test, `check-release-workflow.py`, and `docs/release-process.md`.
No product, tier, target, or publication change.

User or operator value: a free-threaded-only index defect is observed by the
release lane, and a wrong-family `dist/` cannot pass the cheap gate.

Exit conditions: the post-publish lane covers `3.14t`; a wrong-family wheel
fails the metadata gate by mutation test; the 13-pair aggregate and GIL family
are unchanged.

### Milestone 336 — Free-threaded record and tier consistency

Class: polish

Objective: make the merged records internally consistent without rewriting
history: correction blocks for closure 333 §11 ("now Stable") and closure 334
§7 ("Promote to Stable"), a recorded recount for the `861`/`864` suite
count (or an explicit unresolved record), and a sweep of live counts.

Dependencies: Milestone 330 (hard; supplies the records and the merge
amendments); supports Milestone 332 criterion 10.

Deliverable boundary: additive correction blocks, the registry/roadmap counts,
and a recorded recount when an interpreter is available. No product, tier,
classifier, workflow, or historical-body rewrite.

User or operator value: a reader cannot quote a merged record to claim Stable
or a count the repository cannot reproduce.

Exit conditions: both closures state Beta at the header and carry a correction
block; the count is reconciled with a recorded run or explicitly unresolved;
live surfaces agree.

### Milestone 337 — Residual free-threading robustness

Class: invariant

Objective: close the findings outside Milestone 331's state machines:
`ServerProcess` lifecycle races, the closed-loop `max_async_tasks` permit
leak, the user-iterable single-consumer contract, the tunnel `recv`
panic-safe flag, the poisoned-slot restore, `Response.body()` clone offset,
and the `extensions_map`/Threading documentation.

Dependencies: Milestone 330 (hard); Milestone 331 (soft; defines the shared
one-shot and facade state machines this milestone must not duplicate).

Deliverable boundary: `crates/eggserve-python` and its docs/stubs only. No
public API removal, worker-shape change, new dependency, or `unsafe`.

User or operator value: residual concurrent use fails with a typed error or is
explicitly documented, instead of corrupting data or leaking a permit.

Exit conditions: each finding is fixed or documented-plus-tested; the suite
passes on both wheel families; no 331 work package is redesigned.

## 8. Cross-cutting requirements

### Storage and migration

None; no on-disk state.

### Protocol and compatibility

The Python facade stays HTTP/1.1-only. Listing bytes are a user-visible
contract: any change to the static authority's listing HTML changes the
Python response too, and must be recorded in
`docs/python-http-server-compatibility.md`.

### Security and authorization

Directory listing remains opt-in (`DirectoryListingPolicy`). The listing
byte ceiling and entry ceiling are denial-of-service bounds and must be
enforced on every path that can produce a listing.

### Concurrency, cancellation, and recovery

GIL-enabled behavior is unchanged: callbacks and stream producers are bounded
by `max_python_callbacks` and the Plan 322 producer budget. On a
free-threaded build, up to that many callbacks and producers can execute
Python code in parallel; the bridge's Rust state stays behind `Mutex` and
atomics, and handler/iterable thread-safety is the caller's responsibility
(documented, with `max_python_callbacks=1` as the serialized mode). Timeouts
still cannot interrupt Python code. No new cancellation or shutdown
semantics.

### Observability and audit

Bridge diagnostics go through the runtime ops context; no `println!` in
bridge code.

### Performance and resource use

Listing rendering must not buffer more than the configured ceiling.

### Documentation and operations

`docs/python-api.md` and
`docs/python-http-server-compatibility.md` record any listing-output
change; `architecture/eggserve-python.md` records the ownership boundary.

## 9. Verification strategy

Python test suite (`crates/eggserve-python/tests/`), packaging smoke tests,
the Rust workspace suite through the excluded-crate check, stub/runtime
fidelity comparison, and `./scripts/verify.sh fast` plus the Python lane of
`./scripts/verify.sh full`. The free-threaded 3.14t lane is separate: it
compiles the excluded crate against a `-t` interpreter (`Py_GIL_DISABLED`),
builds and installs a `cp314-cp314t` wheel, asserts the GIL stays disabled,
and runs the suite plus `test_free_threaded.py`.

## 10. Risks and decision points

- The static authority's listing renderer is currently crate-private.
  Exposing it is an additive public API change on `eggserve-static` and
  therefore a semver event; the alternative (duplicating the ceiling check
  in the bridge) reintroduces the second authority this milestone removes.
- Listing HTML is user-visible output. Changing it to satisfy a bound
  check is a compatibility change and must not happen silently.
- Free-threaded handlers execute in parallel, which is a user-visible
  semantic change for handlers that share mutable Python state; the Beta
  tier, the documentation, and `max_python_callbacks=1` are the mitigation.
- Routine CI has no TSan or adversarial soak; the promotion gate names that
  evidence explicitly.
- The merged free-threaded records still contain an unreversed Stable sentence
  and an unreconciled test count. Milestone 336 corrects the records; until
  then the classifier and `docs/toolchain-support.md` are the tier authority.
- The post-publish release lane is GIL-only while `docs/release-process.md`
  promises a free-threaded smoke; Milestone 335 closes the gap.
- Free-threaded interpreters are not guaranteed in every release lane
  (ARMv7, Windows arm64, musl), so the family starts on three targets only.

## 11. Completion definition

The Python facade's static behavior is produced by the `eggserve-static`
authority alone; the bridge contains no static-serving decision; stub
fidelity holds; and the Python contract documents match the shipped
behavior.

## 12. Milestone status

| Milestone | Status | Implementation plan | Closure record | Blockers |
|---|---|---|---|---|
| 311 | closed | `plans/implementation/python-facade/311-directory-listing-renderer-consolidation.md` | `plans/closure/python-facade/311-directory-listing-renderer-consolidation.md` | One listing renderer: the bridge delegates to `eggserve-static`, so both surfaces emit byte-identical HTML and enforce the same 1 MiB response-byte ceiling. Gate rule `check_plan311_listing_renderer_authority`. Reported follow-up: six pre-existing clippy lints in the excluded Python crate, which belong to Milestone 313's scope. |
| 322 | closed | `plans/implementation/python-facade/322-streamed-response-producer-lifecycle-bounds.md` | `plans/closure/python-facade/322-streamed-response-producer-lifecycle-bounds.md` | `Response.stream` spawns a detached producer thread per response. The empty-yield branch never checks the closed receiver, and the callback permit ends before the producer runs, so a blocking/endless iterator can accumulate threads after disconnect/timeout. The plan checks closure before each pull, bounds producers with an admission permit, and documents the non-interruptible `__next__` limitation. |
| 330 | closed | `plans/implementation/python-facade/330-free-threaded-314t-branch-adoption.md` | `plans/closure/python-facade/330-free-threaded-314t-branch-adoption.md` | Integrates the adjacent free-threaded branch as Beta; renumbers its records; resolves the three merge conflicts; adds the declaration/tier guard. Hard dependency: none. |
| 331 | closed | `plans/implementation/python-facade/331-free-threading-concurrency-contract-hardening.md` | `plans/closure/python-facade/331-free-threading-concurrency-contract-hardening.md` | `BodySource` lost read, body-bridge restore consistency, single-consumer regressions, facade close/serve, async affinity, test atomicity, runtime envelope. Closed in `03d9e99`: an explicit `Ready`/`Busy`/`Consumed` body slot with a drop-safe restore and a typed `body_in_use` error, one shared request-body take/restore lease, a lifecycle-locked facade with per-call serve events, and loop-thread-only `track()`. 873 tests OK on both wheel families against the commit's own wheels; the runtime envelope showed no deadlock and no starvation, so the 2-worker shape is unchanged. No public API, default, or dependency change. |
| 332 | closed | `plans/implementation/python-facade/332-free-threaded-contention-evidence-and-promotion.md` | `plans/closure/python-facade/332-free-threaded-contention-evidence-and-promotion.md` | Provenance-complete three-target soak, bounded CI gate, aggregate evidence, Beta→Stable decision. Closed on 2026-12-06: every promotion criterion met; the free-threaded family is **Stable**. Three qualified soak records (Linux x86_64 glibc, macOS arm64, Windows x86_64) tied to the exact wheel bytes of the `publish_target: none` aggregate (release run 47657016684), a green bounded contention gate in the free-threaded CI lane, and the four hard prerequisites closed. The GIL `cp311-abi3` family is unchanged; nothing was published. |
| 333 | closed | `plans/implementation/python-facade/333-free-threaded-cpython-314t-staged-support.md` | `plans/closure/python-facade/333-free-threaded-cpython-314t-staged-support.md` | Beta `cp314-cp314t` family on Linux x86_64 glibc, macOS arm64, and Windows x86_64; family-aware matrix/validators/release lanes; free-threaded CI lane and concurrency tests. Closed with both named conditions observed: CI run 45277923657 (`python-free-threaded` green, 861 tests on CPython 3.14.10t, GIL stays disabled) and release run 45283657891 (exact 13-pair aggregate with the three `-ft` wheels; 5/5 ABI-proof lanes). Renumbered from 326 on merge. |
| 334 | closed | `plans/implementation/python-facade/334-free-threaded-314t-qualification-and-tier-decision.md` | `plans/closure/python-facade/334-free-threaded-314t-qualification-and-tier-decision.md` | Produced both 333 conditions, added `scripts/soak-python-free-threaded.py` with three zero-error records as the TSan substitute, and evaluated the promotion gate. The branch promoted to Stable; Milestone 330 reversed it to **Beta** because the records name no commit, wheel filename, or host and cover one macOS arm64 host. Milestone 332 owns promotion. Renumbered from 327 on merge. |
| 335 | closed | `plans/implementation/python-facade/335-free-threaded-post-publish-release-lane.md` | `plans/closure/python-facade/335-free-threaded-post-publish-release-lane.md` | Post-publish `3.14t` lane with the GIL-free assertion; metadata gate requires the declared wheel family. Closed in `8b21615`: three independent native `3.14t` post-publish entries with a `-X gil=0 -W error::RuntimeWarning` assertion, and `wheel_family_errors` in the metadata gate. All release-lane gates and self-tests pass; release run 47647145724 (`publish_target: none`) built all three free-threaded wheels green. No product/tier change. |
| 336 | closed | `plans/implementation/python-facade/336-free-threaded-record-and-tier-consistency.md` | `plans/closure/python-facade/336-free-threaded-record-and-tier-consistency.md` | Correction blocks for closures 333 §11 and 334 §7; reconcile `861`/`864` with a recorded recount or mark it unresolved; live-count sweep. Closed: the correction blocks are purely additive, and the recount settles the count — `Ran 864 tests` on both lanes at the correction commit `d626984` (closure 330's merged number confirmed) and `Ran 885 tests` on both lanes at the final implementation commit `15773ea`; the `+3` from closure 333's branch count `861` is exactly three `TestConfigValidation` methods added by Plan 320. |
| 337 | closed | `plans/implementation/python-facade/337-residual-free-threading-robustness.md` | `plans/closure/python-facade/337-residual-free-threading-robustness.md` | `ServerProcess` races, closed-loop permit leak, user-iterable contract, tunnel `recv` flag, poisoned restore, `Response.body()` clones, `extensions_map`/Threading docs. Closed in `15773ea`: a locked `ServerProcess` with one child, an idempotent stop, and a cached exit status; a permit transferred only once the streaming producer exists; a `Tunnel.recv` drop guard; the documented file-clone offset rule; and `extensions_map` snapshotted at configuration. 885 tests OK on both wheel families against the commit's own wheels. |
| 339 | closed | `plans/implementation/python-facade/339-pypi-version-marches-server.md` | `plans/closure/python-facade/339-pypi-version-marches-server.md` | The wheel version is anchored to the root `[workspace.package] version`, which only `eggnet-tls` inherits, so PyPI marched `0.2.x` instead of the product. Makes `eggserve-server`'s `[package] version` the single wheel authority, moves the wheel `0.2.6` → `0.5.2`, and replaces the workflow's root-manifest grep with the gate's `--print-version`. No published artifact is renumbered and no leaf crate version changes. |
