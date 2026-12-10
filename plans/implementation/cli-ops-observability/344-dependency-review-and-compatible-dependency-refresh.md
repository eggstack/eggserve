# CLI, ops, and observability Milestone 344 — Dependency review and compatible dependency refresh

Status: implemented (closure:
`plans/closure/cli-ops-observability/344-dependency-review-and-compatible-dependency-refresh.md`,
closed)

Repository baseline: `fee32c9` (`main`, merge of PR #17). The tree
carries Milestone 343's corrective release pass and nothing else that moves a
dependency.

Source roadmap:

- `plans/subsystems/cli-ops-observability-roadmap.md` (Milestone 344)

Long-term requirements:

- `plans/000-long-term-specification.md` (no broad dependencies; security
  floors; dependency currency)
- `plans/003-planning-process.md` §2.4 (implementation-plan contents), §2.5
  (closure-record contents), §4 (dependency classes), §7 (corrective passes)

Applicable ADRs: none.

Primary class: infrastructure (distributed lockfile maintenance) with a
publication-readiness constraint (the refresh must land before the release
line is cut, and the reviewed dependency set must be the set the release is
published against).

## 1. Objective

Answer one question with evidence — *does any dependency need updating?* — and
then move the three maintained lockfile closures to the newest
semver-compatible dependency set, so the tree that is published and tested is
the tree consumers resolve.

Bounded outcome: `Cargo.lock`, `crates/eggserve-python/Cargo.lock`, and
`fuzz/Cargo.lock` resolve the newest versions their existing requirements
allow; every audit, deny, floor, MSRV, and test gate passes with no new
ignore; and the dependency review's verdict — with its explicit gate
interpretation — is recorded for the publication milestone that follows.

## 2. Why this milestone exists and what gates it

- The maintainer asked for a dependency review before the publication bump:
  *review our dependencies to see if any need to be updated (especially
  eggstack related ones). If none need updating, continue with the publication
  bump; otherwise, do not publish.*
- Milestone 343 left the release lane ready but published nothing; the
  `0.5.3` line is the next publication, and it should be published against a
  dependency set that has been reviewed rather than inherited by default.
- Milestones 340 and 341 own the two previous refreshes; no open milestone
  owns the lockfiles today, so this pass has no owner conflict.
- Read-only evidence exists (§3), gathered on 2026-12-09 from the three
  closures, the crates.io and OSV APIs, and the inverse dependency trees.
  Nothing has been modified.

## 3. Current implementation evidence (2026-12-09, read-only)

### 3.1 First-party ("eggstack") review — no update needed

Read live from the crates.io API on 2026-12-09:

| Crate | Local `[package] version` | Published (max) | Yanked | Intra-workspace requirement |
|---|---:|---:|---|---|
| `eggnet-tls` | `0.2.6` (workspace table) | `0.2.6` | no | — |
| `eggserve-primitives` | `0.2.4` | `0.2.4` | no | — |
| `eggserve-server` | `0.5.2` | `0.5.2` | no | `primitives ^0.2.4` |
| `eggserve-static` | `0.5.2` | `0.5.2` | no | `primitives ^0.2.4`, `server ^0.5.2` |
| `eggserve-h3` | `0.5.2` | `0.5.2` | no | `primitives ^0.2.4`, `server ^0.5.2`, `eggnet-tls ^0.2.6` |
| `eggserve-core` | `0.5.2` | `0.5.2` | no | `primitives ^0.2.4`, `server ^0.5.2`, `static ^0.5.2`, `eggnet-tls ^0.2.6`, `h3 ^0.5.2` (optional) |
| `eggserve-bin` | `0.2.4` | `0.2.4` | no | `primitives ^0.2.4`, `server ^0.5.2`, `static ^0.5.2`, `core ^0.5.2`, `h3 ^0.5.2` (optional), `eggnet-tls ^0.2.6` |

Every first-party crate's published version equals the version this tree
declares, no first-party release is yanked, and every intra-workspace
requirement states the required crate's own version. The two optional
`eggserve-h3` requirements are the Plan 343 (F7) floor, now guarded by
`scripts/check-crate-topology.py::check_plan343_h3_floor`.

**Verdict: no first-party dependency needs updating.**

### 3.2 Third-party review — four routine compatible updates are available

`cargo update --dry-run` on 2026-12-09 (workspace, wheel, fuzz):

| Closure | Packages | Compatible updates available |
|---|---:|---:|
| `Cargo.lock` (workspace) | 189 | 4 |
| `crates/eggserve-python/Cargo.lock` | 83 | 1 |
| `fuzz/Cargo.lock` | 57 | 1 |

| Package | Locked | Available | Requirement | Graph scope |
|---|---|---|---|---|
| `hyper-util` | `0.1.21` | `0.1.22` | `0.1` (caret) | **production** — direct dependency of `eggserve-core`, `eggserve-server`, `eggserve-static`, `eggserve-h3`, `eggserve-bin` |
| `rand` | `0.10.4` | `0.10.5` | `0.10` (caret) | dev (`proptest`) + optional `http3` (`quinn-proto`) |
| `cpufeatures` | `0.3.1` | `0.3.2` | `0.3` (caret) | dev (`proptest → chacha20`) + optional `http3` |
| `hybrid-array` | `0.4.15` | `0.4.16` | `0.4` (caret) | dev only (`tokio-tungstenite → tungstenite → sha1 → digest → crypto-common`) |

The wheel and fuzz closures move `hyper-util` only; their other packages are
already at the newest compatible release.

One package is behind its latest release but is **not actionable**:
`matchit 0.8.4` (available `0.8.6`) is parent-constrained by the `axum`
dev-dependency, exactly as Milestones 325 and 340 recorded. It must not be
promised here.

### 3.3 Policy pre-checks on the candidate set

- **No advisory is attached to either side.** An OSV query for each of the
  four packages, at the locked version and at the candidate version, returns
  no vulnerability. `cargo audit` is green on the current tree and must stay
  green after the refresh; no ignore is added.
- **MSRV 1.89 holds for every candidate.** The published `rust_version` of
  `hyper-util 0.1.22`, `cpufeatures 0.3.2`, `hybrid-array 0.4.16`, and
  `rand 0.10.5` is `1.85`, at or below the workspace's `1.89`.
- **The security floors are untouched.** The `rustls 0.23.46` caret floor,
  the Plan 320 QUIC/`rustix`/`tokio` floors, and the pinned audit/deny tool
  versions stay exactly as they are; this milestone edits no manifest.
- **No banned crate enters.** No candidate pulls `native-tls` or
  `openssl-sys`; `aws-lc-rs` stays dev-only through `rcgen`.
- **All four candidates were published on 2026-12-09**, the same day as this
  review. They are semver-compatible patch releases inside caret ranges, and
  §6 records the freshness risk and its mitigation.

### 3.4 The gate interpretation this milestone records

The maintainer's condition was: *if any dependency needs updating, do not
publish; if none does, continue with the publication bump.*

The review's verdict is that **no dependency needs updating for safety or
correctness**: there is no advisory, no yanked release, no floor drift, no
MSRV violation, no first-party skew, and no requirement that the current
lockfiles violate. The four available updates are routine upstream patch
releases, not requirements.

They are nevertheless taken in this milestone, for one reason: every affected
requirement is a caret range, so a consumer of the published crates resolves
`hyper-util 0.1.22` and the rest whether or not this tree's lockfiles move.
Refreshing keeps the **tested** closure equal to the **resolved** closure, so
the release evidence describes the artifacts consumers actually install. This
is the Plan 340/325 shape, repeated on the current tree.

## 4. Work packages

### WP-A — Workspace closure

Refresh `Cargo.lock` only, with plain `cargo update`. No `Cargo.toml`
edit, including the `[workspace.dependencies]` table and the `rustls` floor.

### WP-B — Wheel closure

Refresh `crates/eggserve-python/Cargo.lock` through its own manifest
(`--manifest-path`), because the crate is excluded from the workspace and
resolves independently.

### WP-C — Fuzz closure

Refresh `fuzz/Cargo.lock` through its own manifest.

### WP-D — Alignment, verification, and records

Confirm shared packages agree across the closures where the graphs overlap,
run the full gate sequence, update `docs/dependency-policy.md` with the new
resolved baseline, and record the delta, the review verdict, and the deferred
packages.

## 5. Verification

| Check | Command |
|---|---|
| Dry run recorded | `cargo update --dry-run` for each closure before applying |
| Lockfile integrity | `cargo metadata --locked` for the workspace, the wheel crate, and the fuzz crate |
| Supply chain | `bash scripts/check-supply-chain.sh` (pinned `cargo-audit 0.23.0` / `cargo-deny 0.21.0`) |
| Advisory floors | `python3 scripts/check-advisory-floors.py` |
| Topology | `python3 scripts/check-crate-topology.py` |
| Release preflight | `python3 scripts/check-python-release-metadata.py` |
| Routine gate | `./scripts/verify.sh fast` |
| Full gate | `./scripts/verify.sh full` |
| Package dry run | `bash scripts/verify-cargo-packages.sh --mode all` |

Acceptance: every command exits 0; `git diff --name-only` shows only the
three lockfiles plus the plan/record/policy documents; the floors are intact;
the shared packages align; the delta is recorded with before/after versions.

## 6. Risks and non-goals

- **Risk: the candidate set drifts.** crates.io publishes continuously, so
  §3.2 is a snapshot. Mitigation: regenerate the dry run at execution and
  record the set actually applied; never hand-edit a lockfile.
- **Risk: a same-day upstream release carries a fresh defect.** All four
  candidates were published on 2026-12-09. Mitigation: the refresh is
  validated by the full gate sequence and the routine CI lanes before the
  publication milestone starts, and the production exposure is limited to
  one patch release of `hyper-util`, which consumers resolve regardless.
- **Risk: a refreshed transitive raises MSRV or changes license.** The MSRV
  legs and `cargo deny` are the gates; a failure is a finding to record, not
  a reason to pin backwards silently.
- **Non-goal: breaking upgrades.** `pyo3 0.30`, `phf 0.14`, `rcgen 0.14`,
  and `tokio-tungstenite 0.30` were taken by Milestone 341 and are not
  revisited here.
- **Non-goal: tool pins.** The audit/deny pins stay at the Plan 325/338
  values.
- **Non-goal: product version changes.** No crate version moves; the
  `0.5.3`/`0.2.5`/`0.2.6`/wheel `0.5.3` line belongs to the publication
  milestone.
- **Non-goal: publication.** This milestone publishes nothing.

## 7. Rollback

Revert the lockfile commit. No manifest, source, or release state is
involved, so the rollback is a pure lockfile restore.
