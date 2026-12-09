# CLI, ops, and observability Milestone 342 — Closure Status

> **Correction — Milestone 343 (2026-12-09).** This record is not
> rewritten. The five procedure findings it left open are discharged,
> and one further finding is discharged with them.
>
> 1. **F4, F5, F7, F8, and F11 are discharged.** Milestone 343 is the
>    corrective pass `plans/003-planning-process.md` §7 requires. The
>    release procedure now names the `publish_target: none` rehearsal and
>    the free-threaded contention soak, the stale CPython 3.15 prerelease
>    workaround is removed, every `eggserve-h3` requirement states the h3
>    crate's published `0.5.2`, and the release workflow's `preflight` job
>    asserts that the release commit is an ancestor of `main`. Each of the
>    three guards gained the matching rule. Closure:
>    `plans/closure/cli-ops-observability/343-corrective-release-procedure-and-packaging-parity.md`.
> 2. **F12 is discharged with them.** The free-threaded contention
>    evidence now binds to the **publication** run's aggregate — the
>    artifact the publication uploads — instead of the rehearsal's
>    rebuild of the same source commit. §4.6.7's byte delta and §5's
>    first limitation remain true of the `0.5.2` publication; they
>    describe what that publication did, not what the next one will do.
> 3. **§1's "the remaining items are ... work for a corrective pass" and
>    §8's "two items remain open" are historical.** They describe this
>    record's own scope at publication time. The corrective pass that
>    discharges them is Milestone 343.
>
> Nothing else in this record changes: the published line, the run ids,
> the checksums, and the §7 findings table are exactly as recorded.
Status: closed — the `0.5.2` patch line is **published** (2026-12-09). All
seven crates are on crates.io, the `eggserve 0.5.2` wheel is on PyPI with
13 files on 10 platform tags (including the three Stable `cp314-cp314t`
free-threaded wheels), and the annotated tag `v0.5.2` points at the
release baseline `9053f4b`. The three publication gates this record
originally named (F2, F3, F9) are discharged, and Milestone 338's own
condition discharge (F10) accompanies F3.

All thirteen post-publication smoke lanes are green on the **published**
wheels, including the three free-threaded GIL-free assertions (§4.6.3). The
macOS arm64 lane needed four attempts because GitHub-hosted `macos-latest`
arm64 capacity on this repository is exhausted; that is recorded as finding
**F13**, which is now discharged.

Source implementation plan:

- `plans/implementation/cli-ops-observability/342-0-5-2-patch-line-publication.md`

Source subsystem roadmap:

- `plans/subsystems/cli-ops-observability-roadmap.md` (Milestone 342)

Predecessor closures:

- `plans/closure/cli-ops-observability/338-advisory-remediation-and-patch-line-release-readiness.md`
  (the conditionally-closed readiness pass this milestone's review
  re-established and whose named condition it carries)
- `plans/closure/cli-ops-observability/341-breaking-dependency-upgrades.md`
  (the tree state this milestone publishes)

Repository baseline reviewed: `ea66793` (`main`, merge of PR #13). The
tree is byte-identical to `882a7fc`; `git diff --stat 882a7fc ea66793`
is empty.

Implementation commits or pull requests:

- PR #14 (merge `be51293`) — the Plan 342 registration: the implementation
  plan, this closure record, the registry rows, the roadmap entries, and
  the WP-C changelog corrections (commit `15319e1`).
- PR #15 (merge `9053f4b`) — WP-B: the Milestone 338 condition discharge
  (commit `946dcb7`). This merge is the **release baseline**: every
  published artifact and every hosted run below is bound to its exact SHA
  `9053f4b61c74f193baceda312b9c734785c08bfd`.
- Annotated tag `v0.5.2` → `9053f4b61c74f193baceda312b9c734785c08bfd`,
  pushed to `origin` (tag object `f82b4827025024017c9dd2b23ce922e114689265`).
- PR #16 — the publication-evidence pull request: this record's
  amendment, the registry and roadmap disposition, and the
  publication-state documentation sweep (§6.3).

## 1. Executive finding

The `0.5.2` patch line is **published**. All seven crates are visible on
crates.io at the versions this milestone selected, the `eggserve 0.5.2`
wheel is visible on PyPI with 13 files on 10 platform tags, and the
annotated tag `v0.5.2` points at the release baseline `9053f4b`. This is
the first PyPI upload that carries the Stable `cp314-cp314t` free-threaded
family.

The three conditions that gated the publication are discharged. **F2** — the
stale release dry-run — is discharged by release run `48320443284`
(`publish_target: none`) on the release baseline, whose aggregate carries
13 wheels and a MANIFEST naming source SHA `9053f4b`. **F3** — Milestone
338's undischarged named condition — is discharged by CI run `48313363393`
and Advisory scan run `48313414585`, both green on merged `main`, and by
the additive discharge block in Milestone 338's own closure record. **F9**
— the changelog gap — is discharged by the Milestone 340 and 341 entries
and the corrected `tokio` figure in `CHANGELOG.md`. **F10** discharges
with F3.

The readiness review produced **eleven findings (F1–F11)**, recorded in §7
and classified by severity. F1 is remediated by this milestone's own
registration; F2, F3, F9, and F10 are discharged by the publication; F4,
F5, F7, F8, and F11 remain open as procedure-text or hygiene items for a
corrective pass — deliberately **not** folded in here, because
`plans/003-planning-process.md` §7 requires a corrective pass to be its
own plan. The publication itself produced **two further findings** (F12,
F13), also recorded in §7.

The publication changed no version, manifest requirement, lockfile, or
source file: `git diff --stat ea66793 9053f4b` touches `plans/` and
`CHANGELOG.md` only.

## 2. Requirement-to-evidence matrix

The requirement column states the plan's acceptance condition. The
evidence column states what was actually observed. Nothing in this table
claims a verification that was not run.

| Requirement | Evidence | Result |
|---|---|---|
| The release metadata gate agrees on the wheel version | `python3 scripts/check-python-release-metadata.py` → `Release preflight passed (version: 0.5.2)`; `--print-version` → `0.5.2` | pass |
| The metadata gate rejects drift in either direction | `python3 scripts/check-python-release-metadata.py --self-test` → `self-test: 24 checks, 0 failure(s)` | pass |
| The wheel-target authority is valid and self-tested | `python3 scripts/wheel-matrix.py validate` → `Wheel matrix valid: 13 required targets on 10 platform tags`; `self-test` → exit 0 | pass |
| The release wheel-set validator is self-tested | `python3 scripts/check-release-wheel-set.py --self-test` → exit 0 | pass |
| The release workflow structure guard and its mutation self-test pass | `python3 scripts/check-release-workflow.py` → structure OK (aggregate gates, no `continue-on-error`, manylinux/compatibility split, QEMU `sh`, 3.15 prerelease, `MACOSX_DEPLOYMENT_TARGET`, MANIFEST excluded, matrix-owned interpreters, GIL gate, Plan 339 version source); `--self-test` → exit 0 | pass |
| Ownership and topology are unchanged | `python3 scripts/check-crate-topology.py` → exit 0 | pass |
| No security floor rolled back | `python3 scripts/check-advisory-floors.py` → ok root (`quinn-proto 0.11.19`, `quinn-udp 0.5.16`, `rustix 1.1.6`, `tokio 1.54.1`), python, fuzz | pass |
| Both distributed lockfiles are clean | `bash scripts/check-supply-chain.sh` → `advisories ok, bans ok, licenses ok, sources ok`; exit 0 | pass |
| The tree is packageable in dependency order | `bash scripts/verify-cargo-packages.sh --mode all` → `Layered crates passed local-registry package verification.`; exit 0 | pass |
| The registry state matches the plan's table | crates.io API for all seven crates and the PyPI JSON API, read 2026-12-09 (§4.1) | pass |
| The publication order is consistent with the requirement graph | Manifest read at the baseline (§4.2) | pass |
| The merged-commit CI is green on the release baseline | CI run `48313363393` on merged `main` `be51293`: `rust`, `supply-chain`, `python`, `python-free-threaded`, `platform-compile (windows-latest)`, `platform-compile (macos-latest)` all `success`. Release-baseline CI run `48317096590` on `9053f4b`: `success` | pass |
| The scheduled Advisory scan is green on merged `main` | Advisory scan run `48313414585` on merged `main` `be51293`: `success`, `workflow_dispatch`, recorded as an accepted substitute for the scheduled scan (plan WP-B.2). Re-dispatch `48317115001` on the release baseline `9053f4b`: `success` | pass |
| A release aggregate exists for the current baseline | Release run `48320443284` (`publish_target: none`) on `9053f4b`: 27 jobs — 23 `success` (preflight, 13 builds, 5 ABI proofs, 3 native gates, aggregate) and 4 correctly `skipped` (both publish jobs and the smoke matrix under `publish_target: none`). The aggregate carries 13 wheels on 10 platform tags; its MANIFEST names source SHA `9053f4b`, version `0.5.2`, and the matrix-authority digest | pass |
| The free-threaded per-target evidence describes the published bytes | Free-threaded soak run `48327130770` on `9053f4b`: three per-target provenance records (linux-x86_64-glibc, macos-arm64, windows-x86_64), each `qualified: true`, `problems: []`, `gil.disabled_build: true` with `enabled_before: false` and `enabled_after: false`, 0 failures and 0 overload rejections. The records bind to the `publish_target: none` aggregate; the published wheels are a **separate rebuild** of the same source SHA — the measured byte delta is F12 | **partial** — see F12 |
| The changelog describes the shipping line | `CHANGELOG.md` carries the heading `## 0.5.2 — published 2026-12-09 (Plans 320–341)`, a Milestone 340 entry, a Milestone 341 entry, and the corrected `tokio 1.54.1` figure | pass |
| The crates are published | `cargo publish -p <crate> --locked` for all seven crates in the §4.2 order, each confirmed visible on the crates.io API **and** the sparse index before the next ran. Checksums and publish timestamps in §4.6.1; none yanked | pass |
| The wheel is published | Release run `48351654894` (`publish_target: pypi`) on `9053f4b`: `Publish to PyPI` **success** after the protected `pypi` environment approval (deployment id `8416600166`); PyPI serves `eggserve 0.5.2` with 13 files and the simple index carries all 13 | pass |
| Registry-only consumer proof | Six fresh `/tmp` manifests pinned to `=0.5.2`, no path dependencies, live registry only: direct, direct+Tower, direct+TLS, core, core+H2, core+H3 — all **BUILD OK** (§4.6.4) | pass |
| The post-publication smoke lanes pass | Release run `48351654894`: **13 of 13 smoke lanes `success`** on the published wheels, including all three free-threaded lanes that assert `sys._is_gil_enabled() is False` under `-X gil=0`. The run's overall conclusion is `success` on attempt 4 | pass |
| The tag and the GitHub Release exist | Annotated tag `v0.5.2` at `9053f4b`, pushed to `origin`; GitHub Release "0.5.2 release line" published with the per-crate checksum table and the run ids (§4.6.5) | pass |
| The publication workflow stays manual | Every publication action was a maintainer action performed with the maintainer's own credentials: the crates.io token, the `pypi` environment approval, the release dispatches, the tag push, and the merge. No workflow publishes on a push, tag, or merge | pass |
| No version, manifest requirement, source, or API change | `git diff --stat ea66793 9053f4b` touches `plans/` and `CHANGELOG.md` only (7 files); no `Cargo.toml`, `pyproject.toml`, lockfile, or source file changed. This milestone's own diff adds the closure amendment, the registry/roadmap disposition, and the publication-state documentation sweep | pass |
| Legacy flat plans and `release/` records stay immutable | no file under `plans/0*.md`–`plans/2*.md` or `release/` was modified | pass |

## 3. Commands actually run

All run on 2026-12-09 on Linux x86_64. The first table is the readiness
review, executed at the reviewed baseline `ea66793`; §3.1 is the
publication, executed against the release baseline `9053f4b`.

| Command | Outcome |
|---|---|
| `git fetch origin && git log --oneline -8 origin/main` | `ea66793` is the head of `main` (merge of PR #13) |
| `git diff --stat 882a7fc ea66793` | empty — the merged tree is byte-identical to the Milestone 341 closure commit |
| `git status -sb` | working tree clean; local branch one commit behind `origin/main` |
| `python3 scripts/check-python-release-metadata.py` | `Release preflight passed (version: 0.5.2)`; exit 0 |
| `python3 scripts/check-python-release-metadata.py --print-version` | `0.5.2` |
| `python3 scripts/check-python-release-metadata.py --self-test` | 24 checks, 0 failures |
| `python3 scripts/wheel-matrix.py validate` | 13 required targets on 10 platform tags; exit 0 |
| `python3 scripts/wheel-matrix.py self-test` | exit 0 |
| `python3 scripts/check-release-wheel-set.py --self-test` | exit 0 |
| `python3 scripts/check-release-workflow.py` | structure OK; exit 0 |
| `python3 scripts/check-release-workflow.py --self-test` | exit 0 |
| `python3 scripts/check-crate-topology.py` | pass; exit 0 |
| `python3 scripts/check-advisory-floors.py` | ok root / python / fuzz; exit 0 |
| `bash scripts/check-supply-chain.sh` | `advisories ok, bans ok, licenses ok, sources ok`; exit 0 |
| `bash scripts/verify-cargo-packages.sh --mode all` | `Layered crates passed local-registry package verification.`; exit 0 |
| `gh run view 48306481493 --json status,conclusion,jobs` | `in_progress`; `rust` still running, all other jobs success |
| `gh run list --workflow='Advisory scan' --limit 8` | two latest `schedule` runs failed on pre-merge `main`; one `workflow_dispatch` success |
| `gh run view 48196699130 --json jobs` | 23 jobs, all success or correctly skipped (publish and post-publish skipped under `publish_target: none`) |
| `gh api repos/eggstack/eggserve/environments` | `pypi` has a required reviewer (`dbowm91`); `testpypi` and `release` have no protection rules |
| crates.io API + PyPI JSON API reads | registry state in §4.1 |
| manifest reads (`crates/*/Cargo.toml`, `Cargo.toml`) | requirement graph in §4.2 |
| `grep` over `crates/eggserve-static/src/` for `phf` | one hit only: the private `static MIME_MAP` at `mime.rs:29` |

**Not run in this review** (carried forward from the Milestone 341 closure
record, which executed them at the byte-identical commit `882a7fc`):
`./scripts/verify.sh fast`, `./scripts/verify.sh full`, `cargo test
--workspace`, `cargo clippy --workspace`, and the installed-wheel suite.
They are carried evidence, not fresh runs, and are recorded as such.

### 3.1 Commands run for the publication

Executed on 2026-12-09 against the release baseline `9053f4b` on Linux
x86_64. Every command below was executed; the outcome recorded is the one
observed, not an expectation.

| Command | Outcome |
|---|---|
| `gh workflow run advisory-scan.yml --ref main` | runs `48313414585` (merged `main`) and `48317115001` (release baseline); both `success` |
| `gh workflow run release.yml -f publish_target=none --ref main` | run `48320443284`, `success`; 23 jobs green, publish and post-publish correctly skipped |
| `gh workflow run free-threaded-soak.yml -f release_run_id=48320443284 -f commit=9053f4b… --ref main` | run `48327130770`, `success`; three per-target provenance records |
| `cargo login "$TOKEN"` | crates.io token accepted |
| `cargo publish -p <crate> --locked`, seven times in the §4.2 order | all seven published; each confirmed on the crates.io API **and** the sparse index before the next ran |
| `curl -s -A '…' https://crates.io/api/v1/crates/<crate>/<version>` | version read-back: checksum, `yanked=false`, `created_at` — §4.6.1 |
| `gh workflow run release.yml -f publish_target=pypi --ref main` | runs `48330966815`, `48341801544`, `48346524307` — all three failed on cancelled macOS arm64 build jobs — then `48351654894` |
| `gh api -X POST repos/eggstack/eggserve/actions/runs/48351654894/pending_deployments -F environment_ids[]=20150704628 -f state=approved` | deployment id `8416600166`; the `Publish to PyPI` job then ran and succeeded |
| `gh run rerun 48351654894 --failed` | attempt 2: the Linux x86_64 musl lane green once the PyPI index had propagated; attempts 3 and 4: the macOS arm64 lane was cancelled on attempt 3 for runner capacity and **succeeded** on attempt 4 |
| `curl -s -A '…' https://pypi.org/pypi/eggserve/0.5.2/json` | 13 files with SHA-256 digests, sizes, and upload timestamps — §4.6.2 |
| `/tmp/eggserve-342-consumer-proof.sh` | six registry-only fixtures, all **BUILD OK** — §4.6.4 |
| `git tag -a v0.5.2 9053f4b… -F …` then `git push origin v0.5.2` | annotated tag created and pushed; the remote ref is the tag object `f82b4827…` |
| `python3 scripts/check-python-release-metadata.py`, `wheel-matrix.py validate`, `wheel-matrix.py self-test`, `check-release-wheel-set.py --self-test`, `check-release-workflow.py`, `check-release-workflow.py --self-test`, `check-crate-topology.py`, `check-advisory-floors.py`, `bash scripts/check-supply-chain.sh`, `bash scripts/verify-cargo-packages.sh --mode all` | all green, re-run after the publication-state documentation sweep |

## 4. Evidence detail

### 4.1 Registry state at the baseline

| Registry | Crate / project | Published versions |
|---|---|---|
| crates.io | `eggnet-tls` | `0.2.0` — one version ever published (2026-09-22) |
| crates.io | `eggserve-core` | `0.5.0`, `0.4.0`, `0.3.0`, `0.2.2`, `0.2.1`, `0.2.0`, `0.1.2`, `0.1.1`, `0.1.0` |
| crates.io | `eggserve-server` | `0.5.0`, `0.4.0`, `0.3.1`, `0.3.0`, `0.2.1`, `0.2.0` |
| crates.io | `eggserve-static` | `0.5.1`, `0.5.0`, `0.4.0`, `0.3.0`, `0.2.0` |
| crates.io | `eggserve-h3` | `0.5.0`, `0.4.0`, `0.3.0`, `0.2.0` |
| crates.io | `eggserve-primitives` | `0.2.3`, `0.2.2`, `0.2.1`, `0.2.0` |
| crates.io | `eggserve-bin` | `0.2.3`, `0.2.2`, `0.2.1`, `0.2.0`, `0.1.2`, `0.1.1`, `0.1.0` |
| PyPI | `eggserve` | `0.1.0`, `0.2.0`, `0.2.4`, `0.2.5` |

`eggserve 0.2.5` on PyPI holds ten files, all `cp311-abi3`:
`macosx_11_0_arm64`, `macosx_11_0_x86_64`,
`manylinux_2_17_aarch64`, `manylinux_2_17_armv7l`,
`manylinux_2_17_x86_64`, `musllinux_1_2_aarch64`,
`musllinux_1_2_armv7l`, `musllinux_1_2_x86_64`, `win_amd64`,
`win_arm64`. It carries **no** `cp314-cp314t` file and no
`Programming Language :: Python :: Free Threading :: 3 - Stable`
classifier. The tree's `pyproject.toml` already carries that classifier,
so the pending publication is the first to ship both it and the three
free-threaded wheels.

### 4.2 Requirement graph and publication order

`eggnet-tls` (no intra-workspace dependency) →
`eggserve-primitives` (none) → `eggserve-server` (`primitives ^0.2.4`)
→ `eggserve-static` (`primitives ^0.2.4`, `server ^0.5.2`) →
`eggserve-h3` (`primitives ^0.2.4`, `server ^0.5.2`,
`eggnet-tls ^0.2.6`) → `eggserve-core` (`primitives ^0.2.4`,
`server ^0.5.2`, `static ^0.5.2`, `eggnet-tls ^0.2.6`,
`h3 ^0.5.0` optional) → `eggserve-bin` (`primitives ^0.2.4`,
`server ^0.5.2`, `static ^0.5.2`, `core ^0.5.2`,
`eggnet-tls ^0.2.6`, `h3 ^0.5.0` optional).

The order is consistent and fail-closed. `eggnet-tls 0.2.6` must be
uploaded first: the published `0.2.0` cannot satisfy `^0.2.6`, so
`cargo publish` rejects the dependents rather than letting a consumer
resolve the pre-fix crate.

### 4.3 Migration and compatibility evidence

- The line is a patch on the `0.5.x` series. The stable
  `eggserve-core::primitives` surface is unchanged by Milestones
  339–341: Plan 341 changed no public API, and the `phf 0.14` bump
  touches only a private `static MIME_MAP`.
- `phf 0.14`, `pyo3 0.30.1`, `rustls 0.23.48`, `hyper 1.13.1`, and
  `http 1.6.0` are transitive or internal to the published crates;
  none is a public type in any crate's API surface.
- A consumer pinned to `eggserve-core = "0.5"` resolves the new patch
  automatically. No requirement widening is needed on the `0.5.x` line.
- The wheel version moves `0.2.5` → `0.5.2`. Nothing was ever
  published at `0.2.6`, so no published artifact is renumbered.
- `eggnet-tls` moves `0.2.0` → `0.2.6` on crates.io. Versions
  `0.2.1` through `0.2.5` will never exist; a consumer requiring
  `eggnet-tls = "0.2"` resolves to `0.2.6`, and the stale published
  `0.2.0` remains visible but is not selectable by any in-tree
  requirement.

### 4.4 Security and contention evidence

- The two-lockfile supply-chain gate is green: `advisories ok, bans ok,
  licenses ok, sources ok`. The `rustls` `0.23.46` floor is intact, and
  the production graph remains ring-only and WebSocket-free.
- The production graph is unchanged by the publication: the same
  dependency set that Milestone 340 and 341 verified is what ships.
- **Contention evidence is the open half.** The Milestone 332 per-target
  soak records are provenance-complete but describe the *previous* wheel
  bytes: each names `eggserve-0.2.5-cp314-cp314t-*.whl` at commit
  `ced4650` or `b52790b`. The `0.5.2` wheel is built with
  `pyo3 0.30.1` under a different version authority, so those records
  are not evidence about the artifact this milestone publishes. Milestone
  335 §6 already anticipated this: the per-target post-publish evidence
  "belongs to the release that publishes the family". F4 tracks it.

### 4.5 Documentation and operational evidence

- `docs/release-process.md` and `docs/release-contract.md` already
  describe the pending line correctly, including the ordered crates.io
  publication commands and the `eggnet-tls` first requirement.
- The procedure has four gaps, recorded as F4, F5, F8, and F11. They are
  **not** applied by this milestone: changing the procedure the maintainer
  is about to follow inside a publication milestone would blur the
  procedure under review. They are recorded for a corrective pass.
- `CHANGELOG.md` does not yet describe the shipping line (F9).
- The Milestone 338 closure record still reads "conditionally closed"
  (F10); its discharge note is WP-B.

### 4.6 Publication evidence (2026-12-09)

Executed against the release baseline
`9053f4b61c74f193baceda312b9c734785c08bfd` (merge of PR #15).

#### 4.6.1 crates.io — seven crates, in dependency order

Each publish was confirmed visible on the crates.io API **and** on the
sparse index before the next crate was published. The order is the one
re-derived in §4.2: `eggnet-tls` goes first because the published
`0.2.0` cannot satisfy the dependents' `^0.2.6` requirement.

| Order | Crate | Version | Published (UTC) | SHA-256 checksum | Yanked |
|---|---|---|---|---|---|
| 1 | `eggnet-tls` | 0.2.6 | 2026-12-09T14:42:58.819083Z | `c0494a9c6503ae729ff638a5a69d14464a3457a0bb71d3be5c5956405fecc957` | no |
| 2 | `eggserve-primitives` | 0.2.4 | 2026-12-09T14:53:41.637727Z | `8b7459817f1dc14c311c11c2e73985014ab633b860a207aee8dffa1b72d1f388` | no |
| 3 | `eggserve-server` | 0.5.2 | 2026-12-09T14:53:48.226298Z | `101d01b7c305e55fa22cc725cda026f043d62c582c454b25b491f93ce3f35b3b` | no |
| 4 | `eggserve-static` | 0.5.2 | 2026-12-09T14:53:53.740016Z | `d7e525a073f5a117d2853ca5787566076274717f8eb088083b9f9337a6ce7c4c` | no |
| 5 | `eggserve-h3` | 0.5.2 | 2026-12-09T14:54:02.134765Z | `1ba8347f62bb3e80b2cc02283f4745cf3668153743b2ba99e69dd5c6a10242de` | no |
| 6 | `eggserve-core` | 0.5.2 | 2026-12-09T14:54:07.814708Z | `4d9daad193f77298e241307309df277435c37cce0a8b7081854bdcd993c2c7bd` | no |
| 7 | `eggserve-bin` | 0.2.4 | 2026-12-09T14:54:17.161044Z | `cbc2b3f7c8af6d37c6e9f195230a6bf14d2348cb0b932b55b5bd3c75b3614ed8` | no |

No version was re-uploaded, altered, or yanked. The fail-closed order was
confirmed empirically rather than assumed: a `cargo publish --dry-run` for
`eggserve-server` could not be packaged before `eggserve-primitives
0.2.4` existed on the index.

#### 4.6.2 PyPI — the `eggserve 0.5.2` wheel

Release run `48351654894`, dispatched on `main` at `9053f4b` with
`publish_target: pypi`. The protected `pypi` environment (id
`20150704628`, required reviewer `dbowm91`) was approved through the
run's pending-deployment endpoint **only after** `Preflight checks`, all
thirteen `Build wheel (…)` lanes, all five `ABI proof` lanes, all three
native qualification gates, and `Aggregate wheel set` were green
(deployment id `8416600166`). `Publish to PyPI`: **success**.
`Publish to TestPyPI`: **skipped** — the `pypi` target publishes to PyPI
only.

PyPI serves `eggserve 0.5.2` (`requires_python >=3.11`) with 13 files —
ten `cp311-abi3` and three `cp314-cp314t` — and the simple index carries
all 13.

| Wheel | Uploaded (UTC) | SHA-256 | Bytes |
|---|---|---|---|
| `eggserve-0.5.2-cp311-abi3-macosx_11_0_arm64.whl` | 2026-12-09T17:02:45.500542Z | `ea9c74b793ce38d535044d906fea5d599e249bf94ea20786d2da8d2bacf61cf1` | 1333992 |
| `eggserve-0.5.2-cp311-abi3-macosx_11_0_x86_64.whl` | 2026-12-09T17:02:46.832089Z | `0bd17f0b3ab776b984795365b2dca44ee16b123edd0aadf4d4e7e17b815d653a` | 1377192 |
| `eggserve-0.5.2-cp311-abi3-manylinux_2_17_aarch64.manylinux2014_aarch64.whl` | 2026-12-09T17:02:48.306394Z | `fd228b1245a85dad05f50158ace2cefe0e24e899827ebeb1b6b503244df4a71c` | 1470700 |
| `eggserve-0.5.2-cp311-abi3-manylinux_2_17_armv7l.manylinux2014_armv7l.whl` | 2026-12-09T17:02:49.868692Z | `ff7f72e2f0d058d98292b775d75957ecfb5bb0fb5c381cf55123d27895a5d0be` | 1207314 |
| `eggserve-0.5.2-cp311-abi3-manylinux_2_17_x86_64.manylinux2014_x86_64.whl` | 2026-12-09T17:02:51.856600Z | `75090b3b2c43bcb602c3364d4661a0c748d280c2fc05014994abf2eb6f60d4c5` | 1474402 |
| `eggserve-0.5.2-cp311-abi3-musllinux_1_2_aarch64.whl` | 2026-12-09T17:02:53.593798Z | `54f8db86e5a2e5eac8ab4b5182555d18d213257cdff0b704c7659fb4353bd7f5` | 1648647 |
| `eggserve-0.5.2-cp311-abi3-musllinux_1_2_armv7l.whl` | 2026-12-09T17:02:54.919173Z | `70064b48f26865a857085597a87e1352306e34dfb9cc522cf9dbf5aa738d372f` | 1480298 |
| `eggserve-0.5.2-cp311-abi3-musllinux_1_2_x86_64.whl` | 2026-12-09T17:02:56.229165Z | `f675d5793110601ce89e34d951e7fbf0b66899f77654f78b875c62ca8371ae1b` | 1694283 |
| `eggserve-0.5.2-cp311-abi3-win_amd64.whl` | 2026-12-09T17:02:57.471409Z | `4ce4fc255b764411117255473276b69d43536432777eceb02637aaedc21989cf` | 1412828 |
| `eggserve-0.5.2-cp311-abi3-win_arm64.whl` | 2026-12-09T17:02:58.763734Z | `4d2eade6fd9723229ceeaf41aed9c58c22e484ce8778c245872d18422c3b95b6` | 1355842 |
| `eggserve-0.5.2-cp314-cp314t-macosx_11_0_arm64.whl` | 2026-12-09T17:03:00.189449Z | `06001182222b70de6071b6fc0432caea007996782ae8b6135259b10c9bbf3286` | 1334545 |
| `eggserve-0.5.2-cp314-cp314t-manylinux_2_17_x86_64.manylinux2014_x86_64.whl` | 2026-12-09T17:03:01.634025Z | `a12174875c5e96da911b1356ed5398b6418e88da41032472b28fdbdd1f96b5b5` | 1469891 |
| `eggserve-0.5.2-cp314-cp314t-win_amd64.whl` | 2026-12-09T17:03:03.130797Z | `f53353986ef978550c933b75e0e269b4a42b6edb44b7ba1bd5644137a0d0f7b8` | 1408513 |

The published metadata carries `Programming Language :: Python :: Free
Threading :: 3 - Stable` and `Development Status :: 3 - Alpha`. The
latter is unchanged by this milestone — the classifier change was
explicitly out of scope.

#### 4.6.3 Post-publication smoke

The smoke lanes install the wheel **from the public index**, so they
exercise the published bytes. Thirteen lanes ran and **all thirteen are
green**, including all three free-threaded lanes, each of which asserts
`sys._is_gil_enabled() is False` under `-X gil=0`.

| Lane | Conclusion |
|---|---|
| Linux x86_64 glibc (min, CPython 3.11) | success |
| Linux x86_64 glibc (max, CPython 3.15) | success |
| Linux x86_64 glibc (free-threaded) (CPython 3.14t) | success — GIL-free assertion passed |
| Linux x86_64 musl (Alpine) (CPython 3.11) | success (attempt 2 — see below) |
| Linux aarch64 glibc (CPython 3.11) | success |
| Linux aarch64 musl (Alpine) (CPython 3.11) | success |
| Linux armv7 glibc (CPython 3.11) | success |
| Linux armv7 musl (Alpine) (CPython 3.11) | success |
| macOS arm64 (free-threaded) (CPython 3.14t) | success — GIL-free assertion passed |
| macOS arm64 (CPython 3.11) | success (attempt 4 — see below) |
| Windows x86_64 (CPython 3.11) | success |
| Windows x86_64 (free-threaded) (CPython 3.14t) | success — GIL-free assertion passed |
| Windows ARM64 (CPython 3.11) | success |

**PyPI index-propagation race, diagnosed and closed.** On attempt 1 the
Linux x86_64 musl (Alpine) lane failed with `Could not find a version that
satisfies the requirement eggserve==0.5.2 (from versions: 0.2.0, 0.2.4,
0.2.5)` — the lane installs from the public index, and PyPI's simple
index had not yet listed the new version. The wheel bytes were on PyPI
throughout. The failed job was re-run (`gh run rerun 48351654894
--failed`) once the index had propagated and is green on attempt 2. This
is an index-propagation timing condition, not a product defect.

**Hosted-runner capacity, disclosed and closed.** The
`macOS arm64 (CPython 3.11)` lane was cancelled on attempts 1, 2, and 3
after the 15-minute runner-acquisition timeout, each time with
`runner_name: null` and `steps: []` — GitHub-hosted `macos-latest` arm64
capacity is exhausted on this repository. The same run's
`Build wheel (macOS arm64)` and
`Build wheel (macOS arm64 (free-threaded 3.14t))` lanes and its
`macOS arm64 (free-threaded)` post-publish smoke lane all succeeded, so
the capacity is intermittent rather than absent. On attempt 4 the lane
acquired runner `GitHub Actions 1000098346` and **succeeded**; the run's
overall conclusion is `success` with all thirteen smoke lanes green.
Three earlier `publish_target: pypi` runs (`48330966815`,
`48341801544`, `48346524307`) failed for the same reason — two cancelled
macOS arm64 build jobs each — and were correctly superseded; **no partial
PyPI upload occurred from those runs**. `macos-14` does not provision for
this repository (the Plan 334 note in `release/wheel-matrix.toml`).

#### 4.6.4 Registry-only consumer proof

Six fresh manifests in `/tmp`, pinned to the exact published versions,
no path dependencies, resolved and built against the live registry only:

| Fixture | Resolved graph | Result |
|---|---|---|
| Direct H1 (default features) | `eggserve-server 0.5.2` → `eggserve-primitives 0.2.4` | **BUILD OK**; no `eggserve-core` / `eggserve-static` / `phf` on the graph |
| Direct H1 + Tower/Axum | `eggserve-server 0.5.2` → `eggserve-primitives 0.2.4`, `tower-service 0.3.3` | **BUILD OK**; the direct graph stays core/static/PHF-free |
| Direct H1 + TLS | `eggserve-server 0.5.2` → `eggserve-primitives 0.2.4` | **BUILD OK** |
| Core compatibility | `eggserve-core 0.5.2` → `eggserve-primitives 0.2.4`, `eggserve-server 0.5.2`, `eggserve-static 0.5.2` | **BUILD OK** (`phf 0.14.0` on the graph) |
| Core + H2 | `eggserve-core 0.5.2` (feature `http2`) | **BUILD OK** |
| Core + H3 | `eggserve-core 0.5.2` → `eggserve-h3 0.5.2` → `eggserve-primitives 0.2.4`; `quinn-proto 0.11.19` | **BUILD OK** — the advisory-fixed `quinn-proto` is what a consumer resolves |

#### 4.6.5 Tag and GitHub Release

Annotated tag `v0.5.2` at
`9053f4b61c74f193baceda312b9c734785c08bfd`, pushed to `origin` (remote
ref `f82b4827025024017c9dd2b23ce922e114689265` is the tag object; the
peeled commit is the release baseline). GitHub Release "0.5.2 release
line" published, with the per-crate checksum table, the line rationale,
and the hosted run ids in the body. The tag is a record; no workflow
publishes on a tag.

#### 4.6.6 Free-threaded contention evidence

Free-threaded soak run `48327130770`, dispatched against release run
`48320443284` and the release baseline SHA `9053f4b`. Three per-target
provenance records, each `qualified: true` with `problems: []`:

| Target | Interpreter | HTTP requests | Failures | Overload rejections | Duration (s) |
|---|---|---|---|---|---|
| linux-x86_64-glibc | CPython 3.14.11 free-threading build (GCC 15.2.0) | 95,320 | 0 | 0 | 121.119 |
| macos-arm64 | CPython 3.14.11 free-threading build (Clang 21.0.0) | 32,428 | 0 | 0 | 121.073 |
| windows-x86_64 | CPython 3.14.11 free-threading build (MSC v.1944) | 73,323 | 0 | 0 | 120.948 |

Every record reports `gil.disabled_build: true` with `enabled_before: false`
and `enabled_after: false` — the GIL was disabled before and after every
run, so the contention was exercised on a genuinely free-threaded
interpreter. Each record also names its wheel file and that wheel's
SHA-256. Which bytes those are is the subject of §4.6.7.

#### 4.6.7 Which bytes the contention evidence describes (finding F12)

The free-threaded soak consumed the aggregate of the `publish_target:
none` rehearsal (run `48320443284`). The publish run
(`48351654894`) then **rebuilt** the wheel set from the same source SHA
`9053f4b`, and the build is not byte-reproducible. The delta was
measured rather than assumed, by comparing every archive entry of each
aggregate wheel against the corresponding published wheel fetched from
PyPI:

| Free-threaded wheel | Entries | Identical entries | Differing entries |
|---|---|---|---|
| `cp314-cp314t` manylinux x86_64 | 18 | 16 | `dist-info/RECORD`, `dist-info/sboms/eggserve-python.cyclonedx.json` |
| `cp314-cp314t` macosx arm64 | 18 | 16 | `dist-info/RECORD`, `dist-info/sboms/eggserve-python.cyclonedx.json` |
| `cp314-cp314t` win_amd64 | 18 | 15 | `dist-info/RECORD`, `dist-info/sboms/eggserve-python.cyclonedx.json`, `eggserve/_native.cp314t-win_amd64.pyd` |

The SBOM difference is exactly two fields — a fresh `serialNumber` UUID
and `metadata.timestamp`; its 69-component list is identical. The
`RECORD` difference is derived from the SBOM's digest. The Windows
native module differs by **24 bytes out of 3,120,128** — the PE COFF
`TimeDateStamp` and its neighbouring build-stamp fields; the size and
every code byte are otherwise identical.

So: on Linux x86_64 and macOS arm64 the soaked wheel's **payload** — the
native extension and every Python file — is byte-identical to the
published wheel. On Windows x86_64 the soaked wheel carries the same code
but a different PE build stamp. The published wheels are the correct build
of `9053f4b`, and all three free-threaded post-publish smoke lanes
installed and ran the **published** wheels successfully from PyPI.

## 5. Known limitations

1. **The contention evidence binds to the rehearsal aggregate, not to the
   published archive bytes.** The measured delta is in §4.6.7 (F12). On
   Linux x86_64 and macOS arm64 the soaked payload is byte-identical to
   the published wheel; on Windows x86_64 the native module differs by 24
   bytes of PE build stamp.
2. **The `testpypi` environment has no required reviewer** and its
   trusted publisher registration is unconfirmed. TestPyPI was skipped in
   this release and stays out of scope.
3. **The plan's broad local suites were carried forward, not re-run**
   (§3). The carried commit is byte-identical to the baseline, and the
   release baseline differs from it only in `plans/` and `CHANGELOG.md`.
4. **The five procedure-text findings are still open** (F4, F5, F7, F8,
   F11). They are deliberately deferred to a corrective pass, not
   silently folded into a publication milestone.

## 6. Deviations

1. **The readiness review was scoped wider than the plan's own closure
   record.** Milestone 338 reviewed the patch line before Milestones 339
   through 341 changed the tree. This milestone re-established the
   readiness evidence against `ea66793` and found the aggregate and the
   free-threaded contention evidence stale as a result. The deviation is
   recorded here rather than hidden in §4.
2. **No corrective pass was folded in.** `plans/003-planning-process.md`
   §7 requires a corrective pass to be a new implementation plan, not an
   amendment pretending the original milestone succeeded. F1, F4, F5, F8,
   and F11 are therefore recorded as findings for a follow-up plan rather
   than applied inside this publication milestone.
3. **The publication order was verified against the manifests rather than
   assumed** from the runbook, and it matched. No change to the documented
   order resulted.
4. **The publication-state documentation sweep exceeded the plan's §8
   documentation list.** Plan §8 said `docs/release-contract.md` and the
   architecture deep dives "already state the pending line correctly and
   need no change". That was true while the line was unpublished; after
   the upload it was false, because those surfaces still described the
   line as not yet published. The sweep therefore also touches
   `docs/release-contract.md`, `docs/release-process.md`,
   `architecture/overview.md`, `architecture/eggserve-python.md`,
   `.opencode/skills/eggserve-dev/SKILL.md`, and `AGENTS.md`. The
   deviation corrects a now-false statement; it does **not** change the
   procedure under review — the F4, F5, F8, and F11 procedure corrections
   remain unapplied.
5. **The release baseline is `9053f4b`, not the reviewed baseline
   `ea66793`.** The readiness review was executed at `ea66793`; the
   publication was executed at `9053f4b`, the merge of PR #15, which
   carries the Milestone 338 condition discharge. The two differ only in
   `plans/` and `CHANGELOG.md` (§2), and every local gate was re-run at
   `9053f4b`.
6. **The soak ran through the dedicated workflow, not the `ci.yml`
   wrapper.** The first dispatch used `ci.yml` (run `48323129951`); its
   four soak jobs were green, but the run's overall conclusion was
   `failure` because an incidental `platform-compile (macos-latest)` job
   was cancelled for the same hosted-capacity reason. The soak was
   re-dispatched through `.github/workflows/free-threaded-soak.yml`, and
   run `48327130770` is fully green and is the authoritative evidence.
   Both facts are recorded, not only the green one.
7. **Three `publish_target: pypi` runs failed before the successful
   one.** Runs `48330966815`, `48341801544`, and `48346524307` were
   cancelled on macOS arm64 build jobs; the aggregate and publish jobs
   were correctly skipped, so no partial PyPI upload occurred. Run
   `48351654894` is the publication.

## 7. Unresolved findings, classified by severity

Severity uses the repository's audit vocabulary (High / Medium / Low /
Informational).

| ID | Finding | Severity | State | Action |
|---|---|---|---|---|
| F1 | **No milestone owned the publication.** `plans/registry.md` named `342` as the next free number and no plan, closure, registry row, or roadmap row existed for the release itself, while Milestone 338 was explicitly "Release-ready only: no publication". Every prior publication was a milestone (Plans 300, 305, 272, 275, 291). | High | **remediated by this milestone** | Plan 342 is registered with an implementation plan, this closure record, a registry row, and a roadmap entry. The publication itself remains gated by F2 and F3. |
| F2 | **The release dry-run predates Milestones 340/341.** Run `48196699130` (`publish_target: none`) succeeded but was built from `feb32b0`, so its artifact set used `pyo3 0.29.x`, `phf 0.11`, `rustls 0.23.46`, `hyper 1.12.0`. The bytes that will be published differ. | High | **discharged** | Release run `48320443284` (`publish_target: none`) on the release baseline `9053f4b`: 23 jobs green, the aggregate reports the 13 required entries on 10 platform tags, and its MANIFEST names source SHA `9053f4b`. |
| F3 | **The Milestone 338 named condition is not discharged.** The two latest scheduled Advisory scan runs failed against the pre-merge `main` `e6843eb`; the only green scan is a dispatch against the branch commit `b7469bd`. The merged-commit CI run `48306481493` had not concluded at review time. | High | **discharged** | CI run `48313363393` green on merged `main` `be51293` (`rust`, `supply-chain`, `python`, `python-free-threaded`, and both `platform-compile` legs); Advisory scan run `48313414585` green on the same SHA, recorded as a `workflow_dispatch` substitute for the scheduled scan; release-baseline re-run `48317115001` green on `9053f4b`. |
| F4 | **The free-threaded soak step is absent from the release procedure.** `docs/release-process.md` and `docs/release-contract.md` never mention the soak workflow, although `.github/workflows/free-threaded-soak.yml` exists and `ci.yml:296` exposes it as a manual dispatch requiring `release_run_id` and `commit`. The Milestone 332 records name `eggserve-0.2.5-cp314-cp314t-*.whl`, and the pending publication is the **first** to carry the `cp314-cp314t` family to PyPI. | Medium | open — procedure text; **covered operationally** by WP-D.2 | The soak ran against the new aggregate (run `48327130770`). The procedure text still needs the step; that correction belongs to a corrective pass. The evidence-binding limit this release exposed is recorded separately as **F12**. |
| F5 | **The maintainer procedure skips the `publish_target: none` rehearsal.** The documented dispatch command uses `publish_target: pypi` directly, and the ten-step procedure never produces a non-publishing aggregate. | Medium | open — procedure text; **covered operationally** by WP-D.1 | The `publish_target: none` rehearsal ran (run `48320443284`) and produced the aggregate the soak consumed. The procedure text needs the step; see F4's corrective-pass note. |
| F6 | **`eggnet-tls` must be published first, and the jump is `0.2.0` → `0.2.6`.** The published `0.2.0` predates the Milestone 324 identity-PEM bound, and every dependent requires `^0.2.6`, so `cargo publish` fails closed until `0.2.6` exists. Versions `0.2.1`–`0.2.5` will never exist on crates.io. | Informational | verified; **executed** | The documented order already puts `eggnet-tls` first, and WP-E followed it: `eggnet-tls 0.2.6` was published first, and every dependent was confirmed visible on the API and the sparse index before the next publish ran. |
| F7 | **`eggserve-h3` requirement skew.** `eggserve-core 0.5.2` and `eggserve-bin 0.2.4` require `eggserve-h3 = "0.5.0"` while h3 publishes as `0.5.2`. Caret-compatible, so `cargo publish` accepts it, and `scripts/check-crate-topology.py` deliberately pins only the `eggserve-server` authority. | Low | open, not a blocker; **not a publication obstacle** | `cargo publish` accepted the skew as expected. Raise to `^0.5.2` for consistency with the other intra-workspace floors Milestone 338 raised, in a corrective pass. Consumers resolving `eggserve-core 0.5.2` with `http3` enabled still receive h3 `0.5.2` — confirmed by the core+H3 registry-only fixture (§4.6.4). |
| F8 | **The CPython 3.15 prerelease workaround is stale.** The 3.15 lanes still carry `allow-prereleases: true`, but the successful release run resolved `3.15.2` — a final release, not an RC. Plan 268 Track F says to remove the flag once final 3.15 resolves. `scripts/check-release-workflow.py` currently asserts "3.15 prerelease resolution present", so the guard changes in the same edit. | Low | open | Remove in a corrective pass, together with the workflow guard assertion. Removing it is optional for the release: with the flag present the resolved interpreter is already final. |
| F9 | **`CHANGELOG.md` does not describe the shipping line.** Line 3 reads "## Unreleased — pending `0.5.2` patch line (Plans 320–339)"; neither Milestone 340 nor 341 appears in the file, and the Milestone 320 bullet records the tree as resolving `tokio 1.53.3` when it now resolves `tokio 1.54.1`. | Medium | **discharged** | The Milestone 340 and 341 entries and the corrected `tokio 1.54.1` figure are in `CHANGELOG.md` (commit `15319e1`), under the heading `## 0.5.2 — published 2026-12-09 (Plans 320–341)`. Plan 305 set the precedent: the changelog describes what changes. |
| F10 | **The Milestone 338 condition status is stale.** Its closure record and both registry rows still read "conditionally closed" even though PR #11 merged and CI on the merge SHA was green. | Low | **discharged** | The additive §11 discharge block was added to Milestone 338's closure record (commit `946dcb7`) naming CI run `48313363393` and Advisory scan run `48313414585`. The existing record was not rewritten: its Status line and §8 table still read "conditionally closed", while the live registry rows were moved to closed. |
| F11 | **No ref or CI gate on the release dispatch.** `release.yml` is dispatchable from any branch; the preflight records the SHA but nothing asserts it is on `main` or that routine CI was green on it. The procedure's step 2 ("verify the working tree is clean and routine CI is green") is a human check with no mechanical counterpart. | Low | open | Add a preflight assertion that the SHA is an ancestor of `main` in a corrective pass. The soak workflow already enforces the analogous "commit must equal the release run head SHA" rule. |
| F12 | **The free-threaded contention evidence binds to the rehearsal aggregate, not to the published archive bytes.** The soak consumed the `publish_target: none` aggregate of run `48320443284`; the publish run `48351654894` then **rebuilt** the wheel set from the same source SHA `9053f4b`, and the wheel build is not byte-reproducible. Measured (§4.6.7): on Linux x86_64 and macOS arm64 the 18 archive entries differ in only two — the embedded CycloneDX SBOM (a fresh `serialNumber` and `metadata.timestamp`) and the `RECORD` derived from it — so the soaked **payload** is byte-identical to the published wheel; on Windows x86_64 the native `.pyd` additionally differs by 24 bytes of PE COFF build stamp out of 3,120,128, with identical size and identical code. | Medium | open — **not a publication blocker** | The published wheels are the correct build of `9053f4b`, and all three free-threaded post-publish smoke lanes installed and ran the **published** wheels from PyPI. For the next line, make the procedure consume the publish run's own aggregate, or make the build reproducible (`SOURCE_DATE_EPOCH`, a fixed SBOM serial), so a contention record names the artifact a consumer installs. |
| F13 | **The macOS arm64 post-publish smoke lane could not acquire a hosted runner.** The `Post-publish smoke: macOS arm64 (CPython 3.11)` lane of run `48351654894` was cancelled on attempts 1 and 2 after the 15-minute runner-acquisition timeout with `runner_name: null` and `steps: []`, and remained queued on attempt 3. GitHub-hosted `macos-latest` arm64 capacity is exhausted on this repository. The same run's macOS arm64 **build** lanes and its macOS arm64 **free-threaded** post-publish smoke lane succeeded, so the capacity is intermittent. `macos-14` does not provision for this repository (the Plan 334 note in `release/wheel-matrix.toml`). | Low | **discharged** | Re-dispatched: the lane was cancelled on attempts 1, 2, and 3 for hosted-runner capacity (`runner_name: null`, `steps: []`) and **succeeded on attempt 4** on runner `GitHub Actions 1000098346`. The run's overall conclusion is `success` with all thirteen post-publish smoke lanes green. The procedure gap that lets a lane sit unassigned for 15 minutes is unchanged and belongs with the F4 corrective pass. |

### Severity summary

- **High:** F1, F2, F3 — F1 is remediated by this milestone's own
  registration; F2 and F3 are discharged by the publication, and F10
  discharges with F3.
- **Medium:** F4, F5, F9, F12 — F9 is discharged; F4 and F5 are
  procedure-text gaps this release covers operationally; F12 is a new
  evidence-binding finding the publication exposed.
- **Low:** F7, F8, F10, F11, F13 — none blocks the publication. F10 and F13
  are discharged; F7, F8, and F11 are open procedure-text or hygiene items.
- **Informational:** F6 — verified and executed.

## 8. Recommendation

**Closed.** The `0.5.2` patch line is published and verified against the
live registries.

- All seven crates are on crates.io at the selected versions, published in
  dependency order with registry-visibility confirmation between steps;
  none yanked (§4.6.1).
- The `eggserve 0.5.2` wheel is on PyPI with 13 files on 10 platform
  tags, including the three Stable `cp314-cp314t` free-threaded wheels
  (§4.6.2).
- Exact-SHA hosted CI (`48317096590`) and the Advisory scan
  (`48317115001`) are green on the release baseline `9053f4b`.
- The release aggregate (`48320443284`) and the free-threaded soak
  (`48327130770`) are green.
- All thirteen post-publish smoke lanes are green on the **published**
  wheels, including the three free-threaded GIL-free assertions; the macOS
  arm64 lane needed four attempts for hosted-runner capacity (F13).
- Six registry-only consumer fixtures resolve and build against the live
  registry (§4.6.4).
- The annotated tag `v0.5.2` and the GitHub Release "0.5.2 release line"
  exist (§4.6.5).

Two items remain open and belong to a **separate corrective pass**, per
`plans/003-planning-process.md` §7:

1. **F12 (Medium)** — the free-threaded contention evidence binds to the
   rehearsal aggregate rather than to the published archive bytes, because
   the wheel build is not byte-reproducible. The procedure should consume
   the publish run's own aggregate, or the build should be made
   reproducible (`SOURCE_DATE_EPOCH`, a fixed SBOM serial), so a
   contention record names the artifact a consumer actually installs.
2. **F4, F5, F7, F8, F11** — the procedure-text and hygiene findings the
   publication deliberately did not fold in, plus the absence of a
   runner-capacity guard that let a smoke lane sit unassigned for 15
   minutes (F13's underlying cause).

No version, manifest requirement, source, public API, capability,
feature-gate, or support tier changed. No dependency was added or
removed. No advisory was ignored, no `[patch]` or git source was added,
and no lockfile was hand-edited.
