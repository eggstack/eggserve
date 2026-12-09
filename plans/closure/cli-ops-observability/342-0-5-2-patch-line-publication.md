# CLI, ops, and observability Milestone 342 — Closure Status

Status: conditionally closed — the release-readiness assessment and the
staging verification are complete and every local gate is green; the
publication itself was **not** performed, and three named conditions
(F2, F3, F9) must be discharged before any publish dispatch; Milestone 338's
explicit condition discharge (F10) accompanies F3.

Source implementation plan:

- `plans/implementation/cli-ops-observability/342-0-5-2-patch-line-publication.md`

Source subsystem roadmap:

- `plans/subsystems/cli-ops-observability-roadmap.md` (Milestone 342)

Predecessor closures:

- `plans/closure/cli-ops-observability/338-advisory-remediation-and-patch-line-release-readiness.md`
  (the conditionally-closed readiness pass this milestone's review
  re-established and whose named condition it carries)
- `plans/closure/cli-ops-observability/341-breaking-dependency-upgrades.md`
  (the tree state this milestone publishes)

Repository baseline reviewed: `ea66793` (`main`, merge of PR #13). The
tree is byte-identical to `882a7fc`; `git diff --stat 882a7fc ea66793`
is empty.

Implementation commits or pull requests:

- This milestone registers and reviews; it publishes nothing. The
  planning records (this closure, the implementation plan, the registry
  row, and the roadmap entries) are the only artifacts it produces.

## 1. Executive finding

The `0.5.2` patch line is **prepared, version-synchronized, locally
gated, and procedurally reviewed**. Every local release gate is green at
the baseline: the release metadata gate, the wheel-matrix authority and
its self-tests, the release-wheel-set validator, the release-workflow
structure guard and its self-test, the crate-topology gate, the advisory
floor guard, the two-lockfile supply-chain audit, and the layered package
dry-run.

The milestone **cannot close cleanly**, because the publication half of
the plan is a manual maintainer operation that was not performed here:
the merged-commit CI and advisory-scan conditions, a fresh release
aggregate for the current baseline, the crates.io uploads, the PyPI
dispatch and its environment approval, the free-threaded soak and
post-publish evidence, the tag, and the registry-only consumer proof.

The readiness review itself produced **eleven findings (F1–F11)**, recorded
in §7 and classified by severity. Four are open conditions that gate the
publication (F2, F3, F9, F10); four are procedure gaps that this release
covers operationally but that must still be fixed in the procedure text
(F1, F4, F5, F11); and three are informational or deferred (F6, F7, F8).

## 2. Requirement-to-evidence matrix

The requirement column states the plan's acceptance condition. The
evidence column states what was actually observed. Nothing in this table
claims a verification that was not run.

| Requirement | Evidence | Result |
|---|---|---|
| The release metadata gate agrees on the wheel version | `python3 scripts/check-python-release-metadata.py` → `Release preflight passed (version: 0.5.2)`; `--print-version` → `0.5.2` | pass |
| The metadata gate rejects drift in either direction | `python3 scripts/check-python-release-metadata.py --self-test` → `self-test: 24 checks, 0 failure(s)` | pass |
| The wheel-target authority is valid and self-tested | `python3 scripts/wheel-matrix.py validate` → `Wheel matrix valid: 13 required targets on 10 platform tags`; `self-test` → exit 0 | pass |
| The release wheel-set validator is self-tested | `python3 scripts/check-release-wheel-set.py --self-test` → exit 0 | pass |
| The release workflow structure guard and its mutation self-test pass | `python3 scripts/check-release-workflow.py` → structure OK (aggregate gates, no `continue-on-error`, manylinux/compatibility split, QEMU `sh`, 3.15 prerelease, `MACOSX_DEPLOYMENT_TARGET`, MANIFEST excluded, matrix-owned interpreters, GIL gate, Plan 339 version source); `--self-test` → exit 0 | pass |
| Ownership and topology are unchanged | `python3 scripts/check-crate-topology.py` → exit 0 | pass |
| No security floor rolled back | `python3 scripts/check-advisory-floors.py` → ok root (`quinn-proto 0.11.19`, `quinn-udp 0.5.16`, `rustix 1.1.6`, `tokio 1.54.1`), python, fuzz | pass |
| Both distributed lockfiles are clean | `bash scripts/check-supply-chain.sh` → `advisories ok, bans ok, licenses ok, sources ok`; exit 0 | pass |
| The tree is packageable in dependency order | `bash scripts/verify-cargo-packages.sh --mode all` → `Layered crates passed local-registry package verification.`; exit 0 | pass |
| The registry state matches the plan's table | crates.io API for all seven crates and the PyPI JSON API, read 2026-12-09 (§4.1) | pass |
| The publication order is consistent with the requirement graph | Manifest read at the baseline (§4.2) | pass |
| The merged-commit CI is green on the release baseline | CI run `48306481493` on `ea66793`: `supply-chain`, `python`, `python-free-threaded`, `platform-compile (windows-latest)`, `platform-compile (macos-latest)` success; the `rust` job **still in progress** at review time | **not met** — see F3 |
| The scheduled Advisory scan is green on merged `main` | `gh run list --workflow='Advisory scan'`: the two latest `schedule` runs failed against the pre-merge `main` `e6843eb`; the only green scan is a `workflow_dispatch` on the Milestone 338 branch commit `b7469bd` | **not met** — see F3 |
| A release aggregate exists for the current baseline | Release run `48196699130` (`publish_target: none`, ref `feb32b0`) succeeded, but `feb32b0` predates Milestones 340/341 | **not met** — see F2 |
| The free-threaded per-target evidence describes the published bytes | Milestone 332 records name `eggserve-0.2.5-cp314-cp314t-*.whl` at commits `ced4650`/`b52790b` | **not met** — see F4 |
| The changelog describes the shipping line | `CHANGELOG.md:3` reads "Plans 320–339"; neither 340 nor 341 appears in the file | **not met** — see F9 |
| The crates are published | no `cargo publish` was executed | **not met** — publication not performed |
| The wheel is published | no release workflow publish dispatch was executed | **not met** — publication not performed |
| Registry-only consumer proof | not run | **not met** — publication not performed |
| The publication workflow stays manual | no push, tag, merge, `cargo publish`, or workflow dispatch was executed by this milestone | pass |
| No version, manifest requirement, source, or API change | `git diff --stat 882a7fc ea66793` is empty; this milestone's diff is `plans/` only | pass |
| Legacy flat plans and `release/` records stay immutable | no file under `plans/0*.md`–`plans/2*.md` or `release/` was modified | pass |

## 3. Commands actually run

All run on 2026-12-09 from `ea66793` on Linux x86_64.

| Command | Outcome |
|---|---|
| `git fetch origin && git log --oneline -8 origin/main` | `ea66793` is the head of `main` (merge of PR #13) |
| `git diff --stat 882a7fc ea66793` | empty — the merged tree is byte-identical to the Milestone 341 closure commit |
| `git status -sb` | working tree clean; local branch one commit behind `origin/main` |
| `python3 scripts/check-python-release-metadata.py` | `Release preflight passed (version: 0.5.2)`; exit 0 |
| `python3 scripts/check-python-release-metadata.py --print-version` | `0.5.2` |
| `python3 scripts/check-python-release-metadata.py --self-test` | 24 checks, 0 failures |
| `python3 scripts/wheel-matrix.py validate` | 13 required targets on 10 platform tags; exit 0 |
| `python3 scripts/wheel-matrix.py self-test` | exit 0 |
| `python3 scripts/check-release-wheel-set.py --self-test` | exit 0 |
| `python3 scripts/check-release-workflow.py` | structure OK; exit 0 |
| `python3 scripts/check-release-workflow.py --self-test` | exit 0 |
| `python3 scripts/check-crate-topology.py` | pass; exit 0 |
| `python3 scripts/check-advisory-floors.py` | ok root / python / fuzz; exit 0 |
| `bash scripts/check-supply-chain.sh` | `advisories ok, bans ok, licenses ok, sources ok`; exit 0 |
| `bash scripts/verify-cargo-packages.sh --mode all` | `Layered crates passed local-registry package verification.`; exit 0 |
| `gh run view 48306481493 --json status,conclusion,jobs` | `in_progress`; `rust` still running, all other jobs success |
| `gh run list --workflow='Advisory scan' --limit 8` | two latest `schedule` runs failed on pre-merge `main`; one `workflow_dispatch` success |
| `gh run view 48196699130 --json jobs` | 23 jobs, all success or correctly skipped (publish and post-publish skipped under `publish_target: none`) |
| `gh api repos/eggstack/eggserve/environments` | `pypi` has a required reviewer (`dbowm91`); `testpypi` and `release` have no protection rules |
| crates.io API + PyPI JSON API reads | registry state in §4.1 |
| manifest reads (`crates/*/Cargo.toml`, `Cargo.toml`) | requirement graph in §4.2 |
| `grep` over `crates/eggserve-static/src/` for `phf` | one hit only: the private `static MIME_MAP` at `mime.rs:29` |

**Not run in this review** (carried forward from the Milestone 341 closure
record, which executed them at the byte-identical commit `882a7fc`):
`./scripts/verify.sh fast`, `./scripts/verify.sh full`, `cargo test
--workspace`, `cargo clippy --workspace`, and the installed-wheel suite.
They are carried evidence, not fresh runs, and are recorded as such.

## 4. Evidence detail

### 4.1 Registry state at the baseline

| Registry | Crate / project | Published versions |
|---|---|---|
| crates.io | `eggnet-tls` | `0.2.0` — one version ever published (2026-09-22) |
| crates.io | `eggserve-core` | `0.5.0`, `0.4.0`, `0.3.0`, `0.2.2`, `0.2.1`, `0.2.0`, `0.1.2`, `0.1.1`, `0.1.0` |
| crates.io | `eggserve-server` | `0.5.0`, `0.4.0`, `0.3.1`, `0.3.0`, `0.2.1`, `0.2.0` |
| crates.io | `eggserve-static` | `0.5.1`, `0.5.0`, `0.4.0`, `0.3.0`, `0.2.0` |
| crates.io | `eggserve-h3` | `0.5.0`, `0.4.0`, `0.3.0`, `0.2.0` |
| crates.io | `eggserve-primitives` | `0.2.3`, `0.2.2`, `0.2.1`, `0.2.0` |
| crates.io | `eggserve-bin` | `0.2.3`, `0.2.2`, `0.2.1`, `0.2.0`, `0.1.2`, `0.1.1`, `0.1.0` |
| PyPI | `eggserve` | `0.1.0`, `0.2.0`, `0.2.4`, `0.2.5` |

`eggserve 0.2.5` on PyPI holds ten files, all `cp311-abi3`:
`macosx_11_0_arm64`, `macosx_11_0_x86_64`,
`manylinux_2_17_aarch64`, `manylinux_2_17_armv7l`,
`manylinux_2_17_x86_64`, `musllinux_1_2_aarch64`,
`musllinux_1_2_armv7l`, `musllinux_1_2_x86_64`, `win_amd64`,
`win_arm64`. It carries **no** `cp314-cp314t` file and no
`Programming Language :: Python :: Free Threading :: 3 - Stable`
classifier. The tree's `pyproject.toml` already carries that classifier,
so the pending publication is the first to ship both it and the three
free-threaded wheels.

### 4.2 Requirement graph and publication order

`eggnet-tls` (no intra-workspace dependency) →
`eggserve-primitives` (none) → `eggserve-server` (`primitives ^0.2.4`)
→ `eggserve-static` (`primitives ^0.2.4`, `server ^0.5.2`) →
`eggserve-h3` (`primitives ^0.2.4`, `server ^0.5.2`,
`eggnet-tls ^0.2.6`) → `eggserve-core` (`primitives ^0.2.4`,
`server ^0.5.2`, `static ^0.5.2`, `eggnet-tls ^0.2.6`,
`h3 ^0.5.0` optional) → `eggserve-bin` (`primitives ^0.2.4`,
`server ^0.5.2`, `static ^0.5.2`, `core ^0.5.2`,
`eggnet-tls ^0.2.6`, `h3 ^0.5.0` optional).

The order is consistent and fail-closed. `eggnet-tls 0.2.6` must be
uploaded first: the published `0.2.0` cannot satisfy `^0.2.6`, so
`cargo publish` rejects the dependents rather than letting a consumer
resolve the pre-fix crate.

### 4.3 Migration and compatibility evidence

- The line is a patch on the `0.5.x` series. The stable
  `eggserve-core::primitives` surface is unchanged by Milestones
  339–341: Plan 341 changed no public API, and the `phf 0.14` bump
  touches only a private `static MIME_MAP`.
- `phf 0.14`, `pyo3 0.30.1`, `rustls 0.23.48`, `hyper 1.13.1`, and
  `http 1.6.0` are transitive or internal to the published crates;
  none is a public type in any crate's API surface.
- A consumer pinned to `eggserve-core = "0.5"` resolves the new patch
  automatically. No requirement widening is needed on the `0.5.x` line.
- The wheel version moves `0.2.5` → `0.5.2`. Nothing was ever
  published at `0.2.6`, so no published artifact is renumbered.
- `eggnet-tls` moves `0.2.0` → `0.2.6` on crates.io. Versions
  `0.2.1` through `0.2.5` will never exist; a consumer requiring
  `eggnet-tls = "0.2"` resolves to `0.2.6`, and the stale published
  `0.2.0` remains visible but is not selectable by any in-tree
  requirement.

### 4.4 Security and contention evidence

- The two-lockfile supply-chain gate is green: `advisories ok, bans ok,
  licenses ok, sources ok`. The `rustls` `0.23.46` floor is intact, and
  the production graph remains ring-only and WebSocket-free.
- The production graph is unchanged by the publication: the same
  dependency set that Milestone 340 and 341 verified is what ships.
- **Contention evidence is the open half.** The Milestone 332 per-target
  soak records are provenance-complete but describe the *previous* wheel
  bytes: each names `eggserve-0.2.5-cp314-cp314t-*.whl` at commit
  `ced4650` or `b52790b`. The `0.5.2` wheel is built with
  `pyo3 0.30.1` under a different version authority, so those records
  are not evidence about the artifact this milestone publishes. Milestone
  335 §6 already anticipated this: the per-target post-publish evidence
  "belongs to the release that publishes the family". F4 tracks it.

### 4.5 Documentation and operational evidence

- `docs/release-process.md` and `docs/release-contract.md` already
  describe the pending line correctly, including the ordered crates.io
  publication commands and the `eggnet-tls` first requirement.
- The procedure has four gaps, recorded as F4, F5, F8, and F11. They are
  **not** applied by this milestone: changing the procedure the maintainer
  is about to follow inside a publication milestone would blur the
  procedure under review. They are recorded for a corrective pass.
- `CHANGELOG.md` does not yet describe the shipping line (F9).
- The Milestone 338 closure record still reads "conditionally closed"
  (F10); its discharge note is WP-B.

## 5. Known limitations

1. **The publication was not performed.** Nothing was uploaded, tagged, or
   dispatched. The registry state in §4.1 is unchanged by this milestone.
2. **The merged-commit CI was still running.** The `rust` job of run
   `48306481493` had not concluded at review time. Every other job was
   green, including `supply-chain`.
3. **No scheduled Advisory scan has run against merged `main`.** The
   Milestone 338 condition names the scheduled scan specifically; the
   green scan on `b7469bd` is a dispatch against the branch commit.
4. **No release aggregate exists for the current baseline.** The only
   successful aggregate is `48196699130`, built from `feb32b0`.
5. **The PyPI trusted publisher registration is unverified from the
   repository side.** The GitHub `pypi` environment and its required
   reviewer are confirmed; the PyPI-side publisher binding is not
   inspectable from here and must be confirmed by the maintainer before
   the production dispatch.
6. **The `testpypi` environment has no required reviewer** and its
   trusted publisher registration is unconfirmed. TestPyPI is out of scope
   for this milestone.
7. **The plan's broad local suites were carried forward, not re-run**
   (§3). The carried commit is byte-identical to the baseline.

## 6. Deviations

1. **The readiness review was scoped wider than the plan's own closure
   record.** Milestone 338 reviewed the patch line before Milestones 339
   through 341 changed the tree. This milestone re-established the
   readiness evidence against `ea66793` and found the aggregate and the
   free-threaded contention evidence stale as a result. The deviation is
   recorded here rather than hidden in §4.
2. **No corrective pass was folded in.** `plans/003-planning-process.md`
   §7 requires a corrective pass to be a new implementation plan, not an
   amendment pretending the original milestone succeeded. F1, F4, F5, F8,
   and F11 are therefore recorded as findings for a follow-up plan rather
   than applied inside this publication milestone.
3. **The publication order was verified against the manifests rather than
   assumed** from the runbook, and it matched. No change to the documented
   order resulted.

## 7. Unresolved findings, classified by severity

Severity uses the repository's audit vocabulary (High / Medium / Low /
Informational).

| ID | Finding | Severity | State | Action |
|---|---|---|---|---|
| F1 | **No milestone owned the publication.** `plans/registry.md` named `342` as the next free number and no plan, closure, registry row, or roadmap row existed for the release itself, while Milestone 338 was explicitly "Release-ready only: no publication". Every prior publication was a milestone (Plans 300, 305, 272, 275, 291). | High | **remediated by this milestone** | Plan 342 is registered with an implementation plan, this closure record, a registry row, and a roadmap entry. The publication itself remains gated by F2 and F3. |
| F2 | **The release dry-run predates Milestones 340/341.** Run `48196699130` (`publish_target: none`) succeeded but was built from `feb32b0`, so its artifact set used `pyo3 0.29.x`, `phf 0.11`, `rustls 0.23.46`, `hyper 1.12.0`. The bytes that will be published differ. | High | open — **blocks publication** | Dispatch `release.yml` with `publish_target: none` on the release baseline (plan WP-D.1) and record the run id. |
| F3 | **The Milestone 338 named condition is not discharged.** The two latest scheduled Advisory scan runs failed against the pre-merge `main` `e6843eb`; the only green scan is a dispatch against the branch commit `b7469bd`. The merged-commit CI run `48306481493` had not concluded at review time. | High | open — **blocks publication** | Wait for the CI run to conclude `success` on `ea66793` and for a green Advisory scan against merged `main`; add an additive discharge block to the Milestone 338 closure record (plan WP-B). |
| F4 | **The free-threaded soak step is absent from the release procedure.** `docs/release-process.md` and `docs/release-contract.md` never mention the soak workflow, although `.github/workflows/free-threaded-soak.yml` exists and `ci.yml:296` exposes it as a manual dispatch requiring `release_run_id` and `commit`. The Milestone 332 records name `eggserve-0.2.5-cp314-cp314t-*.whl`, and the pending publication is the **first** to carry the `cp314-cp314t` family to PyPI. | Medium | open | For this release, plan WP-D.2 runs the soak against the new aggregate. The procedure text needs the same step; that correction belongs to a corrective pass. |
| F5 | **The maintainer procedure skips the `publish_target: none` rehearsal.** The documented dispatch command uses `publish_target: pypi` directly, and the ten-step procedure never produces a non-publishing aggregate. | Medium | open | Covered operationally by plan WP-D.1. The procedure text needs the step; see F4's corrective-pass note. |
| F6 | **`eggnet-tls` must be published first, and the jump is `0.2.0` → `0.2.6`.** The published `0.2.0` predates the Milestone 324 identity-PEM bound, and every dependent requires `^0.2.6`, so `cargo publish` fails closed until `0.2.6` exists. Versions `0.2.1`–`0.2.5` will never exist on crates.io. | Informational | verified, no change needed | The documented order already puts `eggnet-tls` first. Execute plan WP-E in that order and confirm registry visibility between steps. |
| F7 | **`eggserve-h3` requirement skew.** `eggserve-core 0.5.2` and `eggserve-bin 0.2.4` require `eggserve-h3 = "0.5.0"` while h3 publishes as `0.5.2`. Caret-compatible, so `cargo publish` accepts it, and `scripts/check-crate-topology.py` deliberately pins only the `eggserve-server` authority. | Low | open, not a blocker | Raise to `^0.5.2` for consistency with the other intra-workspace floors Milestone 338 raised, in a corrective pass. Consumers resolving `eggserve-core 0.5.2` with `http3` enabled still receive h3 `0.5.2`. |
| F8 | **The CPython 3.15 prerelease workaround is stale.** The 3.15 lanes still carry `allow-prereleases: true`, but the successful release run resolved `3.15.2` — a final release, not an RC. Plan 268 Track F says to remove the flag once final 3.15 resolves. `scripts/check-release-workflow.py` currently asserts "3.15 prerelease resolution present", so the guard changes in the same edit. | Low | open | Remove in a corrective pass, together with the workflow guard assertion. Removing it is optional for the release: with the flag present the resolved interpreter is already final. |
| F9 | **`CHANGELOG.md` does not describe the shipping line.** Line 3 reads "## Unreleased — pending `0.5.2` patch line (Plans 320–339)"; neither Milestone 340 nor 341 appears in the file, and the Milestone 320 bullet records the tree as resolving `tokio 1.53.3` when it now resolves `tokio 1.54.1`. | Medium | open — **gates publication** | Add the Milestone 340 and 341 entries and correct the tokio figure (plan WP-C). Plan 305 set the precedent: the changelog describes what changes. |
| F10 | **The Milestone 338 condition status is stale.** Its closure record and both registry rows still read "conditionally closed" even though PR #11 merged and CI on the merge SHA was green. | Low | open | Add an additive discharge block naming the evidence and the run ids (plan WP-B.3); do not rewrite the existing record. |
| F11 | **No ref or CI gate on the release dispatch.** `release.yml` is dispatchable from any branch; the preflight records the SHA but nothing asserts it is on `main` or that routine CI was green on it. The procedure's step 2 ("verify the working tree is clean and routine CI is green") is a human check with no mechanical counterpart. | Low | open | Add a preflight assertion that the SHA is an ancestor of `main` in a corrective pass. The soak workflow already enforces the analogous "commit must equal the release run head SHA" rule. |

### Severity summary

- **High:** F2, F3 — both block the publication dispatch. F1 was High and is
  remediated by this milestone.
- **Medium:** F4, F5, F9 — F9 blocks the publication; F4 and F5 are
  procedure-text gaps that this release covers operationally.
- **Low:** F7, F8, F10, F11 — none blocks the publication.
- **Informational:** F6 — verified, no change required.

## 8. Recommendation

**Conditionally closed.** The implementation and the readiness assessment
are complete: the milestone is registered, the review is executed, and
every local release gate is green at the baseline, including the
pinned-tool two-lockfile supply-chain run and the layered package
dry-run.

The named conditions are the three open publication gates and the
unperformed publication itself:

1. **F2** — a release aggregate for the current baseline
   (`publish_target: none` on the release SHA).
2. **F3** — merged-commit CI green on `ea66793` **and** a green Advisory
   scan against merged `main`. Milestone 338's condition must also be
   discharged explicitly in its own closure record, which is finding F10.
3. **F9** — the changelog describes the shipping line.
4. **The publication itself** — plan WP-D through WP-G, performed by the
   maintainer.

**Nothing may be published, tagged, or dispatched to PyPI until items 1
through 3 are discharged.** When they are, the closure record is amended
with the publication evidence: exact-SHA hosted CI, per-crate checksums,
the release run ids, the free-threaded soak and post-publish results, the
registry-only consumer proof, and the tag.

No version, manifest requirement, source, public API, capability,
feature-gate, or support tier changed. No dependency was added or
removed. No advisory was ignored, no `[patch]` or git source was added,
and no lockfile was hand-edited.
