# CLI, Ops, and Observability Roadmap

Status: active (312–319, 320, 323, 325, and 326 closed; 338, 340, 341, 342, 343, 344, and 345 closed)

Long-term references:

- `plans/000-long-term-specification.md#2` (safe defaults; operator-visible diagnostics)
- `plans/001-terminology-and-domain-model.md` (`OpsContext`, `RuntimeConfig`)
- `plans/002-long-term-roadmap.md` (phase 5)
- `plans/003-planning-process.md` (verification and guard requirements)

Related ADRs:

- none yet (no accepted ADR governs the tooling/verification boundary)

## 1. Purpose and ownership boundary

Owns the operator-facing and repository-facing surfaces: the `eggserve-bin`
CLI grammar and behavior, the structured ops/logging authority, the
verification harness (fuzz targets, conformance corpora, platform
qualification), the CI job graph, the static lint policy, the supply-chain
gates, and dependency-version specification hygiene.

Owns: `crates/eggserve-bin/`, `scripts/`, `.github/workflows/`,
`scripts/check-crate-topology.py`, `scripts/verify-conformance-matrix.py`,
`scripts/check-supply-chain.sh`, `deny.toml`, `audit.toml`, and the
workspace dependency-specification surface (`[workspace.dependencies]`).

Does not own: runtime behavior, protocol framing, static/path/filesystem
decisions, TLS identity, or the Python bridge semantics. Those stay in
their owning subsystems.

Consumes: every crate (as a consumer for verification), but must never
change another subsystem's behavior to satisfy a tooling need.

## 2. Work classification

### Invariants

- No `println!`/`eprintln!` in library code; runtime code emits through
  `OpsContext`.
- `Logger` stays a `OnceLock` initialized with `try_init()`; never
  `init()` twice.
- The CLI grammar stays `[OPTIONS] [PORT] [DIRECTORY]` with manual parsing
  (no clap); a directory after an occupied port slot is verbatim even if
  numeric.
- Routine CI must not silently stop compiling or linting a code path that
  the product can build.
- Dependency floors that respond to an advisory (currently the `rustls`
  `0.23.45` caret floor for RUSTSEC-2026-0285) stay present in **every**
  constraining manifest, including the excluded Python crate, which is not
  a workspace member and therefore cannot inherit a workspace table.
- `deny.toml` wildcard and `native-tls`/`openssl-sys` bans stay green for
  both lockfiles; `aws-lc-rs` remains dev-only and the production tree stays
  ring-only.
- Verification claims are never made from an unrun command.

### Capabilities

- `eggserve-bin` CLI: static-only server with the documented option set.
- `verify.sh fast|full|deep` as the ordered verification entry point.
- Topology gate, conformance-matrix gate, Python release-metadata gate, and
  supply-chain gates as executable static guards.
- CI job graph (rust / supply-chain / python) plus the manual
  platform-qualification workflow.

### Infrastructure

- Fuzz harness crate (`fuzz/`) and its committed corpus.
- Conformance inventories (`conformance/*.toml`, `corpus.json`,
  `body_corpus.json`).
- Workspace `[workspace.dependencies]` specification surface.
- Lint policy (`missing_docs`, `undocumented_unsafe_blocks`) and the
  workspace `[lints]` table.

### Polish

- Job-graph parallelism and evidence ergonomics.
- Diagnostic wording for gate failures.

## 3. Non-goals

- No CLI feature expansion beyond the documented grammar.
- No new verification framework that replaces `verify.sh` or the existing
  gate scripts.
- No dependency added, removed, or version-floored as part of tooling
  hygiene work without an explicit advisory or dependency-policy reason
  (`docs/dependency-policy.md`).
- No change to published crate behavior from this subsystem.

## 4. Current state

The tooling surface is strong on policy and weak on coverage breadth.

- `scripts/verify.sh` encodes the required ordering (cheap topology and
  metadata checks before builds) with `fast`, `full`, and `deep` scopes.
- `scripts/check-crate-topology.py` enforces crate ownership and includes a
  `--self-test` mutation suite (25 checks) that exercises the gate against
  synthetic fixture trees.
- `scripts/verify-conformance-matrix.py` validates the shape of the
  conformance inventories (ids, categories, transports, consumers, routine
  flags, evidence strings). All 55 `app_server_conformance.toml` scenarios
  currently reference evidence files that exist.

Known gaps at the baseline:

- **Routine CI compiles only `ubuntu-latest`.** All rust jobs in
  `.github/workflows/ci.yml` run on `ubuntu-latest`. The Windows
  handle-relative filesystem implementation
  (`crates/eggserve-static/src/fs/windows.rs`, roughly 2,800 lines with
  roughly 42 `unsafe` blocks) is therefore never compiled by routine CI;
  Windows and macOS evidence comes only from the manual
  `workflow_dispatch`-only `platform-qualification.yml`. The Windows
  adversarial suite is additionally gated behind
  `cfg(all(windows, feature = "windows-adversarial-qualification"))`.
- **The fuzz harness does not build.** `cargo check --bins` in `fuzz/`
  fails for four of eleven targets (`range_header`,
  `fuzz_header_block`, `fuzz_normalize_response`, `fuzz_request_body`),
  and `fuzz_directory_buffer` is `#![cfg(windows)]`-gated, so it is a no-op
  on Linux and references a module (`eggserve_core::fs::windows`) that was
  deleted when filesystem ownership moved to `eggserve-static`. Nothing in
  routine CI builds this crate, so the breakage is invisible. The
  `static-confinement` roadmap's verification strategy claims "11 fuzz
  targets", which is not currently true.
- **The lint policy is unenforced.** `missing_docs` and
  `undocumented_unsafe_blocks` appear zero times in the workspace, although
  `docs/unsafe-code-policy.md` names specific approved unsafe boundaries and
  the crates are published API surfaces.
- **The `python-bindings-internal` feature is never linted.** It appears
  zero times in `.github/` and `scripts/`, so the Python-only internal code
  path escapes clippy entirely.
- **Dependency versions are repeated per manifest.** There is no
  `[workspace.dependencies]` table; the `rustls` `0.23.45` floor is
  restated in every constraining manifest, which is the drift risk the
  agent guide warns about.
- `docs/fuzzing.md` cites `crates/eggserve-core/src/path/decode.rs` and
  `crates/eggserve-core/src/path/platform.rs`, both of which were deleted
  when path authority moved to `eggserve-static`.

## 5. Target architecture

Every code path the product can build is compiled and linted by routine CI
on the platforms the product claims to support, at minimum as a
cross-target `cargo check`. The verification harness is built by CI, not
only by hand. The lint policy that the documented unsafe and API policies
imply is enforced mechanically. Dependency specifications are declared
once per workspace and restated only where a manifest is not a workspace
member.

## 6. Dependency graph

```text
platform coverage + lint policy + dependency specs (independent)
    |
    `--> routine CI evidence completeness (future)

post-audit security correctives (independent)
    |
    +--> 320 QUIC advisory remediation + resolved-version guard
    +--> 323 operator and repository hygiene sweep
    `--> 325 compatible dependency refresh + supply-chain tool pins
```

These milestones have no hard dependency on other open milestones; they
depend only on closed code state. Milestone 320 needs network access to the
advisory database/registry; Milestone 323 needs registry access only for
the optional image-digest package. Milestone 325 needs crates.io and the
advisory database, plus a standalone checkout for the excluded Python crate;
its tool-pin work package is independently closable.

## 7. Milestones

### Milestone 312 — Cross-platform compile coverage

Class: invariant

Objective: ensure the hardened filesystem path compiles on every platform
the product claims to support, on every push, without depending on a
manual qualification dispatch.

Dependencies: none beyond the closed code state.

Deliverable boundary: CI compile coverage for the Windows and macOS
targets; no runtime behavior change; the manual platform-qualification
workflow remains the source of *runtime* evidence.

User or operator value: a Windows-only compile break is caught at PR time
instead of at the next manual qualification run, months later.

Exit conditions: routine CI compiles the workspace for the Windows and
macOS targets (including the Windows filesystem module) on every push; the
manual qualification workflow is unchanged; no published artifact changes.

### Milestone 313 — Lint policy enforcement

Class: invariant

Objective: enforce the documentation and unsafe-comment policies that the
crate contracts already promise, and bring the Python-only feature path
under clippy.

Dependencies: none beyond the closed code state.

Deliverable boundary: workspace lint configuration; doc comments added
where the lints require them; a clippy lane for
`python-bindings-internal`; no behavior change.

User or operator value: published API items carry doc comments, every
`unsafe` block carries a `SAFETY:` justification, and the Python-internal
path cannot rot unnoticed.

Exit conditions: the lints are enabled and the workspace is clean under
them; the Python-internal feature lane runs in CI; no behavior change is
observable.

### Milestone 315 — Dependency specification consolidation

Class: polish

Objective: declare shared dependency versions once per workspace so that
advisory floors and shared versions cannot drift between manifests.

Dependencies: none beyond the closed code state.

Deliverable boundary: `[workspace.dependencies]` table plus manifest
references; the excluded Python crate keeps explicit specifications
because it is not a workspace member; resolved versions unchanged.

User or operator value: one place to raise a floor when an advisory lands,
instead of N manifests.

Exit conditions: both lockfiles are byte-identical before and after the
change; `cargo deny`/`cargo audit` stay green; no resolved dependency
version changes.

### Milestone 318 — Rustls security floor and its mechanical guard

Class: invariant

Objective: make the declared `rustls` floor match the patched release and
protect it mechanically, so a consumer cannot unify to a vulnerable release
alongside these crates.

Dependencies: Milestone 315 (hard, closed) — the floor lives in the
`[workspace.dependencies]` table that milestone created.

Deliverable boundary: the floor raised from `0.23.45` to `0.23.46` in the
workspace table and in the excluded Python crate; a gate rule that fails
when any constraining manifest declares a lower floor; the TestPyPI
staging path's GitHub-side configuration established and its one remaining
account-side step recorded.

User or operator value: the floor is what protects a *consumer*, not the
resolution. Every lockfile in this repository already resolved the patched
release, but a consumer who pinned `rustls = "=0.23.45"` could unify to the
vulnerable release alongside these crates while the floor sat below it.

Exit conditions: all three lockfiles and the resolved feature sets are
unchanged; the floor is declared once and inherited; the gate rule fails
closed on a regressed floor in either the table or the excluded crate.

### Milestone 326 — Public-bind acknowledgment hardening

Class: invariant

Objective: align the CLI and Python public-bind gates with the threat-model
asset that without an explicit public acknowledgment the process must not
bind a public (non-loopback) interface.

Dependencies: none beyond the closed code state.

Deliverable boundary: CLI `Args` parsing, Python `ServeConfig` and native
runtime constructor, `HTTPServer` address normalization, and the user/docs
surfaces that describe `--public`. No filesystem, TLS, or protocol change.

User or operator value: a LAN or routable unicast bind cannot slip through
without `--public`/`public=True`, and documentation no longer claims the
flag alone expands the default host to `0.0.0.0`.

Exit conditions: non-loopback binds without acknowledgment fail; loopback
and acknowledged non-loopback binds succeed; docs match the acknowledgment
semantics verified by Plan 303 (`--public --port` still loopback).

### Milestone 319 — `eggserve-static` 0.5.1 patch release and current-line sweep

Class: polish

Objective: publish the `eggserve-static` patch that carries the NT
directory-buffer fixes, and make the normative documentation name the
published line instead of the superseded one.

Dependencies: Milestone 316 and Milestone 317 (hard, closed) — they produced
the `eggserve-static` changes this release carries. Independent of
Milestone 318: `eggserve-static` does not constrain `rustls`.

Deliverable boundary: `eggserve-static` bumped to `0.5.1` and published; the
current-line version statements corrected in `docs/release-contract.md` and
the `architecture/` deep dives; the changelog entry for the patch.

User or operator value: the published `eggserve-static` no longer carries the
NT directory-buffer defect batch, and the release contract — the normative
reference for what EggServe ships — names the line that actually exists.

Exit conditions: the layered package dry-run passes; the published version
resolves from the registry and a registry-only consumer installs against it;
no current-line statement names a superseded version.

### Milestone 320 — QUIC advisory remediation and resolved-version guard

Class: invariant

Objective: restore a green advisory gate by resolving every advisory-named
patched release in the QUIC, `rustix`, and `tokio` closures, and protect
the resolved floors with an offline guard.

Dependencies: none beyond the closed code state. Operational: network
access to the advisory database and registry to perform and verify the
updates.

Deliverable boundary: precise lockfile updates for `quinn-proto`,
`quinn-udp`, `rustix`, and `tokio`; a resolved-version guard with a
self-test; documentation of the floors. No `h3`/`h3-quinn` upgrade, no H3
tier change, no behavior change, no publication.

User or operator value: H3-enabled deployments no longer resolve
advisory-vulnerable QUIC releases, and the routine/daily supply-chain gates
stop failing on a lockfile the repository distributes.

Exit conditions: both distributed lockfiles meet the advisory floors where
the crate is present; `cargo audit` and `cargo deny` pass for both
closures; the guard fails closed on a seeded regression; the default graph
remains QUIC-free; H3 tests pass without a tier claim.

### Milestone 323 — Post-audit operator and repository hygiene sweep

Class: polish

Objective: correct the operator documentation and repository-hygiene items
the security audit found: `--public` semantics, audit-tool configuration,
the unused core `tokio/signal` feature, credential-file ignore patterns,
release container-image pins, action-pinning inventory, a corrupted
threat-model paragraph, the macOS test canonicalization, and the release
manifest provenance wording.

Dependencies: none. Operational: registry access to resolve image digests;
if unavailable, the digest package is recorded blocked rather than guessed.

Deliverable boundary: docs/tests/`.gitignore`/workflow pins only. No
`--public` behavior change, no new attestation infrastructure, no
confinement behavior change.

User or operator value: the public-bind documentation no longer promises
behavior the CLI does not implement; the dependency and CI surfaces match
their policy claims; release qualification inputs are reproducible.

Exit conditions: the plan's acceptance criteria hold, `cargo test -p
eggserve-bin` and the macOS static test pass, the core feature graph has no
`signal`, and `deny.toml` is unchanged.

### Milestone 325 — Compatible dependency refresh and supply-chain tool pins

Class: infrastructure

Objective: move the root, Python, and fuzz lockfiles to the newest
semver-compatible dependency set in one bounded pass, align shared packages
across the closures, and raise the pinned advisory tools to their current
stable releases with the gate scripts adapted — without taking breaking
upgrades or changing the product surface.

Dependencies: none beyond the closed code state. The 2026-11-17 read-only
audit and trial at `f137877` established the available set and that it
passes MSRV 1.89 and the workspace tests. Operational: crates.io and the
RustSec advisory database; a standalone checkout for the excluded Python
crate.

Deliverable boundary: lockfile-only dependency changes (no manifest
requirement changes), a shared-crate alignment check, and the tool pins in
`scripts/install-cargo-tools.sh` plus the corresponding
`scripts/check-supply-chain.sh` invocation. No source/API/behavior change,
no publication, no breaking upgrades (`pyo3 0.30`, `phf 0.14`, `rcgen 0.14`,
`tokio-tungstenite 0.30`).

User or operator value: one consistent HTTP/TLS stack across the published
crates, the wheel, and the fuzz workspace; compatible bug fixes land; the
advisory gate keeps running on current tooling; future advisory response
reconciles one resolution instead of three.

Exit conditions: all three closures are on the latest compatible set and
agree on shared packages; audits, denies, and the floor guard pass with no
ignores; MSRV 1.89, the feature-neutrality checks, the full test lanes, and
the installed-wheel suite pass; the tool pins are current and
`check-supply-chain.sh` passes end-to-end (or the tool package is recorded
blocked).

### Milestone 338 — Advisory remediation and patch-line release readiness

Class: infrastructure (with invariant constraints)

Objective: restore the remote supply-chain gate and leave the tree in a
release-ready state on the maintainer-selected patch line, without publishing
anything.

The root-closure audit reports three vulnerabilities against
`serde_json 1.0.154` (RUSTSEC-2026-0659, -0649, -0650; patched at 1.0.156 /
1.0.157), which fails both `main`'s `supply-chain` job and the scheduled
Advisory scan. The same audit reports `pin-project-lite 0.2.17` as yanked in
all three closures. The readiness review also found that the repository
claims a published `eggnet-tls 0.2.5` while crates.io carries only `0.2.0`
(which predates the Plan 324 identity-PEM bound), and that the Stable
free-threaded wheel family has never been uploaded to PyPI.

Dependencies: Milestones 319, 320, and 325 (hard, closed) supply the
patch-release sweep shape, the advisory-floor mechanism, and the
three-lockfile refresh procedure. Operational: the RustSec advisory database
and crates.io.

Deliverable boundary: lockfile changes for `serde_json` and
`pin-project-lite`; patch-line version synchronization; the `eggnet-tls`
requirement floor in its four dependents; truthful release-state
documentation plus a publication runbook. No source/API/behavior change, no
workflow change, no publication, no tag.

User or operator value: CI and the daily advisory scan are green again; a
later publication cannot silently resolve a pre-fix `eggnet-tls`; operators
can read a release record that matches the registries.

Exit conditions: `check-supply-chain.sh` and `verify-cargo-packages.sh --mode
all` pass; every version-bearing surface agrees; the remote `supply-chain`
job is green; no document claims an unpublished artifact is published; the
publication commands are written down but not executed.

Outcome (2026-12-08): every local gate is green — the pinned-tool
supply-chain run, `verify.sh fast` (31/31), `verify.sh full` (38/38, including
the installed-wheel suite and the layered package dry-run), and the topology
and release-metadata gates. The remote merged-commit CI and the next scheduled
advisory scan are the named condition that closes the record
(`plans/closure/cli-ops-observability/338-advisory-remediation-and-patch-line-release-readiness.md`).

### Milestone 340 — Compatible dependency refresh

Class: infrastructure

Objective: move the root, wheel, and fuzz lockfiles to the newest
semver-compatible dependency set in one bounded pass, without changing a
manifest requirement or taking a breaking upgrade.

The three closures are behind. The workspace lockfile has 26 compatible
updates available — including the direct `rustls 0.23.46 → 0.23.48`, `hyper
1.12.0 → 1.13.1`, `http 1.5.0 → 1.6.0`, `bytes 1.12.1 → 1.12.2`, and `serde
1.0.229 → 1.0.230` — the excluded wheel closure 8, and the fuzz closure 8.
Every candidate declares `rust_version` at or below MSRV 1.89, and the
`rustls` caret floor already admits the newer patch.

Dependencies: Milestone 325 (hard, closed) supplies the three-lockfile
procedure and the shared-package alignment check; Milestone 338 (closed)
refreshed only the two advisory-driven packages. Operational: crates.io.

Deliverable boundary: lockfile-only changes, refreshed through each crate's
own manifest; shared-package alignment across the closures; the deferred four
(`pyo3 0.30`, `phf 0.14`, `rcgen 0.14`, `tokio-tungstenite 0.30`) stay at
their current requirements. No manifest requirement, product version, source,
or API change.

User or operator value: one consistent compatible HTTP/TLS stack across the
published crates, the wheel, and the fuzz workspace; compatible fixes land;
future advisory response reconciles one resolution instead of three.

Exit conditions: all three closures are refreshed and aligned; audits,
denies, and the floor guard pass with no ignores; the MSRV 1.89 lanes, the
full test suites, and the installed-wheel suite pass; `git diff` shows only
lockfiles.

Closed (2026-12-09): the applied set matched the recorded dry runs exactly
(26 root, 8 wheel, 8 fuzz), shared identities align, and the post-apply dry
runs offer nothing further inside a declared requirement except the four
Milestone 341 packages and two parent-constrained transitives. One recorded
deviation: `rustls 0.23.48` deprecates the *ring* default provider, which
would fail the `-D warnings` clippy lane, so the lockfile commit is followed
by an independently revertable commit carrying a scoped
`#[allow(deprecated)]` at the two production sites and the fixtures that
install the process default. The policy rule is recorded in
`docs/dependency-policy.md`. Closure:
`plans/closure/cli-ops-observability/340-compatible-dependency-refresh.md`.

### Milestone 341 — Breaking dependency upgrades

Class: infrastructure (with four owning-subsystem contracts)

Objective: take the four upgrades Milestone 325 explicitly deferred —
`pyo3 0.29.2 → 0.30.1` (production, wheel), `phf 0.11 → 0.14.0` (production,
the single 55-entry `MIME_MAP` site), `rcgen 0.13 → 0.14.12` (dev only, ~17
TLS fixture files across four crates), and `tokio-tungstenite 0.26 → 0.30.0`
(dev only, one tunnel-upgrade fixture) — as four independently landable work
packages.

Dependencies: Milestone 340 (hard) for a current review baseline; interface
with the owning subsystems (python-facade, static-confinement, tls-identity,
direct-h1-runtime). Status is `proposed` because the breaking surfaces are
not yet enumerated in code.

Deliverable boundary: four manifest requirement changes plus the adaptations
each requires. No dependency is added or removed, no public API changes, no
tier changes, and no release is cut.

User or operator value: the tree is current beyond the semver boundary on the
maintainers' schedule rather than at an upstream deadline, with each breakage
reviewed by the subsystem that owns the contract.

Exit conditions: each work package lands green on its own — the
`#[pymodule(gil_used = false)]` declaration and both wheel ABI families
survive the `pyo3` move, the MIME map behaves byte-identically, every TLS
fixture still generates real material, and the production core graph stays
WebSocket-free.

Closed (2026-12-09) in four commits: `tokio-tungstenite 0.30.0` (fixture
unchanged, 9/9 tunnel tests, production graph still WebSocket-free, and the
`generic-array` residual from Milestone 340 disappears), `phf 0.14.0` (55-entry
map unchanged, 373 static tests), `rcgen 0.14.12` (one field rename;
`CertifiedKey::key_pair` -> `signing_key`; every TLS suite green), and
`pyo3 0.30.1` (bridge unchanged, both wheel families at `0.5.2`, 885
installed-wheel tests, free-threaded import GIL-free). Closure:
`plans/closure/cli-ops-observability/341-breaking-dependency-upgrades.md`.


### Milestone 342 — 0.5.2 patch-line publication

Class: infrastructure (release publication)

Objective: publish the maintainer-selected `0.5.2` patch line — the seven
Rust crates to crates.io and the `eggserve` wheel to PyPI — and close the
release record with registry-only consumer proof. This is the first
milestone in the subsystem to own a release rather than prepare one.

Milestone 338 closed the readiness half and cut no release. Milestones
339–341 then changed the tree materially after that review: the wheel
version authority moved to `eggserve-server`, the lockfiles were
refreshed, and one production dependency moved. The readiness evidence
therefore had to be re-established against the new baseline rather than
inherited. The milestone also exists because a publication is a change,
and the repository's plan-driven rule requires one.

Dependencies: Milestones 338, 339, 340, and 341 (hard, closed) supply the
version-synchronized tree, the wheel-version authority, the current
lockfiles, and the dependency-currency baseline. Operational: crates.io,
PyPI, the protected `pypi` environment, and the GitHub-hosted runners the
release matrix needs.

Deliverable boundary: the publication itself, its evidence, and the
closure record. No version bump, no manifest requirement change, no
source change, no public API change, no tier change. The procedure-text
corrections the review raised (F4, F5, F8, F11) are deliberately **not**
folded in: changing the procedure the maintainer is about to follow inside
a publication milestone would blur the procedure under review, and
`plans/003-planning-process.md` §7 requires a corrective pass to be its
own plan.

User or operator value: the first PyPI upload that carries the Stable
`cp314-cp314t` family, with the post-publish evidence bound to the
published artifact set rather than to an earlier build. The one binding
limit that remained — the contention soak names the rehearsal aggregate's
archive bytes rather than the published ones — is recorded as F12.

Exit conditions: a release aggregate for the current baseline
(`publish_target: none`); merged-commit CI green plus a green Advisory
scan against merged `main`; a changelog that names the shipping line;
the seven crates and the wheel visible on their registries at the
published versions; exact-SHA hosted CI; registry-only consumer proof;
and the post-publication smoke lanes, including the three free-threaded
GIL-free assertions.

Closed (2026-12-09): the `0.5.2` patch line is **published** from the
release baseline `9053f4b` (merge of PR #15). Seven crates are on
crates.io — `eggnet-tls 0.2.6`, `primitives 0.2.4`,
`server`/`static`/`h3`/`core 0.5.2`, `bin 0.2.4` — published in
dependency order with registry visibility confirmed between steps; the
`eggserve 0.5.2` wheel is on PyPI with 13 files on 10 platform tags, the
first PyPI upload of the Stable `cp314-cp314t` family. Exact-SHA CI
`48317096590` and Advisory scan `48317115001` are green on that SHA;
release aggregate `48320443284` and free-threaded soak `48327130770` are
green; publish run `48351654894` uploaded the wheel after the protected
`pypi` environment approval, with all 13 of its post-publish smoke lanes
green including all three free-threaded GIL-free assertions; six
registry-only consumer proofs are green; the annotated tag `v0.5.2` and
the GitHub Release "0.5.2 release line" exist.

The readiness review produced eleven findings (F1–F11) and the publication
two more (F12, F13). F1 is remediated by the registration; F2, F3, F9, and
F10 are discharged by the publication. F4, F5, F7, F8, and F11 remain
procedure-text or hygiene items for a corrective pass. F12 (Medium)
records that the contention evidence binds to the rehearsal aggregate
rather than the published archive bytes, because the wheel build is not
byte-reproducible; F13 (Low) records the macOS arm64 post-publish smoke
lane's hosted-runner capacity problem — it was cancelled on attempts 1, 2,
and 3 and succeeded on attempt 4, so it is discharged. Only F12 remains
open among the publication findings, and it does not block the published
line. Closure:
`plans/closure/cli-ops-observability/342-0-5-2-patch-line-publication.md`.

### Milestone 343 — Corrective release procedure, packaging parity, and dependency-floor corrections

Class: infrastructure (release procedure, packaging metadata, dependency
floors), with a documentation component (the PyPI-facing description).

Objective: discharge the five procedure and hygiene findings Milestone
342's readiness review left open — **F4, F5, F7, F8, and F11** — and make
the PyPI-facing wheel description identical to the GitHub README.

`plans/003-planning-process.md` §7 requires a corrective pass to be its
own implementation plan, so this milestone is registered as **343**
rather than as an amendment to the Plan 342 records. Milestone 342's
closure record stays as the accepted record of the publication and carries
an additive correction block naming the discharges.

Dependencies: Milestone 342 (hard, closed) supplies the published line,
the findings this pass discharges, and the baseline the procedure is
written against. No new dependency: no crate, no lockfile, no API.

Deliverable boundary: the release procedure text, the release workflow's
dispatch gate and 3.15 interpreter resolution, the intra-workspace
`eggserve-h3` floor, and the wheel's packaging metadata. No publication, no
tag, no version bump, no source change, no public API change, no tier
change.

User or operator value: the release procedure is complete and
mechanically backed — a rehearsal that publishes nothing, a contention
soak bound to the bytes the publication uploads, and a dispatch that
refuses a commit `main` does not contain — and a PyPI visitor reads the
same documentation a GitHub visitor reads.

Exit conditions: the procedure names the rehearsal, the
publication-bound soak, and the dispatch gate, and each is mechanically
backed; the 3.15 lanes resolve without prerelease resolution and the
guard fails if the flag returns; the preflight rejects a commit `main`
does not contain; every `eggserve-h3` requirement states the h3 crate's
published version; the wheel's `long_description` is the repository
README, byte for byte, and the release preflight fails on drift; every
local gate green.

### Milestone 344 — Dependency review and compatible dependency refresh

Class: infrastructure (distributed lockfile maintenance) with a
publication-readiness constraint.

Objective: answer the maintainer's dependency-review question with evidence
— *does any dependency need updating?* — and move the three maintained
lockfile closures to the newest semver-compatible dependency set.

The lockfiles are a distributed security boundary, and every change in this
repository traces to a registered milestone, so the refresh is a milestone
rather than an incidental edit. Milestone 343 published nothing, so the
tree's dependency set is exactly what the next release line would ship; the
refresh is that line's dependency baseline.

Dependencies: Milestone 343 (hard, closed) supplies the baseline the review
runs against. Milestones 340 and 341 (closed) own the two previous
refreshes. No new dependency: no crate, no manifest requirement, no API.

Deliverable boundary: the three lockfiles, the resolved-baseline section of
`docs/dependency-policy.md`, and the plan and closure records. No manifest
requirement, no product version, no source change, no public API change, no
tier change, no publication.

User or operator value: the release that follows is published against a
dependency set that was reviewed rather than inherited, and the reviewed set
is the set consumers resolve — the tested closure and the resolved closure
are the same closure.

Exit conditions: the review's verdict is recorded with its evidence (the
advisory status of both sides of every available transition, the yank
status, the first-party version agreement, and the MSRV of every
candidate); the three lockfiles resolve the newest compatible set; the
shared package identities align across the closures; the security floors
hold; every gate in the plan's verification table is green.

### Milestone 345 — 0.5.3 patch-line publication

Class: infrastructure (release publication).

Objective: publish the maintainer-selected `0.5.3` patch line — six crates
to crates.io and the `eggserve` wheel to PyPI — and close the record with
registry-only consumer proof.

`plans/003-planning-process.md` §2.5 requires a publication milestone to
carry registry-only consumer proof and exact-SHA hosted CI, so the
publication needs its own registered milestone and closure record rather
than an amendment of the Milestone 342 records.

Dependencies: Milestone 344 (hard, closed) supplies the reviewed dependency
closure this line ships against; Milestone 343 (hard, closed) supplies the
corrected release procedure this line is published with. No new dependency:
no crate, no API, no capability.

Deliverable boundary: the version line, the intra-workspace floors, the
release procedure's execution, the two registries, the tag, and the GitHub
Release. No public API, capability, feature-gate, or support-tier change;
`eggnet-tls` is unchanged and is not republished.

User or operator value: a published patch line that carries the corrected
`eggserve-h3` floor and the GitHub-README PyPI description, published
against a dependency set that was reviewed rather than inherited.

Exit conditions: six crates visible on crates.io at their published versions
with recorded checksums; thirteen wheels on ten platform tags at `0.5.3` on
PyPI with the README as the description; three green soak records bound to
the publication run's aggregate; the registry-only consumer fixtures green;
the tag and the GitHub Release in place; the closure record complete.

Outcome (2026-12-10): **published**. Every exit condition is met. The line
was published from the release baseline `9a70c99` — six crates on crates.io
(`server`/`static`/`h3`/`core 0.5.3`, `primitives`/`bin 0.2.5`) in
dependency order with per-crate checksums, the `eggserve 0.5.3` wheel on
PyPI with 13 files on 10 platform tags and the GitHub README as the
description, the free-threaded soak `48631910865` green on all three
records, six registry-only consumer proofs, and the annotated tag `v0.5.3`
with the GitHub Release "0.5.3 release line". `eggnet-tls` stayed at
`0.2.6` and was not republished. All thirteen post-publication smoke lanes
are green and the publication run's conclusion is `success`. One Low
finding remains open — the hosted macOS arm64 runner capacity condition
(F1); it does not qualify the publication. Closure:
`plans/closure/cli-ops-observability/345-0-5-3-patch-line-publication.md`.

### Milestone 349 — eggnet-tls 0.2.7 and 0.5.4 patch-line publication

Class: infrastructure (release publication).

Objective: publish the corrected neutral leaf `eggnet-tls 0.2.7` and the
maintainer-selected `0.5.4` product patch line — six Rust crates on
crates.io and the `eggserve` wheel on PyPI — and close the record with
registry-only consumer proof.

Dependencies: Plan 346 (static eepsite origin), Plan 347 (experimental strict
hybrid transport adapters), and Plan 348 (strict reload result correction
and leaf publication review) supply the source changes; the 0.5.3 line and
its reviewed dependency closure supply the published baseline. No new
dependency: no crate, no API, no capability.

Deliverable boundary: the leaf 0.2.7 publication, the version line, the
intra-workspace floors, the release procedure's execution, the two
registries, the tag, and the GitHub Release. No public API, capability,
feature-gate, or support-tier change; ordinary TLS, CLI, and Python defaults
stay unchanged and H3 remains experimental.

User or operator value: the strict TLS rotation correction and additive
strict hybrid APIs are available from the registry, and the product line is
published at `0.5.4` / `0.2.6` with all floors matching the published leaf.

Exit conditions: `eggnet-tls 0.2.7` visible with recorded checksum and
registry-only lean/PQC proofs; six crates visible on crates.io at
`0.5.4`/`0.2.6` with recorded checksums; thirteen wheels on ten platform
tags at `0.5.4` on PyPI with the README as the description; three green soak
records bound to the publication run's aggregate; registry-only consumer
fixtures green; the tag and the GitHub Release in place; the closure record
complete.

Outcome: **published 2026-12-30.** `eggnet-tls 0.2.7` was published
2026-12-29 (checksum `c85f44…`); the six product crates
(`server`/`static`/`h3`/`core 0.5.4`, `primitives`/`bin 0.2.6`) were
published in dependency order with recorded checksums; the `eggserve 0.5.4`
wheel was published on PyPI with 13 files on 10 platform tags and the
README as the description; exact-SHA CI `52638713581`, shared PQC
`52638713155`, and strict transport `52638713300` were green on `1c9e92a`;
the release rehearsal `52642395444`, publication run `52649401549`, and
free-threaded soak `52655601915` (three green records bound to the
publication aggregate) completed; registry-only consumer proofs were
green; and tag `v0.5.4` with the GitHub Release "0.5.4 release line" were
created. Closure:
`plans/closure/cli-ops-observability/349-0-5-4-patch-line-publication.md`.

### Milestone 357 — 0.5.5 patch-line publication and independent leaves

Class: infrastructure (release publication).

Objective: publish the independent `eggnet-sign 0.1.0` and `eggnet-tls 0.2.8`
leaves and the maintainer-selected `0.5.5` product patch line — six Rust crates
on crates.io and the `eggserve` wheel on PyPI — and close the record with
registry-only consumer proof.

Dependencies: Plans 352 (passive Core owner completion), 353 (category-5 key
establishment in the TLS leaf), 354 (initial `eggnet-sign` package readiness),
355 (explicit H1 Upgrade denial close), and 356 (stable connection-overlap
measurement) supply the source changes; the 0.5.4 line and its reviewed
dependency closure supply the published baseline. No new product dependency.

Deliverable boundary: the independent leaf publications, the version line,
the intra-workspace floors, the release procedure's execution, the two
registries, the tag, and the GitHub Release. No feature-gate default,
support-tier, or safe-default change; H3 remains experimental and ordinary
TLS, CLI, and Python defaults stay unchanged.

User or operator value: the passive Core completion, explicit H1 Upgrade denial
close, and standardized category-5 TCP key-establishment profile are available
from the registry, and the product line is published at `0.5.5` / `0.2.7`
with every floor matching the published `eggnet-tls 0.2.8` leaf; the
independent signer is available at `eggnet-sign 0.1.0`.

Exit conditions: `eggnet-sign 0.1.0` published with recorded checksum and
registry-only consumer proof; `eggnet-tls 0.2.8` visible with recorded checksum
and registry-only lean/PQC proofs; six crates visible on crates.io at
`0.5.5`/`0.2.7` with recorded checksums; thirteen wheels on ten platform tags
at `0.5.5` on PyPI with the README as the description; three green soak records
bound to the publication run's aggregate; registry-only consumer fixtures
green; the tag and the GitHub Release in place; the closure record complete.

Outcome: **published 2027-01-02.** `eggnet-sign 0.1.0` was published
2027-01-02 (checksum `8d0b2e5d…`), `eggnet-tls 0.2.8` was published next
(checksum `f839a542…`), and the six product crates (`server`/`static`/`h3`/
`core 0.5.5`, `primitives`/`bin 0.2.7`) were published in dependency order with
recorded checksums; the `eggserve 0.5.5` wheel was published on PyPI with 13
files on 10 platform tags and the README as the description; exact-SHA CI
`53262470827`, shared PQC `53262470825`, and strict transport `53262470911`
were green on `6540a71`; the release rehearsal `53262730422`, publication run
`53271812333`, and free-threaded soak `53273075610` (three green records bound
to the publication aggregate) completed; registry-only consumer proofs were
green; and tag `v0.5.5` with the GitHub Release "0.5.5 release line" were
created. Closure:
`plans/closure/cli-ops-observability/357-0-5-5-patch-line-publication.md`.

## 8. Cross-cutting requirements

### Storage and migration

None.

### Protocol and compatibility

None; tooling changes must not alter wire behavior.

### Security and authorization

Lint and dependency work must not weaken `docs/security-policy.md` or
`docs/threat-model.md`. Cross-platform compile coverage raises assurance
for the Windows confinement path; it must not be described as a substitute
for runtime qualification.

### Concurrency, cancellation, and recovery

Not applicable to the tooling milestones themselves; the platforms brought
under compile coverage must not be given behavior that differs from the
Linux path.

### Observability and audit

Gate failures must name the failing check and the evidence required. CI
job names remain stable so release evidence can cite them.

### Performance and resource use

Added CI jobs must not make routine PR latency unacceptable; prefer
cross-target `cargo check` over full test execution on added platforms.

### Documentation and operations

`docs/fuzzing.md`, `docs/dependency-policy.md`, `docs/toolchain-support.md`,
and `architecture/testing-and-conformance.md` must describe the actual
harness and platform coverage.

## 9. Verification strategy

CI job-graph inspection, cross-target `cargo check` runs, the fuzz crate
build, `python3 scripts/check-crate-topology.py` (plus `--self-test`),
`python3 scripts/verify-conformance-matrix.py`,
`bash scripts/check-supply-chain.sh`, `cargo fmt --all -- --check`, and
`./scripts/verify.sh fast`.

## 10. Risks and decision points

- Adding Windows and macOS runners to routine CI increases PR latency and
  consumes runner minutes. The mitigation is compile-only coverage on those
  platforms, with runtime evidence remaining a manual, gated activity.
- Enabling `missing_docs` workspace-wide may surface a large number of
  undocumented public items. Remediation must be additive documentation
  only; items that should not be public should be made private rather than
  documented as public API.
- Introducing `[workspace.dependencies]` must not change any resolved
  version. Any lockfile delta is a stop condition, not a cleanup item.

## 11. Completion definition

Every platform the product claims to support compiles in routine CI, every
buildable code path is linted, the documented lint policy is enforced
mechanically, and dependency specifications are declared once without
changing any resolved version.

## 12. Milestone status

| Milestone | Status | Implementation plan | Closure record | Blockers |
|---|---|---|---|---|
| 312 | closed | `plans/implementation/cli-ops-observability/312-cross-platform-compile-coverage.md` | `plans/closure/cli-ops-observability/312-cross-platform-compile-coverage.md` | Routine CI now compiles the workspace (base, `http2,tls`, `http3,tls`) and the excluded Python crate on native `windows-latest` and `macos-latest` runners. Compile-only: runtime qualification stays manual and the Windows posture stays functional-only. The gate was proven to catch a deliberate `#[cfg(windows)]` break (run `39820541031`: the Windows leg failed, the macOS leg stayed green). |
| 313 | closed | `plans/implementation/cli-ops-observability/313-lint-policy-enforcement.md` | `plans/closure/cli-ops-observability/313-lint-policy-enforcement.md` | `missing_docs` and `clippy::undocumented_unsafe_blocks` are enabled in the root `[workspace.lints]` table; 539 undocumented public items and 23 missing `SAFETY:` comments were remediated; the `python-bindings-internal`, excluded-Python-crate, and Windows-confinement clippy lanes are in CI. The plan's lint name was wrong — the lint is `clippy::undocumented_unsafe_blocks`, not a rustc or rustdoc lint — and the deviation is recorded in the plan and the closure record. |
| 315 | closed | `plans/implementation/cli-ops-observability/315-dependency-specification-consolidation.md` | `plans/closure/cli-ops-observability/315-dependency-specification-consolidation.md` | A root `[workspace.dependencies]` table owns every shared dependency version and the `rustls` `0.23.45` floor; the excluded Python crate keeps explicit specs. All three lockfiles are byte-identical and the resolved package and feature sets are unchanged. The plan's `default-features` guidance was factually backwards and is recorded as a deviation. |
| 318 | closed | `plans/implementation/cli-ops-observability/318-rustls-floor-and-testpypi-staging.md` | `plans/closure/cli-ops-observability/318-rustls-floor-and-testpypi-staging.md` | The manifest `rustls` floor is raised from `0.23.45` to `0.23.46` in the workspace table and in the excluded Python crate. The resolution does not move — all three lockfiles and the resolved feature sets are unchanged — but a consumer pinned to `=0.23.45` can no longer unify to the vulnerable release alongside these crates. The guard `docs/dependency-policy.md` already required but that never existed now does: gate rule `check_plan318_rustls_floor`. The TestPyPI trusted publisher's GitHub-side environment exists and its workflow job is wired; the PyPI-side account registration remains a maintainer step. |
| 319 | closed | `plans/implementation/cli-ops-observability/319-static-0-5-1-patch-release-and-doc-sweep.md` | `plans/closure/cli-ops-observability/319-static-0-5-1-patch-release-and-doc-sweep.md` | `eggserve-static` is bumped to `0.5.1` and published with the NT directory-buffer fixes the published `0.5.0` still carried; the dependent crates' caret requirements already accept it and are unchanged. `docs/release-contract.md` and five `architecture/` deep dives no longer name the superseded `0.4.0` line's versions. The six factually-wrong doc comments an audit found in Plan 313's 539-item remediation are corrected. |
| 320 | closed | `plans/implementation/cli-ops-observability/320-h3-quic-advisory-remediation.md` | `plans/closure/cli-ops-observability/320-h3-quic-advisory-remediation.md` | Root advisory gate is red at the baseline: `quinn-proto 0.11.18`, `quinn-udp 0.5.15`, `rustix 1.1.4`, and `tokio 1.52.3`/`1.53.1` carry RUSTSEC-2026-0523/-0524/-0538 (vulnerabilities; H3-only) and -0486/-0386 (unsound; no in-tree affected API calls). The plan bumps the patched releases, proves resolution neutrality, adds an offline resolved-version guard, and keeps H3 experimental. Operational dependency: network access to the advisory database/registry. |
| 323 | closed | `plans/implementation/cli-ops-observability/323-post-audit-operator-and-repository-hygiene-sweep.md` | `plans/closure/cli-ops-observability/323-post-audit-operator-and-repository-hygiene-sweep.md` | Low/Informational audit sweep: `--public` docs vs actual CLI, inert `audit.toml`, unused core `tokio/signal`, missing credential ignore patterns, mutable release image tags, stale action-pinning inventory, corrupted threat-model opening, macOS static-test canonicalization, and release-manifest provenance wording. No `--public` behavior change; image digests may be recorded blocked if registry access is unavailable. |
| 325 | closed | `plans/implementation/cli-ops-observability/325-compatible-dependency-refresh-and-tool-pins.md` | `plans/closure/cli-ops-observability/325-compatible-dependency-refresh-and-tool-pins.md` | Closed: all three latest-compatible lockfiles are refreshed, shared package identities align, and post-update dry runs offer zero further updates. Both audit tools are current and the end-to-end supply-chain script passes. Floors, MSRV 1.89, and first-party feature activations remain intact; upstream transitive tree differences and the macOS wrapper skip limitation are recorded in the closure. No source/API/behavior change, publication, or version bump. |
| 326 | closed | `plans/implementation/cli-ops-observability/326-public-bind-acknowledgment-hardening.md` | `plans/closure/cli-ops-observability/326-public-bind-acknowledgment-hardening.md` | CLI/Python gate requires `--public`/`public=True` for any non-loopback bind; docs corrected; `HTTPServer` constructor address remains intent. Originally allocated 320 on the feature branch before the post-audit batch claimed that number. |
| 338 | closed | `plans/implementation/cli-ops-observability/338-advisory-remediation-and-patch-line-release-readiness.md` | `plans/closure/cli-ops-observability/338-advisory-remediation-and-patch-line-release-readiness.md` | `serde_json 1.0.154` advisories (RUSTSEC-2026-0659/-0649/-0650) fail the supply-chain job and the daily Advisory scan; `pin-project-lite 0.2.17` is yanked. The readiness review also found `eggnet-tls 0.2.5` unpublished (crates.io has `0.2.0`) and no `cp314t` wheel on PyPI. Release-ready only; no publish. **Condition discharged** (Plan 342, 2026-12-09): CI run `48313363393` green on merged `main` `be51293` and Advisory scan run `48313414585` green on the same SHA. |
| 340 | closed | `plans/implementation/cli-ops-observability/340-compatible-dependency-refresh.md` | `plans/closure/cli-ops-observability/340-compatible-dependency-refresh.md` | Three closures were behind (26/8/8 compatible updates). Closed in `194d5e5` with the exact set the dry runs recorded, shared identities aligned, floors and MSRV 1.89 intact, and every gate green. Recorded deviation in `3802494`: `rustls 0.23.48` deprecates the *ring* default provider, so the production sites and the fixtures that install the process default carry a scoped `#[allow(deprecated)]` and `docs/dependency-policy.md` states the rule. The four breaking upgrades stay deferred to 341; two parent-constrained transitives are recorded as not actionable. |
| 341 | closed | `plans/implementation/cli-ops-observability/341-breaking-dependency-upgrades.md` | `plans/closure/cli-ops-observability/341-breaking-dependency-upgrades.md` | The four upgrades 325 deferred, landed as four independent commits. Three needed no source change; `rcgen 0.14` needed only `CertifiedKey::key_pair` -> `signing_key`. Both wheel families build at `0.5.2`, 885 installed-wheel tests pass, the free-threaded import stays GIL-free, the production graph stays WebSocket-free, and the tungstenite bump removed `generic-array` from the root closure. |
| 342 | closed | `plans/implementation/cli-ops-observability/342-0-5-2-patch-line-publication.md` | `plans/closure/cli-ops-observability/342-0-5-2-patch-line-publication.md` | The first milestone to own a release, and it **published** the `0.5.2` patch line on 2026-12-09 from release baseline `9053f4b`: seven crates on crates.io (`server`/`static`/`h3`/`core 0.5.2`, `primitives`/`bin 0.2.4`, `eggnet-tls 0.2.6`) in dependency order, and the wheel `0.5.2` on PyPI with 13 files on 10 platform tags including the first Stable `cp314-cp314t` upload. Exact-SHA CI `48317096590`, Advisory scan `48317115001`, release aggregate `48320443284`, free-threaded soak `48327130770`, publish run `48351654894`, six registry-only consumer proofs, tag `v0.5.2`, GitHub Release "0.5.2 release line". Eleven readiness findings (F1–F11) plus two publication findings (F12, F13); F1–F3, F9, and F10 discharged, the rest deferred to a corrective pass. |
| 343 | closed | `plans/implementation/cli-ops-observability/343-corrective-release-procedure-and-packaging-parity.md` | `plans/closure/cli-ops-observability/343-corrective-release-procedure-and-packaging-parity.md` | The corrective pass Milestone 342 deferred. F4, F5, F7, F8, and F11 are discharged, plus F12: the procedure names the `publish_target: none` rehearsal, the free-threaded soak bound to the publication run's aggregate, and the ancestor-of-main dispatch gate that `release.yml`'s `preflight` asserts; the CPython 3.15 prerelease workaround is removed and the guard now fails if it returns; every `eggserve-h3` requirement states the h3 crate's published `0.5.2`, with a new topology rule; the wheel's PyPI description is the GitHub README byte for byte, gated by the release preflight. No publication, no version bump. The description and the corrected h3 floor ship with the next release line. |
| 344 | closed | `plans/implementation/cli-ops-observability/344-dependency-review-and-compatible-dependency-refresh.md` | `plans/closure/cli-ops-observability/344-dependency-review-and-compatible-dependency-refresh.md` | The maintainer-requested dependency review before the next release line. Verdict: no dependency needs updating for safety or correctness — no advisory on either side of any available transition (OSV), no yanked release, every first-party published version equals the version the tree declares, every candidate at or below MSRV 1.89 — with the three lockfiles refreshed anyway (4 root / 1 wheel / 1 fuzz transitions) so the tested closure equals the closure consumers resolve; only `hyper-util` is in the production graph; `matchit 0.8.4` stays parent-constrained by `axum` and is recorded as not actionable. No manifest requirement, product version, API, or tier changed; no publication. |
| 345 | closed | `plans/implementation/cli-ops-observability/345-0-5-3-patch-line-publication.md` | `plans/closure/cli-ops-observability/345-0-5-3-patch-line-publication.md` | The `0.5.3` patch line, published 2026-12-10 from the release baseline `9a70c99`: six crates on crates.io (`server`/`static`/`h3`/`core 0.5.3`, `primitives`/`bin 0.2.5`) in dependency order with per-crate checksums, the `eggserve 0.5.3` wheel on PyPI with 13 files on 10 platform tags and the README as the description, release rehearsal `48606706877`, publication run `48619632955`, free-threaded soak `48631910865` with three green records, six registry-only consumer proofs, tag `v0.5.3` and the GitHub Release "0.5.3 release line". `eggnet-tls` unchanged at `0.2.6` and not republished. All thirteen post-publication smoke lanes are green, discharging F2; the one open finding, F1, is the hosted macOS arm64 runner capacity condition. |
| 349 | closed | `plans/implementation/cli-ops-observability/349-0-5-4-patch-line-publication.md` | `plans/closure/cli-ops-observability/349-0-5-4-patch-line-publication.md` | `eggnet-tls 0.2.7` published 2026-12-29 (checksum `c85f44…`) from corrected PR #26 source and not republished. Product line `0.5.4` / `0.2.6` / wheel `0.5.4` published 2026-12-30 with all floors on `eggnet-tls ^0.2.7`: six crates on crates.io with per-crate checksums, 13 PyPI wheels on 10 platform tags with the README as description, exact-SHA CI `52638713581`, shared PQC `52638713155`, strict transport `52638713300`, rehearsal `52642395444`, publication run `52649401549`, free-threaded soak `52655601915` with three green records, eight registry-only consumer proofs, tag `v0.5.4` and GitHub Release "0.5.4 release line". |
| 354 | closed | `plans/implementation/cli-ops-observability/354-eggnet-sign-initial-package-readiness.md` | `plans/closure/cli-ops-observability/354-eggnet-sign-initial-package-readiness.md` | Independent `eggnet-sign 0.1.0` initial package published 2027-01-02 (checksum `8d0b2e5d…`) with exact-archive/VCS and registry-only consumer proof; no product graph or cryptographic policy change. |
| 357 | closed | `plans/implementation/cli-ops-observability/357-0-5-5-patch-line-publication.md` | `plans/closure/cli-ops-observability/357-0-5-5-patch-line-publication.md` | Independent `eggnet-sign 0.1.0` and `eggnet-tls 0.2.8` leaves plus the `0.5.5` / `0.2.7` product patch line and wheel published 2027-01-02; exact-SHA CI `53262470827`/`53262470825`/`53262470911`, rehearsal `53262730422`, publication run `53271812333`, soak `53273075610` (three green records), registry-only consumer proofs, tag `v0.5.5`, and GitHub Release "0.5.5 release line". |
