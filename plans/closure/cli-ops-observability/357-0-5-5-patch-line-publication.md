# CLI, Ops, and Observability Milestone 357 — Closure Status

Status: **closed**. The independent `eggnet-sign 0.1.0` leaf, the
`eggnet-tls 0.2.8` leaf, and the `0.5.5` product patch line are published:
six product Rust crates on crates.io, the `eggserve 0.5.5` wheel on PyPI with
13 files on 10 platform tags, the annotated tag `v0.5.5`, and the GitHub
Release "0.5.5 release line".

Source implementation plan:

- `plans/implementation/cli-ops-observability/357-0-5-5-patch-line-publication.md`

Source subsystem roadmap:

- `plans/subsystems/cli-ops-observability-roadmap.md` (Milestone 357)

Repository baseline reviewed: `6540a71f40016ded304cb2ccb10775beaddf2c56`
(`main`, merge of PR #35 `work/category5-core-tcp`). The tree carries Plans
352–356 and the reviewed 0.5.4 dependency closure.

Release commit: `6540a71f40016ded304cb2ccb10775beaddf2c56` (merge of PR #35).
The release workflow's `preflight` job asserted mechanically that `6540a71`
is an ancestor of `main` in both the rehearsal and the publication run.

Implementation state: the version bump and intra-workspace floors, the
lockfile updates, the leaf package work, the plan and registry entries, and
the pre-publication docs were merged in PR #35. The publication was performed
on 2027-01-02 from that commit. The post-publication documentation sweep is a
separate docs-only commit after both registries reported the new versions.

## 1. Executive finding

The `0.5.5` additive product patch line is **published**, and the two
independent leaves were published separately on the same day:
`eggnet-sign 0.1.0` first (no product dependency edge),
`eggnet-tls 0.2.8` next and before the product crates. Six product crates
moved on crates.io — `eggserve-server`, `eggserve-static`, `eggserve-h3`,
and `eggserve-core` to `0.5.5`, and `eggserve-primitives` and
`eggserve-bin` to `0.2.7` — and the wheel moved to `0.5.5`, marching
`eggserve-server` (Plan 339). Every product floor requires the published
`^0.2.8`.

The line carries Plan 352 (`ServerHandle::wait_passive`), Plan 355
(`TunnelCapability::close_after_denial`), Plan 353 (RFC 10024
P384MLKEM1024 / TLS_AES_256_GCM_SHA384 strict TLS 1.3 TCP constructors,
validated reload pinning, and the Rustls `0.23.49` floor), Plan 354 (the
initial independent `eggnet-sign 0.1.0` leaf), and Plan 356 (the stable
connection-overlap measurement gate). It is an additive patch line: no
feature-gate default, support-tier, or safe-default change; H3 remains
experimental and ordinary ring-backed TLS, CLI, and Python defaults are
unchanged.

All release gates passed: exact-SHA hosted CI on `6540a71`, the local layered
package gate, the release rehearsal, crates.io publication in dependency
order, the protected `pypi` publication after three green free-threaded soak
records bound to the publication run's aggregate, registry-only consumer
proofs, the tag and GitHub Release, and all thirteen post-publication smoke
lanes (two initially failed on a registry propagation race and passed on
rerun).

## 2. Requirement-to-evidence matrix

| Requirement | Evidence | Result |
|---|---|---|
| Review and merge PR #35 | merged `6540a71`; head `789d46e`; exact-SHA CI `53262470827`, shared PQC `53262470825`, strict transport `53262470911` green | Pass |
| `eggnet-sign 0.1.0` published independently | 2027-01-02T07:50:27.21741Z; checksum `8d0b2e5d…`; exact archive/VCS check; registry-only consumer at stable and MSRV 1.89; closure 354 | Pass |
| `eggnet-tls 0.2.8` unused, published first, source verified | crates.io API pre-check `unused`; published 2027-01-02T07:55:42.71292Z; checksum `f839a542…`; registry-only lean/PQC consumers at stable and MSRV 1.89 | Pass |
| Version bump to `0.5.5` / `0.2.7` / leaf `0.2.8` | manifest reads; `python3 scripts/check-python-release-metadata.py --print-version` → `0.5.5`; preflight passes | Pass |
| Intra-workspace floors match published versions | `python3 scripts/check-crate-topology.py` and self-test (104 checks); registry metadata `internal_deps` read-back | Pass |
| Lockfiles resolve with only the intended delta | `cargo metadata --locked` on all three manifests; delta `v0.5.4..6540a71` | Pass |
| crates.io metadata reviewed | description/license/repository/homepage/readme/keywords/categories/MSRV/include/docs.rs features checked; excluded Python crate marked `publish = false` | Pass |
| Release gates | §4 local gate table | Pass |
| Exact-SHA hosted CI on release commit | CI `53262470827` (6 success, 1 skipped `free-threaded-soak`), shared PQC `53262470825` (3/3), strict transport `53262470911` (3/3) | Pass |
| Rehearsal aggregate (13 entries on 10 platform tags) | release run `53262730422`; `check-release-wheel-set.py --version 0.5.5` all checks passed | Pass |
| Six product crates published in dependency order | §6.2 | Pass |
| Wheel set on PyPI at `0.5.5` with README description | §6.3 — 13 files on 10 platform tags; description matches README after trailing-newline normalization | Pass |
| Free-threaded soak bound to publication run's aggregate | §6.4 — run `53273075610`; three records `qualified: true`, `problems: []`, matching MANIFEST wheel digests | Pass |
| Post-publication smoke lanes | §6.7 — all thirteen lanes green after rerun; publication run conclusion `success` | Pass |
| Registry-only product consumer proofs | §6.5 — eight Rust fixtures and a fresh-venv `eggserve==0.5.5` smoke | Pass |
| Tag `v0.5.5` and GitHub Release | §6.6 — annotated tag at `6540a71`; Release "0.5.5 release line" published 2027-01-02T09:15:25Z | Pass |
| Documentation/publication-state sweep | §6.8 — version baseline, release state, architecture, planning records closed after publication | Pass |

## 3. Leaf publication records

`eggnet-sign 0.1.0` (independent leaf, no product dependency edge):

```text
crate:            eggnet-sign
version:          0.1.0
published_at:     2027-01-02T07:50:27.21741Z
checksum:         8d0b2e5db905b602ce863c9c15ffad6d0aac72391f4bb918443df04f31882194
features:         none
rust_version:     1.89
dependency:       aws-lc-rs =1.19.0 (default-features = false, non-fips, alloc)
```

`eggnet-tls 0.2.8` (neutral TLS leaf, published before the product train):

```text
crate:            eggnet-tls
version:          0.2.8
published_at:     2027-01-02T07:55:42.71292Z
checksum:         f839a542e6701248ff0bf378778b3eded7efb5962c75b44239cb4f214de8a34e
features:         default=[], http2=[], pqc=["rustls/aws_lc_rs"]
rust_version:     1.89
```

Local verification before publication:

- `bash scripts/verify-eggnet-sign-package.sh` on the clean release tree:
  exact archive contents (16 files), normalized manifest, registry lock
  identities and VCS source verified; packaged tests, warning-denied rustdoc,
  and an isolated consumer passed. Local cached archive SHA-256 was
  `371448e6f16b7d98319454d0d1e72f2aff1b769be869b646d220b505f90338f3`;
  the registry tarball differs only in archive metadata, and extracted source
  files are byte-identical to commit `6540a71`.
- `bash scripts/verify-cargo-packages.sh --mode all`: `Layered crates passed
  local-registry package verification.`
- Registry-only leaf consumer proofs: `/tmp/eggnet-sign-registry-proof` and
  `/tmp/eggnet-tls-registry-proof/{lean,pqc}` resolve from crates.io and build
  at stable and MSRV 1.89; the TLS proofs resolve `rustls 0.23.49`.
- Downloaded registry archives `eggnet-sign-0.1.0.crate` and
  `eggnet-tls-0.2.8.crate` were extracted and compared with commit
  `6540a71`: all source files match (only packaged `Cargo.lock`
  normalization differs), and their live crates.io checksums match the values
  above.

## 4. Local release gates

Executed before publication on the clean release commit `6540a71`, on Linux
x86_64:

| Gate | Outcome |
|---|---|
| `python3 scripts/verify-conformance-matrix.py` | pass |
| `python3 scripts/check-crate-topology.py` (`--self-test`: 104 checks) | pass |
| `python3 scripts/check-python-release-metadata.py` (`--print-version`: `0.5.5`; `--self-test`: 31 checks) | `Release preflight passed (version: 0.5.5)` |
| `python3 scripts/check-advisory-floors.py` | ok root / Python / fuzz |
| `python3 scripts/wheel-matrix.py validate` / `self-test` | valid: 13 required targets on 10 platform tags |
| `python3 scripts/check-release-wheel-set.py --self-test` | pass |
| `python3 scripts/check-release-workflow.py` / `--self-test` | pass |
| `cargo metadata --format-version 1 --locked` (root, Python, fuzz) | resolve with the intended lockfile delta |
| `bash scripts/install-cargo-tools.sh` | pinned `cargo-audit 0.23.0`, `cargo-deny 0.21.0` |
| `bash scripts/check-supply-chain.sh` | advisories ok, bans ok, licenses ok, sources ok (root, Python, fuzz) |
| `bash scripts/verify-eggnet-sign-package.sh` | exact package contents, manifest, lock identities, VCS, packaged tests/docs, and isolated consumer pass |
| `bash scripts/verify-cargo-packages.sh --mode all` | exit 0 — `Layered crates passed local-registry package verification.` |

`verify-eggnet-sign-package.sh` asserts a clean git status, so it ran before
the post-publication documentation commit.

## 5. Lockfile evidence

Delta `v0.5.4..6540a71`: the root and excluded Python lockfiles add
`eggnet-sign 0.1.0`, update the first-party version entries, and move
`rustls 0.23.48 → 0.23.49`; the fuzz lockfile moves only the product
versions. All three `cargo metadata --locked` checks pass. The declared
`rustls` `0.23.46` caret floor and MSRV 1.89 are unchanged.

## 6. Publication evidence

### 6.1 Exact-SHA hosted CI and release rehearsal

Exact-SHA hosted workflows on release commit
`6540a71f40016ded304cb2ccb10775beaddf2c56` (PR #35 merged into `main`):

- CI run `53262470827` — success (6 success, 1 skipped
  `free-threaded-soak`).
- Shared `eggnet-tls` PQC qualification run `53262470825` — success
  (3/3 native jobs).
- EggServe strict hybrid transport qualification run `53262470911` —
  success (3/3 native jobs).

Release rehearsal: `release.yml` dispatched with `publish_target: none`,
ref `main`, head `6540a71…` — run `53262730422`, conclusion `success`
(24 success, 3 skipped). The downloaded aggregate
(`/tmp/rehearsal-53262730422`) passed
`python3 scripts/check-release-wheel-set.py /tmp/rehearsal-53262730422 --version 0.5.5`:
13 wheels found, exact required target set, 10 platform tags, all checks
passed. Its MANIFEST records Source
`6540a71f40016ded304cb2ccb10775beaddf2c56`, Version `0.5.5`, and Matrix
authority
`release/wheel-matrix.toml@0463f0b3038108b5ff4baa10db746b1754bf9301a5e0ba82c3c99113897898e4`.
The rehearsal aggregate is rehearsal evidence, not the published artifact set.

### 6.2 crates.io publication

Eight versions were published on 2027-01-02 — the two independent leaves and
the six product crates. The product crates were published in dependency order
from release commit `6540a71` with a clean worktree, each confirmed visible on
the crates.io API **and** the sparse index before the next one ran; the leaf
versions were similarly confirmed before their dependents. Checksums and
creation times read back from
`https://crates.io/api/v1/crates/<crate>/<version>` after publication:

| Order | Crate | Version | Created (UTC) | Checksum |
|---|---|---|---|---|
| 0 | `eggnet-sign` | `0.1.0` | 2027-01-02T07:50:27.21741Z | `8d0b2e5db905b602ce863c9c15ffad6d0aac72391f4bb918443df04f31882194` |
| 1 | `eggnet-tls` | `0.2.8` | 2027-01-02T07:55:42.71292Z | `f839a542e6701248ff0bf378778b3eded7efb5962c75b44239cb4f214de8a34e` |
| 2 | `eggserve-primitives` | `0.2.7` | 2027-01-02T08:02:20.569599Z | `2e9a80333031e9857fa6d43ea8a2dfe053bbefb92804c4639a60bc0da90cac0d` |
| 3 | `eggserve-server` | `0.5.5` | 2027-01-02T08:02:26.710741Z | `dc653d179bf68e1f48cca1c59cb162edc0d8df6ba8478e3e5859dae914fe34e2` |
| 4 | `eggserve-static` | `0.5.5` | 2027-01-02T08:02:32.571723Z | `547b9941065cc62f75bd48952a521abc5889044a1b28e10e6389cd9d0bada4ef` |
| 5 | `eggserve-h3` | `0.5.5` | 2027-01-02T08:02:41.140636Z | `d4f87012a08140d59a0c303981eb15b5cb7da49455965b92d99493934a737073` |
| 6 | `eggserve-core` | `0.5.5` | 2027-01-02T08:02:48.114601Z | `da584a329931cbd51cd7be964a13cdac83ffcb1e63e57dfefc8fd28298aa78f5` |
| 7 | `eggserve-bin` | `0.2.7` | 2027-01-02T08:02:57.018554Z | `06a95b3bd1772f1a3b7ec55b1c1aa5267106ade059d76a71657ef8222960ca22` |

For every crate the API checksum equals the sparse-index checksum and the
published dependency floors match §3: `eggnet-tls ^0.2.8`,
`eggserve-primitives ^0.2.7`, `eggserve-server/static/h3/core ^0.5.5`, and
`eggserve-bin ^0.2.7`. The live read-back confirms all versions are published
and none is yanked. The `eggnet-sign 0.1.0` and `eggnet-tls 0.2.8` registry
archives extract to source identical to commit `6540a71` (apart from
packaged `Cargo.lock` normalization).

### 6.3 Wheel publication on PyPI

Publication run `53271812333` (`publish_target: pypi`, ref `main`, head
`6540a71…`, created 2027-01-02T08:23:38Z, updated 2027-01-02T08:59:01Z),
conclusion `success` on attempt 2 (38 jobs success; one skipped — `Publish to
TestPyPI`, because the TestPyPI trusted publisher remains unconfigured as
recorded in the registry).

Run sequence:

- `Preflight checks` succeeded and asserted `6540a71` is an ancestor of
  `main`.
- All thirteen build lanes, five ABI-proof lanes, `Native AArch64 glibc`,
  `Native AArch64 musl`, `Native Windows ARM64`, and `Aggregate wheel set`
  completed green.
- The first attempt's publication upload succeeded. Two post-publication smoke
  lanes failed on a registry propagation race; the run was rerun with
  `gh run rerun 53271812333 --failed` and attempt 2 completed green with all
  thirteen smoke lanes passing.

The publication aggregate (`release-wheel-set`, downloaded to
`/tmp/pub-53271812333`) passed
`python3 scripts/check-release-wheel-set.py /tmp/pub-53271812333 --version 0.5.5`:
13 wheels found, exact required target set, 10 platform tags, all checks
passed. Its MANIFEST records Source
`6540a71f40016ded304cb2ccb10775beaddf2c56`, Version `0.5.5`, and Matrix
authority
`release/wheel-matrix.toml@0463f0b3038108b5ff4baa10db746b1754bf9301a5e0ba82c3c99113897898e4`.

The `pypi` environment was approved only after the aggregate verification and
the three green soak records in §6.4.

The published file set, read from
`https://pypi.org/pypi/eggserve/0.5.5/json`:

| Property | Value |
|---|---|
| Version | `0.5.5` |
| Files | 13 wheels on 10 platform tags |
| ABI families | ten `cp311-abi3`, three `cp314-cp314t` |
| Platform tags | `macosx_11_0_arm64`, `macosx_11_0_x86_64`, `manylinux_2_17_aarch64`, `manylinux_2_17_armv7l`, `manylinux_2_17_x86_64`, `musllinux_1_2_aarch64`, `musllinux_1_2_armv7l`, `musllinux_1_2_x86_64`, `win_amd64`, `win_arm64` |
| `requires_python` | `>=3.11` |
| Description | the GitHub README byte for byte after trailing-newline normalization (description 6986 bytes with one added trailing newline; README 6985 bytes; sha256 `55f8e32e…` vs `6b5eae1b…`) |
| First upload | 2027-01-02T08:45:47.872977Z |
| Digest check | all 13 uploaded SHA-256 digests equal the publication MANIFEST digests |

### 6.4 Free-threaded contention soak

Soak run `53273075610`, dispatched with `release_run_id=53271812333` and
`commit=6540a71f40016ded304cb2ccb10775beaddf2c56` — the **publication** run,
not the rehearsal. All 4 jobs succeeded, so each record names the exact wheel
bytes uploaded to PyPI.

| Target | Host | Wheel soaked | Wheel SHA-256 | Qualified | Problems |
|---|---|---|---|---|---|
| `linux-x86_64-glibc` | `linux-x86_64-glibc@Linux-X64` | `eggserve-0.5.5-cp314-cp314t-manylinux_2_17_x86_64.manylinux2014_x86_64.whl` | `d2556841e0b75973fb7133cbcab3bc1ecc55bbf615a20a8349ea46a7b0ec2ff8` | `true` | `[]` |
| `macos-arm64` | `macos-arm64@macOS-ARM64` | `eggserve-0.5.5-cp314-cp314t-macosx_11_0_arm64.whl` | `05dd1dc5d45c2555a857c42e746e4f9b9e0e4ea3235f1bc35f85193d0e80712b` | `true` | `[]` |
| `windows-x86_64` | `windows-x86_64@Windows-X64` | `eggserve-0.5.5-cp314-cp314t-win_amd64.whl` | `c126637eaffc215d4edaa293f0544362aed5aafd273205846110f4dc7bb654e5` | `true` | `[]` |

Every record carries `commit: 6540a71f40016ded304cb2ccb10775beaddf2c56`, a
CPython 3.14.11 free-threading interpreter with the GIL disabled before and
after, a 120-second contention window, `problems: []`, and zero failed
requests or overload rejections. All three wheel digests equal the publication
MANIFEST digests.

### 6.5 Registry-only consumer proof

No path dependency, no local tree, no cache: every fixture in
`/tmp/eggserve-registry-proof-055` resolves against the live registry only,
and each ran `cargo generate-lockfile && cargo build --locked` with
registry-only lockfiles and exit 0.

| Fixture | Requirement | Resolved first-party packages | Build |
|---|---|---|---|
| `direct` | `eggserve-server = "=0.5.5"` | `server 0.5.5`, `primitives 0.2.7` | pass |
| `direct-tower` | `eggserve-server = { version = "=0.5.5", features = ["tower"] }` | `server 0.5.5`, `primitives 0.2.7` | pass |
| `direct-tls` | `eggserve-server = { version = "=0.5.5", features = ["tls"] }` | `server 0.5.5`, `primitives 0.2.7` | pass |
| `core` | `eggserve-core = "=0.5.5"` | `core 0.5.5`, `primitives 0.2.7`, `server 0.5.5`, `static 0.5.5` | pass |
| `core-h2` | `eggserve-core = { version = "=0.5.5", features = ["http2"] }` | above + `eggnet-tls 0.2.8` | pass |
| `core-h3` | `eggserve-core = { version = "=0.5.5", features = ["http3"] }` | above + `eggserve-h3 0.5.5` | pass |
| `core-pqc` | `eggserve-core = { version = "=0.5.5", features = ["tls-pqc"] }` | `core 0.5.5`, `primitives 0.2.7`, `server 0.5.5`, `static 0.5.5`, `eggnet-tls 0.2.8` | pass |
| `h3-pqc` | `eggserve-h3 = { version = "=0.5.5", features = ["pqc"] }` | `h3 0.5.5`, `primitives 0.2.7`, `server 0.5.5`, `eggnet-tls 0.2.8` | pass |

Separate leaf proofs: `/tmp/eggnet-sign-registry-proof` resolves
`eggnet-sign 0.1.0`; `/tmp/eggnet-tls-registry-proof/{lean,pqc}` resolves
`eggnet-tls 0.2.8` with `rustls 0.23.49`. Each builds at stable and MSRV
1.89.

Python proof: a fresh venv (`/tmp/eggserve-pypi-055-venv`) installed
`eggserve==0.5.5` from PyPI and reported version `0.5.5`;
`scripts/release_smoke.py` passed (`GET /smoke.txt => 200` with the exact
body) and `scripts/abi_smoke.py` passed.

### 6.6 Tag and GitHub Release

- Annotated tag `v0.5.5` created and pushed, pointing at release commit
  `6540a71f40016ded304cb2ccb10775beaddf2c56`; remote tag object
  `079382c44847eb00d65eb2c77184c20895f3b970`.
- GitHub Release "0.5.5 release line" published 2027-01-02T09:15:25Z
  (`https://github.com/eggstack/eggserve/releases/tag/v0.5.5`, target
  `main`), carrying the eight crate checksums, the wheel summary, the line
  notes, and the experimental/limitations notes.

The tag is a record, not a publication trigger: it was created after both
registries reported the new versions (crates.io 07:50–08:02Z, PyPI
08:45:47Z) and points at the release commit.

### 6.7 Post-publication smoke

The initial publication attempt had two failed post-publication smoke lanes on
a PyPI propagation race: `Linux armv7 glibc` and `macOS arm64
free-threaded`. The publication upload itself succeeded. Rerunning the failed
jobs in the same run (`gh run rerun 53271812333 --failed`) made all thirteen
smoke lanes green and the publication run attempt 2 completed with conclusion
`success` (38 success, 1 skipped TestPyPI). No lane was waived.

### 6.8 Documentation/publication-state sweep

The sweep was applied after both registries reported the new versions and
committed separately: `CHANGELOG.md` (`0.5.5 — published 2027-01-02`),
`AGENTS.md`, `.opencode/skills/eggserve-dev/SKILL.md`,
`docs/api-stability.md`, `docs/tls.md`, `docs/release-contract.md`,
`docs/release-process.md` (new 0.5.5 patch-line and updated leaf records),
`docs/dependency-policy.md`, `crates/eggnet-tls/README.md`,
`crates/eggnet-sign/README.md`, `architecture/overview.md`,
`architecture/crate-topology.md`, the `architecture/egg*.md` version
baselines, `plans/shared-eggnet-tls-pqc.md`, `plans/registry.md`,
`plans/subsystems/cli-ops-observability-roadmap.md`,
`plans/subsystems/tls-identity-roadmap.md`,
`plans/subsystems/direct-h1-runtime-roadmap.md`, the Plan 354
implementation record, the new Plan 357 implementation record, the Plan 354
closure, and this closure. The preserved Plan 348 records were restored after
the release commit. No live document describes `0.5.5`, `0.2.8`, or
`eggnet-sign 0.1.0` as pending.

## 7. Known limitations, deviations, and unresolved findings

### Known limitations

- The `eggserve-h3` tier stays **experimental**; this line changes no tier.
- The `0.5.4` line and earlier versions stay published and resolvable;
  nothing is yanked.
- The wheel build is not byte-reproducible, so the contention evidence is
  bound to the publication run's aggregate rather than to a rebuild.
- The immutable published `.crate` artifacts for `eggnet-sign 0.1.0` and
  `eggnet-tls 0.2.8` retain the pre-publication conditional README wording;
  the source READMEs now state publication, and published crate metadata cannot
  be edited in place.
- The local cached `eggnet-sign-0.1.0.crate` hash differs from the crates.io
  checksum because of archive metadata only; extracted source is identical.
- Plan 353's dedicated feature closure remains pending and Plans 352/355/356
  retain their pre-existing closing/active statuses as found; their changes
  shipped in published `0.5.5` and their publication evidence is in this
  record.
- TestPyPI remains unconfigured; the publication workflow's TestPyPI job is
  skipped.

### Deviations

None from the release procedure.

### Unresolved findings, classified by severity

| Severity | Finding | Disposition |
|---|---|---|
| Low | F1 — PyPI propagation race: two post-publication smoke lanes (`Linux armv7 glibc`, `macOS arm64 free-threaded`) failed on the initial upload's immediate smoke because the newly uploaded files were not yet visible from every CDN edge. | Discharged by rerun: `gh run rerun 53271812333 --failed` made all thirteen smoke lanes green; no code change, no waiver, publication run conclusion `success`. |
| Low | F2 — Immutable leaf artifacts retain pre-publication conditional README wording. | Operational documentation limitation; source READMEs updated post-publication. No product defect. |
| Info | F3 — Local cached `eggnet-sign-0.1.0.crate` archive metadata differs from the registry tarball. | Contents verified identical against commit `6540a71`; live crates.io checksum is the publication authority. |

## 8. Recommendation

**Closed.** The independent `eggnet-sign 0.1.0` and `eggnet-tls 0.2.8` leaves
and the `0.5.5` product patch line are published on both registries, the tag
and the GitHub Release exist, the contention evidence is bound to the
published wheel bytes, the registry-only consumer proofs are green, and all
thirteen post-publication smoke lanes are green after the propagation-race
rerun. The remaining findings are operational and documentation limitations;
none qualifies the published line.
