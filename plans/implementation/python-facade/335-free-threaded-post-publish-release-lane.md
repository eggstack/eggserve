# Python Facade Milestone 335 — Free-threaded post-publish release lane and wheel-tag guard

Status: ready for handoff (hard dependency: Milestone 330; supports Milestone 332)

Repository baseline: merged `main` `e6843eb` (PR #9), where the free-threaded
`cp314-cp314t` family is **Beta**. This milestone corrects two release-time
gaps found by the 2026-12-06 post-merge audit; it does not change the tier.

Source roadmap:

- `plans/subsystems/python-facade-roadmap.md#7` (milestones)

Long-term requirements:

- `plans/000-long-term-specification.md#2`
- `plans/002-long-term-roadmap.md` (phase 4)

Applicable ADRs: none.

Primary class: infrastructure (release coverage). The user-visible outcome is
that the release-process contract becomes true for the Beta family.

## 1. Objective

Make the released free-threaded family covered end to end:

1. The post-publish install check exercises a `cp314-cp314t` wheel and asserts
   the GIL stays disabled, not only the GIL wheels.
2. The cheap metadata gate rejects a wrong wheel family when a free-threaded
   wheel is expected, instead of accepting any string that contains a family
   token.
3. Both properties are covered by the existing self-tests, so a future edit
   cannot silently remove them.

No product behavior, wheel tag, platform, or tier change.

## 2. Why this milestone is ready

- The Beta family exists and its release aggregate is fail-closed
  (`release/wheel-matrix.toml`: 13 required pairs on 10 tags; three
  `cp314t` entries; `scripts/check-release-wheel-set.py`).
- The pre-publish lane already asserts the GIL-free property
  (`.github/workflows/release.yml:145,149`;
  `scripts/test-python-wheel.sh:139-142`).
- The gaps are narrow and independently verifiable: a missing matrix entry and
  a substring check.

## 3. Current implementation evidence

### 3.1 Post-publish smoke is GIL-only

`.github/workflows/release.yml:445-504` defines the post-publish matrix with
ten entries and no `3.14t` interpreter. `docs/release-process.md:34-35`
promises that the free-threaded build and smoke run "with python3.14t and an
explicit GIL-free assertion". That promise is true before publish (the build
job) but not after publish, where the check installs from the index.

Consequence: a defect that affects only the `cp314-cp314t` tags after index
publication would not be observed by the post-publish lane. The aggregate
still fails closed on missing wheels, so this is defense in depth, not a
wrong-artifact path.

### 3.2 The metadata gate's wheel-tag check is existence-only

`scripts/check-python-release-metadata.py` accepts a wheel when its text
contains any of `abi3`, `cp311`, `cp314t`, or `cp314`. A `dist/` tree
containing only the GIL wheel passes that check even when the matrix declares
the free-threaded family. The strict authority is
`scripts/check-release-wheel-set.py` (`family_for_wheel` plus exact required
pairs), which runs in the release aggregate and self-tests the missing and
duplicate cases.

Consequence: the cheap pre-build gate can pass with the wrong artifact set;
the expensive release gate still catches it. The two gates should agree on
the family they require.

## 4. Invariants that must not regress

- The 13 required pairs on 10 platform tags and the 5/5 ABI-proof lanes are
  unchanged.
- The GIL `cp311-abi3` family remains untouched; no new platform, `abi3t`,
  3.13t/3.15t, PyPy, ARMv7, Windows arm64, or musl free-threaded target.
- The post-publish check stays binary-only; it never builds an sdist.
- No tier statement changes; Milestone 332 owns promotion.
- No publication, tag, or version bump is performed by this milestone.

## 5. Scope

### In scope

- The post-publish matrix/step in `.github/workflows/release.yml`.
- The wheel-tag check and its self-test in
  `scripts/check-python-release-metadata.py`.
- `scripts/check-release-workflow.py` assertions for the new lane.
- `docs/release-process.md` wording if the implementation changes the
  mechanism.

### Explicitly out of scope

- Any change to `release/wheel-matrix.toml` targets or tags.
- The three-target soak, provenance, or promotion decision (Milestone 332).
- Product code, the Python facade, or native bindings.
- TestPyPI/PyPI configuration or publication.

## 6. Required production changes

### Crates and ownership

None. This milestone changes release tooling and documentation only.

### Config and policy

The release workflow gains one free-threaded post-publish entry. The
interpreter comes from the workflow entry, not a hard-coded `python3.14`.

### Protocol and compatibility

None.

### Runtime and concurrency

None. The GIL-free assertion reuses the existing harness pattern.

### Security and confinement

No change. The check installs the published wheel into an isolated
environment and runs a loopback-free import assertion.

## 7. Ordered work packages

### Work package A — Post-publish free-threaded lane

Intent: observe the published `cp314-cp314t` wheel.

Required changes:

- Add a `3.14t` entry (or a dedicated step) to the post-publish matrix with
  the same install-only shape as the other entries.
- Assert `sys._is_gil_enabled() is False` under `-X gil=0` after importing
  the installed wheel, matching the pre-publish assertion.
- Keep the existing ten GIL entries and their selection logic.
- Do not turn the post-publish lane into a build lane.

Acceptance evidence: `scripts/check-release-workflow.py` fails when the new
entry is removed (mutation) and passes with it present.

### Work package B — Exact wheel-family check

Intent: make the cheap gate require the declared family.

Required changes:

- When the resolved family list contains `cp314t`, require an exact
  `cp314-cp314t` wheel filename in `dist/`; a `cp311-abi3` wheel alone
  must fail with a family-specific message.
- Keep the existing existence check for the GIL family and for local
  single-family builds (no false failure when only the GIL wheel is expected).
- Add self-test cases: missing free-threaded wheel, wrong-family wheel,
  both present, GIL-only expected.

Acceptance evidence: the self-test fails on the mutation and passes on the
correct set; the release aggregate behavior is unchanged.

### Work package C — Documentation and closure

Intent: leave the release-process claim true.

Required changes:

- `docs/release-process.md`: state the actual post-publish coverage.
- Record the self-test outcomes and the run URLs used as evidence.
- Update the registry/roadmap status only at closure.

Acceptance evidence: the doc statement names the free-threaded lane and the
GIL-free assertion; no claim exceeds the workflow.

## 8. Failure, cancellation, restart, and contention semantics

- An index-only install failure is a release-lane failure, not a reason to
  skip the entry.
- The free-threaded post-publish entry runs independently of the GIL entries;
  one failure does not mask the other.
- No retry loop: a failed install or import assertion fails the job.

## 9. Compatibility and migration

- No install, tag, or wire behavior changes.
- The release artifact set is unchanged; only its post-publish observation
  improves.
- If the index or the interpreter is unavailable, record the lane as blocked
  rather than substituting a GIL interpreter.

## 10. Required tests

### Focused checks

- `python3 scripts/check-release-workflow.py` and `--self-test`.
- `python3 scripts/check-python-release-metadata.py` and its self-test.
- `python3 scripts/wheel-matrix.py validate` and `self-test`.

### Integration checks

- A `publish_target: none` release run if available; otherwise the workflow
  self-test is the evidence and the closure says no live run was performed.

### Negative checks

- Removing the free-threaded post-publish entry fails the workflow gate.
- Supplying a GIL wheel when `cp314t` is expected fails the metadata gate.
- Supplying both wheels passes.

## 11. Required verification commands

```bash
python3 scripts/check-release-workflow.py
python3 scripts/check-release-workflow.py --self-test
python3 scripts/check-python-release-metadata.py
python3 scripts/check-python-release-metadata.py --self-test
python3 scripts/wheel-matrix.py validate
python3 scripts/wheel-matrix.py self-test
python3 scripts/check-release-wheel-set.py --self-test
```

Do not claim a release run that was not performed. A workflow self-test is
not a live release.

## 12. Documentation updates

- `docs/release-process.md` (post-publish coverage).
- `plans/registry.md` and `plans/subsystems/python-facade-roadmap.md` at
  closure only.
- No tier-bearing doc changes; Beta remains the tier.

## 13. Acceptance criteria

1. The post-publish lane installs and imports a `cp314-cp314t` wheel and
   asserts the GIL is disabled.
2. The metadata gate fails when the declared family's wheel is absent or has
   the wrong tag, and passes when both families are present.
3. Both behaviors are covered by self-tests that fail on mutation.
4. The 13-pair aggregate, ABI-proof lanes, and GIL family are unchanged.
5. No product code, tier, platform, or publication change.

## 14. Stop conditions

Stop and report when:

- the post-publish runner cannot provision a `3.14t` interpreter;
- satisfying the gate would require a change to `release/wheel-matrix.toml`
  targets or the build model;
- the metadata check cannot distinguish "GIL-only expected" from
  "free-threaded expected" without a new configuration input;
- the change would alter the published artifact set.

## 15. Closure evidence required

- The workflow and metadata-gate diffs.
- Self-test outcomes for both gates, including the mutation cases.
- A live post-publish run URL if one was performed; otherwise an explicit
  "not performed" statement.
- Confirmation that the GIL family and the 13-pair aggregate are unchanged.

## 16. Handoff notes

- Keep the free-threaded entry independent; do not fold it into the GIL
  entries' `python-version` list if that would make one failure mask another.
- The pre-publish assertion is the model: `-X gil=0` plus
  `sys._is_gil_enabled() is False`.
- This milestone is a prerequisite for Milestone 332's promotion decision,
  but it is not itself a tier decision.
