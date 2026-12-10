# CLI, ops, and observability Milestone 345 — 0.5.3 patch-line publication

Status: implemented (closure:
`plans/closure/cli-ops-observability/345-0-5-3-patch-line-publication.md`,
closed).

Repository baseline: `de2dd21` (`main`, merge of PR #18). The tree
carries Milestone 343's corrective release pass and Milestone 344's reviewed
and refreshed dependency closure.

Source roadmap:

- `plans/subsystems/cli-ops-observability-roadmap.md` (Milestone 345)

Long-term requirements:

- `plans/000-long-term-specification.md` (release discipline; no broad
  dependencies; security floors)
- `plans/003-planning-process.md` §2.4 (implementation-plan contents), §2.5
  (closure-record contents — a publication milestone requires registry-only
  consumer proof and exact-SHA hosted CI), §4 (dependency classes)

Applicable ADRs: none.

Primary class: infrastructure (release publication), with two consequences
that only a new publication can carry: the packaging metadata that makes the
PyPI description identical to the GitHub README, and the corrected
intra-workspace `eggserve-h3` floor.

## 1. Objective

Publish the maintainer-selected `0.5.3` patch line — the six Rust crates
whose version moves to crates.io, and the `eggserve` wheel to PyPI — and
close the release record with registry-only consumer proof.

Bounded outcome:

| Artifact | Pending | Most recently published |
|---|---|---|
| `eggserve-server`, `eggserve-static`, `eggserve-h3`, `eggserve-core` | `0.5.3` | `0.5.2` |
| `eggserve-primitives`, `eggserve-bin` | `0.2.5` | `0.2.4` |
| `eggnet-tls` | `0.2.6` — **unchanged, not republished** | `0.2.6` |
| wheel `eggserve` | `0.5.3` | `0.5.2` (13 files on 10 platform tags) |

Three facts constrain the sequence, and all three are load-bearing:

- **Six crates move; the tree holds seven.** `eggnet-tls` stays at
  `0.2.6`, because that version is the root `[workspace.package] version`
  and `eggnet-tls` is the only member that inherits it. The published
  `0.2.6` already carries the Milestone 324 bounded identity-PEM read, so
  it needs no republication, and the dependents' `^0.2.6` requirements
  still resolve it on the registry.
- **The two consequences Milestone 343 left open ship with this line.** The
  corrected `eggserve-h3` floor and the GitHub-README PyPI description both
  require a new publication, because published crate versions and published
  PyPI file metadata are immutable.
- **The wheel version marches `eggserve-server`** (Plan 339), so the wheel
  is `0.5.3`, and the excluded Python crate's `Cargo.toml` and
  `pyproject.toml` move with it.

## 2. Why this milestone exists and what gates it

- Milestone 343 corrected the release procedure but published nothing. Its
  two open consequences are, by construction, waiting for the next
  publication.
- Milestone 344 reviewed every dependency and refreshed the three
  maintained lockfiles. This line is published against that closure, so the
  published crates and the tested closure are the same dependency set.
- A publication is a change, and `plans/003-planning-process.md` §2.5
  requires a registered milestone with a closure record, a
  requirement-to-evidence matrix, registry-only consumer proof, and
  exact-SHA hosted CI.

The milestone is **active**. The version bump and the records are ordinary
work; the publication itself is a manual maintainer operation (a crates.io
token, the protected `pypi` environment approval, and a workflow dispatch).

## 3. Current implementation evidence (2026-12-09, read-only)

### 3.1 Registry reality at the baseline

Read live from the crates.io and PyPI APIs on 2026-12-09:

| Registry | Crate / project | Published versions |
|---|---|---|
| crates.io | `eggnet-tls` | `0.2.6` — unchanged by this line |
| crates.io | `eggserve-core` / `eggserve-server` / `eggserve-h3` / `eggserve-static` | `0.5.2` |
| crates.io | `eggserve-primitives` / `eggserve-bin` | `0.2.4` |
| PyPI | `eggserve` | `0.1.0`, `0.2.0`, `0.2.4`, `0.2.5`, `0.5.2` |

The published PyPI `0.5.2` file set carries thirteen wheels on ten platform
tags — ten `cp311-abi3` and the three Stable `cp314-cp314t` wheels — and
its description is the 744-byte stub, not the GitHub README. The description
becomes the README only with this publication.

### 3.2 The publication order is consistent with the requirement graph

| Order | Crate | Requires (intra-workspace) |
|---|---|---|
| 1 | `eggserve-primitives 0.2.5` | none |
| 2 | `eggserve-server 0.5.3` | `primitives ^0.2.5` |
| 3 | `eggserve-static 0.5.3` | `primitives ^0.2.5`, `server ^0.5.3` |
| 4 | `eggserve-h3 0.5.3` | `primitives ^0.2.5`, `server ^0.5.3`, `eggnet-tls ^0.2.6` |
| 5 | `eggserve-core 0.5.3` | `primitives ^0.2.5`, `server ^0.5.3`, `static ^0.5.3`, `eggnet-tls ^0.2.6`, `h3 ^0.5.3` (optional) |
| 6 | `eggserve-bin 0.2.5` | `primitives ^0.2.5`, `server ^0.5.3`, `static ^0.5.3`, `core ^0.5.3`, `h3 ^0.5.3` (optional), `eggnet-tls ^0.2.6` |

`eggnet-tls 0.2.6` is already published and is **not** republished. Nothing
may precede `eggserve-primitives` or `eggserve-server`.

### 3.3 Local gates, green at the baseline

The Milestone 344 gate set — the release preflight, the wheel-matrix
authority, the release-workflow structure guard, the crate-topology gate,
the advisory floors, the supply-chain audit and deny, and the layered
package dry run — is green on the refreshed closure, and the full local
verification sequence is recorded in
`plans/closure/cli-ops-observability/344-dependency-review-and-compatible-dependency-refresh.md`.

## 4. Invariants that cannot regress

- **No serving outside the configured root**, and the safe defaults stay
  `docs/security-policy.md`-shaped: loopback bind, no symlinks, no
  dotfiles, no directory listing unless explicitly opted in.
- **Static/path/filesystem authority stays in `eggserve-static`**, the H1
  runtime in `eggserve-server`, the QUIC dependency set behind
  `eggserve-h3`. A release never moves an ownership boundary.
- **The production dependency graph stays ring-only and WebSocket-free.**
  `aws-lc-rs`, `openssl-sys`, and `native-tls` stay banned;
  `tungstenite` stays absent from `cargo tree -e normal`.
- **The `rustls` `0.23.46` caret floor is never rolled back**, in the root
  `[workspace.dependencies]` table or in the excluded Python crate.
- **The wheel keeps `#[pymodule(gil_used = false)]`, `abi3-py311`, and the
  two declared ABI families** (`cp311-abi3`, `cp314-cp314t`). No
  `Development Status` classifier change.
- **The manual publication workflow stays manual.** No push, tag, merge,
  `cargo publish`, or workflow dispatch happens without the maintainer.
- **The public Rust API does not change.** `0.5.3` is a patch line on the
  `0.5.x` series; the stable `eggserve-core::primitives` surface is
  unchanged by Milestones 343 and 344.
- **The published description is the GitHub README, byte for byte.** The
  release preflight enforces it, and the wheel build must embed it.

## 5. Non-goals

- No public API, capability, feature-gate, or support-tier change.
- No H3 promotion and no HTTP/2 tier change.
- No `rustls` provider change.
- No TestPyPI publication; the `testpypi` environment's trusted publisher
  registration is not confirmed and the production path does not depend on
  it.
- No dependency change beyond Milestone 344's refresh, and no manifest
  requirement change.
- No new soak methodology: the free-threaded soak workflow and its
  provenance contract are Milestone 332/334/335 assets and are reused
  unchanged.

## 6. Work packages

### WP-A — Version bump and intra-workspace floors

Raise `eggserve-server`, `eggserve-static`, `eggserve-h3`, and
`eggserve-core` to `0.5.3`; raise `eggserve-primitives` and
`eggserve-bin` to `0.2.5`; raise the excluded Python crate and
`pyproject.toml` to `0.5.3`. Raise every intra-workspace requirement to
the version its dependency now publishes, including the two optional
`eggserve-h3` requirements that Plan 343 corrected to `0.5.2` and that now
read `0.5.3`. The root `[workspace.package] version` stays `0.2.6`, so
`eggnet-tls` is unchanged and is not republished. The
`check_plan343_h3_floor` topology rule enforces the h3 floor against the
h3 crate's own version, so the floors cannot drift.

### WP-B — Changelog and release-state sweep

- Add the `0.5.3` entry to `CHANGELOG.md`, naming Milestones 343 and 344.
- Move the release-state documents (`docs/release-process.md`,
  `docs/release-contract.md`, `docs/dependency-policy.md`, the agent skill,
  `AGENTS.md`, and the architecture deep dives) from the `0.5.2` line to
  the `0.5.3` line — after the publication, not before, so no document
  claims a published state that does not exist yet.

### WP-C — Release rehearsal

Dispatch `release.yml` with `publish_target: none` on the release
baseline. This builds all 13 required wheels on 10 platform tags and
exercises every build and qualification gate without uploading anything. The
run id is recorded. Its aggregate is **rehearsal** evidence, not the
published artifact set (Plan 343, F5).

### WP-D — Publish the Rust crates to crates.io

From the release commit with a clean worktree, after routine CI and
`bash scripts/verify-cargo-packages.sh --mode all` are green:

```sh
cargo publish -p eggserve-primitives --locked
cargo publish -p eggserve-server --locked
cargo publish -p eggserve-static --locked
cargo publish -p eggserve-h3 --locked
cargo publish -p eggserve-core --locked
cargo publish -p eggserve-bin --locked
```

Each step is confirmed by registry visibility before the next one runs, and
the exact checksums are recorded. `eggnet-tls` is not republished: it is
already published at `0.2.6` and every dependent still requires `^0.2.6`.

### WP-E — Publish the wheel to PyPI

1. Dispatch `release.yml` with `publish_target: pypi` on the release
   baseline, and wait for the `aggregate` job to report the 13 required
   entries. The publish job stays blocked until the protected `pypi`
   environment is approved.
2. Run the free-threaded contention soak **against the publication run's**
   aggregate:

   ```sh
   gh workflow run free-threaded-soak.yml \
     -f release_run_id=<publication-run-id> \
     -f commit=<release-commit-sha>
   ```

   The soak downloads that run's `release-wheel-set` artifact, so each
   per-target record names the exact `cp314-cp314t` wheel the publication
   uploads (Plan 343, F4/F12).
3. Approve the protected `pypi` environment only after the aggregate
   reports the 13 required entries **and** the three soak records are green
   (`qualified: true`, `problems: []`).
4. Review the post-publication smoke lanes, including the three
   free-threaded lanes that assert `sys._is_gil_enabled() is False` under
   `-X gil=0`.
5. Confirm the published description is the GitHub README.

### WP-F — Tag, registry-only consumer proof, and closure

1. Tag `v0.5.3` and push it, after both registries report the new
   versions. The tag is a record, not a publication trigger.
2. Create the GitHub Release for the line.
3. Run the registry-only consumer fixtures against the published set: direct,
   direct+Tower, direct+TLS, core, core+H2, core+H3.
4. Write the closure record's publication sections: exact-SHA hosted CI, the
   per-crate checksums, the release run ids, the soak records, the
   post-publish smoke results, and the registry-only consumer proof.

## 7. Verification commands

### 7.1 Focused (per work package)

```sh
# WP-A — version and floor consistency
python3 scripts/check-python-release-metadata.py
python3 scripts/check-crate-topology.py

# WP-C — rehearsal
gh workflow run release.yml -f publish_target=none --ref <release-baseline-sha>

# WP-E — publication, soak, approval
gh workflow run release.yml -f publish_target=pypi --ref <release-baseline-sha>
gh workflow run free-threaded-soak.yml \
  -f release_run_id=<publication-run-id> -f commit=<release-baseline-sha>
gh api repos/eggstack/eggserve/actions/runs/<id>/pending_deployments

# WP-D — crates.io
cargo publish -p <crate> --locked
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
./scripts/verify.sh fast
./scripts/verify.sh full
```

### 7.3 After publication

```sh
curl -s -A 'eggserve-release/1.0 (maintainer)' \
  https://crates.io/api/v1/crates/<crate>/<version>
curl -s -A 'eggserve-release/1.0 (maintainer)' \
  https://pypi.org/pypi/eggserve/0.5.3/json
```

## 8. Acceptance and stop conditions

Acceptance:

- Every crate in §3.2 is visible on crates.io at its published version,
  with the recorded checksum.
- The wheel set on PyPI is thirteen files on ten platform tags, all at
  `0.5.3`, and the published description is the GitHub README.
- The three free-threaded soak records are green and name the publication
  run's wheel bytes.
- The registry-only consumer fixtures resolve the published set.
- The tag `v0.5.3` and the GitHub Release exist.
- The closure record carries the requirement-to-evidence matrix, the exact
  commands and their outcomes, and the unresolved findings.

Stop conditions:

- Any routine gate fails on the release baseline: stop before dispatching.
- The rehearsal's aggregate is not 13 entries on 10 platform tags: stop
  before the publication dispatch.
- The soak is not green, or its records do not name the publication run:
  stop before approving the `pypi` environment.
- A crates.io publication fails: stop; do not publish a dependent whose
  dependency is not visible.
- Any crate version, floor, or the published description drifts from this
  plan: stop and record a finding.

## 9. Closure evidence required

Per `plans/003-planning-process.md` §2.5: implementation commits and PRs, a
requirement-to-evidence matrix, the exact commands and their outcomes,
migration and compatibility evidence, security and contention evidence,
documentation and operational evidence, known limitations, unresolved
findings by severity, and the recommendation. For a publication milestone,
registry-only consumer proof and exact-SHA hosted CI are required.
