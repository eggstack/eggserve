# CLI, ops, and observability Milestone 340 — Compatible dependency refresh

Status: implemented (closure:
`plans/closure/cli-ops-observability/340-compatible-dependency-refresh.md`,
closed)

Recorded deviation: the refresh resolves `rustls 0.23.48`, which deprecates
`crypto::ring::default_provider()` and therefore breaks the `-D warnings`
clippy lane. The "lockfile-only" acceptance is met by the lockfile commit
alone; a second, independently revertable commit adds the scoped
`#[allow(deprecated)]` the deprecation requires. See closure §4.

Repository baseline: `feb32b0` (`main`, merge of PR #11), clean worktree. The
dependency state is unchanged by Milestone 339, which touched no lockfile
entry other than the excluded Python crate's own package version.

Source roadmap:

- `plans/subsystems/cli-ops-observability-roadmap.md` (Milestone 340)

Long-term requirements:

- `plans/000-long-term-specification.md` (dependency and verification policy;
  security floors; no broad dependencies)
- `plans/003-planning-process.md` §6 and §10 (required verification and
  planning review)

Applicable ADRs: none.

Primary class: infrastructure (distributed lockfile maintenance) with
invariant constraints (no manifest requirement change, no breaking upgrade,
MSRV 1.89, graph neutrality)

## 1. Objective

Move the three maintained lockfile closures to the newest semver-compatible
dependency set in one bounded pass, so the workspace, the wheel, and the fuzz
harness share current compatible versions — without changing a manifest
requirement, taking a breaking upgrade, or touching the product surface.

Bounded outcome: `Cargo.lock`, `crates/eggserve-python/Cargo.lock`, and
`fuzz/Cargo.lock` resolve the newest versions their existing requirements
allow; every audit, deny, floor, MSRV, and test gate passes with no new
ignore.

## 2. Why this milestone is ready

- Milestone 325 (hard, closed) established the three-lockfile refresh
  procedure, the shared-package alignment check, and the tool pins. This
  milestone repeats that shape on a newer tree.
- Milestone 338 (closed) refreshed `serde_json` and `pin-project-lite` for
  advisory reasons; it did not perform a general compatible refresh.
- No open milestone owns the lockfiles. Milestone 341 owns the four breaking
  upgrades and is deliberately separate.
- Read-only evidence exists (section 3), gathered with `cargo update
  --dry-run` on all three closures. Nothing has been modified.

## 3. Current implementation evidence (2026-12-09, read-only)

| Closure | Packages | Compatible updates available |
|---|---|---|
| `Cargo.lock` (workspace) | 189 | 26 |
| `crates/eggserve-python/Cargo.lock` | 83 | 8 |
| `fuzz/Cargo.lock` | 57 | 8 |

Direct dependencies behind within their declared range:

| Crate | Locked | Available | Requirement | Scope |
|---|---|---|---|---|
| `rustls` | 0.23.46 | 0.23.48 | `0.23.46` (caret floor) | production |
| `hyper` | 1.12.0 | 1.13.1 | `1` | production |
| `http` | 1.5.0 | 1.6.0 | `1` | production |
| `bytes` | 1.12.1 | 1.12.2 | `1` | production |
| `serde` | 1.0.229 | 1.0.230 | `1` | production |

Transitive packages the root dry run would move: `h2 0.4.20 → 0.4.21`,
`cc 1.11.2 → 1.13.0`, `find-msvc-tools 0.1.15 → 0.1.17`, `memchr 2.8.3 →
2.8.4`, `smallvec 1.16.5 → 1.16.6`, `zerocopy`/`zerocopy-derive 0.8.63 →
0.8.66`, `borsh`/`borsh-derive 1.8.1 → 1.9.0`, `toml_edit 0.25.19 → 0.25.21`,
`toml_parser 1.1.5 → 1.1.7`, `hashbrown 0.17.1 → 0.17.2`, `getrandom 0.4.3 →
0.4.4`, `r-efi 6.0.0 → 7.2.0`, `rand_pcg 0.10.2 → 0.10.3`, `regex-syntax
0.8.11 → 0.8.12`, `rustc-hash 2.1.3 → 2.1.4`, `signal-hook-registry 1.4.8 →
1.4.9`, `sync_wrapper 1.0.2 → 0.1.3`. The exact set must be regenerated at
execution: it drifts with upstream publication.

Two transitive packages are behind their latest release but are **not**
actionable in this milestone and must not be promised: `generic-array 0.14.7`
(available 0.14.9; reached through `tokio-tungstenite → tungstenite → sha1 →
digest → block-buffer`) and `matchit 0.8.4` (available 0.8.6; reached through
the `axum` dev-dependency). Both are constrained by their parents, and both
parents move only under Milestone 341 or an `axum` upgrade.

Requirement-blocked direct dependencies belong to Milestone 341 and are out
of scope here: `pyo3 0.29.2` (0.30.1), `phf 0.11` (0.14.0), `rcgen 0.13`
(0.14.12), `tokio-tungstenite 0.26` (0.30.0).

### 3.1 Policy pre-checks on the candidate set

- **MSRV 1.89 holds for every candidate.** Published `rust_version` values:
  `rustls 0.23.48` 1.71, `hyper 1.13.1` 1.63, `http 1.6.0` 1.57, `bytes
  1.12.2` 1.57, `serde 1.0.230` 1.71, `h2 0.4.21` 1.63, `cc 1.13.0` 1.65.
- **The `rustls` floor is satisfied.** The `0.23.46` caret floor admits
  0.23.48; `scripts/check-advisory-floors.py` must stay green and the floor
  must not be rolled back.
- **No banned crate enters.** No candidate pulls `native-tls` or
  `openssl-sys`; `aws-lc-rs` stays dev-only through `rcgen`.
- **No wildcard requirement is introduced.** This milestone changes no
  manifest at all, so `deny.toml`'s wildcard ban is untouched by
  construction.

## 4. Work packages

### WP-A — Workspace closure

Refresh `Cargo.lock` only. No `Cargo.toml` edit, including the
`[workspace.dependencies]` table and the `rustls` floor.

### WP-B — Wheel closure

Refresh `crates/eggserve-python/Cargo.lock` through its own manifest
(`--manifest-path`), because the crate is excluded from the workspace and has
an independent resolution. Its eight candidates are a subset of the root set
plus `signal-hook-registry`.

### WP-C — Fuzz closure

Refresh `fuzz/Cargo.lock` through its own manifest. It is a separate
workspace-less crate with its own lockfile.

### WP-D — Alignment, verification, and records

Confirm shared packages agree across the closures where the graphs overlap,
run the full gate sequence, and record the delta and the deferred upgrades.

## 5. Verification

| Check | Command |
|---|---|
| Dry run recorded | `cargo update --dry-run` for each closure before applying |
| Lockfile integrity | `cargo metadata --locked` for the workspace, the wheel crate, and the fuzz crate |
| Supply chain | `bash scripts/check-supply-chain.sh` (pinned `cargo-audit 0.23.0` / `cargo-deny 0.21.0`) |
| Advisory floors | `python3 scripts/check-advisory-floors.py` |
| Routine gate | `PYTHON=python3.14 ./scripts/verify.sh fast` |
| Full gate | `PYTHON=python3.14 ./scripts/verify.sh full` |
| Package dry run | `bash scripts/verify-cargo-packages.sh --mode all` |
| Topology | `python3 scripts/check-crate-topology.py` |
| MSRV | the `--workspace`, `http2`, and `http3` MSRV legs that `verify.sh fast` skips |

Acceptance: every command exits 0; no manifest requirement changed
(`git diff` shows only lockfiles); the deferred four are still at their
pre-milestone requirements; the delta is recorded with before/after versions.

## 6. Risks and non-goals

- **Risk: the candidate set drifts.** crates.io publishes continuously, so
  the section 3 set is a snapshot. Mitigation: regenerate the dry run at
  execution and record the set actually applied; never hand-edit a lockfile.
- **Risk: a refreshed transitive raises MSRV or changes license.** The MSRV
  legs and `cargo deny` are the gates; a failure is a finding to record, not
  a reason to pin backwards silently.
- **Risk: the three closures diverge on a shared package.** WP-D aligns them
  the way Plan 325 did; a divergence that cannot be reconciled is recorded
  rather than hidden.
- **Non-goal: breaking upgrades.** `pyo3 0.30`, `phf 0.14`, `rcgen 0.14`, and
  `tokio-tungstenite 0.30` are Milestone 341. Taking one here would break the
  "lockfile-only" property that makes this pass reviewable.
- **Non-goal: tool pins.** The audit/deny pins stay at the Plan 325/338
  values unless a pin is itself broken; refreshing them is a separate change.
- **Non-goal: product version changes.** No crate version moves; the
  `0.5.2`/`0.2.4`/`0.2.6`/wheel `0.5.2` line is Milestone 338/339 territory.

## 7. Rollback

Revert the lockfile commits. No manifest, source, or release state is
involved, so the rollback is a pure lockfile restore.
