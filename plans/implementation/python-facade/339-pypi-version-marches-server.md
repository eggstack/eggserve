# Python facade Milestone 339 — PyPI wheel version marches `eggserve-server`

Status: active (implementation)

Repository baseline: `feb32b0` (`main`, merge of PR #11), clean worktree

Source roadmap:

- `plans/subsystems/python-facade-roadmap.md` (Milestone 339)

Long-term requirements:

- `plans/000-long-term-specification.md` (release metadata truthfulness; no
  broad dependencies)
- `plans/003-planning-process.md` §6 and §10 (required verification and
  planning review)

Applicable ADRs: none.

Primary class: policy (release-version authority) with invariant constraints
(no published artifact is renumbered, no runtime behavior change)

## 1. Objective

Make the PyPI distribution version equal `eggserve-server`'s version, so one
number names the product line on both crates.io and PyPI.

Bounded outcome: `crates/eggserve-server/Cargo.toml` `[package] version`
becomes the single wheel-version authority; the release gate, the release
workflow, the excluded Python crate, `pyproject.toml`, and every live document
state that authority and agree on `0.5.2`.

## 2. Why this milestone is ready

- Milestone 139 established the wheel version contract but anchored it to the
  root `[workspace.package] version`.
- Milestone 338 (closed) synchronized the tree to the
  `0.5.2`/`0.2.4`/`0.2.6` patch line and left the wheel at `0.2.6`.
- The maintainer directed on 2026-12-08 that the PyPI version march
  `eggserve-server` "to avoid confusion". The direction is an input, not an open
  question.
- Verified in the tree at `feb32b0`: `crates/eggnet-tls/Cargo.toml` is the only
  manifest that sets `version.workspace = true`, so the root
  `[workspace.package] version` is the TLS leaf's line and nothing else's.

## 3. Current implementation evidence

### 3.1 The defect

`scripts/check-python-release-metadata.py` §B2 sets
`expected_version = workspace_version`, where `workspace_version` is the root
`[workspace.package] version`. That value is `0.2.6` because `eggnet-tls`
inherits it, while the product crate is at `0.5.2`. The gate therefore
requires the wheel to equal the TLS leaf's version:

| Surface | Value at `feb32b0` | Authority the gate enforced |
|---|---|---|
| `eggserve-server` `[package] version` | `0.5.2` | none (never read) |
| root `[workspace.package] version` (only `eggnet-tls` inherits) | `0.2.6` | **the wheel version** |
| `crates/eggserve-python/Cargo.toml` | `0.2.6` | must equal the root table |
| `crates/eggserve-python/pyproject.toml` | `0.2.6` | must equal the root table |

`.github/workflows/release.yml` repeats the same authority independently: the
`Record expected version` step greps the first `version` line out of the root
`Cargo.toml`, and that output feeds `check-release-wheel-set.py --version`,
the `MANIFEST`, and every post-publish `eggserve.__version__` assertion.

Consequence: the PyPI line has marched the TLS substrate (`0.2.x`) rather than
the product (`0.5.x`), so a consumer comparing `cargo add eggserve-server`
with `pip install eggserve` sees two unrelated numbers.

### 3.2 What this milestone does not change

- No crate version changes. `eggserve-primitives`/`eggserve-bin` stay `0.2.4`
  and `eggnet-tls` stays `0.2.6`; the topology gate's
  `compatible_core_server_patch_line()` rule (same minor, `core <= server`
  patch) is untouched.
- No published artifact is renumbered. PyPI carries no `0.2.6`: the most
  recently published wheel set is `0.2.5` (ten `cp311-abi3` wheels). The next
  publication is therefore a jump `0.2.5` → `0.5.2`, not a rewrite of anything
  published.
- No runtime, HTTP, TLS, Python API, or security behavior change. The wheel
  contents differ only in the embedded version string.
- The `Development Status :: 3 - Alpha` classifier is out of scope.

## 4. Work packages

### WP-A — Gate authority (`scripts/check-python-release-metadata.py`)

- Read `crates/eggserve-server/Cargo.toml` `[package] version` as the product
  version; `expected_version` becomes that value.
- Require `crates/eggserve-python/Cargo.toml` and `pyproject.toml` to equal the
  product version; drop the root `[workspace.package]` comparison entirely.
- Extract the rule into a pure
  `version_alignment_errors(product, py_crate, pyproject)` so `--self-test` can
  exercise it without a tree.
- Keep the existing `0.1.x` refusal, now applied to the product version.
- Add `--print-version`, which prints the product version and nothing else on
  stdout, so the workflow has one authority instead of a second grep.
- Turn the previously unused `__version__` literal read into a live guard: the
  façade may assign only the `"0.0.0"` metadata fallback, never a release
  version.
- Extend `--self-test` with aligned / Python-crate-drift / pyproject-drift /
  missing-product / `0.1.x` / hard-coded-`__version__` cases.

### WP-B — Workflow (`.github/workflows/release.yml`)

- `Record expected version` runs
  `python3 scripts/check-python-release-metadata.py --print-version`.
- `scripts/check-release-workflow.py` gains a structural rule for both halves: the
  version step must call the gate, and the workflow must not grep the root
  `Cargo.toml` for the release version. Self-test mutations cover each half.

### WP-C — Manifests

- `crates/eggserve-python/Cargo.toml`: `version = "0.2.6"` → `"0.5.2"`; correct
  the dependency comment that claims the versions track the workspace package
  version.
- `crates/eggserve-python/pyproject.toml`: `version = "0.2.6"` → `"0.5.2"`.
- Refresh `crates/eggserve-python/Cargo.lock` for the package entry only; the
  `eggnet-tls 0.2.6` requirement and the root lockfile are unchanged.

### WP-D — Documents and records

`docs/python-packaging.md` (Versioning), `docs/release-contract.md`
(development metadata and artifact table), `docs/release-process.md`
(pending-line table, publication-jump note, preflight description),
`CHANGELOG.md`, `AGENTS.md`, `.opencode/skills/eggserve-dev/SKILL.md`,
`architecture/overview.md`, `architecture/eggserve-python.md`,
`architecture/crate-topology.md`, `plans/subsystems/python-facade-roadmap.md`,
`plans/registry.md`, plus an additive correction block in the Plan 338 closure.
Plan 338's implementation plan and closure are otherwise left as written.

## 5. Verification

| Check | Command |
|---|---|
| Gate | `python3 scripts/check-python-release-metadata.py` → `Release preflight passed (version: 0.5.2)` |
| Gate self-test | `python3 scripts/check-python-release-metadata.py --self-test` |
| Version output | `python3 scripts/check-python-release-metadata.py --print-version` → `0.5.2` |
| Workflow structure | `python3 scripts/check-release-workflow.py` and `--self-test` |
| Topology | `python3 scripts/check-crate-topology.py` |
| Wheel matrix | `python3 scripts/wheel-matrix.py validate` |
| Excluded-crate lock | `cargo metadata --manifest-path crates/eggserve-python/Cargo.toml --locked` |
| Rust workspace | `PYTHON=python3.14 ./scripts/verify.sh fast` |
| Full gate | `PYTHON=python3.14 ./scripts/verify.sh full` |
| Local wheel | `maturin build --profile dist --locked --interpreter python3.11 --compatibility linux` → `eggserve-0.5.2-cp311-abi3-*` |

Acceptance: every command above exits 0, the built wheel's `METADATA` reports
`Version: 0.5.2`, and the gate rejects a drift in each direction.

## 6. Risks and non-goals

- **Risk: a stale local `dist/*.whl` fails the gate.** The gate compares wheel
  metadata in `dist/` and `target/wheels/` against the product version, so a
  wheel built before this change fails it. Mitigation: rebuild, never relax the
  check.
- **Risk: a second authority reappears.** Mitigated by the workflow structural
  rule in WP-B.
- **Non-goal: making the root `[workspace.package] version` the product
  version.** That would create a workspace value no crate inherits, because
  every other member states its own version.
- **Non-goal: aligning the leaf crates** (`eggserve-primitives`,
  `eggserve-bin`, `eggnet-tls`) to the product version. They version
  independently by design.

## 7. Rollback

Revert the branch. No publication, tag, or registry state is involved, so the
only artifacts are the manifests, scripts, and documents in the change set.
