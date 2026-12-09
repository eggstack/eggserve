# CLI, ops, and observability Milestone 341 — Breaking dependency upgrades

Status: implemented (closure:
`plans/closure/cli-ops-observability/341-breaking-dependency-upgrades.md`,
closed)

All four work packages landed. The breaking surfaces were enumerated against
the code before each upgrade: three needed no source change, and `rcgen 0.14`
needed one field rename (`CertifiedKey::key_pair` -> `signing_key`).

Repository baseline: `feb32b0` (`main`, merge of PR #11). Each work package
re-bases onto the commit it lands on.

Source roadmap:

- `plans/subsystems/cli-ops-observability-roadmap.md` (Milestone 341)

Long-term requirements:

- `plans/000-long-term-specification.md` (dependency policy; no broad
  dependencies; security floors)
- `plans/003-planning-process.md` §6 and §10 (required verification and
  planning review)

Applicable ADRs: none.

Primary class: infrastructure (dependency currency) with capability
constraints in four owning subsystems (python-facade, static-confinement,
tls-identity, direct-h1-runtime)

## 1. Objective

Take the four dependency upgrades that Milestone 325 explicitly deferred, so
the tree is current beyond the semver-compatible boundary — each as an
independent, separately reviewable work package with no behavior change.

Bounded outcome: `pyo3 0.29.2 → 0.30.1`, `phf 0.11 → 0.14.0`, `rcgen 0.13 →
0.14.12`, and `tokio-tungstenite 0.26 → 0.30.0` are each adopted, with the
code or test adaptations they require, and every gate green after each one.

## 2. Why this milestone exists and what gates it

Milestone 325 (closed) drew the boundary this milestone inherits: its
deliverable statement names these exact four versions as excluded breaking
upgrades. Milestone 340 refreshes the compatible set first, so the breakages
below are reviewed against a current lockfile rather than a stale one.

Readiness is deliberately **proposed**, not **ready**: the breaking surfaces
have not been enumerated in code yet, and each work package is scoped by the
owning subsystem's contract. A work package starts only when its surface is
listed in this plan.

## 3. Current implementation evidence (2026-12-09, read-only)

Every candidate's published `rust_version` is at or below the workspace MSRV
of 1.89, so no upgrade is blocked on MSRV:

| Crate | Declared | Latest | Published MSRV | Scope | Usage site |
|---|---|---|---|---|---|
| `pyo3` | 0.29.2 | 0.30.1 | 1.85 | production (wheel) | `crates/eggserve-python/src/lib.rs` |
| `phf` | 0.11 | 0.14.0 | 1.85 | production (static) | `crates/eggserve-static/src/mime.rs` |
| `rcgen` | 0.13 | 0.14.12 | 1.88 | dev only | ~17 test files in 4 crates |
| `tokio-tungstenite` | 0.26 | 0.30.0 | 1.85 | dev only | `crates/eggserve-core/tests/tunnel_upgrade.rs` |

Known surfaces to enumerate per package:

- **`pyo3`** — the module declaration is
  `#[pymodule(gil_used = false)]` at `src/lib.rs:1881`; the feature set is
  `extension-module`, `abi3-py311`, `generate-import-lib`. The wheel contract
  (`cp311-abi3` plus `cp314-cp314t`, Stable free-threading tier 3) is a
  published claim (Plans 333/334) and must survive unchanged.
- **`phf`** — exactly one call site: a `phf::Map` static built with
  `phf::phf_map!` holding 55 entries at `src/mime.rs:29`. The MIME mapping's
  observable behavior must be byte-identical.
- **`rcgen`** — dev-only, declared in four manifests. The observed call shape
  is `KeyPair::generate()`, `CertificateParams::new(vec![...])`, then
  `params.self_signed(&key_pair)`. It backs the TLS fixtures for the neutral
  substrate, core TLS/HTTP2/HTTP3, listener ownership, tunnel upgrade, and
  downstream-embedding suites.
- **`tokio-tungstenite`** — dev-only, a single WebSocket interop fixture
  proving the generic tunnel handoff is codec-agnostic (Plan 199 Track I).
  Production core has no WebSocket dependency and must not gain one.

## 4. Work packages

Each work package is independently landable and independently revertable. The
milestone closes when all four are green, or when a work package is descoped
with a recorded decision and its requirement left at the current version.

### WP-A — `pyo3 0.29.2 → 0.30.1` (production, highest risk)

Enumerate the 0.30 breaking surface against the bridge, then adopt. Must
preserve: the explicit GIL-free module declaration, `abi3-py311`, the
`extension-module` build, the two ABI families in `release/wheel-matrix.toml`,
the typed stubs and `py.typed`, and the excluded crate's clippy `-D warnings`
lane. Owning subsystem: python-facade.

### WP-B — `phf 0.11 → 0.14.0` (production, contained)

Adopt the current macro and map API at the single `MIME_MAP` call site.
Behavioral acceptance is the existing MIME conformance tests: the same 55
extensions map to the same values and unknown extensions still fall back to
`application/octet-stream`. Owning subsystem: static-confinement.

### WP-C — `rcgen 0.13 → 0.14.12` (dev only, wide blast radius)

Adopt the current key-pair and certificate-parameter API across the fixtures.
Acceptance is that every TLS-bearing suite still builds and passes with no
weakened assertion: no test may switch to a pre-generated fixture to dodge an
API change, because the tests assert real generation paths. Owning
subsystems: tls-identity (neutral substrate), direct-h1-runtime (core TLS,
HTTP2/HTTP3, tunnel, listener), static-confinement and python-facade only if
their fixtures reference it.

### WP-D — `tokio-tungstenite 0.26 → 0.30.0` (dev only, isolated)

Adopt the current client/server message API in the tunnel-upgrade fixture.
Acceptance is that the fixture still proves the generic handoff, and the
production core graph still has no WebSocket dependency (topology gate plus
`cargo tree -e normal`). Owning subsystem: direct-h1-runtime.

### WP-E — Verification and records

Run the full gate sequence after each work package, record the adopted
versions, and record any work package that stays deferred.

## 5. Verification

| Check | Command |
|---|---|
| Routine gate | `PYTHON=python3.14 ./scripts/verify.sh fast` |
| Full gate | `PYTHON=python3.14 ./scripts/verify.sh full` |
| Wheel build, both families | `maturin build --profile dist --locked --interpreter python3.11` and `--interpreter python3.14t` |
| Wheel metadata gate | `python3 scripts/check-python-release-metadata.py` |
| Supply chain | `bash scripts/check-supply-chain.sh` |
| Production graph has no WebSocket | `cargo tree -p eggserve-core -e normal` contains no `tungstenite` |
| Topology | `python3 scripts/check-crate-topology.py` |
| Package dry run | `bash scripts/verify-cargo-packages.sh --mode all` |

Acceptance per work package: the gates above pass, no public API changed, no
support tier changed, and `git diff` on the owning crate contains only the
adaptation the upgrade required.

## 6. Risks and non-goals

- **Risk: `pyo3 0.30` changes the GIL-free mechanism or the abi3 feature
  naming.** That would touch a published claim (Plans 333/334) and the wheel
  contract. If the mechanism changes, the tier statement and the classifier
  gate must be re-derived in the same change — not silently carried over.
- **Risk: `rcgen 0.14` makes a fixture's assertion impossible to express.**
  The resolution is to record the gap, not to weaken the test.
- **Risk: an upgrade pulls a new transitive into a production graph.** The
  topology gate and `cargo tree -e normal` are the checks; a new production
  dependency is a finding under `docs/dependency-policy.md`, not a free pass.
- **Non-goal: compatible refreshes.** Those belong to Milestone 340.
- **Non-goal: adding, replacing, or removing a dependency.** This milestone
  moves four existing requirements; it introduces nothing.
- **Non-goal: publishing, tagging, or bumping the product version.** No
  release is cut and no version line moves.
- **Non-goal: tier promotion or demotion.** H3 stays experimental; the
  free-threaded family stays Stable unless a work package proves otherwise
  and says so explicitly.

## 7. Rollback

Each work package is one commit touching one manifest plus its adaptation
sites. Revert that commit; the other three are unaffected. A partially
completed milestone is a legitimate end state, recorded with the remaining
work packages still open.
