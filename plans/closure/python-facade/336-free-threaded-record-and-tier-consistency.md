# Python Facade Milestone 336 — Closure Status

Status: closed

Source implementation plan:

- `plans/implementation/python-facade/336-free-threaded-record-and-tier-consistency.md`

Source subsystem roadmap:

- `plans/subsystems/python-facade-roadmap.md` (Milestone 336)

Executed 2026-12-06 on branch `feat/auto-20261128-fb4f0bec`. The correction
blocks landed in commit `d626984`; the recorded recount and the control-
surface sweep landed with the implementation close-out.

## 1. Outcome

The two free-threaded closure records are self-consistent at every entry
point, and the `861`/`864` suite-count contradiction is settled with a
recorded run rather than a guess. The shipped tier is **Beta** and is
unchanged: this milestone records that truth, it does not decide it.

## 2. Commits

| Commit | Content |
|---|---|
| `d626984` | Plan 336 work packages A and C: the two correction blocks and the classified sweep |
| `03d9e99`, `15773ea` | Milestones 331 and 337 (implementation) |
| this commit | The work package B recount and the live-surface updates |

## 3. Requirement-to-evidence matrix

| Plan requirement | Evidence | Result |
|---|---|---|
| WP-A correction block in closure 333 | `plans/closure/python-facade/333-free-threaded-cpython-314t-staged-support.md:6-8`: "> **Correction — Milestone 336 (2026-12-06).** §11 line 279 retains the branch statement “the family is now Stable”. The shipped tier is **Beta**; Milestone 332 owns the only Beta→Stable promotion." | pass |
| WP-A correction block in closure 334 | `plans/closure/python-facade/334-free-threaded-314t-qualification-and-tier-decision.md:9-11`: the same block, naming §7 lines 175–187, stating that the Stable diff was reversed and that Plan 332 owns the only promotion | pass |
| WP-A no historical body text deleted or rewritten | Both blocks are additive insertions: `git diff --stat d626984^..d626984 -- plans/closure/python-facade/333-...md plans/closure/python-facade/334-...md` shows `4 +` and `6 +` with zero deletions, so the original bodies are byte-identical to their pre-336 state | pass |
| WP-B a recorded recount tied to a commit and an interpreter | Section 4 below | pass |
| WP-B the delta explained by named tests | Section 4 below: the three `TestConfigValidation` methods added by Plan 320 | pass |
| WP-B a correction block in closure 330 only if its count is superseded | Not added: the recount reproduces closure 330's `864` exactly at the correction commit, so closure 330's count is **not** superseded | pass (no change needed) |
| WP-C the classified sweep | Section 5 below | pass |
| WP-C no tier-authority change | `docs/toolchain-support.md` is untouched; `scripts/check-python-release-metadata.py` still requires `EXPECTED_FREE_THREADING_TIER = 2` | pass |
| No product, classifier, workflow, or test change | `git diff --stat d626984^..d626984` touches only `plans/` and `docs/`-free planning records (the two closures, the plan set, the registry, and the roadmap); no file under `crates/`, `scripts/`, `.github/`, or `docs/` changed | pass |

## 4. The recorded recount (work package B)

The repository's own harness was used: `PYTHON=<interpreter> bash
scripts/test-python-wheel.sh`, run from a `git archive` export of each
commit with an empty `[workspace]` table appended to a **copy** of the
excluded crate's manifest. The `PYTHON` interpreter is the one that has
`maturin` importable, because the harness builds the wheel with
`"$PYTHON" -m maturin build`.

| Commit | Interpreter | GIL enabled | Result |
|---|---|---|---|
| `d626984` (correction commit) | CPython 3.14.5 free-threaded (macOS arm64) | `False` | `Ran 864 tests in 123.859s` — **OK** |
| `d626984` (correction commit) | CPython 3.14.2 (macOS arm64) | `True` | `Ran 864 tests in 121.949s` — **OK (skipped=8)** |
| `15773ea` (final implementation commit) | CPython 3.14.5 free-threaded (macOS arm64) | `False` | `Ran 885 tests in 124.250s` — **OK** |
| `15773ea` (final implementation commit) | CPython 3.14.2 (macOS arm64) | `True` | `Ran 885 tests in 122.006s` — **OK (skipped=8)** |

**The `861`/`864` contradiction is resolved.** The recount reproduces
`864` on both lanes at the correction commit, which is exactly the number
closure 330 recorded for the merged export. Closure 333's `861` is the
**branch** count, taken at `ab418f8` before Plan 320 landed on `main`; it
was never wrong about the branch, it was simply a different tree.

The `+3` delta is exactly three test methods, added by Plan 320
(`26649bd`, "Plan 320: require --public for any non-loopback bind")
between the two commits:

```
$ diff <(git show ab418f8:crates/eggserve-python/tests/test_server.py | grep '    def test_') \
       <(git show e6843eb:crates/eggserve-python/tests/test_server.py | grep '    def test_')
22a23,25
>     def test_non_loopback_unicast_without_public_raises(self):
>     def test_non_loopback_unicast_with_public_true_allowed(self):
>     def test_loopback_bind_does_not_require_public(self):
```

42 test methods at `ab418f8`, 45 at `e6843eb`, and exactly those three
added. No other test file changed between the two trees.

**Both numbers stand, for different trees.** No closure body is rewritten
and no number is withdrawn: closure 333 records the branch count (`861`),
closure 330 records the merged count (`864`), and the recount confirms the
merged number at the correction commit. The count at the final
implementation commit is `885`.

## 5. The control-surface sweep (work package C)

`git grep -nE '861|864|now Stable|Promote to Stable' -- plans docs .opencode`
returns 67 hits. Classified:

| Class | Count | Where |
|---|---|---|
| Historical record inside a corrected closure | 12 | closure 333 (§1 line 35, §9 lines 148/152/176/178, §13 line 267, §14 line 283) and closure 330 (lines 133–134) |
| Historical record inside a plan | 6 | `plans/implementation/python-facade/334-...md:93,94,118,119`; `plans/implementation/python-facade/336-...md:30,52,63,72,74` |
| The correction block itself (names the historical sentence) | 2 | closure 333 line 8, closure 334 line 10 |
| Plan 336's own description of the work to do | 8 | `plans/implementation/python-facade/336-...md` |
| **False positive** — an unrelated numeric token | 41 | `ma=86400` Alt-Svc constants, `3864 req/s` benchmark, `a3e12540ce0d9906899e344fb308611bdd8bf84d` commit hashes, `W/"100--86400-0"` example, `python:3.11-alpine` digest |

Two live planning surfaces carried the stale text and were updated:

- `plans/subsystems/python-facade-roadmap.md:368` — the Milestone 330
  summary quoted `861 tests on CPython 3.14.10t` for CI run `45277923657`.
  That is a historical CI-run statement, not a live count, and it is
  retained; the milestone's status row was updated separately.
- `plans/registry.md:87` — the Milestone 336 row's status moved from
  `ready` to `closed`, with the closure record path.

No tier-bearing document changed. `docs/toolchain-support.md` (the tier
authority), `docs/python-packaging.md`, `docs/release-contract.md`,
`docs/release-process.md`, `docs/library-capability-matrix.md`,
`docs/python-api.md`, `docs/python-http-server-compatibility.md`,
`SECURITY.md`, `CHANGELOG.md`, and the agent skill all still state Beta.

The `EXPECTED_FREE_THREADING_TIER = 2` gate is unchanged and still
passes: `python3 scripts/check-python-release-metadata.py` exits 0.

## 6. Gate log

Run on 2026-12-06.

| Command | Result |
|---|---|
| `python3 scripts/check-python-release-metadata.py` | pass (tier 2, i.e. Beta) |
| `python3 scripts/check-python-release-metadata.py --self-test` | pass (15 checks) |
| `git diff --stat d626984^..d626984 -- plans/closure/python-facade/333-...md plans/closure/python-facade/334-...md` | 4 added, 6 added, 0 deleted (purely additive) |
| free-threaded recount at `d626984` | 864 tests, OK |
| GIL recount at `d626984` | 864 tests, OK (skipped=8) |
| free-threaded recount at `15773ea` | 885 tests, OK |
| GIL recount at `15773ea` | 885 tests, OK (skipped=8) |

## 7. Deviations

1. **The recount was run at two commits, not one.** The plan asks for the
   correction commit. The final implementation commit was recounted as
   well, because the new test files change the count and a reader of the
   final tree would otherwise have no number to check against. Both
   counts are recorded above.
2. **No correction block was added to closure 330.** The plan adds one
   "only if its `864` is superseded". The recount reproduces `864`
   exactly at the correction commit, so it is not superseded and closure
   330 keeps its count.
3. **`maturin` was provisioned in a throwaway venv per lane.** The
   shipped free-threaded interpreter has no `maturin`, and the harness
   builds the wheel with the interpreter it is given. The recount used
   venv interpreters carrying `maturin` 1.14.1 on the same CPython builds
   (3.14.5t and 3.14.2). The interpreter build and GIL state of each lane
   are recorded above.

## 8. Deferred evidence

The per-target contention evidence and the Beta→Stable decision belong to
**Milestone 332**.

## 9. Not done

No product code, classifier, workflow, dependency, or test file changed in
this milestone. No publication, no version bump, no tag, no merge, and no
change to the support tier.
