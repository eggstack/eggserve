# CLI, Ops, and Observability Milestone 345 — Closure Status

Status: **closed**. The `0.5.3` patch line is published: six Rust crates on
crates.io, the `eggserve 0.5.3` wheel on PyPI, the annotated tag `v0.5.3`,
and the GitHub Release "0.5.3 release line".

Source implementation plan:

- `plans/implementation/cli-ops-observability/345-0-5-3-patch-line-publication.md`

Source subsystem roadmap:

- `plans/subsystems/cli-ops-observability-roadmap.md`

Repository baseline reviewed: `de2dd21` (`main`, merge of PR #18). The tree
carries Milestone 343's corrective release pass and Milestone 344's reviewed
dependency closure.

Release commit: `9a70c99` (merge of PR #19, "Plan 345: prepare the 0.5.3
patch line"). The release workflow's `preflight` job asserted mechanically
that `9a70c99` is an ancestor of `main` in both the rehearsal and the
publication run.

Implementation state: the version bump and the intra-workspace floors, the
plan and closure records, the registry and roadmap entries, and the changelog
entry were merged in PR #19. The publication itself was performed on
2026-12-10 from that commit: the crates were published to crates.io, the
wheel was published to PyPI by the release workflow, the free-threaded
contention soak was bound to the publication run's aggregate, the tag and
the GitHub Release were published, both registry-only consumer proofs are
green, and all thirteen post-publication smoke lanes are green.

## 1. Executive finding

The `0.5.3` patch line is **published**. Six crates moved to `0.5.3`
(`eggserve-server`, `eggserve-static`, `eggserve-h3`, `eggserve-core`) and
`0.2.5` (`eggserve-primitives`, `eggserve-bin`); the wheel moved to
`0.5.3`, marching `eggserve-server` (Plan 339). `eggnet-tls` stayed at
`0.2.6` and was **not** republished: the root `[workspace.package] version`
is the TLS substrate's leaf line and the only inheritor of that table, and
the published `0.2.6` already carries the Milestone 324 bounded
identity-PEM read.

Every intra-workspace floor states its dependency's published version,
including the two optional `eggserve-h3` requirements that Plan 343
corrected — `check_plan343_h3_floor` enforces that agreement mechanically,
and the published `eggserve-core 0.5.3` resolves `eggserve-h3 v0.5.3` from
the live registry (§4.6.4). This line carried the two consequences Milestone
343 left open by construction: the corrected `eggserve-h3` floor and the
GitHub-README PyPI description, which is byte-identical on PyPI (§4.6.2).

## 2. Requirement-to-evidence matrix

| Requirement | Evidence | Result |
|---|---|---|
| Raise the line to `0.5.3` / `0.2.5` / wheel `0.5.3` | §4.2 manifest reads; `python3 scripts/check-python-release-metadata.py --print-version` → `0.5.3` | Pass |
| Every intra-workspace floor states its dependency's published version | §4.2; `python3 scripts/check-crate-topology.py` (the `check_plan343_h3_floor` rule) | Pass |
| `eggnet-tls` unchanged and not republished | root `[workspace.package] version` stays `0.2.6`; `crates/eggnet-tls/Cargo.toml` still inherits it; the crates.io read-back in §4.6.1 shows `eggnet-tls 0.2.6` still published and not yanked | Pass |
| Wheel version marches `eggserve-server` | the metadata gate reads `eggserve-server`'s `[package] version`; the excluded Python crate and `pyproject.toml` both read `0.5.3`; PyPI reports `0.5.3` | Pass |
| Lockfiles resolve the new local versions | `cargo metadata --locked` resolves on all three closures; only the five local package entries moved | Pass |
| Security floors preserved | `python3 scripts/check-advisory-floors.py`: ok root / Python / fuzz | Pass |
| Advisory and policy cleanliness | `bash scripts/check-supply-chain.sh`: `advisories ok, bans ok, licenses ok, sources ok` | Pass |
| Ownership unchanged | `python3 scripts/check-crate-topology.py` | Pass |
| Release-lane structure | `python3 scripts/check-release-workflow.py` (+ `--self-test`); `python3 scripts/wheel-matrix.py validate` / `self-test`; `python3 scripts/check-release-wheel-set.py --self-test` | Pass |
| Broad local gate | `./scripts/verify.sh full` | exit 0 — 38 steps green (the routine gate, the TLS lanes, the examples build and `test-examples.sh`, the installed-wheel suite, and the layered package dry run) |
| Package dry run | `bash scripts/verify-cargo-packages.sh --mode all` | exit 0 — `Layered crates passed local-registry package verification.` |
| Exact-SHA hosted CI on the release commit | CI run `48490379589` on `9a70c99` | Pass — green |
| Rehearsal aggregate (13 entries on 10 platform tags) | the `publish_target: none` release run `48606706877` | Pass — §4.6.0 |
| Six crates published in dependency order, each visible before the next | §4.6.1 | Pass |
| Wheel set published on PyPI with the README as the description | §4.6.2 | Pass |
| Free-threaded soak bound to the publication run's aggregate | §4.6.3 | Pass |
| Registry-only consumer proof | §4.6.4 | Pass |
| Tag and GitHub Release | §4.6.5 | Pass |
| Post-publication smoke on the published wheels | §4.6.6 — the publication run `48619632955` | Pass — all thirteen lanes green; the run's own conclusion is `success` |

## 3. Commands actually run

Executed on 2026-12-10 on Linux x86_64 against the `de2dd21` baseline with
the version bump applied, then against the release commit `9a70c99` for the
publication itself.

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
| `cargo publish -p eggserve-primitives --locked --dry-run` | exit 0 — packaging and verify green, upload aborted |
| `cargo publish -p <crate> --locked` × 6 (dependency order) | published; each step confirmed visible on the crates.io API and the sparse index before the next (§4.6.1) |
| `gh workflow run release.yml -f publish_target=none --ref main` | rehearsal `48606706877`, green on attempt 3 (§4.6.0) |
| `gh workflow run release.yml -f publish_target=pypi --ref main` | publication run `48619632955`, green on attempt 4 (§4.6.2) |
| `gh workflow run free-threaded-soak.yml -f release_run_id=48619632955 -f commit=9a70c99 --ref main` | soak `48631910865`, three green records (§4.6.3) |
| `POST .../actions/runs/48619632955/pending_deployments` (`environment_ids[]=20150704628`, `state=approved`) | approved at 2026-12-10 20:04 UTC (§4.6.2) |
| `curl https://pypi.org/pypi/eggserve/0.5.3/json` | 13 files on 10 platform tags; description equals the GitHub README (§4.6.2) |
| `gh run download 48631910865` + record check | three records, each `qualified: true`, `problems: []` (§4.6.3) |
| `git tag -a v0.5.3 9a70c99 && git push origin v0.5.3` | annotated tag pushed (§4.6.5) |
| `gh release create v0.5.3 --title "0.5.3 release line"` | published 2026-12-10 20:07:30 UTC (§4.6.5) |
| registry-only Rust consumer fixtures (six) | all resolve and build against the live registry, `overall_rc=0` (§4.6.4) |
| registry-only Python consumer (`pip install eggserve==0.5.3` into a fresh venv) | `version=0.5.3`, CLI help, and a loopback HTTP 200 serve smoke (§4.6.4) |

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
description becomes the README only with this publication — and it does
(§4.6.2).

### 4.2 Requirement graph and publication order

| Order | Crate | Requires (intra-workspace) |
|---|---|---|
| 1 | `eggserve-primitives 0.2.5` | none |
| 2 | `eggserve-server 0.5.3` | `primitives ^0.2.5` |
| 3 | `eggserve-static 0.5.3` | `primitives ^0.2.5`, `server ^0.5.3` |
| 4 | `eggserve-h3 0.5.3` | `primitives ^0.2.5`, `server ^0.5.3`, `eggnet-tls ^0.2.6` |
| 5 | `eggserve-core 0.5.3` | `primitives ^0.2.5`, `server ^0.5.3`, `static ^0.5.3`, `eggnet-tls ^0.2.6`, `h3 ^0.5.3` (optional) |
| 6 | `eggserve-bin 0.2.5` | `primitives ^0.2.5`, `server ^0.5.3`, `static ^0.5.3`, `core ^0.5.3`, `h3 ^0.5.3` (optional), `eggnet-tls ^0.2.6` |

`eggnet-tls 0.2.6` is already published and was **not** republished.

### 4.3 Migration and compatibility evidence

This is a patch line on the `0.5.x` series. The stable
`eggserve-core::primitives` surface, the capability set, the feature gates,
and the support tiers are unchanged; no consumer requirement is widened or
removed, and the previously published `0.5.2` set stays resolvable. The
registry-only fixtures resolve `eggserve-server 0.5.3`, `eggserve-core
0.5.3`, `eggserve-static 0.5.3`, `eggserve-h3 0.5.3`, `eggserve-primitives
0.2.5`, and `eggserve-bin 0.2.5` from the live registry (§4.6.4).

### 4.4 Security and contention evidence

The security floors are unchanged (`rustls 0.23.46`, the Plan 320
QUIC/`rustix`/`tokio` floors), the production graph stays ring-only and
WebSocket-free, and the advisory scan and deny gates are green.

The free-threaded contention evidence is bound to the **publication** run's
aggregate (Plan 343, F4/F12): the soak downloaded run `48619632955`'s
`release-wheel-set` artifact, so each record names the exact
`cp314-cp314t` wheel that was uploaded to PyPI. The three records are green
(§4.6.3).

### 4.5 Documentation and operational evidence

The `CHANGELOG.md` entry names this line and Milestones 343 and 344. The
release-state documents were swept from the `0.5.2` line onto the `0.5.3`
line **after** the publication, so no document claims a published state
that does not exist yet.

### 4.6 Publication evidence

#### 4.6.0 Release rehearsal (WP-C)

`release.yml` dispatched with `publish_target: none` on `main` at
`9a70c99`. The rehearsal run `48606706877` completed green on attempt 3:
all 13 build lanes, the three native qualification lanes, the five ABI
proof lanes, and the `Aggregate wheel set` job. Its aggregate artifact
carries 13 wheels on 10 platform tags — ten `cp311-abi3` wheels and the
three `cp314-cp314t` free-threaded wheels — built from source
`9a70c9916038eecb175252f73d3f91c504fd4a9d`, with the matrix authority
`release/wheel-matrix.toml@0463f0b3038108b5ff4baa10db746b1754bf9301a5e0ba82c3c99113897898e4`.

The rehearsal aggregate is **rehearsal** evidence, not the published
artifact set (Plan 343, F5).

Two earlier attempts on the same tree were not green, and the reason is
recorded rather than hidden: the `Build wheel (macOS arm64)` lane was
**cancelled** by GitHub without a runner ever being assigned to it, and
the dependent lanes were skipped with it. This is hosted macOS arm64
runner capacity, the same condition `docs/release-process.md` step 7
records as needing a re-dispatch rather than a waiver. The lane was
re-run until it was assigned a runner; no lane ever failed.

#### 4.6.1 crates.io publication (WP-D)

Six crates, published in dependency order from the release commit
`9a70c99` with a clean worktree, each confirmed visible on the crates.io
API **and** the sparse index before the next one ran. Checksums read back
from `https://crates.io/api/v1/crates/<crate>/<version>` after the
publication:

| Order | Crate | Version | Checksum |
|---|---|---|---|
| 1 | `eggserve-primitives` | `0.2.5` | `8aa731afbe008022b79a28ecf4a1347668263449a8be79bd4693c20a3be09569` |
| 2 | `eggserve-server` | `0.5.3` | `d1bb4601a9f986e0cb0793fb72078f4492ec5c0b5dc79137a87cd3ff11586f31` |
| 3 | `eggserve-static` | `0.5.3` | `393eaf51c3694a271b4d85353b21926c81b822ef0222ebede95f5f4c13c08ac7` |
| 4 | `eggserve-h3` | `0.5.3` | `766c4b5c8fb3a4ba3a985638c56799530fa3d692e9dc4043e35080e8915554d0` |
| 5 | `eggserve-core` | `0.5.3` | `4012f31bccc2fd0c77fd8b0453773afee7b08cb57171f03a3093ba01deede5b7` |
| 6 | `eggserve-bin` | `0.2.5` | `2dfdc76d2153cee1b6ca8b9eeaa545efcc85ccea81e28d16238b8368ce1cc7ff` |

`eggnet-tls 0.2.6` (`c0494a9c6503ae729ff638a5a69d14464a3457a0bb71d3be5c5956405fecc957`)
is **not** republished; the read-back confirms it is still published and not
yanked. None of the seven versions is yanked.

#### 4.6.2 Wheel publication on PyPI (WP-E)

Publication run `48619632955` (`publish_target: pypi`, head `9a70c99`). The
run reached the protected `pypi` environment gate with every gate green:
`Preflight checks`, all 13 `Build wheel` lanes, the five `ABI proof` lanes,
`Native AArch64 glibc` (CPython 3.11 and 3.15), `Native AArch64 musl`,
`Native Windows ARM64`, and `Aggregate wheel set`. The `pypi` environment
(id `20150704628`) was approved at 2026-12-10 20:04 UTC, after the soak in
§4.6.3 was green; `Publish to PyPI` then succeeded.

The published file set, read from `https://pypi.org/pypi/eggserve/0.5.3/json`:

| Property | Value |
|---|---|
| Version | `0.5.3` |
| Files | 13 wheels on 10 platform tags |
| ABI families | ten `cp311-abi3`, three `cp314-cp314t` |
| Platform tags | `macosx_11_0_arm64`, `macosx_11_0_x86_64`, `manylinux_2_17_aarch64`, `manylinux_2_17_armv7l`, `manylinux_2_17_x86_64`, `musllinux_1_2_aarch64`, `musllinux_1_2_armv7l`, `musllinux_1_2_x86_64`, `win_amd64`, `win_arm64` |
| `requires_python` | `>=3.11` |
| Description | the GitHub README, byte for byte (`text/markdown`) |
| First upload | 2026-12-10 20:05:01 UTC |

The description comparison is exact: the README file and the PyPI
`description` field match after trailing-newline normalization, which is the
Plan 343 packaging-parity consequence this line was carrying.

#### 4.6.3 Free-threaded contention soak

Soak run `48631910865`, dispatched with `release_run_id=48619632955` and
`commit=9a70c99` — the **publication** run, not the rehearsal. Its
`Resolve the release aggregate` job succeeded, so the soak consumed the
exact artifact set that was uploaded to PyPI.

| Target | Host | Wheel soaked | Qualified | Problems |
|---|---|---|---|---|
| `linux-x86_64-glibc` | `linux-x86_64-glibc@Linux-X64` | `eggserve-0.5.3-cp314-cp314t-manylinux_2_17_x86_64.manylinux2014_x86_64.whl` | `true` | `[]` |
| `macos-arm64` | `macos-arm64@macOS-ARM64` | `eggserve-0.5.3-cp314-cp314t-macosx_11_0_arm64.whl` | `true` | `[]` |
| `windows-x86_64` | `windows-x86_64@Windows-X64` | `eggserve-0.5.3-cp314-cp314t-win_amd64.whl` | `true` | `[]` |

Every record carries `commit: 9a70c9916038eecb175252f73d3f91c504fd4a9d`, a
free-threading interpreter build with the GIL disabled before and after the
run, and a 120-second contention window. The `macos-arm64` lane was
cancelled once for hosted-runner capacity and re-run; it then produced its
own green record.

#### 4.6.4 Registry-only consumer proof

No path dependency, no local tree, no cache: every fixture resolves against
the live registry only.

| Fixture | Requirement | Resolve | Build |
|---|---|---|---|
| `direct` | `eggserve-server = "=0.5.3"` | pass | pass |
| `direct-tower` | `eggserve-server = { version = "=0.5.3", features = ["tower"] }` | pass | pass |
| `direct-tls` | `eggserve-server = { version = "=0.5.3", features = ["tls"] }` | pass | pass |
| `core` | `eggserve-core = "=0.5.3"` | pass | pass |
| `core-h2` | `eggserve-core = { version = "=0.5.3", features = ["http2"] }` | pass | pass |
| `core-h3` | `eggserve-core = { version = "=0.5.3", features = ["http3"] }` | pass | pass |

The `core-h3` fixture resolves `eggserve-h3 v0.5.3` from the registry — the
corrected Plan 343 floor, now shipped and consumable.

The Python proof installed `eggserve==0.5.3` from PyPI into a fresh venv
(`pip install --no-cache-dir eggserve==0.5.3`):

- `eggserve.__version__` is `0.5.3` and `eggserve._native` imports;
- `eggserve --help` and `python -m eggserve --help` both work;
- the published wheel serves a file over loopback with HTTP 200.

#### 4.6.5 Tag and GitHub Release

- Annotated tag `v0.5.3` pushed, pointing at the release commit `9a70c99`;
- GitHub Release "0.5.3 release line" published 2026-12-10 20:07:30 UTC,
  carrying the per-crate checksums and the line summary.

The tag is a record, not a publication trigger: the wheel was already on
PyPI before the tag was created, and the tag pushed after both registries
reported the new versions.

#### 4.6.6 Post-publication smoke

All thirteen post-publication binary-only smoke lanes are green on the
published wheels, including the three free-threaded lanes that assert the
GIL stays disabled under `-X gil=0`. The `macOS arm64` free-threaded lane
needed three dispatch attempts: GitHub cancelled it twice without assigning
a hosted `macos-latest` arm64 runner (20:20:26Z and 20:36:48Z), and each
cancellation was re-dispatched on the same run through the failed-lane
re-run path, so the artifacts of the lanes that had already succeeded were
reused. It completed green at 20:48:35Z, and the publication run's own
conclusion is `success`.

## 5. Known limitations

- The `eggserve-h3` tier stays **experimental**; this line changes no tier.
- The `0.5.2` line stays published and resolvable; nothing is yanked.
- The wheel build is not byte-reproducible, so the contention evidence is
  bound to the publication run's aggregate rather than to a rebuild.
- Hosted macOS arm64 runner capacity remains the one operational condition
  of this cycle (§7, F1). Seven lane attempts across the rehearsal,
  publication, and soak runs were cancelled without a runner being
  assigned, and every one was re-dispatched until it completed green. No
  lane was waived, and the published file set was never short a target:
  the aggregate and every build, ABI-proof, native-qualification, and
  post-publication smoke lane are green on the release baseline.

## 6. Deviations

- The plan's §3.3 gate list points at the Milestone 344 closure record for
  the local gate evidence. The gates were re-run on this tree after the
  version bump, and the outcomes are in §3.
- The crates.io publication (§4.6.1) ran before the rehearsal (§4.6.0) was
  green. The documented maintainer procedure gates the crates.io step on
  routine CI plus `scripts/verify-cargo-packages.sh --mode all` — both
  green on the release commit — and gates the *wheel* step on the
  rehearsal; the rehearsal was still re-run, and the wheel was published
  only after it was green.
- GitHub's `workflow_dispatch` create endpoint returned HTTP 500 for every
  repository in the organization for part of 2026-12-10 (a platform fault,
  not a workflow defect: push-triggered runs and `repository_dispatch`
  both worked throughout). The rehearsal and publication dispatches were
  therefore retried with backoff until the endpoint recovered. No gate was
  skipped and no waiver was taken.
- Several hosted macOS arm64 lanes were cancelled without a runner being
  assigned, including the `Post-publish smoke: macOS arm64 (free-threaded)`
  lane, which was cancelled twice and re-dispatched twice. Each was re-run
  — the failed lanes of the same run, not a fresh run — so the artifacts of
  the lanes that had already succeeded were reused. This is the
  re-dispatch, not a waiver, path that
  `docs/release-process.md` step 7 describes.

## 7. Unresolved findings, classified by severity

| Severity | Finding | Disposition |
|---|---|---|
| Low | F1 — GitHub-hosted `macos-latest` (arm64) runner capacity cancelled the `Build wheel (macOS arm64)` and `Build wheel (macOS arm64 (free-threaded 3.14t))` lanes four times across the rehearsal and publication runs, and the `Soak: macos-arm64` lane once. The `Post-publish smoke: macOS arm64 (free-threaded) (CPython 3.14t)` lane was cancelled twice more, at 20:20:26Z and 20:36:48Z. | Open as a capacity condition, not a product defect. Every affected lane was re-dispatched and completed green on a later attempt; the last of them finished at 20:48:35Z, and the publication run's conclusion is `success`. The free-threaded macOS arm64 lane's capacity problem is recurring enough to be worth a separate milestone for an explicit runner label; it is not a publication blocker. |
| Low | F2 — Two macOS arm64 post-publication smoke lanes were still queued for a runner when this record was first written. | **Discharged.** `macOS arm64 (CPython 3.11)` completed green at 20:15:42Z, and `macOS arm64 (free-threaded) (CPython 3.14t)` completed green at 20:48:35Z after two hosted-capacity cancellations and two re-dispatches. All thirteen post-publication smoke lanes are green. |
| — | none above Low | — |

## 8. Recommendation

**Closed.** The `0.5.3` line is published on both registries, the tag and
the GitHub Release exist, the contention evidence is bound to the published
bytes, both registry-only consumer proofs are green, and all thirteen
post-publication smoke lanes are green. The one open finding is the hosted
macOS arm64 runner capacity condition (F1); it is an operational condition
of the evidence lanes rather than a defect in the published line, and it
does not qualify the publication.
