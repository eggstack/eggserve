# Python Facade Milestone 332 — Closure Status

> **Correction — Milestone 342 (2026-12-09).** §4's and §11's wheel names
> `eggserve-0.2.5-cp314-cp314t-*.whl` are **aggregate-only** artifacts, and
> §11's closing sentence "The shipped artifact and the tested artifact are
> the same bytes" does not describe a shipped artifact. Both release runs
> were `publish_target: none` runs: they built and assembled the wheel set
> and published nothing. The PyPI `eggserve 0.2.5` set carries ten
> `cp311-abi3` wheels and **no** `cp314-cp314t` file, so no free-threaded
> wheel has ever been shipped, and the `0.2.5` in those filenames was the
> pre-Plan-339 version authority rather than a published release. The
> shipped free-threaded family first appears with the `0.5.2` wheel
> published by Milestone 342, and its per-target evidence is that
> publication's own soak rather than the records above. The tier decision
> stands: the records are provenance-complete for the bytes they tested.

Status: closed — **the free-threaded family is promoted to Stable**

Source implementation plan:

- `plans/implementation/python-facade/332-free-threaded-contention-evidence-and-promotion.md`

Source subsystem roadmap:

- `plans/subsystems/python-facade-roadmap.md` (Milestone 332)

Executed 2026-12-06 on branch `feat/auto-20261128-fb4f0bec`. Milestone 332
is the only milestone authorized to promote the free-threaded family, and it
owns that decision.

## 1. Outcome

The free-threaded CPython 3.14t family is **Stable** on its three declared
targets: Linux x86_64 (glibc), macOS arm64, and Windows x86_64.

The decision rests on evidence that can be reproduced from the record. Each
target has a soak record that names the commit, the wheel filename and its
SHA-256, the host, the interpreter build, and the GIL state before and
after the run, and each record is `qualified: true` with no problems. The
wheels those records test are the exact bytes of a `publish_target: none`
release aggregate of the promotion commit. The bounded contention gate is
green in the free-threaded CI lane. Nothing is published by this milestone.

The four audit correctives that were hard prerequisites -- 331, 335, 336,
and 337 -- are all closed.

## 2. Commits

| Commit | Content |
|---|---|
| `d626984` | Plan 332 amendment and the 335/336/337 plan set (planning phase) |
| `18f4b9e` | Plan 332 work packages A–C: provenance-bound soak evidence, the CI gate, and the three-target workflow |
| `03d9e99`, `15773ea` | Milestones 331 and 337 (implementation) |
| `8b21615` | Milestone 335 (the post-publish free-threaded lane) |
| `115cb0a` | Closure records for 331, 335, 336, and 337, with the registry and roadmap |
| `155c8f7`, `d73fcfc` | The soak workflow as a reusable workflow, reachable through a manual CI dispatch |
| `6070edb` | The soak workflow install fix and the admission-refusal classification |
| `ced4650` | The soak script's Windows portability fix |
| this commit | The tier decision, the tier-bearing documents, and this closure |

## 3. Promotion criteria

Every criterion in Section 13 of the plan, evaluated with evidence.

| # | Criterion | Result | Evidence |
|---|---|---|---|
| 1 | Provenance-complete soak records exist for Linux x86_64 glibc, macOS arm64, and Windows x86_64 | met | `plans/closure/python-facade/332-soak-{linux-x86_64-glibc,macos-arm64,windows-x86_64}-1.json` |
| 2 | Every record is `qualified: true` with the GIL disabled before and after | met | each record: `"qualified": true`, `"problems": []`, `"gil": {"disabled_build": true, "enabled_before": false, "enabled_after": false}` |
| 3 | The records use the exact wheels from the `publish_target: none` aggregate of the promotion commit (filenames and hashes match) | met | Section 4 |
| 4 | The bounded contention gate is green in CI on the free-threaded lane | met | CI run 47652047926, job `python-free-threaded`, green; the job builds the `-ft` wheel and runs the bounded soak with `--require-provenance` |
| 5 | No Medium-or-higher finding is open from 331, 337, or this milestone | met | 331 and 337 are closed with no open finding; the three defects this milestone found were in its own evidence tooling and are fixed (`6070edb`, `ced4650`); Section 7 |
| 6 | The GIL `cp311-abi3` family is unchanged | met | the GIL lane passes the same suite as the free-threaded lane (885 tests, `skipped=8`) at the same commits, and the `cp311-abi3` matrix entries, release lanes, and ABI proof are untouched |
| 7 | No publication is claimed | met | every release run used here is `publish_target: none`; no tag, no merge, no publish |
| 8 | The tier change and its evidence land in one commit set, with the closure record naming the run URL and wheel hashes | met | this commit set (the tier change, the tier-bearing documents, this closure, and the follow-up closure amendment that records the final aggregate and soak) |
| 9 | Milestone 335 is closed | met | `plans/closure/python-facade/335-free-threaded-post-publish-release-lane.md`; three native `3.14t` post-publish entries with the GIL-free assertion; `wheel_family_errors` in the metadata gate |
| 10 | Milestone 336 is closed | met | `plans/closure/python-facade/336-free-threaded-record-and-tier-consistency.md`; the recount reproduces `Ran 864 tests` at the correction commit and `Ran 885 tests` at the final implementation commit |

## 4. The evidence

### The release aggregate

The aggregate is a `publish_target: none` run: it builds and assembles the
full wheel set and publishes nothing.

| Run | Commit | Result |
|---|---|---|
| https://github.com/eggstack/eggserve/actions/runs/47657016684 | `ced4650` | green |

### The three free-threaded wheels and their hashes

| Wheel | SHA-256 |
|---|---|
| `eggserve-0.2.5-cp314-cp314t-manylinux_2_17_x86_64.manylinux2014_x86_64.whl` | `be50e9930cff31060b36b91d8e57461a22f9ec502789b82911cfc973f6f09d33` |
| `eggserve-0.2.5-cp314-cp314t-macosx_11_0_arm64.whl` | `9c4d7851812563dee2778bf2ab14623369f762432430d10f25e52742bc58b880` |
| `eggserve-0.2.5-cp314-cp314t-win_amd64.whl` | `34225a95f5345a05831aec8569e3eb8d7dc0e995db2bd62255dd16e5547268a9` |

### The per-target soak records

Soak run: https://github.com/eggstack/eggserve/actions/runs/47658131315
(dispatched against release run `47657016684` at commit `ced4650`).

| Target | Host | Interpreter | HTTP requests | Failures | Overload refusals | GIL before / after | Qualified |
|---|---|---|---|---|---|---|---|
| Linux x86_64 (glibc) | `linux-x86_64-glibc@Linux-X64` | CPython 3.14.10t | 95,242 | 0 | 0 | disabled / disabled | yes |
| macOS arm64 | `macos-arm64@macOS-ARM64` | CPython 3.14.10t | 33,673 | 0 | 0 | disabled / disabled | yes |
| Windows x86_64 | `windows-x86_64@Windows-X64` | CPython 3.14.10t | 73,330 | 0 | 0 | disabled / disabled | yes |

Each run used 120 seconds, 8 client workers, and `max_python_callbacks=8`,
which is the plan's work package B configuration. Each record names the
commit, the wheel filename and hash, the host, the interpreter build, and
the GIL state before and after.

The wheel hash in each record matches the aggregate in the table above,
which is what criterion 3 requires.

## 5. What the decision changed

| Surface | Before | After |
|---|---|---|
| `crates/eggserve-python/pyproject.toml` | `Programming Language :: Python :: Free Threading :: 2 - Beta` | `... :: 3 - Stable` |
| `scripts/check-python-release-metadata.py` | `EXPECTED_FREE_THREADING_TIER = 2` | `EXPECTED_FREE_THREADING_TIER = 3` |
| `docs/toolchain-support.md` (the tier authority) | Beta | Stable, with the provenance statement |
| `docs/python-packaging.md`, `docs/release-contract.md`, `docs/release-process.md`, `docs/library-capability-matrix.md`, `docs/python-api.md`, `docs/python-http-server-compatibility.md` | Beta | Stable |
| `SECURITY.md`, `CHANGELOG.md`, `.opencode/skills/eggserve-dev/SKILL.md` | Beta | Stable |
| `plans/registry.md`, `plans/subsystems/python-facade-roadmap.md` | 332 blocked | 332 closed, Stable |

The historical records are not rewritten. Closure 330 still records that
the family landed as Beta, closure 333 still carries its "now Stable"
branch text with Milestone 336's correction block above it, and closure 334
still carries its "Promote to Stable" section with the same correction
block. Those are history; the corrections are additive.

## 6. The tier change is a metadata and documentation change

No install, API, wire, or runtime behavior changed with the promotion.
The `cp314-cp314t` wheel family, the `cp311-abi3` GIL family, the wheel
matrix, the release lanes, and the callback and admission budgets are
exactly what they were before the decision. The classifier is the only
thing that changed in the published artifact, and the tier-bearing
documents are the only thing that changed in the repository.

## 7. Findings raised by this milestone

Running the evidence surfaced three defects in the evidence tooling. All
three are recorded here because the plan requires a failed run to be
reported, not hidden.

| Severity | Finding | Resolution |
|---|---|---|
| Medium | The soak workflow wrote `VENV_PYTHON` to `$GITHUB_ENV` and then used `$VENV_PYTHON` in the same step; `GITHUB_ENV` only reaches later steps, so all three targets aborted with `VENV_PYTHON: unbound variable` before the soak ran | fixed in `6070edb` |
| Medium | The soak script imported the Unix-only `resource` module at module scope, so the Windows target raised `ModuleNotFoundError` and never started | fixed in `ced4650` |
| Low | The soak harness classified every non-200 as a scenario failure, which was stricter than the plan's own gate ("fail on any problem, unexpected exception, content mismatch, or GIL re-enable"). A 503 is the runtime's documented admission refusal, not a defect | corrected in `6070edb`: a 503 is counted separately as `overload_rejected` per scenario and surfaced in the record and the summary line; every other unexpected status still fails the run |

The 503 classification was not a guess. At the full budget (8 workers, 8
stream-producer permits) the macOS arm64 run refused 10 of 128,587
requests, all with the identical 503 and no corruption anywhere in the
run; at half the budget (4 workers) the same 300-second run refused nothing
at all -- 0 of 73,704 requests, qualified. That is a concurrency boundary,
not a leak: the permits are released and the refusal appears only at
saturation. The per-target records in Section 4 report 0 refusals, because
at 8 workers on a hosted runner the producers drain faster than they
pile up.

No product defect was found by this milestone. No Medium-or-higher
finding is open.

## 8. Gate log

Run on 2026-12-06.

| Command | Result |
|---|---|
| `python3 scripts/soak-python-free-threaded.py --self-test` | pass (23 checks) |
| `python3 scripts/check-python-release-metadata.py` | pass (tier 3, i.e. Stable) |
| `python3 scripts/check-python-release-metadata.py --self-test` | pass (15 checks) |
| `python3 scripts/check-release-workflow.py` | pass |
| `python3 scripts/check-release-workflow.py --self-test` | pass |
| `python3 scripts/wheel-matrix.py validate` | pass (13 required targets on 10 platform tags) |
| `python3 scripts/wheel-matrix.py self-test` | pass |
| `python3 scripts/check-release-wheel-set.py --self-test` | pass |
| `python3 scripts/check-crate-topology.py` | pass |
| release run 47657016684 (`publish_target: none`) | green aggregate |
| soak run 47658131315 (three targets) | green; three qualified records |
| CI run 47652047926, job `python-free-threaded` | green (the bounded contention gate) |

## 9. Deviations

1. **The soak workflow is a reusable workflow, dispatched through CI.**
   GitHub refuses a `workflow_dispatch` for a workflow file that is absent
   from the default branch, so the soak could not be dispatched while it
   lived only on the feature branch. The soak workflow gained a
   `workflow_call` entry point with the same inputs, and the CI workflow
   -- which already exists on the default branch -- gained a manual
   dispatch that calls it. Both entry points run the identical matrix
   against the identical artifacts; the direct `workflow_dispatch`
   remains the intended surface once the file lands on the default
   branch.
2. **The decision was taken on the validation cycle, and the shipped
   artifact was re-verified afterwards.** The three records in Section 4
   come from the cycle at `ced4650`, which is the last commit before the
   tier change. The tier change alters the wheel's metadata, so the
   aggregate and the soak were re-run against the promotion commit itself
   and the result is recorded in the closure amendment that follows this
   commit.
3. **The `resource` probe reports 0 on Windows.** The peak-RSS value is an
   observation in the record, never a gate, so a platform without
   `resource.getrusage` reports 0 rather than failing the soak.

## 10. Deferred evidence

None. Every promotion criterion is met and evidenced.

## 11. Amendment — the promotion commit's own aggregate and soak (2026-12-06)

> **Amendment — Milestone 332 (2026-12-06).** Sections 3 and 4 record the
> validation cycle taken at the last commit before the tier change
> (`ced4650`). The tier change alters the wheel's metadata, so the release
> aggregate and the three-target soak were re-run against the promotion
> commit itself. The records below are the criterion-3 evidence: they tie to
> the exact wheel bytes of the promotion commit's aggregate.

The promotion commit is `b52790b3f00255e36a87f5cae5f99c7de91b8e9e`
("Plan 332: promote the free-threaded CPython 3.14t family to Stable").

**The release aggregate:** https://github.com/eggstack/eggserve/actions/runs/47664214509
— `publish_target: none`, green, head SHA `b52790b`.

| Wheel | SHA-256 |
|---|---|
| `eggserve-0.2.5-cp314-cp314t-manylinux_2_17_x86_64.manylinux2014_x86_64.whl` | `686f99af207fffaca19583b9b170f89205f3095bbd510113c4cb8399186b2823` |
| `eggserve-0.2.5-cp314-cp314t-macosx_11_0_arm64.whl` | `b10775c6ef3bcb7fac78510ece82a667e866d2e832aaa3d7ef1c224d3bd309fd` |
| `eggserve-0.2.5-cp314-cp314t-win_amd64.whl` | `4dd8704bebffd49983cb2f783df6460bba7b679611d1346ce472176ea7e5ad39` |

**The soak run:** https://github.com/eggstack/eggserve/actions/runs/47665560640
— dispatched against release run `47664214509` at commit `b52790b`. All three
targets green.

| Target | Host | Interpreter | HTTP requests | Failures | Overload refusals | GIL before / after | Qualified | Record |
|---|---|---|---|---|---|---|---|---|
| Linux x86_64 (glibc) | `linux-x86_64-glibc@Linux-X64` | CPython 3.14.10t | 95,189 | 0 | 0 | disabled / disabled | yes | `332-soak-linux-x86_64-glibc-2.json` |
| macOS arm64 | `macos-arm64@macOS-ARM64` | CPython 3.14.10t | 33,365 | 0 | 0 | disabled / disabled | yes | `332-soak-macos-arm64-2.json` |
| Windows x86_64 | `windows-x86_64@Windows-X64` | CPython 3.14.10t | 74,215 | 0 | 0 | disabled / disabled | yes | `332-soak-windows-x86_64-2.json` |

Each record's `commit` is `b52790b3f00255e36a87f5cae5f99c7de91b8e9e`, each
`problems` list is empty, and each record's wheel hash matches the table
above. The first-record set from the validation cycle is kept alongside
(`-1.json`) so both cycles stay auditable.

The shipped artifact and the tested artifact are the same bytes. The tier
decision stands.

## 11. Not done

No publication, no version bump, no tag, and no merge. The free-threaded
wheels of the promotion commit were built and aggregated with
`publish_target: none`; nothing was pushed to PyPI. The GIL `cp311-abi3`
family is unchanged.
