# Python Facade Milestone 336 — Free-threaded record and tier consistency

Status: ready for handoff (hard dependency: Milestone 330; supports Milestone 332)

Repository baseline: merged `main` `e6843eb` (PR #9). The shipped tier is
**Beta**; two closure records and a test count contradict that state.

Source roadmap:

- `plans/subsystems/python-facade-roadmap.md#7` (milestones)

Long-term requirements:

- `plans/000-long-term-specification.md#2`
- `plans/003-planning-process.md#2.5` (closure records) and `#7` (corrective
  passes)

Applicable ADRs: none.

Primary class: polish (audit-trail correctness). No product, tier, or runtime
change.

## 1. Objective

Make the merged free-threaded records internally consistent without rewriting
history:

1. Add correction blocks to the two closure records that still contain a
   Stable statement their own header reverses.
2. Reconcile the suite-count contradiction (`861` versus `864`) with a
   recorded recount, or record it as an explicit unresolved gap.
3. Sweep the registry, roadmap, and tier-bearing docs for the same stale
   count or tier text.

The shipped tier stays Beta. Milestone 332 remains the only promotion owner.

## 2. Why this milestone is ready

- The contradictions are concrete and quoted in Section 3; no interpretation
  is required.
- The repository already uses header amendment blocks for exactly this
  purpose, so the correction shape is established.
- No product file needs to change.

## 3. Current implementation evidence

### 3.1 Closure 333 contradicts its own header

`plans/closure/python-facade/333-free-threaded-cpython-314t-staged-support.md`:

- header, line 5: "the Beta tier is unchanged";
- §11, line 279: "the family is now Stable".

The §11 sentence is also contradicted by `docs/toolchain-support.md:100`
and by the classifier (`Free Threading :: 2 - Beta`).

### 3.2 Closure 334 still records the Stable promotion as applied

`plans/closure/python-facade/334-free-threaded-314t-qualification-and-tier-decision.md`:

- header, lines 3-7: the promotion "is **reversed**" and the family is
  **Beta**;
- §7, lines 175-187: "**Promote to Stable**" and
  "`EXPECTED_FREE_THREADING_TIER = 3`", presented as applied in the change
  set.

The body is the branch's original decision; the header is the merge
amendment. A reader who starts at §7 can still conclude Stable.

### 3.3 The suite count is unreconciled

- `plans/closure/python-facade/333-...md:144,148,172,174`: `Ran 861 tests`
  (macOS 3.14.5t, macOS GIL, CI ubuntu 3.14.10t, CI ubuntu GIL).
- `plans/closure/python-facade/330-...md:133-134`: "**864 tests, OK**" for
  the same two lanes on the merged export.

The +3 is not explained anywhere. `/tmp/ft-venv` from the merge is gone, so
the audit could not reproduce either count. This is an audit-trail defect,
not a product defect; the suite passed in both records.

### 3.4 Why the original verification did not catch it

Closure 334 was written before the merge; closure 330 added the merged count
without re-running the branch closure's count check. The header amendment was
added during the merge but the body was left as authored. No gate compares
closure prose to the classifier.

## 4. Invariants that must not regress

- The shipped tier stays **Beta** until Milestone 332 closes.
- Historical body text is preserved; corrections are additive blocks, not
  rewrites or deletions.
- No product code, classifier, script, workflow, or dependency changes.
- No claim is invented: an unrun recount is recorded as unrun.

## 5. Scope

### In scope

- Correction blocks in closures 333 and 334.
- A recorded recount (or an explicit unresolved record) for `861`/`864`.
- A correction block in closure 330 if its count is superseded.
- Registry/roadmap/doc count and tier-text sweep.

### Explicitly out of scope

- Changing the tier or the classifier (Milestone 332).
- Rewriting the branch's promotion narrative.
- Re-qualifying the wheel family.
- Any code or test change.

## 6. Required production changes

### Crates and ownership

None.

### Config and policy

None.

### Protocol and compatibility

None.

### Runtime and concurrency

None.

### Frontend or operator surface

None. The Python package metadata is untouched.

### Documentation and static guards

Closure records, the registry, and the roadmap. No new gate is required; the
existing tier gate remains the machine authority.

## 7. Ordered work packages

### Work package A — Correction blocks

Intent: make the two records self-consistent at every entry point.

Required changes:

- In closure 333, add a `> **Correction — Milestone 336 (2026-12-06).**`
  block immediately after the existing header amendment, naming §11 line 279
  and stating that the tier is Beta.
- In closure 334, add the same correction block immediately after the header
  amendment, naming §7 lines 175-187 and stating that the Stable diff was
  reversed and Plan 332 owns the only promotion.
- Do not delete or rewrite the original body text.

Acceptance evidence: reading only the header plus §7/§11 yields Beta; a grep
for "now Stable" and "Promote to Stable" finds only the historical text
inside the corrected records.

### Work package B — Recorded recount

Intent: settle `861` versus `864` with evidence, not a guess.

Required changes:

- Build the installed wheel from the correction commit with the 3.14t
  interpreter and run `PYTHON=<3.14t> bash scripts/test-python-wheel.sh`;
  record the exact command, commit, interpreter build, and the
  `Ran N tests` line.
- Repeat with a GIL 3.14 interpreter; record the same.
- If the difference is explained by tests added between the branch closure
  and the merge, name the added tests. If it cannot be reproduced, record the
  discrepancy as unresolved and do not pick a number.
- Add a correction block to closure 330 only if its `864` is superseded.

Acceptance evidence: an exact count tied to a commit and interpreter, or an
explicit unresolved statement. Never both.

### Work package C — Control-surface sweep

Intent: no stale count or tier text outside the corrected records.

Required changes:

- Search `plans/`, `docs/`, and the agent skill for `861`, `864`,
  "now Stable", and "Promote to Stable".
- Update live surfaces (registry, roadmap) to the authoritative count or to
  "unresolved"; leave historical records alone.
- Do not change the tier authority (`docs/toolchain-support.md`).

Acceptance evidence: the grep result is listed in the closure with each hit
classified (historical / live-updated / false positive).

## 8. Failure, cancellation, restart, and contention semantics

- An unavailable 3.14t interpreter is a blocker for Work package B only;
  Work packages A and C still close.
- A recount that disagrees with both recorded numbers is recorded; do not
  adjust the number to fit the prose.
- No retry loop that hides a flaky run; a failed suite is a finding.

## 9. Compatibility and migration

- Docs/records only; no install, API, or wire behavior.
- The correction blocks are additive and do not change any plan number.

## 10. Required tests

### Focused checks

- `git grep -nE '861|864|now Stable|Promote to Stable'` over `plans/`,
  `docs/`, and `.opencode/skills/eggserve-dev/`.
- `python3 scripts/check-python-release-metadata.py` (tier gate unchanged).

### Integration checks

- `PYTHON=<3.14t> bash scripts/test-python-wheel.sh` and the GIL lane, only
  if the recount is performed.

### Negative checks

- A mutation that removes a correction block must be visible in review; no
  automated guard is added.

## 11. Required verification commands

```bash
python3 scripts/check-python-release-metadata.py
git grep -nE '861|864|now Stable|Promote to Stable' -- plans docs .opencode
# recount (only when the interpreter is available)
PYTHON=<3.14t> bash scripts/test-python-wheel.sh
PYTHON=<3.14> bash scripts/test-python-wheel.sh
```

Do not claim a recount that was not run.

## 12. Documentation updates

- Closures 333 and 334 (correction blocks).
- Closure 330 (only if its count is superseded).
- `plans/registry.md` and `plans/subsystems/python-facade-roadmap.md` for
  the live count/status.
- No tier-bearing doc changes.

## 13. Acceptance criteria

1. Closures 333 and 334 each state Beta at their header and carry a
   correction block covering the contradictory section.
2. The suite count is either reconciled with a recorded run or explicitly
   marked unresolved; no number is asserted without evidence.
3. Live planning surfaces agree with the outcome.
4. No product, tier, classifier, workflow, or test file changes.
5. No historical body text is deleted or rewritten.

## 14. Stop conditions

Stop and report when:

- a correction would require rewriting an accepted closure body instead of
  adding a block;
- the recount requires an interpreter that is not available;
- the sweep finds a tier contradiction outside the two named records that
  belongs to Milestone 332 (do not fix the tier here);
- the work would change the classifier or any published claim.

## 15. Closure evidence required

- The two correction blocks with their file paths.
- The recount command, commit, interpreter build, and exact `Ran N tests`
  line, or the explicit unresolved statement.
- The sweep output with each hit classified.
- Confirmation that no product or tier file changed.

## 16. Handoff notes

- The shipped tier is Beta; this milestone records that truth, it does not
  decide it.
- Use additive blocks. The repository's merge amendments are the precedent.
- If you cannot reproduce `861` or `864`, say so. An honest gap is better
  than a third number.
- Do not "clean up" the branch promotion narrative; it is history.
