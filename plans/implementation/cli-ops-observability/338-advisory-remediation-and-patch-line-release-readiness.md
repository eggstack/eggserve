# CLI, ops, and observability Milestone 338 — Advisory remediation and patch-line release readiness

Status: implemented (closure: `plans/closure/cli-ops-observability/338-advisory-remediation-and-patch-line-release-readiness.md`, conditionally closed)

Repository baseline: `1ff261d` (`main`, merge of PR #10), clean worktree

Source roadmap:

- `plans/subsystems/cli-ops-observability-roadmap.md` (Milestone 338)

Long-term requirements:

- `plans/000-long-term-specification.md` (dependency and verification policy;
  security floors; no broad dependencies)
- `plans/003-planning-process.md` §6 and §10 (required verification and
  planning review)

Applicable ADRs: none.

Primary class: infrastructure (distributed closure maintenance and release
metadata) with invariant constraints (security floors, MSRV, graph neutrality,
truthful publication claims)

## 1. Objective

Restore a green remote supply-chain gate and leave the repository in a
release-ready state on the next patch line, without publishing anything.

Two bounded outcomes:

1. The three advisories that fail `scripts/check-supply-chain.sh` on both
   `main` and the daily advisory scan are remediated in the distributed
   lockfile closure, and the yanked transitive dependency is refreshed.
2. The tree is synchronized to the patch line the maintainer selected
   (`eggserve-server`/`eggserve-static`/`eggserve-h3`/`eggserve-core 0.5.2`,
   `eggserve-primitives`/`eggserve-bin 0.2.4`, `eggnet-tls 0.2.6`, wheel
   `0.2.6`), the release metadata agrees, every local release gate passes, and
   every document states the **published** facts rather than the intended
   ones.

## 2. Why this milestone is ready

- Milestone 320 (hard, closed) already established the advisory-floor
  mechanism this milestone reuses.
- Milestone 325 (hard, closed) established the three-lockfile refresh
  procedure and the tool pins.
- Milestone 319 (hard, closed) established the patch-release metadata sweep
  shape and the caret-requirement rule for dependent members.
- The maintainer selected the scope (release-ready tree, no publish), the
  patch version line, and the integration path (branch plus PR) on
  2026-12-08. Those three decisions are inputs, not open questions.

## 3. Current implementation evidence

### 3.1 Remote failure (2026-12-08)

| Run | Workflow | Job | Result |
|---|---|---|---|
| `48154312058` | CI (`main` push) | `supply-chain` | failed at `Audit every distributed dependency closure` |
| `48154196966` | CI (PR #10) | `supply-chain` | same failure |
| `48119875147` | Advisory scan (`main`, schedule) | `audit` | same failure |
| `47888569625` | Advisory scan (`main`, schedule) | `audit` | same failure |

The failed step is `bash scripts/check-supply-chain.sh`. Its root-closure
audit reports three vulnerabilities against `serde_json 1.0.154`:

| Advisory | Title | Patched |
|---|---|---|
| RUSTSEC-2026-0659 | Deserialization of `bool` in a map key can produce non-UTF-8 error message | `>=1.0.156` |
| RUSTSEC-2026-0649 | Deserializing `RawValue` from Map skips JSON validation | `>=1.0.157` |
| RUSTSEC-2026-0650 | Parsing `Value` from untrusted input can overflow stack | `>=1.0.157` |

The same audit reports one allowed warning: `pin-project-lite 0.2.17` is
yanked. That warning is not the failure cause.

`serde_json` reaches only the dev-dependency closure
(`eggserve-core` `[dev-dependencies]` to `eggserve-bin` tests). It is not a
distributed dependency of any published crate, so this is a lockfile
remediation: no manifest requirement and no runtime behavior changes.

An independent infrastructure failure also appears in the same runs:
`platform-compile (macos-latest)` ended with "The job was not acquired by
Runner of type hosted even after multiple attempts". That is GitHub-hosted
capacity, not a compile defect; the Windows leg and the workspace compile were
green. No workflow change is justified by it.

### 3.2 Release-state defects found during readiness review

These are documentation/state defects, not code defects:

1. **`eggnet-tls` publication is claimed but absent.** `docs/release-contract.md`,
   `docs/release-process.md`, and the agent guide state `eggnet-tls 0.2.5`.
   crates.io publishes only `0.2.0` (`max_version = 0.2.0`). The workspace has
   carried `0.2.5` since `v0.4.0`. The published `0.2.0` source contains **zero**
   occurrences of `MAX_IDENTITY_PEM_BYTES`, so Milestone 324's bounded identity
   PEM read is absent from the published crate while all four dependents
   accept `eggnet-tls = "0.2.0"` and would silently resolve it.
2. **The free-threaded wheel family is not on PyPI.** Plan 332 promoted
   `cp314-cp314t` to Stable, but the PyPI `eggserve 0.2.5` release contains
   10 `cp311-abi3` files and no `cp314t` file. The promotion evidence used a
   `publish_target: none` aggregate, which is correct for evidence and is not
   a publication.
3. **The version line is stale.** Every crate still carries the published
   `0.5.0` line (except `eggserve-static 0.5.1`), while 50 commits including
   the free-threading campaign have landed since `v0.5.0`.

## 4. Invariants that must not regress

- No advisory ignore, `[patch]`, git source, or hand-edited lockfile.
- No security-floor rollback: the `rustls` `0.23.46` caret floor and the
  `quinn-proto`/`quinn-udp`/`rustix`/`tokio` advisory floors stay intact.
- MSRV 1.89 compatibility.
- No new dependency and no production-graph package added by the resolution.
- No source, API, behavior, feature-gate, or tier change.
- Nothing is published, tagged, or released by this milestone.
- Every publication claim in documentation matches the registry.

## 5. Scope

### In scope

- Root, Python, and fuzz lockfile refresh for `serde_json` and
  `pin-project-lite` where they appear.
- Patch-line version synchronization across the workspace table, the seven
  member manifests, the excluded Python manifest, and `pyproject.toml`.
- The `eggnet-tls` requirement floor in all four dependents, so a consumer
  can never silently resolve the pre-fix published crate.
- Truthful reconciliation of release-state documentation, including the
  unreleased-`eggnet-tls` correction and the unpublished free-threaded wheel
  family.
- A publication runbook that names the dependency order, the exact commands,
  and the evidence a later closure requires.
- Plan, roadmap, registry, and closure records for this milestone.

### Explicitly out of scope

- Any upload to crates.io, PyPI, or TestPyPI; any tag; any GitHub Release.
- Any CI workflow redesign, runner-label change, or action-pin bump.
- Breaking upgrades (`pyo3 0.30`, `phf 0.14`, `rcgen 0.14`,
  `tokio-tungstenite 0.30`).
- Wheel-matrix changes. The 13 required entries are already correct.
- Source-code changes of any kind.

## 6. Required production changes

None. This milestone changes lockfiles, version metadata, one dependency
requirement floor, and documentation only.

### Crates and ownership

No ownership change. `eggnet-tls` remains a workspace member published from
this workspace; the floor change is a requirement edit in
`eggserve-bin`, `eggserve-core`, `eggserve-h3`, and `eggserve-python`.

### Config and policy

No configuration or policy change.

### Protocol and compatibility

The patch line is source-compatible: every public item added since `v0.5.0`
is additive (`PeerTransport`, `accept_error`, `render_directory_listing`,
`MAX_IDENTITY_PEM_BYTES`, the `dirbuf` re-exports). No public item was
removed; the apparent removals in the diff are moves behind re-exports.

### Runtime and concurrency

No runtime change.

### Frontend or operator surface (CLI / Python)

CLI and Python behavior are unchanged. The wheel version moves to `0.2.6`
so a later publication can carry the free-threaded family; the classifier
already states Stable.

### Security and confinement

The advisory remediation closes three deserialization/stack advisories in the
dev closure. The `eggnet-tls` floor makes the Plan 324 identity-PEM bound a
resolvable requirement instead of an unpublished local edit.

### Documentation and static guards

Reconcile `docs/release-contract.md`, `docs/release-process.md`,
`architecture/overview.md`, the per-crate architecture pages that name a
version, and the agent guide, and add the publication runbook to
`docs/release-process.md`.

## 7. Ordered work packages

### Work package A — Advisory remediation

Intent: make the supply-chain gate green without weakening any floor.

Required changes:

- `cargo update -p serde_json` in the root closure (expect `1.0.154` to
  `1.0.157`).
- `cargo update -p pin-project-lite` in all three closures (expect
  `0.2.17` to `0.2.19`), because a yanked transitive must not ship in a
  release line.
- No manifest requirement change.

Acceptance evidence: `bash scripts/check-supply-chain.sh` exits 0;
`cargo audit` reports no vulnerabilities; `cargo deny check` passes in both
distributed closures; the advisory-floor guard still passes.

### Work package B — Patch-line version synchronization

Intent: one coherent version set for a later publication.

Required changes:

- Root `Cargo.toml`: `[workspace.package] version` `0.2.5` to `0.2.6`
  (carries `eggnet-tls`).
- `eggserve-server`, `eggserve-static`, `eggserve-h3`, `eggserve-core`:
  `0.5.x` to `0.5.2`.
- `eggserve-primitives`, `eggserve-bin`: `0.2.3` to `0.2.4`.
- `crates/eggserve-python/Cargo.toml` and `pyproject.toml`: `0.2.5` to
  `0.2.6`, with `[profile.dist]` still byte-equal to the workspace profile.
- `eggnet-tls` requirement `"0.2.0"` to `"0.2.6"` in `eggserve-bin`,
  `eggserve-core`, `eggserve-h3`, and `eggserve-python`.
- Raise every intra-workspace requirement floor to the new version
  (`^0.5.2` / `^0.2.4`). **Deviation from the first draft:** the draft
  followed the Milestone 319 "leave the caret requirement alone" precedent on
  the theory that `^0.5.0` already accepts `0.5.2`.
  `scripts/check-crate-topology.py` rejected it — it requires
  `eggserve-core`'s requirement on its server authority to equal
  `^<core version>` — so a coordinated line move must raise every floor.

Acceptance evidence: `python3 scripts/check-python-release-metadata.py`
exits 0; `cargo metadata` shows the intended set; the workspace resolves
with `--locked` after the lockfile refresh.

### Work package C — Release-state documentation reconciliation

Intent: every statement about publication is true.

Required changes:

- Replace the "published `eggnet-tls 0.2.5`" claim with the fact that
  crates.io carries `0.2.0` and that the current line targets `0.2.6`
  publication **first** in dependency order.
- State that PyPI `eggserve 0.2.5` carries the ten `cp311-abi3` wheels only,
  and that the `cp314-cp314t` Stable family ships with the next wheel
  publication.
- State that the tree is at the `0.5.2` patch line **pending publication**;
  the published line remains `0.5.0`/`0.5.1` plus wheel `0.2.5`.
- Add the publication runbook (dependency order, commands, evidence) to
  `docs/release-process.md`.

Acceptance evidence: a `grep` review shows no document claims an unpublished
artifact as published.

### Work package D — Release-readiness gates

Intent: prove the tree is releasable at the new versions.

Required changes: none (verification only).

Acceptance evidence, all run locally and recorded verbatim:

```bash
python3 scripts/check-python-release-metadata.py
python3 scripts/check-crate-topology.py
bash scripts/check-supply-chain.sh
bash scripts/verify-cargo-packages.sh --mode all
./scripts/verify.sh fast
```

`./scripts/verify.sh full` runs when Python 3.14 and maturin are present;
otherwise the closure records the gap and the wheel preflight that did run.

### Work package E — Records and integration

Intent: make the change traceable and reviewable.

Required changes: this plan, the roadmap section and status row, the registry
row, a closure record, one commit series on a `fix/` branch, and a pull
request.

## 8. Failure, cancellation, restart, and contention semantics

Not applicable: no runtime behavior changes. A failed `cargo update` leaves
the previous lockfile intact and must be reported rather than forced. A
version-sync mistake is caught by `check-python-release-metadata.py`, which
runs before any build in CI.

## 9. Compatibility and migration

The patch line preserves source compatibility for `eggserve-core::primitives`
and the experimental `server` surface. The `eggnet-tls` floor is a
requirement tightening, not an API change: any consumer resolving
`eggserve-core 0.5.2` must also resolve `eggnet-tls 0.2.6`, which is the
intended publication order. No migration guide entry is required because no
source-visible behavior changed; the release notes must still name the
advisory remediation and the free-threaded wheel family.

## 10. Required tests

No new tests. The change surface is metadata and lockfiles; the existing
workspace suite is the regression net.

### Focused unit tests

`cargo test -p eggserve-core --doc` and `cargo test -p eggserve-server` after
the version and floor changes, to prove the manifests and docs still build.

### Integration tests

`./scripts/verify.sh fast` covers the workspace suites, H2/H3 lanes, the
Tower/interop lanes, and the excluded Python crate check.

### Restart and recovery tests

Not applicable.

### Contention and cancellation tests

Not applicable.

### Security and negative tests

The supply-chain script is the security gate for this milestone; it must run
against all three closures, not only the root.

### Migration and compatibility tests

`bash scripts/verify-cargo-packages.sh --mode all` proves each publishable
crate packages with the new requirements, which is the compatibility check
that matters for the floor change.

## 11. Required verification commands

```bash
cargo update -p serde_json -p pin-project-lite --dry-run   # scope the move first
python3 scripts/check-python-release-metadata.py
python3 scripts/check-crate-topology.py
bash scripts/check-supply-chain.sh
bash scripts/verify-cargo-packages.sh --mode all
./scripts/verify.sh fast
cargo +1.89 check --workspace --all-targets --locked
```

Do not claim commands that were not actually run in the closure record.

## 12. Documentation updates

- `docs/release-contract.md` — development metadata, current line, artifact
  status.
- `docs/release-process.md` — current line, `eggnet-tls` publication fact,
  runbook.
- `docs/dependency-policy.md` — advisory remediation note and tool pins if
  they moved.
- `architecture/overview.md` and the per-crate pages that name a version.
- `AGENTS.md` and the `eggserve-dev` skill where they state the published
  line.
- `plans/registry.md` and `plans/subsystems/cli-ops-observability-roadmap.md`.

## 13. Acceptance criteria

1. The remote supply-chain job and the daily advisory scan pass on the merged
   commit.
2. `bash scripts/check-supply-chain.sh` exits 0 locally with no ignored
   advisory.
3. All eight version-bearing surfaces agree at
   `server/static/h3/core 0.5.2`, `primitives/bin 0.2.4`,
   `eggnet-tls 0.2.6`, wheel `0.2.6`.
4. `bash scripts/verify-cargo-packages.sh --mode all` passes.
5. No document claims an unpublished artifact is published.
6. Nothing has been published, tagged, or released.

## 14. Stop conditions

Stop and report rather than improvise when:

- a `cargo update` would move a package outside the MSRV or across a
  security floor;
- the advisory database requires a manifest requirement change beyond the
  `eggnet-tls` floor;
- `verify-cargo-packages.sh` fails for a reason unrelated to this milestone;
- the version-sync check rejects a surface that is not listed in Section 6.

## 15. Closure evidence required

- The exact audit output before and after (advisory IDs, versions).
- The three lockfile deltas for `serde_json` and `pin-project-lite`.
- The version matrix read from the manifests.
- Verbatim outcomes for every Section 11 command that ran, with the
  full/`verify.sh` gaps named explicitly.
- The remote run identifiers proving the supply-chain job is green.
- The publication runbook location and the ordered statements it makes.

## 16. Handoff notes

- `verify.sh full` requires Python 3.14 and maturin; `PYTHON=` overrides the
  interpreter. Use `fast` when they are absent and record the gap.
- Never substitute a root-only `cargo audit` for
  `scripts/check-supply-chain.sh`: both distributed lockfiles are security
  boundaries.
- `crates/eggserve-python` is excluded from the workspace and keeps its own
  lockfile and explicit dependency specs.
- Do not resolve the macOS `platform-compile` infrastructure failure by
  editing the workflow: it is runner capacity, and a later run exercises it.
- Preserve the published-version statements for `0.5.0`/`0.5.1` and wheel
  `0.2.5`; this milestone adds a pending line, it does not rewrite history.
