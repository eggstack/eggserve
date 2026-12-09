# CLI, ops, and observability Milestone 342 — 0.5.2 patch-line publication

> **Correction — Milestone 343 (2026-12-09).** The procedure corrections
> this plan declined to apply (§8) were applied by the corrective pass
> `plans/implementation/cli-ops-observability/343-corrective-release-procedure-and-packaging-parity.md`,
> which discharges F4, F5, F7, F8, and F11. This plan's text is not
> rewritten.
Status: active (work package A, the readiness review, is executed; the
publication half is a manual maintainer operation that has **not** been
performed and remains in progress. The milestone's closure record,
`plans/closure/cli-ops-observability/342-0-5-2-patch-line-publication.md`,
is **conditionally closed**: it closes the readiness assessment and names
the publication and its preconditions as the open condition)

Repository baseline: `ea66793` (`main`, merge of PR #13). The tree is
byte-identical to `882a7fc`, the Milestone 341 closure commit.

Source roadmap:

- `plans/subsystems/cli-ops-observability-roadmap.md` (Milestone 342)

Long-term requirements:

- `plans/000-long-term-specification.md` (release discipline; no broad
  dependencies; security floors)
- `plans/003-planning-process.md` §2.4 (implementation-plan contents),
  §2.5 (closure-record contents; publication milestones require
  registry-only consumer proof and exact-SHA hosted CI), §4 (dependency
  classes), §7 (corrective passes)

Applicable ADRs: none.

Primary class: infrastructure (release publication) with a capability
constraint on the Python facade (the first publication of the Stable
`cp314-cp314t` wheel family).

## 1. Objective

Publish the maintainer-selected `0.5.2` patch line — the seven Rust
crates to crates.io and the `eggserve` wheel to PyPI — and close the
release record with registry-only consumer proof.

The tree has already been prepared for this line by Milestones 338
(advisory remediation and version synchronization), 339 (the wheel
version marches `eggserve-server`), 340 (the compatible dependency
refresh), and 341 (the four breaking dependency upgrades). This milestone
owns the remaining half: the evidence refresh, the publication itself, and
the closure record.

Bounded outcome:

| Artifact | Pending | Most recently published |
|---|---|---|
| `eggserve-server`, `eggserve-static`, `eggserve-h3`, `eggserve-core` | `0.5.2` | `0.5.0` (`eggserve-static 0.5.1`) |
| `eggserve-primitives`, `eggserve-bin` | `0.2.4` | `0.2.3` |
| `eggnet-tls` | `0.2.6` | `0.2.0` |
| wheel `eggserve` | `0.5.2` | `0.2.5` (ten `cp311-abi3` wheels) |

Two facts constrain the sequence, and both are load-bearing:

- **`eggnet-tls` has never been published past `0.2.0`.** The published
  `0.2.0` predates the Milestone 324 bounded identity-PEM read, and every
  dependent now requires `eggnet-tls = "0.2.6"`. `cargo publish` fails
  closed until `0.2.6` exists on the registry, so it must be uploaded
  first.
- **PyPI `eggserve 0.2.5` carries no `cp314-cp314t` wheel.** The
  `0.5.2` publication is the first PyPI upload of the Stable
  free-threaded family, so the post-publish lane and the per-target
  contention evidence are exercised against real published bytes for the
  first time.

## 2. Why this milestone exists and what gates it

Milestone 338 closed the *readiness* half of the patch line and explicitly
recorded that it cut no release: "Release-ready only: no publication, tag,
or workflow change." Milestones 339–341 then changed the tree materially
after that review — the wheel version authority moved, and the lockfiles
and one production dependency moved — so the readiness evidence must be
re-established against the new baseline rather than inherited.

A separate milestone is also required by the repository's own rule: every
change traces to a plan, and a publication is a change. Without a
registered milestone, the publication would have no closure record, no
requirement-to-evidence matrix, and no place to record the registry-only
consumer proof that `plans/003-planning-process.md` §2.5 requires for
publication milestones.

The milestone is **active**: work package A (the readiness review) is
executed, and the publication half requires manual maintainer operations
(a crates.io token, the protected `pypi` environment approval, and a
workflow dispatch). Three named conditions are still open at the baseline
(§3.4), and they are the reason the milestone closes conditionally rather
than cleanly.

## 3. Current implementation evidence (2026-12-09, read-only)

### 3.1 Registry reality at the baseline

Checked live against the crates.io and PyPI APIs on 2026-12-09:

| Registry | Crate / project | Published versions |
|---|---|---|
| crates.io | `eggnet-tls` | `0.2.0` — **one version ever published** |
| crates.io | `eggserve-core` / `eggserve-server` / `eggserve-h3` | `0.5.0` |
| crates.io | `eggserve-static` | `0.5.1` |
| crates.io | `eggserve-primitives` / `eggserve-bin` | `0.2.3` |
| PyPI | `eggserve` | `0.1.0`, `0.2.0`, `0.2.4`, `0.2.5` |

`eggserve 0.2.5` holds ten `cp311-abi3` wheels and **no** `cp314t`
file; its classifier set does not carry the free-threaded classifier. The
tree's `pyproject.toml` already carries
`Programming Language :: Python :: Free Threading :: 3 - Stable`, so the
pending publication is the first that ships both the classifier and the
corresponding wheels.

### 3.2 The publication order is consistent with the requirement graph

Read from the manifests at the baseline:

| Order | Crate | Requires (intra-workspace) |
|---|---|---|
| 1 | `eggnet-tls 0.2.6` | none |
| 2 | `eggserve-primitives 0.2.4` | none |
| 3 | `eggserve-server 0.5.2` | `primitives ^0.2.4` |
| 4 | `eggserve-static 0.5.2` | `primitives ^0.2.4`, `server ^0.5.2` |
| 5 | `eggserve-h3 0.5.2` | `primitives ^0.2.4`, `server ^0.5.2`, `eggnet-tls ^0.2.6` |
| 6 | `eggserve-core 0.5.2` | `primitives ^0.2.4`, `server ^0.5.2`, `static ^0.5.2`, `eggnet-tls ^0.2.6`, `h3 ^0.5.0` (optional) |
| 7 | `eggserve-bin 0.2.4` | `primitives ^0.2.4`, `server ^0.5.2`, `static ^0.5.2`, `core ^0.5.2`, `eggnet-tls ^0.2.6`, `h3 ^0.5.0` (optional) |

`eggserve-h3` may be published after `eggserve-core` if the H3 lane is
the last gate to clear. Nothing may precede `eggnet-tls`,
`eggserve-primitives`, or `eggserve-server`.

### 3.3 Local gates, green at the baseline

| Command | Outcome |
|---|---|
| `python3 scripts/check-python-release-metadata.py` | `Release preflight passed (version: 0.5.2)`; `--print-version` → `0.5.2`; `--self-test` 24 checks, 0 failures |
| `python3 scripts/wheel-matrix.py validate` | `Wheel matrix valid: 13 required targets on 10 platform tags` |
| `python3 scripts/wheel-matrix.py self-test` | pass |
| `python3 scripts/check-release-wheel-set.py --self-test` | pass |
| `python3 scripts/check-release-workflow.py` (+ `--self-test`) | pass |
| `python3 scripts/check-crate-topology.py` | pass |
| `python3 scripts/check-advisory-floors.py` | ok root / python / fuzz |
| `bash scripts/check-supply-chain.sh` | `advisories ok, bans ok, licenses ok, sources ok` (exit 0, both lockfiles) |
| `bash scripts/verify-cargo-packages.sh --mode all` | `Layered crates passed local-registry package verification.` |

### 3.4 Remote evidence, and why part of it is stale

| Evidence | State at the baseline |
|---|---|
| CI run `48306481493` on `ea66793` | `supply-chain`, `python`, `python-free-threaded`, `platform-compile (windows-latest)`, and `platform-compile (macos-latest)` success; the `rust` job still in progress |
| Release run `48196699130` (`publish_target: none`, ref `feb32b0`) | success — 13 wheel builds, 5 ABI-proof minors, 3 native qualifier gates, green aggregate; publish and post-publish correctly skipped |
| Scheduled Advisory scan | the two latest scheduled runs (`48119875147`, `47888569625`) **failed** against the pre-merge `main` `e6843eb`; the only green scan is a `workflow_dispatch` (`48177698749`) on the Milestone 338 branch commit `b7469bd` |
| Milestone 332 per-target soak records | six JSON records naming wheel `eggserve-0.2.5-cp314-cp314t-*.whl` at commits `ced4650` / `b52790b` |

The release dry run is **stale**: `feb32b0` predates Milestones 340 and
341, so the artifact set it produced was built with `pyo3 0.29.x`,
`phf 0.11`, `rustls 0.23.46`, and `hyper 1.12.0`. The published bytes
will differ. Likewise, the Milestone 332 soak records are bound to a wheel
version string that is no longer a release line and to a pre-Milestone 339
version authority, so they do not describe the bytes this milestone
publishes.

## 4. Invariants that cannot regress

- **No serving outside the configured root**, and the safe defaults stay
  `docs/security-policy.md`-shaped: loopback bind, no symlinks, no
  dotfiles, no directory listing unless explicitly opted in.
- **Static/path/filesystem authority stays in `eggserve-static`**, the H1
  runtime in `eggserve-server`, the QUIC dependency set behind
  `eggserve-h3`. A release never moves an ownership boundary.
- **The production dependency graph stays ring-only and WebSocket-free.**
  `aws-lc-rs`, `openssl-sys`, and `native-tls` stay banned;
  `tungstenite` stays absent from `cargo tree -e normal`. Milestone 341
  verified both at the baseline.
- **The `rustls` `0.23.46` caret floor is never rolled back** in the
  root `[workspace.dependencies]` table or in the excluded Python crate.
- **The wheel keeps `#[pymodule(gil_used = false)]`, `abi3-py311`, and
  the two declared ABI families** (`cp311-abi3`, `cp314-cp314t`). The
  `Development Status :: 3 - Alpha` classifier is explicitly out of scope
  and does not change here.
- **The manual publication workflow stays manual.** No push, tag, merge,
  `cargo publish`, or workflow dispatch is performed by this milestone
  without the maintainer.
- **The public Rust API does not change.** `0.5.2` is a patch line on the
  `0.5.x` series; the stable `eggserve-core::primitives` surface is
  unchanged by Milestones 339–341. The `phf 0.14` bump touches only a
  private `static MIME_MAP` (`crates/eggserve-static/src/mime.rs:29`) and
  exposes no public type.

## 5. Non-goals

- No version bump, no manifest requirement change, and no source change.
  The line is already synchronized; this milestone publishes it.
- No public API, capability, feature-gate, or support-tier change.
- No H3 promotion and no HTTP/2 tier change.
- No `rustls` provider change (an `aws-lc-rs` production provider is a
  policy change requiring its own plan).
- No TestPyPI publication. The `testpypi` environment has no required
  reviewer and its trusted publisher registration is not confirmed; the
  production path does not depend on it.
- No `Development Status` classifier change.
- No new soak methodology: the free-threaded soak workflow and its
  provenance contract are Milestone 332/334/335 assets and are reused
  unchanged.

## 6. Work packages

### WP-A — Release-readiness review of the `0.5.2` line (executed)

Establish the readiness evidence and the pre-publication gate list against
the `ea66793` baseline. The result is the requirement-to-evidence matrix
and the eleven findings F1–F11 recorded in the closure record. No
publication action is taken in this package.

### WP-B — Discharge the Milestone 338 named condition

Milestone 338 closed conditionally on "merged-commit remote evidence: the
`supply-chain` job green on the merge SHA and a green scheduled Advisory
scan." Both halves must be discharged on merged `main`:

1. CI run `48306481493` reaches `success` on `ea66793`.
2. The daily Advisory scan (`0 6 * * *`) runs against merged `main` and
   succeeds. A `workflow_dispatch` of `.github/workflows/advisory-scan.yml`
   on `ea66793` is an acceptable substitute and is recorded as such.
3. A discharge note is added to
   `plans/closure/cli-ops-observability/338-advisory-remediation-and-patch-line-release-readiness.md`
   as an additive correction block. The existing record is not rewritten.

### WP-C — Changelog and record corrections

- Add the Milestones 340 and 341 entries to the `CHANGELOG.md` Unreleased
  section, which currently names only "Plans 320–339".
- Correct the stale `tokio 1.53.3` figure in the Milestone 320
  changelog bullet; the tree resolves `tokio 1.54.1`.
- Correct the Milestone 332 soak-record description wherever it presents
  the `0.2.5` free-threaded wheel as the published one.

### WP-D — Refresh the release evidence on the release baseline

1. Dispatch `release.yml` with `publish_target: none` on the release
   baseline. This produces the 13-wheel aggregate that the soak consumes
   and rehearses every build and qualification gate without publishing.
   The run id is recorded.
2. Dispatch the free-threaded contention soak against that run and the
   release baseline SHA, so the per-target provenance records bind to the
   bytes that will actually be published rather than to the
   `0.2.5`-versioned artifacts Milestone 332 recorded.
3. Record both run ids in the closure record.

### WP-E — Publish the Rust crates to crates.io

From the release commit with a clean worktree, after routine CI and
`bash scripts/verify-cargo-packages.sh --mode all` are green:

```sh
cargo publish -p eggnet-tls --locked
cargo publish -p eggserve-primitives --locked
cargo publish -p eggserve-server --locked
cargo publish -p eggserve-static --locked
cargo publish -p eggserve-h3 --locked
cargo publish -p eggserve-core --locked
cargo publish -p eggserve-bin --locked
```

Each step is confirmed by registry visibility before the next runs. The
exact checksums are recorded.

### WP-F — Publish the wheel to PyPI

1. Dispatch `release.yml` with `publish_target: pypi` on the release
   baseline.
2. Approve the protected `pypi` environment only after `preflight`,
   `build`, `abi-proof`, `qualify-aarch64-glibc`,
   `qualify-aarch64-musl`, and `qualify-windows-arm64` are green and
   `aggregate` reports the 13 required entries.
3. Review the post-publication smoke lanes, including the three
   free-threaded lanes that assert `sys._is_gil_enabled() is False` under
   `-X gil=0`. These are the first post-publish checks of the Stable
   free-threaded family, because PyPI `0.2.5` carried no `cp314t` wheel.

### WP-G — Tag, registry-only consumer proof, and closure

1. Tag `v0.5.2` and push it, after both registries report the new
   versions. The tag is a record, not a publication trigger.
2. Run the registry-only consumer fixtures against the published set:
   direct, direct+Tower, direct+TLS, core, core+H2, core+H3.
3. Write the closure record's publication sections: exact-SHA hosted CI,
   per-crate checksums, release run ids, post-publish smoke results, and
   the registry-only consumer proof.

## 7. Verification commands

### 7.1 Focused (per work package)

```sh
# WP-B — merged-commit evidence
gh run view 48306481493 --json status,conclusion
gh run list --workflow='Advisory scan' --limit 3

# WP-D — release evidence
gh workflow run release.yml -f publish_target=none --ref <release-baseline-sha>
gh workflow run ci.yml -f release_run_id=<run-id> -f commit=<release-baseline-sha>

# WP-E — publication
cargo publish -p <crate> --locked --dry-run
```

### 7.2 Broad (before the publication dispatch)

```sh
bash scripts/install-cargo-tools.sh
bash scripts/check-supply-chain.sh
bash scripts/verify-cargo-packages.sh --mode all
python3 scripts/check-python-release-metadata.py
python3 scripts/check-python-release-metadata.py --self-test
python3 scripts/wheel-matrix.py validate
python3 scripts/wheel-matrix.py self-test
python3 scripts/check-release-wheel-set.py --self-test
python3 scripts/check-release-workflow.py
python3 scripts/check-release-workflow.py --self-test
python3 scripts/check-crate-topology.py
python3 scripts/check-advisory-floors.py
PYTHON=python3.14 ./scripts/verify.sh full
```

## 8. Static guards and documentation updates

- No new static guard is required: the existing release gates
  (`check-python-release-metadata.py`, `wheel-matrix.py`,
  `check-release-wheel-set.py`, `check-release-workflow.py`) already
  cover the artifact set and the workflow structure.
- Documentation updates are limited to `CHANGELOG.md`, the Milestone 338
  closure record's additive discharge block, and the closure record for
  this milestone. The `docs/release-process.md` procedure corrections
  raised as findings F4, F5, F8, and F11 are **not** applied here: they
  change the procedure the maintainer is about to follow, so they are
  recorded as findings for a separate corrective pass and are not
  silently folded into a publication milestone.
- `docs/release-contract.md` and the architecture deep dives already state
  the pending line correctly and need no change.

## 9. Acceptance and stop conditions

Acceptance for this milestone:

- All seven crates and the wheel are published and visible on their
  registries at the versions in §1.
- The wheel publication contains the 13 required entries on 10 platform
  tags, including the three `cp314-cp314t` entries.
- Exact-SHA hosted CI is green on the release baseline.
- The registry-only consumer fixtures resolve the published set.
- The post-publication smoke lanes pass, including the three
  free-threaded GIL-free assertions.
- The closure record carries the requirement-to-evidence matrix, the
  checksums, the run ids, and the residual findings.

Stop conditions — the maintainer halts and does not publish if:

- Any F1–F3 condition is still open at dispatch time.
- The `rust` job of the merged-commit CI run is not green.
- The scheduled Advisory scan is red against merged `main`.
- The release dry run's aggregate does not report 13 required entries.
- crates.io shows any of the target versions as already published
  (versions are immutable; a correction needs a new version number).
- The `pypi` environment's required reviewer is unavailable.

## 10. Closure evidence required

Per `plans/003-planning-process.md` §2.5, a publication milestone's
closure requires, in addition to the standard evidence:

1. Exact-SHA hosted CI on the release baseline.
2. Per-crate checksums and registry-visibility confirmation for all seven
   crates, with the publication order actually used.
3. The release run id and its aggregate evidence (13 entries, 10 platform
   tags).
4. The per-target free-threaded soak records bound to the published
   artifact set.
5. Post-publication smoke results, including the three free-threaded
   lanes.
6. Registry-only consumer proof.
7. The tag, the GitHub Release, and the closure record itself.

A commit message asserting closure is not closure evidence.
