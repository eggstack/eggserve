# CLI, Ops, and Observability Milestone 349 — Closure Status

Status: **closed**. The `eggnet-tls 0.2.7` leaf and the `0.5.4` product patch
line are published: six product Rust crates on crates.io, the
`eggserve 0.5.4` wheel on PyPI with 13 files on 10 platform tags, the
annotated tag `v0.5.4`, and the GitHub Release "0.5.4 release line".

Source implementation plan:

- `plans/implementation/cli-ops-observability/349-0-5-4-patch-line-publication.md`

Source subsystem roadmap:

- `plans/subsystems/cli-ops-observability-roadmap.md`

Repository baseline reviewed: `1f5b34d` (`main`, merge of PR #26). The
tree carries Plan 346's static eepsite origin, Plan 347's experimental strict
hybrid transport adapters, Plan 348's strict reload result fix, and the
reviewed 0.5.3 dependency closure.

Release commit: `1c9e92a03302a151b4eae8a523f783fa8808f74e` (merge of PR #27,
`plan/349-0-5-4-patch-line-publication`). The release workflow's `preflight`
job asserted mechanically that `1c9e92a` is an ancestor of `main` in both the
rehearsal and the publication run.

Implementation state: the version bump and the intra-workspace floors, the
three lockfile updates, the plan and closure records, the registry and
roadmap entries, and the changelog entry were merged in PR #27. The
publication was performed on 2026-12-29 (`eggnet-tls 0.2.7`) and
2026-12-30 (the six product crates and the wheel) from that commit.

## 1. Executive finding

The `0.5.4` product patch line is **published** and the corrected
`eggnet-tls 0.2.7` leaf was published separately the previous day. Six
crates moved on crates.io — `eggserve-server`, `eggserve-static`,
`eggserve-h3`, and `eggserve-core` to `0.5.4`, and `eggserve-primitives` and
`eggserve-bin` to `0.2.6` — and the wheel moved to `0.5.4`, marching
`eggserve-server` (Plan 339). `eggnet-tls 0.2.7` was published on 2026-12-29
from the corrected PR #26 source and was **not** republished with the
product crates; every product floor requires the published `^0.2.7`.

Every intra-workspace floor states its dependency's published version, and
the three maintained lockfiles moved only the first-party package versions;
every third-party identity and checksum is unchanged. The line carries the
strict TLS reload result correction (Plan 348), the experimental opt-in
strict hybrid TCP/H3 adapters (Plan 347), and the opt-in static eepsite
origin (Plan 346). It is a patch line: no public API, capability,
feature-gate, or support-tier change; H3 remains experimental and ordinary
TLS, CLI, and Python defaults are unchanged.

All release gates passed: exact-SHA hosted CI on `1c9e92a`, the release
rehearsal, crates.io publication in dependency order, the protected `pypi`
publication after three green free-threaded soak records bound to the
publication run's aggregate, registry-only consumer proofs, the tag and
GitHub Release, and all thirteen post-publication smoke lanes.

## 2. Requirement-to-evidence matrix

| Requirement | Evidence | Result |
|---|---|---|
| Review and merge PR #26 | merged `1f5b34d`; head `adab78c` passed CI, shared PQC, strict transport, and package rehearsal; strict reload tests pass | Pass |
| `eggnet-tls 0.2.7` unused and published from corrected source | crates.io API pre-check `unused`; published 2026-12-29T22:23:49Z; checksum matches local package `c85f44…` | Pass |
| Registry-only leaf consumers (lean + `pqc`) | temp consumers resolve `=0.2.7` from crates.io; `cargo check --locked` green at stable and Rust 1.89 | Pass |
| Version bump to `0.5.4` / `0.2.6` / leaf `0.2.7` | manifest reads; `python3 scripts/check-python-release-metadata.py --print-version` → `0.5.4`; preflight passes | Pass |
| Intra-workspace floors match published versions | `python3 scripts/check-crate-topology.py` (including `check_plan343_h3_floor`; self-test 98 checks) | Pass |
| Lockfiles resolve with unchanged third-party graph | `cargo metadata --locked` on all three manifests; diff moves only first-party version lines | Pass |
| crates.io metadata reviewed | description/license/repository/homepage/readme/keywords/categories/MSRV/include/docs.rs features checked; excluded Python crate marked `publish = false` | Pass |
| Release gates | §4 local gate table | Pass |
| Exact-SHA hosted CI on release commit | CI `52638713581`, shared PQC `52638713155`, strict transport `52638713300` on `1c9e92a` | Pass |
| Rehearsal aggregate (13 entries on 10 platform tags) | release run `52642395444`; `check-release-wheel-set.py --version 0.5.4` all checks passed | Pass |
| Six product crates published in dependency order | §6.1 | Pass |
| Wheel set on PyPI at `0.5.4` with README description | §6.2 — 13 files on 10 platform tags; description matches README after trailing-newline normalization | Pass |
| Free-threaded soak bound to publication run's aggregate | §6.3 — run `52655601915`; three records `qualified: true`, `problems: []`, matching MANIFEST wheel digests | Pass |
| Post-publication smoke lanes | §6.6 — all thirteen lanes green; publication run conclusion `success` | Pass |
| Registry-only product consumer proofs | §6.4 — eight Rust fixtures and a fresh-venv `eggserve==0.5.4` install/serve smoke | Pass |
| Tag `v0.5.4` and GitHub Release | §6.5 — annotated tag at `1c9e92a`; Release "0.5.4 release line" published 2026-12-30T02:12:39Z | Pass |
| Documentation/publication-state sweep | §6.7 — version baseline, release state, architecture, planning records closed after publication | Pass |

## 3. Leaf publication record

```text
crate:            eggnet-tls
version:          0.2.7
published_at:     2026-12-29T22:23:49.910241Z
checksum:         c85f4412835948f2cbead10e8934f59a358d653dc64461e98c012b6cb3e42ac6
features:         default=[], http2=[], pqc=["rustls/aws_lc_rs"]
rust_version:     1.89
```

Local verification before publication:

- `cargo test -p eggnet-tls --locked` — 3 unit + 10 integration tests green.
- `cargo test -p eggnet-tls --features pqc --locked` — 3 unit + 10
  integration + 3 PQC tests green.
- `RUSTDOCFLAGS='-D warnings' cargo doc -p eggnet-tls --no-deps [--features pqc] --locked`
  — both green.
- `cargo package --locked -p eggnet-tls` — 10 files, sha256 `c85f44…`.

## 4. Local release gates

Executed on 2026-12-29 after the version bump and leaf doc-state
corrections, on Linux x86_64:

| Gate | Outcome |
|---|---|
| `python3 scripts/verify-conformance-matrix.py` | pass |
| `python3 scripts/check-crate-topology.py` (`--self-test`: 98 checks) | pass |
| `python3 scripts/check-python-release-metadata.py` (`--print-version`: `0.5.4`; `--self-test`: 31 checks) | `Release preflight passed (version: 0.5.4)` |
| `python3 scripts/check-advisory-floors.py` | ok root / Python / fuzz |
| `python3 scripts/wheel-matrix.py validate` / `self-test` | valid: 13 required targets on 10 platform tags |
| `python3 scripts/check-release-wheel-set.py --self-test` | pass |
| `python3 scripts/check-release-workflow.py` / `--self-test` | pass |
| `cargo metadata --format-version 1 --locked` (root, Python, fuzz) | resolve with unchanged third-party graph |
| `bash scripts/install-cargo-tools.sh` | pinned `cargo-audit 0.23.0`, `cargo-deny 0.21.0` |
| `bash scripts/check-supply-chain.sh` | `advisories ok, bans ok, licenses ok, sources ok` |
| `./scripts/verify.sh full` (first 37 steps) | pass in a private network namespace — see host-port note |
| `ALLOW_DIRTY=true bash scripts/verify-cargo-packages.sh --mode all` | exit 0 — `Layered crates passed local-registry package verification.` |

Host-port note: the first local `./scripts/verify.sh full` attempt failed
in `cargo test -p eggserve-core --no-default-features --features tower`:
`default_construction_uses_global_compat_path` binds the server default
`127.0.0.1:8000` and the host has an unrelated `granian` process on
`0.0.0.0:8000`. The unrelated process was not stopped. The full suite was
re-run unchanged as the normal user inside a private network namespace
(`sudo unshare -n`, loopback raised) so the test bound its own loopback:
all steps through `test-python-wheel.sh` passed, including the previously
blocked core test, the H2+TLS and H3+TLS lanes, the examples, the
installed-wheel suite, and every clippy/fmt/MSRV lane. The final
`verify-cargo-packages.sh` step needed crates.io access, which the
network namespace isolates, so it was run on the host and passed (exit 0).
No test was edited, skipped, or waived; hosted CI runs the same suite on a
clean runner without the port collision.

## 5. Lockfile evidence

Only the first-party package entries moved:
`Cargo.lock` (6 entries), `crates/eggserve-python/Cargo.lock` (6 entries),
`fuzz/Cargo.lock` (4 entries). All three `cargo metadata --locked` checks
pass.

## 6. Publication evidence

### 6.1 Exact-SHA hosted CI and release rehearsal

Exact-SHA hosted workflows on release commit
`1c9e92a03302a151b4eae8a523f783fa8808f74e` (PR #27 merged into `main`):

- CI run `52638713581` — success (the macOS `platform-compile` lane was
  cancelled once for hosted capacity; rerun passed).
- Shared `eggnet-tls` PQC qualification run `52638713155` — success (macOS
  lane queued/cancelled for hosted capacity; rerun passed).
- EggServe strict hybrid transport qualification run `52638713300` —
  success.

Release rehearsal: `release.yml` dispatched with `publish_target: none`,
ref `main`, head `1c9e92a…`, created 2026-12-30T00:04:43Z — run
`52642395444`, conclusion `success`. The macOS arm64 build lanes were
cancelled twice by hosted capacity and re-run in the same run; all thirteen
build lanes, five ABI-proof lanes, the three native qualification lanes,
and the aggregate completed green. The downloaded aggregate
(`/tmp/rehearsal-52642395444`) passed
`python3 scripts/check-release-wheel-set.py /tmp/rehearsal-52642395444 --version 0.5.4`:
13 wheels found, exact required target set, 10 platform tags, all checks
passed. Its MANIFEST records Source
`1c9e92a03302a151b4eae8a523f783fa8808f74e`, Version `0.5.4`, and Matrix
authority
`release/wheel-matrix.toml@0463f0b3038108b5ff4baa10db746b1754bf9301a5e0ba82c3c99113897898e4`.
The rehearsal aggregate is rehearsal evidence, not the published artifact
set.

### 6.2 crates.io publication

Six product crates were published in dependency order from the release
commit `1c9e92a` with a clean worktree, each confirmed visible on the
crates.io API **and** the sparse index before the next one ran. Checksums
and creation times read back from
`https://crates.io/api/v1/crates/<crate>/<version>` after publication:

| Order | Crate | Version | Created (UTC) | Checksum |
|---|---|---|---|---|
| 1 | `eggserve-primitives` | `0.2.6` | 2026-12-30T00:10:25.41784Z | `dece49a3aa9d0d31293ef8cfad9383479e4443797e804cb24f25948c7a36384d` |
| 2 | `eggserve-server` | `0.5.4` | 2026-12-30T00:10:47.897233Z | `cdab9456549ee6115cdaf336a89f0269d76b31d15f0e4db594426a805fd9d70e` |
| 3 | `eggserve-static` | `0.5.4` | 2026-12-30T00:11:01.001437Z | `f0b07c9566d1bfbcfb9a91492ff10f2368595adee6a6289b08744bf910de3f51` |
| 4 | `eggserve-h3` | `0.5.4` | 2026-12-30T00:11:17.343311Z | `4482c486493f7d609138bf9f77cb7c1ab95d2aa1e655802d15b270a23a9f51ca` |
| 5 | `eggserve-core` | `0.5.4` | 2026-12-30T00:11:30.337748Z | `93176b82ea9a2d385a23995bb5480d119368423328929735a0cc1f850a8a59ca` |
| 6 | `eggserve-bin` | `0.2.6` | 2026-12-30T00:11:45.259313Z | `90286bff87755f05261230334f8ee477939802dcb16ce1481c56e8c23b0e563f` |

For every crate the API checksum equals the sparse-index checksum and the
published dependency floors match the plan's §3 order. `eggnet-tls 0.2.7`
(`c85f4412835948f2cbead10e8934f59a358d653dc64461e98c012b6cb3e42ac6`,
2026-12-29T22:23:49.910241Z) was **not** republished; its live read-back
confirms it is still published and not yanked. None of the seven versions is
yanked.

### 6.3 Wheel publication on PyPI

Publication run `52649401549` (`publish_target: pypi`, ref `main`, head
`1c9e92a…`, created 2026-12-30T00:51:11Z), conclusion `success` (38 jobs
success; one skipped — `Publish to TestPyPI`, because the TestPyPI trusted
publisher remains unconfigured as recorded in the registry).

Run sequence:

- `Preflight checks` succeeded.
- `Build wheel (Linux AArch64 (glibc))` failed at ~00:57Z on a transient
  infrastructure error pulling `ghcr.io/rust-cross/manylinux2014-cross:aarch64`
  (`httpReadSeeker: failed open: … connection reset by peer`); the failed
  lane was re-run in the same run and succeeded at 01:14:23Z.
- `Build wheel (macOS arm64)` was cancelled once by hosted capacity at
  01:12:13Z without a runner; re-run in the same run, it succeeded at
  01:29:59Z.
- All thirteen build lanes, five ABI-proof lanes, `Native AArch64 glibc`
  (CPython 3.11 and 3.15), `Native AArch64 musl`, `Native Windows ARM64`,
  and `Aggregate wheel set` completed green.

The publication aggregate (`release-wheel-set`, downloaded to
`/tmp/pub-52649401549`) passed
`python3 scripts/check-release-wheel-set.py /tmp/pub-52649401549 --version 0.5.4`:
13 wheels found, exact required target set, 10 platform tags, all checks
passed. Its MANIFEST records Source
`1c9e92a03302a151b4eae8a523f783fa8808f74e`, Version `0.5.4`, and Matrix
authority
`release/wheel-matrix.toml@0463f0b3038108b5ff4baa10db746b1754bf9301a5e0ba82c3c99113897898e4`.

The `pypi` environment (id `20150704628`, deployment `8947160909`) entered
`waiting` at 01:32:53Z. It was approved at 02:09:19Z only after the
aggregate verification and the three green soak records in §6.4; the
`Publish to PyPI` job ran 02:09:25Z–02:10:08Z and succeeded.

The published file set, read from
`https://pypi.org/pypi/eggserve/0.5.4/json`:

| Property | Value |
|---|---|
| Version | `0.5.4` |
| Files | 13 wheels on 10 platform tags |
| ABI families | ten `cp311-abi3`, three `cp314-cp314t` |
| Platform tags | `macosx_11_0_arm64`, `macosx_11_0_x86_64`, `manylinux_2_17_aarch64`, `manylinux_2_17_armv7l`, `manylinux_2_17_x86_64`, `musllinux_1_2_aarch64`, `musllinux_1_2_armv7l`, `musllinux_1_2_x86_64`, `win_amd64`, `win_arm64` |
| `requires_python` | `>=3.11` |
| Description | the GitHub README, byte for byte after trailing-newline normalization (description 6980 bytes with one added trailing newline; README 6979 bytes; sha256 `55f8e32e…` vs `6b5eae1b…`) |
| First upload | 2026-12-30T02:09:46.892757Z |
| Digest check | all 13 uploaded SHA-256 digests equal the publication MANIFEST digests |

### 6.4 Free-threaded contention soak

Soak run `52655601915`, dispatched with `release_run_id=52649401549` and
`commit=1c9e92a03302a151b4eae8a523f783fa8808f74e` — the **publication**
run, not the rehearsal. Its `Resolve the release aggregate` job succeeded,
so each record names the exact wheel bytes uploaded to PyPI.

| Target | Host | Wheel soaked | Wheel SHA-256 | Qualified | Problems |
|---|---|---|---|---|---|
| `linux-x86_64-glibc` | `linux-x86_64-glibc@Linux-X64` | `eggserve-0.5.4-cp314-cp314t-manylinux_2_17_x86_64.manylinux2014_x86_64.whl` | `f6bd1384a819b624b20b0e651198f2846cb90f626b9ef40c9e7580c0227d9bc5` | `true` | `[]` |
| `macos-arm64` | `macos-arm64@macOS-ARM64` | `eggserve-0.5.4-cp314-cp314t-macosx_11_0_arm64.whl` | `e53577df6ebda9f41503ec5639e570f25bd0439b9f206f8a89907dee8436d00b` | `true` | `[]` |
| `windows-x86_64` | `windows-x86_64@Windows-X64` | `eggserve-0.5.4-cp314-cp314t-win_amd64.whl` | `2b82d2b155901ad13d3ffe7a4dbc58c653bf681c76170cd05cd53cc2b4c51d0a` | `true` | `[]` |

Every record carries `commit: 1c9e92a03302a151b4eae8a523f783fa8808f74e`, a
CPython 3.14.11 free-threading interpreter with the GIL disabled before and
after, a 120-second contention window, and `problems: []`. All three wheel
digests equal the publication MANIFEST digests. The `Soak: macos-arm64`
lane was cancelled twice by hosted capacity (queued 01:34:48 and 01:50:41)
and succeeded on the third attempt (started 02:05:58, finished 02:08:56).

### 6.5 Registry-only consumer proof

No path dependency, no local tree, no cache: every fixture in
`/tmp/eggserve-registry-proof-054` resolves against the live registry only,
and each ran `cargo generate-lockfile && cargo build --locked` with
registry-only lockfiles and exit 0.

| Fixture | Requirement | Resolved first-party packages | Build |
|---|---|---|---|
| `direct` | `eggserve-server = "=0.5.4"` | `server 0.5.4`, `primitives 0.2.6` | pass |
| `direct-tower` | `eggserve-server = { version = "=0.5.4", features = ["tower"] }` | `server 0.5.4`, `primitives 0.2.6` | pass |
| `direct-tls` | `eggserve-server = { version = "=0.5.4", features = ["tls"] }` | `server 0.5.4`, `primitives 0.2.6` | pass |
| `core` | `eggserve-core = "=0.5.4"` | `core 0.5.4`, `primitives 0.2.6`, `server 0.5.4`, `static 0.5.4` | pass |
| `core-h2` | `eggserve-core = { version = "=0.5.4", features = ["http2"] }` | above + `eggnet-tls 0.2.7` | pass |
| `core-h3` | `eggserve-core = { version = "=0.5.4", features = ["http3"] }` | above + `eggserve-h3 0.5.4`, `eggnet-tls 0.2.7` | pass |
| `core-pqc` | `eggserve-core = { version = "=0.5.4", features = ["tls-pqc"] }` | `core 0.5.4`, `primitives 0.2.6`, `server 0.5.4`, `static 0.5.4`, `eggnet-tls 0.2.7` | pass |
| `h3-pqc` | `eggserve-h3 = { version = "=0.5.4", features = ["pqc"] }` | `h3 0.5.4`, `primitives 0.2.6`, `server 0.5.4`, `eggnet-tls 0.2.7` | pass |

The `core-pqc` and `h3-pqc` fixtures are the registry-only product package
proof that closes Plan 347's remaining dependency; their exact resolved
checksums are recorded in
`plans/closure/tls-identity/347-strict-hybrid-transport-integration.md`.

Python proof: `pip install --no-cache-dir eggserve==0.5.4` into a fresh venv
(`/tmp/eggserve-pypi-054-venv`):

- `eggserve.__version__` is `0.5.4` and `eggserve._native` imports;
- `eggserve --help` and `python -m eggserve --help` both work;
- the published CLI serves `/hello.txt` over loopback with HTTP 200 and the
expected body.

### 6.6 Tag and GitHub Release

- Annotated tag `v0.5.4` created and pushed, pointing at release commit
  `1c9e92a03302a151b4eae8a523f783fa8808f74e`.
- GitHub Release "0.5.4 release line" published 2026-12-30T02:12:39Z
  (`https://github.com/eggstack/eggserve/releases/tag/v0.5.4`), carrying the
  per-crate checksums, the wheel summary, and the line notes.

The tag is a record, not a publication trigger: it was created after both
registries reported the new versions (crates.io 00:10–00:11Z, PyPI
02:09:46Z) and points at the release commit whose preflight prepublished
nothing.

### 6.7 Post-publication smoke

All thirteen post-publication smoke lanes on the published wheels are
green, including the three free-threaded lanes that assert the GIL stays
disabled under `-X gil=0`. The `macOS arm64 (CPython 3.11)` lane waited for
a hosted runner from 02:10:08Z until 02:20:18Z and then completed green; it
was not cancelled. The publication run `52649401549` finished with
conclusion `success` at 02:20:41Z (38 jobs success, 1 skipped TestPyPI).

### 6.8 Documentation/publication-state sweep

The sweep was applied after both registries reported the new versions and
committed in the closure commit: `CHANGELOG.md` (`0.5.4 — published
2026-12-30`), `AGENTS.md`, `.opencode/skills/eggserve-dev/SKILL.md`,
`docs/release-contract.md`, `docs/release-process.md` (new 0.5.4 patch-line
and updated leaf records), `docs/dependency-policy.md`, `docs/tls.md`,
`architecture/overview.md`, `architecture/crate-topology.md`,
`architecture/eggserve-server.md`, `architecture/eggserve-h3.md`,
`architecture/eggserve-core.md`, `architecture/eggserve-python.md`,
`architecture/eggserve-primitives.md`, `architecture/eggserve-bin.md`,
`plans/registry.md`, `plans/subsystems/cli-ops-observability-roadmap.md`,
`plans/subsystems/tls-identity-roadmap.md`, the Plan 347/348/349
implementation records, the new Plan 347 closure, and this closure. No
live document describes `0.5.4` or `0.2.7` as pending.

## 7. Known limitations, deviations, and unresolved findings

### Known limitations

- The `eggserve-h3` tier stays **experimental**; this line changes no tier.
- The `0.5.3` line and earlier versions stay published and resolvable;
  nothing is yanked.
- The wheel build is not byte-reproducible, so the contention evidence is
  bound to the publication run's aggregate rather than to a rebuild.
- Out of scope and untouched: Plan 346's registry row remains in its
  pre-existing `closing` state (hosted CI pending) as found.

### Deviations

- The product crates (§6.2) were published before the rehearsal (§6.1)
  aggregate was confirmed green. The documented maintainer procedure gates
  the crates.io step on routine CI plus
  `scripts/verify-cargo-packages.sh --mode all` — both green on the release
  commit — and gates the **wheel** step on the rehearsal; the wheel was
  published only after the rehearsal aggregate was green. This matches the
  deviation Plan 345 recorded.
- The first local `./scripts/verify.sh full` attempt hit the host port-8000
  collision described in §4. The unrelated process was not stopped; the
  unchanged suite was re-run inside a private network namespace as the
  normal user, and the package dry-run was re-run on the host. No test was
  edited, skipped, or waived.

### Unresolved findings, classified by severity

| Severity | Finding | Disposition |
|---|---|---|
| Low | F1 — GitHub-hosted `macos-latest` (arm64) runner capacity caused repeated cancellations during the release cycle: the `platform-compile` macOS lane in CI `52638713581` and the shared PQC macOS lane in `52638713155`, the two macOS arm64 build lanes in rehearsal `52642395444`, `Build wheel (macOS arm64)` in publication run `52649401549` (cancelled at 01:12:13Z, rerun succeeded 01:29:59Z), and `Soak: macos-arm64` twice (queued 01:34:48 and 01:50:41, succeeded on the third attempt 02:05:58–02:08:56Z). The `Post-publish smoke: macOS arm64 (CPython 3.11)` lane queued 02:10:08Z–02:20:18Z before completing green. | Open as a hosted-capacity operational condition, not a product defect. Every affected lane was rerun in the same run (reusing already-succeeded artifacts) and completed green; no lane was waived, and the publication run's conclusion is `success` with all thirteen smoke lanes green. |
| Low | F2 — `Build wheel (Linux AArch64 (glibc))` failed once at ~00:57Z on a transient Docker pull reset of `ghcr.io/rust-cross/manylinux2014-cross:aarch64` (`httpReadSeeker: failed open: … connection reset by peer`). | Discharged by rerun: the lane succeeded at 01:14:23Z in the same run; no code change and no waiver. |
| — | none above Low | — |

## 8. Recommendation

**Closed.** The `eggnet-tls 0.2.7` leaf and the `0.5.4` product patch line are
published on both registries, the tag and the GitHub Release exist, the
contention evidence is bound to the published wheel bytes, the registry-only
consumer proofs are green, and all thirteen post-publication smoke lanes are
green. The remaining findings are the hosted macOS arm64 runner capacity
condition (F1) and the discharged transient Docker pull failure (F2); neither
qualifies the published line.
