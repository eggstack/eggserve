# Python Facade Milestone 335 — Closure Status

Status: closed

Source implementation plan:

- `plans/implementation/python-facade/335-free-threaded-post-publish-release-lane.md`

Source subsystem roadmap:

- `plans/subsystems/python-facade-roadmap.md` (Milestone 335)

Executed 2026-12-06 on branch `feat/auto-20261128-fb4f0bec`. Implemented and
closed in commit `8b21615`
("Plan 335: close the post-threaded post-publish free-threaded release lane").

## 1. Outcome

The free-threaded wheel family now has a post-publish lane that actually
exercises the published `cp314-cp314t` wheels on the three claimed
platforms, and the release metadata gate can tell a `cp314-cp314t` wheel
apart from a `cp311-abi3` one instead of trusting the artifact name.

This milestone is release-lane infrastructure. It is **not** a tier
decision: the shipped tier stays **Beta**, and Milestone 332 remains the
only owner of a Beta→Stable promotion.

## 2. Commits

| Commit | Content |
|---|---|
| `d626984` | Plan 335 plan set and registry/roadmap records (planning phase) |
| `8b21615` | Plan 335: the post-publish free-threaded release lane |

## 3. Requirement-to-evidence matrix

| Plan requirement | Evidence | Result |
|---|---|---|
| Three independent native `3.14t` post-publish entries | `.github/workflows/release.yml` post-publish matrix: "Linux x86_64 glibc (free-threaded)" on `ubuntu-latest`, "macOS arm64 (free-threaded)" on `macos-latest`, "Windows x86_64 (free-threaded)" on `windows-latest`, all `mode: native`, `python-version: "3.14t"` | pass |
| The installed free-threaded wheel must stay GIL-free | Step "Verify installed free-threaded wheel stays GIL-free", gated on `if: matrix.python-version == '3.14t'`, runs `python -X gil=0 -W error::RuntimeWarning -c "import sys, eggserve._native; assert sys._is_gil_enabled() is False"` | pass |
| The gate must distinguish wheel families | `scripts/check-python-release-metadata.py`: `wheel_family_errors(expected_families, wheel_filenames)` requires an exact `-cp311-abi3-` marker for the GIL family and an exact `-cp314-cp314t-` marker for the free-threaded family when wheels are present | pass |
| The workflow gate must keep the lane honest | `scripts/check-release-workflow.py` asserts all three entries exist, that the interpreter comes from the matrix, that the install is binary-only, and that the GIL-free assertion is present; the self-test mutates each of those away and requires a failure | pass |
| Operator documentation | `docs/release-process.md` describes the free-threaded post-publish lane and its GIL-free assertion | pass |

## 4. Gate log

Run on 2026-12-06.

| Command | Result |
|---|---|
| `python3 scripts/check-release-workflow.py` | pass |
| `python3 scripts/check-release-workflow.py --self-test` | pass |
| `python3 scripts/check-python-release-metadata.py` | pass (tier 2, i.e. Beta) |
| `python3 scripts/check-python-release-metadata.py --self-test` | pass (15 checks) |
| `python3 scripts/wheel-matrix.py validate` | pass (13 required targets on 10 platform tags) |
| `python3 scripts/wheel-matrix.py self-test` | pass |
| `python3 scripts/check-release-wheel-set.py --self-test` | pass |
| `python3 -c 'yaml.safe_load(...)'` on `.github/workflows/release.yml` | valid YAML |
| release run `47647145724` (`publish_target: none`, ref `feat/auto-20261128-fb4f0bec`) | green aggregate; the three free-threaded **build** jobs succeeded; the post-publish and publish jobs were correctly skipped because `publish_target` was `none` |

The post-publish lanes are skipped under `publish_target: none` by design:
that mode builds and aggregates the wheel set without publishing, so there
is nothing published for a post-publish smoke to install. The lanes run
on a real publish.

## 5. Deviations

1. **The self-test mutation coverage was extended, not replaced.** The
   workflow gate's existing assertions were kept and three were added:
   the three free-threaded entries must all exist, the interpreter must
   come from the matrix, and the GIL-free assertion must be present. The
   self-test removes each one and requires the gate to fail.
2. **The wheel-family check lives in the metadata gate, not a new script.**
   The plan asked for a gate that can tell the families apart. The metadata
   gate now owns that check as `wheel_family_errors`, so the tier
   constant, the classifier, and the wheel-family rule are read together
   from one authority.

## 6. Deferred evidence

The per-target **post-publish** evidence requires a real publication and
belongs to the release that publishes the family. Until then the tier
stays Beta.

## 7. Not done

No publication, no version bump, no tag, no merge, and no change to the
support tier.
