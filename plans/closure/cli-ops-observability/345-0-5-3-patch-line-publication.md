# CLI, Ops, and Observability Milestone 345 — Closure Status

Status: active — the publication has **not** been performed yet. This record
carries the pre-publication evidence; the publication sections (§4.6) are
completed when the registries report the new versions.

Source implementation plan:

- `plans/implementation/cli-ops-observability/345-0-5-3-patch-line-publication.md`

Source subsystem roadmap:

- `plans/subsystems/cli-ops-observability-roadmap.md`

Repository baseline reviewed: `de2dd21` (`main`, merge of PR #18). The tree
carries Milestone 343's corrective release pass and Milestone 344's reviewed
dependency closure.

Implementation state: the version bump and the intra-workspace floors, the
plan and closure records, the registry and roadmap entries, and the changelog
entry. Nothing is published, tagged, or released yet.

## 1. Executive finding

The `0.5.3` patch line is prepared. Six crates move to `0.5.3`
(`eggserve-server`, `eggserve-static`, `eggserve-h3`, `eggserve-core`) and
`0.2.5` (`eggserve-primitives`, `eggserve-bin`); the wheel moves to
`0.5.3`, marching `eggserve-server` (Plan 339). `eggnet-tls` stays at
`0.2.6` and is **not** republished: the root `[workspace.package] version`
is the TLS substrate's leaf line and the only inheritor of that table, and
the published `0.2.6` already carries the Milestone 324 bounded
identity-PEM read.

Every intra-workspace floor states its dependency's published version,
including the two optional `eggserve-h3` requirements that Plan 343
corrected — `check_plan343_h3_floor` enforces that agreement mechanically.
This line also carries the two consequences Milestone 343 left open by
construction: the corrected `eggserve-h3` floor and the GitHub-README PyPI
description. Published crate versions and published PyPI file metadata are
immutable, so only a new publication can deliver them.

## 2. Requirement-to-evidence matrix

| Requirement | Evidence | Result |
|---|---|---|
| Raise the line to `0.5.3` / `0.2.5` / wheel `0.5.3` | §4.2 manifest reads; `python3 scripts/check-python-release-metadata.py --print-version` → `0.5.3` | Pass |
| Every intra-workspace floor states its dependency's published version | §4.2; `python3 scripts/check-crate-topology.py` (the `check_plan343_h3_floor` rule) | Pass |
| `eggnet-tls` unchanged and not republished | root `[workspace.package] version` stays `0.2.6`; `crates/eggnet-tls/Cargo.toml` still inherits it | Pass |
| Wheel version marches `eggserve-server` | the metadata gate reads `eggserve-server`'s `[package] version`; the excluded Python crate and `pyproject.toml` both read `0.5.3` | Pass |
| Lockfiles resolve the new local versions | `cargo metadata --locked` resolves on all three closures; only the five local package entries moved | Pass |
| Security floors preserved | `python3 scripts/check-advisory-floors.py`: ok root / Python / fuzz | Pass |
| Advisory and policy cleanliness | `bash scripts/check-supply-chain.sh`: `advisories ok, bans ok, licenses ok, sources ok` | Pass |
| Ownership unchanged | `python3 scripts/check-crate-topology.py` | Pass |
| Release-lane structure | `python3 scripts/check-release-workflow.py` (+ `--self-test`); `python3 scripts/wheel-matrix.py validate` / `self-test`; `python3 scripts/check-release-wheel-set.py --self-test` | Pass |
| Broad local gate | `./scripts/verify.sh full` | exit 0 — 38 steps green (the routine gate, the TLS lanes, the examples build and `test-examples.sh`, the installed-wheel suite, and the layered package dry run) |
| Package dry run | `bash scripts/verify-cargo-packages.sh --mode all` | exit 0 — `Layered crates passed local-registry package verification.` |
| Exact-SHA hosted CI on the release commit | the CI run on the release commit | NOT YET RUN — the release commit is not yet merged |
| Rehearsal aggregate (13 entries on 10 platform tags) | the `publish_target: none` release run | NOT YET RUN |
| Six crates published in dependency order, each visible before the next | §4.6.1 | NOT YET RUN |
| Wheel set published on PyPI with the README as the description | §4.6.2 | NOT YET RUN |
| Free-threaded soak bound to the publication run's aggregate | §4.6.3 | NOT YET RUN |
| Registry-only consumer proof | §4.6.4 | NOT YET RUN |
| Tag and GitHub Release | §4.6.5 | NOT YET RUN |

## 3. Commands actually run

Executed on 2026-12-10 on Linux x86_64 against the `de2dd21` baseline with
the version bump applied.

| Command | Outcome |
|---|---|
| `cargo metadata --format-version 1` (root, wheel, fuzz) | lockfiles refreshed for the new local versions; no third-party package moved |
| `cargo metadata --locked` (all three) | resolve |
| `python3 scripts/check-python-release-metadata.py` | `Release preflight passed (version: 0.5.3)` |
| `python3 scripts/check-python-release-metadata.py --print-version` | `0.5.3` |
| `python3 scripts/check-crate-topology.py` | pass |
| `python3 scripts/check-advisory-floors.py` | ok root / Python / fuzz |
| `bash scripts/check-supply-chain.sh` | `advisories ok, bans ok, licenses ok, sources ok` |
| `python3 scripts/wheel-matrix.py validate` / `self-test` | pass |
| `python3 scripts/check-release-wheel-set.py --self-test` | pass |
| `python3 scripts/check-release-workflow.py` (+ `--self-test`) | pass |
| `./scripts/verify.sh full` | exit 0 — 38 steps green |
| `bash scripts/verify-cargo-packages.sh --mode all` | exit 0 — `Layered crates passed local-registry package verification.` |

## 4. Evidence detail

### 4.1 Registry state at the baseline

| Registry | Crate / project | Published versions |
|---|---|---|
| crates.io | `eggnet-tls` | `0.2.6` — unchanged by this line |
| crates.io | `eggserve-core` / `eggserve-server` / `eggserve-h3` / `eggserve-static` | `0.5.2` |
| crates.io | `eggserve-primitives` / `eggserve-bin` | `0.2.4` |
| PyPI | `eggserve` | `0.1.0`, `0.2.0`, `0.2.4`, `0.2.5`, `0.5.2` |

The published PyPI `0.5.2` set carries thirteen wheels on ten platform tags
and its description is the 744-byte stub, not the GitHub README. The
description becomes the README only with this publication.

### 4.2 Requirement graph and publication order

| Order | Crate | Requires (intra-workspace) |
|---|---|---|
| 1 | `eggserve-primitives 0.2.5` | none |
| 2 | `eggserve-server 0.5.3` | `primitives ^0.2.5` |
| 3 | `eggserve-static 0.5.3` | `primitives ^0.2.5`, `server ^0.5.3` |
| 4 | `eggserve-h3 0.5.3` | `primitives ^0.2.5`, `server ^0.5.3`, `eggnet-tls ^0.2.6` |
| 5 | `eggserve-core 0.5.3` | `primitives ^0.2.5`, `server ^0.5.3`, `static ^0.5.3`, `eggnet-tls ^0.2.6`, `h3 ^0.5.3` (optional) |
| 6 | `eggserve-bin 0.2.5` | `primitives ^0.2.5`, `server ^0.5.3`, `static ^0.5.3`, `core ^0.5.3`, `h3 ^0.5.3` (optional), `eggnet-tls ^0.2.6` |

`eggnet-tls 0.2.6` is already published and is **not** republished.

### 4.3 Migration and compatibility evidence

This is a patch line on the `0.5.x` series. The stable
`eggserve-core::primitives` surface, the capability set, the feature gates,
and the support tiers are unchanged; no consumer requirement is widened or
removed, and the previously published `0.5.2` set stays resolvable.

### 4.4 Security and contention evidence

The security floors are unchanged (`rustls 0.23.46`, the Plan 320
QUIC/`rustix`/`tokio` floors), the production graph stays ring-only and
WebSocket-free, and the advisory scan and deny gates are green. The
free-threaded contention evidence is bound to the **publication** run's
aggregate (Plan 343, F4/F12) and is recorded in §4.6.3 when the publication
is performed.

### 4.5 Documentation and operational evidence

The `CHANGELOG.md` entry names this line and Milestones 343 and 344. The
release-state documents are swept from the `0.5.2` line onto the `0.5.3`
line **after** the publication, so no document claims a published state
that does not exist yet.

### 4.6 Publication evidence

Not yet run. This section is completed with the per-crate checksums, the
release run ids, the soak records, the post-publication smoke results, the
registry-only consumer proof, and the tag when the publication is
performed.

## 5. Known limitations

- The `eggserve-h3` tier stays **experimental**; this line changes no tier.
- The `0.5.2` line stays published and resolvable; nothing is yanked.
- The wheel build is not byte-reproducible, so the contention evidence is
  bound to the publication run's aggregate rather than to a rebuild.

## 6. Deviations

- The plan's §3.3 gate list points at the Milestone 344 closure record for
  the local gate evidence. The gates were re-run on this tree after the
  version bump, and the outcomes are in §3.

## 7. Unresolved findings, classified by severity

| Severity | Finding | Disposition |
|---|---|---|
| — | none at the baseline | — |

## 8. Recommendation

**Not closed yet.** The line is prepared and every local gate is green; the
publication itself is a manual maintainer operation with named
preconditions, and this record is completed when the registries report the
new versions.
