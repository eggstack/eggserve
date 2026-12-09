# Closure — Plan 338 advisory remediation and patch-line release readiness

Status: conditionally closed — every local release gate is green; the remote
merged-commit evidence is the one named condition (see §8)

Implementation: `plans/implementation/cli-ops-observability/338-advisory-remediation-and-patch-line-release-readiness.md`

Source roadmap: `plans/subsystems/cli-ops-observability-roadmap.md` (Milestone 338)

## 1. What landed

- Root lockfile: `serde_json` `1.0.154` to `1.0.157` (fixes
  RUSTSEC-2026-0659, -0649, -0650), and `pin-project-lite` `0.2.17` to
  `0.2.19` (the `0.2.17` release is yanked).
- Python and fuzz lockfiles: `pin-project-lite` `0.2.17` to `0.2.19`.
  Neither closure contains `serde_json`.
- Patch-line version synchronization: `eggserve-server`/`eggserve-static`/
  `eggserve-h3`/`eggserve-core 0.5.2`, `eggserve-primitives`/`eggserve-bin
  0.2.4`, `eggnet-tls 0.2.6` (workspace table), wheel `0.2.6` in the
  excluded Python manifest and `pyproject.toml`.
- Every intra-workspace requirement floor raised to the new line
  (`^0.5.2` / `^0.2.4`), and the four `eggnet-tls` dependents now
  require `"0.2.6"` instead of `"0.2.0"`.
- Documentation reconciled to the published facts; a publication runbook was
  added to `docs/release-process.md`.
- Plan 305's closure record gained an additive correction block for its
  incorrect "content identical" characterization of the `eggnet-tls` gap.

No source, API, behavior, feature-gate, tier, or workflow change. Nothing was
published, tagged, or released.

## 2. Requirement to evidence matrix

| Requirement | Evidence |
|---|---|
| The three advisories no longer resolve | `cargo audit` 0.23.0: 189 root packages and 83 Python packages scanned, no vulnerabilities; only pre-existing `warning[duplicate]` notes |
| The yanked transitive is gone | `pin-project-lite 0.2.19` in all three lockfiles; no yanked warning in the audit output |
| No security floor rolled back | `scripts/check-advisory-floors.py`: `ok` for root, Python, and fuzz (quinn-proto 0.11.19, quinn-udp 0.5.16, rustix 1.1.6, tokio 1.54.1) |
| Dependency policy still passes | `cargo deny check`: `advisories ok, bans ok, licenses ok, sources ok` in both distributed closures |
| Version surfaces agree | `scripts/check-python-release-metadata.py`: `Release preflight passed (version: 0.2.6)`; `cargo metadata --locked` resolves |
| Ownership and topology unchanged | `scripts/check-crate-topology.py` passes |
| The tree is releasable | `verify-cargo-packages.sh --mode all`: layered crates passed local-registry package verification; Plan 276 direct/core registry consumers green |
| No regressions | `verify.sh fast` (31/31 steps) and `verify.sh full` (38/38 steps), zero failures |
| Publication claims are true | See §4 |

## 3. Commands actually run

All run on 2026-12-08 from `1ff261d` plus this change set, on Linux x86_64.

| Command | Outcome |
|---|---|
| `cargo update -p serde_json` | `1.0.154` to `1.0.157` |
| `cargo update -p pin-project-lite` (root, Python, fuzz) | `0.2.17` to `0.2.19` in all three |
| `cargo update --workspace` (all three closures) | workspace members move to the new line |
| `bash scripts/install-cargo-tools.sh` | `cargo-audit 0.23.0`, `cargo-deny 0.21.0` (the CI pins) |
| `bash scripts/check-supply-chain.sh` | exit 0 with the pinned tools |
| `python3 scripts/check-crate-topology.py` | pass |
| `python3 scripts/check-python-release-metadata.py` | pass, version 0.2.6 |
| `cargo metadata --locked` | resolves |
| `PYTHON=python3.14 ./scripts/verify.sh fast` | exit 0, 31/31 steps |
| `PYTHON=python3.14 ./scripts/verify.sh full` | exit 0, 38/38 steps (TLS lanes, examples, installed-wheel suite, layered package dry-run) |

`verify.sh full` ran with `python3.14 3.14.10` and `maturin 1.14.1`;
no gate was skipped for missing prerequisites.

## 4. Publication-state corrections

The readiness review found three documentation defects, each now corrected:

| Claim before | Registry reality |
|---|---|
| `eggnet-tls 0.2.5` published | crates.io `max_version = 0.2.0`, one version ever published |
| the `eggnet-tls` local/published gap is "version-string drift; content identical" (Plan 305 closure §10) | the published `0.2.0` contains no `MAX_IDENTITY_PEM_BYTES`; it predates the Plan 324 bounded identity-PEM read, and the sources differ by 215 diff lines |
| wheel `0.2.5` ships the Stable free-threaded family | PyPI `eggserve 0.2.5` holds 10 `cp311-abi3` files and no `cp314t` file |

Corrected in `docs/release-contract.md`, `docs/release-process.md`,
`docs/dependency-policy.md`, `CHANGELOG.md`, `AGENTS.md`, the
`eggserve-dev` skill, seven `architecture/` pages, the Plan 305 closure
correction block, and the registry and roadmap.

## 5. Version matrix after this milestone

| Surface | Version |
|---|---|
| `eggserve-server`, `eggserve-static`, `eggserve-h3`, `eggserve-core` | `0.5.2` |
| `eggserve-primitives`, `eggserve-bin` | `0.2.4` |
| `eggnet-tls` (root `[workspace.package]`) | `0.2.6` |
| `eggserve-python` crate, `pyproject.toml`, wheel | `0.2.6` |

Published at the time of this record: `server`/`h3`/`core 0.5.0`,
`static 0.5.1`, `primitives`/`bin 0.2.3`, `eggnet-tls 0.2.0`,
wheel `0.2.5`.

## 6. Deviations

The first draft of work package B followed the Milestone 319 precedent and
left the other caret requirements at `^0.5.0` / `^0.2.3`, on the theory
that they already accept the new leaves. `scripts/check-crate-topology.py`
rejected that: it requires `eggserve-core`'s requirement on its server
authority to equal `^<core version>`. Every intra-workspace floor was
raised instead. The plan records the deviation in §7 WP-B.

No other deviation. No advisory was ignored, no `[patch]` or git source was
added, and no lockfile was hand-edited.

## 7. Security and contention evidence

The remediation closes three advisories in the dev closure and one yanked
transitive across all three closures. The floors that already guarded
`rustls`, `quinn-proto`, `quinn-udp`, `rustix`, and `tokio` are unchanged and
still pass their offline guard. The new `eggnet-tls = "0.2.6"` floor makes
the Plan 324 identity-PEM bound resolvable rather than a local edit, and makes
`cargo publish` fail closed until `0.2.6` exists.

No runtime code changed, so no contention or cancellation evidence applies.

## 8. Residuals and named condition

| Finding | Severity | Status |
|---|---|---|
| `platform-compile (macos-latest)` failed in runs 48154312058 and 48154196966 with "The job was not acquired by Runner of type hosted even after multiple attempts" | informational | GitHub-hosted capacity, not a compile or product defect. The Windows leg and the workspace compile were green in the same runs. No workflow change was made; a later run re-exercises it |
| The remote `supply-chain` job and the daily Advisory scan are still red on `main` until this change merges | release condition | The local run with the CI pins is green; the merged-commit run is the condition that closes this record |
| `eggnet-tls 0.2.6` and the other new versions are not published | by design | Release-ready only, per the maintainer decision of 2026-12-08. The ordered publication commands are in `docs/release-process.md` |

## 9. Recommendation

**Conditionally closed.** The implementation, the advisory remediation, the
version synchronization, the documentation correction, and every local release
gate are complete and green, including the pinned-tool supply-chain run and the
layered package dry-run. The condition is the merged-commit remote evidence
named in §8: `supply-chain` green on the merge SHA and a green scheduled
Advisory scan. Nothing in this milestone publishes, tags, or releases.

## 10. Correction — wheel version superseded (Plan 339, 2026-12-08)

This record is not rewritten. Two of its statements are superseded, and the
correction is additive:

1. **The wheel version is no longer `0.2.6`.** Every table and paragraph here
   that records wheel `0.2.6` (§3, §4, §5, §6) states what Milestone 338
   implemented. Milestone 339 then made the PyPI version march
   `eggserve-server`, so the pending wheel is **`0.5.2`** and
   `crates/eggserve-python/Cargo.toml` plus `pyproject.toml` carry it. Nothing
   was ever published at `0.2.6`, so no published artifact is renumbered: the
   next PyPI publication moves `0.2.5` → `0.5.2`.
2. **The gate's version authority changed.** §5 and §6 report
   `check-python-release-metadata.py` passing at `0.2.6`. It still passes, now
   at `0.5.2`, because §B2 no longer reads the root
   `[workspace.package] version` — that value is `eggnet-tls`'s leaf line, and
   the only crate that inherits it. The gate reads `eggserve-server`'s
   `[package] version` and exposes it through `--print-version`, which is now
   the release workflow's single version source instead of a root-manifest
   grep.

Everything else in this record stands: the advisory remediation, the
`eggnet-tls = "0.2.6"` floor, the leaf crate versions, the publication runbook,
and the named condition in §8. See
`plans/closure/python-facade/339-pypi-version-marches-server.md`.

## 11. Discharge — the named condition of §8 (Plan 342, 2026-12-09)

This record is not rewritten. Its Status line and §8's table still read
"conditionally closed"; the condition named there is discharged by the
merged-commit remote evidence below, and the discharge is additive.

| Half of the condition | Evidence | Result |
|---|---|---|
| `supply-chain` green on the merge SHA | CI run `48313363393` on `be51293` (the merge of PR #14, on merged `main`): `rust`, `supply-chain`, `python`, `python-free-threaded`, `platform-compile (windows-latest)`, and `platform-compile (macos-latest)` all `success` | met |
| A green Advisory scan against merged `main` | Advisory scan run `48313414585` on `be51293`, event `workflow_dispatch` — `success` | met, as a dispatch substitute |

**The scheduled scan had never run against merged `main`.** The two latest
`schedule` runs (`48119875147`, `47888569625`) failed against the
pre-merge `main` `e6843eb`, and the only green scan before this was a
`workflow_dispatch` on the Milestone 338 branch commit `b7469bd`. Plan
342's work package B accepts a `workflow_dispatch` of
`.github/workflows/advisory-scan.yml` on merged `main` as a substitute and
records it as such: the workflow runs the same pinned audit/deny gates over
both distributed lockfiles on either event.

**What the discharge covers.** PR #11 (Milestone 338) merged as `ea66793`,
and CI run `48306481493` on that SHA is `success`. Milestones 339–341
then changed the tree, and the merge of PR #14 (`be51293`) carried those
changes plus Plan 342's registration and its changelog corrections. Both
merged SHAs are green on the `supply-chain` job and on the Advisory scan,
so the condition named in §8 and restated in §9 is discharged.

**What it does not cover.** This discharge is evidence only. It publishes
nothing, tags nothing, and releases nothing: the `0.5.2` patch line remains
unpublished, and Milestone 342 owns that publication.
