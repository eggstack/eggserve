# CLI, ops, and observability Milestone 349 — eggnet-tls 0.2.7 and 0.5.4 patch-line publication

Status: implemented (closure:
`plans/closure/cli-ops-observability/349-0-5-4-patch-line-publication.md`,
closed).

Repository baseline: `1f5b34d` (`main`, merge of PR #26). The tree carries
the strict TLS reload correction, the experimental strict hybrid transport
adapters, the opt-in static eepsite origin, and the reviewed 0.5.3
dependency closure.

Source roadmap:

- `plans/subsystems/cli-ops-observability-roadmap.md` (Milestone 349)

Long-term requirements:

- `plans/000-long-term-specification.md` (release discipline; no broad
  dependencies; security floors)
- `plans/003-planning-process.md` §2.4 (implementation-plan contents), §2.5
  (closure-record contents — a publication milestone requires registry-only
  consumer proof and exact-SHA hosted CI), §4 (dependency classes)

Applicable ADRs: none.

Primary class: infrastructure (release publication).

## 1. Objective

Publish the corrected neutral leaf `eggnet-tls 0.2.7`, then publish the
maintainer-selected `0.5.4` product patch line — six Rust crates on
crates.io and the `eggserve` wheel on PyPI — and close the release record
with registry-only consumer proof.

| Artifact | Selected | Most recently published at selection |
|---|---|---|
| `eggnet-tls` | `0.2.7` — **published 2026-12-29** | `0.2.6` |
| `eggserve-server`, `eggserve-static`, `eggserve-h3`, `eggserve-core` | `0.5.4` — **published 2026-12-30** | `0.5.3` |
| `eggserve-primitives`, `eggserve-bin` | `0.2.6` — **published 2026-12-30** | `0.2.5` |
| wheel `eggserve` | `0.5.4` — **published 2026-12-30** | `0.5.3` (13 files on 10 platform tags) |

Facts that constrain the sequence:

- **The leaf publishes first.** The 0.2.7 source changes the strict reload
  return contract and adds additive strict hybrid APIs. Every product crate
  requires `^0.2.7`, so the leaf must already be visible on crates.io before
  the product crates can be published.
- **The wheel version marches `eggserve-server`** (Plan 339): the wheel is
  `0.5.4`, and the excluded Python crate's `Cargo.toml` and
  `pyproject.toml` move with it. The root `[workspace.package] version`
  stays `0.2.7` as the leaf line.
- **The line carries Plans 346–348**: the opt-in static eepsite profile,
  the experimental strict hybrid TCP/H3 adapters, and the strict reload
  result fix. Ordinary TLS, CLI, and Python defaults are unchanged; H3
  remains experimental.
- **This is a patch line.** The stable `eggserve-core::primitives` surface
  is source-compatible; no public capability, feature-gate, or support-tier
  change is included.

## 2. Registry reality after publication (2026-12-30)

Read live from the crates.io and PyPI APIs:

| Registry | Crate / project | Published versions |
|---|---|---|
| crates.io | `eggnet-tls` | `0.2.0`, `0.2.6`, `0.2.7` |
| crates.io | `eggserve-core` / `eggserve-server` / `eggserve-h3` / `eggserve-static` | `0.5.3`, `0.5.4` |
| crates.io | `eggserve-primitives` / `eggserve-bin` | `0.2.5`, `0.2.6` |
| PyPI | `eggserve` | `0.1.0`, `0.2.0`, `0.2.4`, `0.2.5`, `0.5.2`, `0.5.3`, `0.5.4` |

The new product versions `0.5.4` / `0.2.6` and the PyPI `0.5.4` release
were confirmed unused before the bump and are now published.

## 3. Publication order

| Order | Crate | Requires (intra-workspace) |
|---|---|---|
| 1 | `eggnet-tls 0.2.7` | none — **published 2026-12-29T22:23:49Z** |
| 2 | `eggserve-primitives 0.2.6` | none |
| 3 | `eggserve-server 0.5.4` | `primitives ^0.2.6` |
| 4 | `eggserve-static 0.5.4` | `primitives ^0.2.6`, `server ^0.5.4` |
| 5 | `eggserve-h3 0.5.4` | `primitives ^0.2.6`, `server ^0.5.4`, `eggnet-tls ^0.2.7` |
| 6 | `eggserve-core 0.5.4` | `primitives ^0.2.6`, `server ^0.5.4`, `static ^0.5.4`, `eggnet-tls ^0.2.7`, `h3 ^0.5.4` (optional) |
| 7 | `eggserve-bin 0.2.6` | `primitives ^0.2.6`, `server ^0.5.4`, `static ^0.5.4`, `core ^0.5.4`, `h3 ^0.5.4` (optional), `eggnet-tls ^0.2.7` |

Each step is confirmed visible on the crates.io API and sparse index before
the next one runs. `eggnet-tls` was published first with checksum
`c85f4412835948f2cbead10e8934f59a358d653dc64461e98c012b6cb3e42ac6`.

## 4. Leaf publication evidence (WP-A, completed)

- Merged PR #26 at `1f5b34d`; its head `adab78c` passed all four hosted
  workflows (CI, shared PQC qualification, strict transport qualification,
  and the exact package rehearsal).
- Local default and `pqc` tests: 13 lean and 16 all-feature tests pass;
  warning-denied rustdoc builds in both feature sets.
- `cargo package --locked -p eggnet-tls` produced
  `eggnet-tls-0.2.7.crate` with local SHA-256
  `c85f4412835948f2cbead10e8934f59a358d653dc64461e98c012b6cb3e42ac6`,
  matching the crates.io checksum.
- Registry-only consumer proofs (lean and `pqc`) compile at stable and at
  MSRV 1.89 against the published `0.2.7` crate.

## 5. Invariants that cannot regress

- Safe defaults stay loopback bind, path confinement, no symlinks, no
  dotfiles, no directory listing.
- Static/path/filesystem authority stays in `eggserve-static`, the H1
  runtime in `eggserve-server`, the QUIC dependency set behind
  `eggserve-h3`.
- The production dependency graph stays ring-only and WebSocket-free. The
  `rustls` `0.23.46` caret floor is never rolled back.
- The three maintained lockfiles change only the first-party package
  versions; every third-party identity and checksum stays unchanged.
- The wheel keeps `#[pymodule(gil_used = false)]`, `abi3-py311`, and the
  two declared ABI families (`cp311-abi3`, `cp314-cp314t`).
- The public Rust API does not change; `0.5.4` is a patch line.
- Publication stays manual and gated: no tag or merge publishes.

## 6. Work packages

### WP-A — Publish `eggnet-tls 0.2.7` (completed)

Review and merge PR #26, verify the corrected source, confirm the version is
unused, package, publish, confirm registry visibility and checksum, and run
registry-only lean/PQC consumer proofs.

### WP-B — Version bump, lockfiles, and metadata review (completed)

Raise `eggserve-server`/`eggserve-static`/`eggserve-h3`/`eggserve-core`
to `0.5.4`, `eggserve-primitives`/`eggserve-bin` to `0.2.6`, the excluded
Python crate and `pyproject.toml` to `0.5.4`, and every intra-workspace
requirement to the published floor (`eggnet-tls ^0.2.7`, `primitives
^0.2.6`, `server/static/h3/core ^0.5.4`, `bin ^0.2.6`). Update only the
first-party entries in all three maintained lockfiles. Review every crate's
crates.io metadata (description, license, repository, homepage, readme,
keywords, categories, MSRV, package include list, docs.rs features) and mark
the excluded Python crate `publish = false`. Add the `0.5.4` changelog
entry and record the milestone in the registry and roadmap.

### WP-C — Full release gates (completed)

Run the complete local pre-release suite: metadata sync and self-tests,
wheel-matrix validate/self-test, release-wheel-set self-test,
release-workflow structure guard and self-test, crate topology, advisory
floors, supply-chain audit/deny for both lockfiles, `./scripts/verify.sh
full`, and `bash scripts/verify-cargo-packages.sh --mode all`. Commit and
merge the release metadata branch; require exact-SHA hosted CI green on the
release commit.

### WP-D — Release rehearsal and crates.io publication (completed)

Dispatch `release.yml` with `publish_target: none` on the release commit
and require the aggregate to report 13 entries on 10 platform tags. Then
publish the six product crates in dependency order with registry visibility
confirmed between steps, recording each checksum. `eggnet-tls 0.2.7` is
already published and is not republished.

### WP-E — PyPI publication (completed)

Dispatch `release.yml` with `publish_target: pypi` on the release commit.
Wait for the aggregate to report the 13 required entries, run the
free-threaded contention soak against the **publication run's** aggregate,
approve the protected `pypi` environment only after the aggregate and the
three soak records are green, confirm publication succeeds, and review the
post-publication smoke lanes (including the three GIL-free assertions).

### WP-F — Tag, consumer proof, documentation sweep, closure (completed)

After both registries report the new versions: create and push the
annotated tag `v0.5.4`, create the GitHub Release, run the registry-only
consumer fixtures (direct, direct+Tower, direct+TLS, core, core+H2,
core+H3, plus a fresh-venv wheel install), update the publication-state
documents, close Milestones 347/348/349, and record all evidence in the
closure record.

## 7. Verification commands

```sh
python3 scripts/check-python-release-metadata.py
python3 scripts/check-python-release-metadata.py --self-test
python3 scripts/check-crate-topology.py
python3 scripts/check-advisory-floors.py
python3 scripts/wheel-matrix.py validate
python3 scripts/wheel-matrix.py self-test
python3 scripts/check-release-wheel-set.py --self-test
python3 scripts/check-release-workflow.py
python3 scripts/check-release-workflow.py --self-test
bash scripts/install-cargo-tools.sh
bash scripts/check-supply-chain.sh
bash scripts/verify-cargo-packages.sh --mode all
./scripts/verify.sh full
```

## 8. Acceptance and stop conditions

Acceptance:

- `eggnet-tls 0.2.7` is visible on crates.io with the recorded checksum and
  registry-only lean/PQC consumers build at stable and MSRV.
- Every product crate in §3 is visible on crates.io at its published version
  with recorded checksums.
- The wheel set on PyPI is thirteen files on ten platform tags at `0.5.4`,
  with the GitHub README as the description.
- The three free-threaded soak records are green and name the publication
  run's wheel bytes.
- Registry-only consumer fixtures resolve the published set.
- Tag `v0.5.4` and the GitHub Release exist.
- The closure record carries the requirement-to-evidence matrix, exact
  commands and outcomes, and any unresolved findings.

Stop conditions:

- Any routine gate fails on the release baseline: stop before publishing.
- The rehearsal aggregate is not 13 entries on 10 platform tags: stop.
- The soak is not green, or its records do not name the publication run:
  stop before approving the `pypi` environment.
- A crates.io publication fails: stop; do not publish a dependent whose
  dependency is not visible.
- Any crate version, floor, or published description drifts from this plan:
  stop and record a finding.

## 9. Closure evidence required

Per `plans/003-planning-process.md` §2.5: implementation commits and PRs, a
requirement-to-evidence matrix, exact commands and outcomes, compatibility
evidence, security and contention evidence, documentation and operational
evidence, known limitations, unresolved findings by severity, and the
recommendation. Registry-only consumer proof and exact-SHA hosted CI are
required for publication.
