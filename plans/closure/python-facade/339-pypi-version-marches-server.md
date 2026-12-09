# Python Facade Milestone 339 — Closure Status

> **Correction — Milestone 342 (2026-12-09).** This record is not rewritten.
> Two of §6's residuals are discharged, and one of its statements is
> superseded.
>
> 1. **The Milestone 338 residual is discharged.** Milestone 338's named
>    condition — merged-commit remote CI — was observed and then explicitly
>    discharged by Plan 342's WP-B: CI run `48313363393` and Advisory scan
>    run `48313414585` are green on merged `main` `be51293`, and
>    `plans/closure/cli-ops-observability/338-advisory-remediation-and-patch-line-release-readiness.md`
>    carries an additive §11 discharge block. Milestone 338's live registry
>    rows are closed; the 338 record's own Status line and §8 table still
>    read "conditionally closed".
> 2. **The pending-line heading was renamed.** `docs/release-process.md`
>    now carries the heading ``### The \`0.5.2\` patch line (\`0.5.2\` / \`0.2.4\` / \`0.2.6\`, Plan 338)``
>    instead of ``### Pending patch line (\`0.5.2\` / \`0.2.4\` / \`0.2.6\`, Plan 338)``,
>    because Plan 342 published the line. The anchor moved from
>    `#pending-patch-line-052--024--026-plan-338` to
>    `#the-052-patch-line-052--024--026-plan-338`, and the in-document link
>    was updated with it. The heading's three numbers are unchanged, so §6's
>    rationale still holds; only the heading's word and the anchor moved.
> 3. **§5's "Publication remains manual and unperformed" is historical.** It
>    describes Milestone 339's own scope. The publication was performed
>    afterwards by Milestone 342 on 2026-12-09 — the `0.5.2` wheel is on
>    PyPI with 13 files on 10 platform tags, and the annotated tag `v0.5.2`
>    points at the release baseline `9053f4b`.

Status: closed

Source implementation plan:

- `plans/implementation/python-facade/339-pypi-version-marches-server.md`

Source subsystem roadmap:

- `plans/subsystems/python-facade-roadmap.md` (Milestone 339)

Executed 2026-12-09 on branch `fix/plan-339-pypi-version-marches-server`, cut
from `main` at `feb32b0` (merge of PR #11).

## 1. Outcome

The PyPI distribution version is now `eggserve-server`'s version. The root
`[workspace.package] version` was the wheel authority, and because
`eggnet-tls` is its only inheritor that value carried the TLS leaf's line —
`0.2.6` while the product was at `0.5.2`. The release gate therefore required
the wheel to match the TLS substrate, so the published PyPI line (`0.2.5`) and
the published Rust line (`0.5.0`/`0.5.1`) named different things.

`crates/eggserve-server/Cargo.toml` `[package] version` is now the single
wheel authority. The metadata gate reads it, the release workflow takes its
`version` output from the gate instead of grepping a manifest, and the
excluded Python crate plus `pyproject.toml` carry `0.5.2`.

No leaf crate version changed, no dependency changed, no `unsafe` was added,
and there is no runtime, HTTP, TLS, Python API, or security behavior change.
The wheel contents differ only in the embedded version string. Nothing was
published, tagged, or released.

## 2. Version surfaces

| Surface | Before | After | Authority |
|---|---|---|---|
| `eggserve-server` `[package] version` | `0.5.2` | `0.5.2` (unchanged) | **the wheel version** (Plan 339) |
| root `[workspace.package] version` | `0.2.6` | `0.2.6` (unchanged) | `eggnet-tls`'s leaf line; no longer read by the gate |
| `crates/eggserve-python/Cargo.toml` | `0.2.6` | `0.5.2` | must equal the product version |
| `crates/eggserve-python/pyproject.toml` | `0.2.6` | `0.5.2` | must equal the product version |
| `python/eggserve/__init__.py` | metadata-derived | metadata-derived (unchanged) | derives from the installed distribution; the gate rejects any literal except the `"0.0.0"` fallback |

`crates/eggserve-python/Cargo.lock` changed exactly one line — the
`eggserve-python` package entry — and the `eggnet-tls 0.2.6` requirement is
untouched. The root lockfile is untouched.

## 3. Requirement-to-evidence matrix

| Plan requirement | Evidence | Result |
|---|---|---|
| WP-A gate reads the product crate | `check-python-release-metadata.py`: `read_product_version()` reads `crates/eggserve-server/Cargo.toml`; §B2 uses it as `expected_version` and no longer reads `[workspace.package]` | pass |
| WP-A drift in either direction fails | `version_alignment_errors(product, py_crate, pyproject)` requires both surfaces to equal the product; before the manifest fix the gate printed both violations (`'0.2.6' != eggserve-server version '0.5.2'`) and exited 1 | pass |
| WP-A `0.1.x` refusal retained | `version_alignment_errors` rejects a `0.1.x` product version with the Plan 226 message; self-test `version-0-1-line-rejected` | pass |
| WP-A `--print-version` is the single source | `--print-version` prints `0.5.2` and nothing else on stdout; it exits before `main()`, so no preflight text can reach `GITHUB_OUTPUT` | pass |
| WP-A hard-coded `__version__` rejected | the previously unused literal read is now `init_version_errors()`: any literal except `"0.0.0"` fails; self-test covers the fallback, an absent literal, and a hard-coded release version | pass |
| WP-A self-test coverage | `--self-test`: 24 checks, 0 failures (9 new version-alignment checks) | pass |
| WP-B workflow uses the gate | `.github/workflows/release.yml` `Record expected version` runs `python3 scripts/check-python-release-metadata.py --print-version` | pass |
| WP-B the second authority cannot return | `check-release-workflow.py` fails when the gate call is absent and when a manifest is grepped for the version; both mutations fail in its self-test | pass |
| WP-C manifests aligned | Python crate and `pyproject.toml` at `0.5.2`; `cargo metadata --manifest-path crates/eggserve-python/Cargo.toml --locked` exits 0 | pass |
| WP-D documents state the authority | `docs/python-packaging.md` (Versioning rewritten), `docs/release-contract.md`, `docs/release-process.md`, `CHANGELOG.md`, `AGENTS.md`, `.opencode/skills/eggserve-dev/SKILL.md`, `architecture/overview.md`, `architecture/eggserve-python.md`, `architecture/crate-topology.md` | pass |
| WP-D records stay truthful | the Plan 338 closure keeps its `0.2.6` rows and gains an additive §10 correction; Plan 338's implementation plan is unchanged | pass |

## 4. Gate evidence

| Check | Command | Result |
|---|---|---|
| Metadata gate | `python3 scripts/check-python-release-metadata.py` | pass — `Release preflight passed (version: 0.5.2)` |
| Version authority | `python3 scripts/check-python-release-metadata.py --print-version` | pass — `0.5.2` |
| Gate self-test | `python3 scripts/check-python-release-metadata.py --self-test` | pass — 24 checks, 0 failures |
| Workflow structure | `python3 scripts/check-release-workflow.py` | pass |
| Workflow self-test | `python3 scripts/check-release-workflow.py --self-test` | pass — both new mutations fail as designed |
| Topology | `python3 scripts/check-crate-topology.py` | pass |
| Wheel matrix | `python3 scripts/wheel-matrix.py validate` | pass |
| Excluded-crate lock | `cargo metadata --manifest-path crates/eggserve-python/Cargo.toml --locked` | pass |
| Routine gate | `PYTHON=python3.14 ./scripts/verify.sh fast` | pass — exit 0; the excluded crate checks and clippy `-D warnings` run at `v0.5.2` |
| Full gate | `PYTHON=python3.14 ./scripts/verify.sh full` | pass — exit 0, including the wheel build/smoke lanes and `verify-cargo-packages.sh --mode all` (`Layered crates passed local-registry package verification.`) |
| Local wheel | `maturin build --profile dist --locked --interpreter python3.11 --compatibility linux` | pass — `eggserve-0.5.2-cp311-abi3-linux_x86_64.whl`; `METADATA` reports `Name: eggserve`, `Version: 0.5.2`, `Requires-Python: >=3.11` |

## 5. Publication consequences

- **The next PyPI publication moves `0.2.5` → `0.5.2`.** Nothing was ever
  published at `0.2.6`, so no published artifact is renumbered and no
  consumer is asked to downgrade a pin.
- **The wheel and the Rust product line now share one number.** Tag
  `v0.5.2` names both, which is the point of the milestone.
- **Leaf versions are unchanged.** `eggserve-primitives`/`eggserve-bin` stay
  `0.2.4` and `eggnet-tls` stays `0.2.6`; they version independently by
  design, and the topology gate's core/server patch-line rule is untouched.
- **Publication remains manual and unperformed.** No tag, release, PyPI
  upload, or crates.io publish happened in this milestone.

## 6. Residuals

| Finding | Severity | Status |
|---|---|---|
| Milestone 338 is recorded as `conditionally closed` although its named condition (merged-commit remote CI) is now observed: PR #11 merged as `feb32b0`, PR run `48173917247` green, dispatched Advisory scan `48177698749` green | bookkeeping | Not changed here. Discharging a closure condition is its own record update and this milestone does not own it. Recorded so the next planning pass can close 338 with that evidence |
| `docs/release-process.md` keeps `Plan 338` in the pending-line heading | informational | Deliberate: line 120 links to that anchor (`#pending-patch-line-052--024--026-plan-338`), and the heading's three numbers are still correct. The wheel's new value is stated in the table and the new bullet below it |
| `Development Status :: 3 - Alpha` classifier | out of scope | Explicitly excluded by the maintainer direction; the classifier is a support-tier statement, not a version statement |
| A stale pre-change wheel in `dist/` or `target/wheels/` fails the gate | operational | By design: the gate compares wheel metadata against the product version. Rebuild rather than relax the check |

## 7. Recommendation

**Closed.** The version authority is single and mechanically enforced in both
directions, every live document states it, and the routine and full local
gates pass. No publication, tag, or release is included.
