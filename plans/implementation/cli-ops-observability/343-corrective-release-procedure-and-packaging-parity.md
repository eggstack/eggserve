# CLI, ops, and observability Milestone 343 — Corrective release procedure, packaging parity, and dependency-floor corrections

Status: active (work packages A–E are implemented on this branch; the
closure record is
`plans/closure/cli-ops-observability/343-corrective-release-procedure-and-packaging-parity.md`).

Repository baseline: `c29f2d7` (`main`, merge of PR #16) — the tree that
carries the published `0.5.2` line.

Source roadmap:

- `plans/subsystems/cli-ops-observability-roadmap.md` (Milestone 343)

Long-term requirements:

- `plans/000-long-term-specification.md` (release discipline; no broad
  dependencies; security floors)
- `plans/003-planning-process.md` §2.4 (implementation-plan contents),
  §2.5 (closure-record contents), §4 (dependency classes), §7 (corrective
  passes)

Applicable ADRs: none.

Primary class: infrastructure (release procedure, packaging metadata, and
dependency floors), with a documentation component (the PyPI-facing
description).

## 1. Objective

Discharge the five procedure and hygiene findings that Milestone 342's
readiness review left open — **F4, F5, F7, F8, and F11** — in one
corrective pass, and make the PyPI-facing description of the wheel
identical to the GitHub README.

`plans/003-planning-process.md` §7 requires a corrective pass to be its
own implementation plan, not an amendment pretending the original milestone
succeeded. Milestone 342's records therefore stay as they are, and this
milestone is registered as **343**.

## 2. Why this milestone exists and what gates it

### 2.1 The five findings

Milestone 342 published the `0.5.2` patch line and deliberately declined
to fold the procedure corrections into a publication milestone, because
changing the procedure the maintainer is about to follow inside that
milestone would blur the procedure under review. The findings are recorded
in `plans/closure/cli-ops-observability/342-0-5-2-patch-line-publication.md`
§7:

| Finding | Severity | What it says |
|---|---|---|
| F4 | Medium | The free-threaded soak step is absent from the release procedure. |
| F5 | Medium | The procedure skips the `publish_target: none` rehearsal. |
| F7 | Low | `eggserve-core` and `eggserve-bin` require `eggserve-h3 = "0.5.0"` while h3 publishes as `0.5.2`. |
| F8 | Low | The CPython 3.15 prerelease workaround is stale: final 3.15 resolves without it. |
| F11 | Low | Nothing asserts that the release dispatch's commit is on `main` or that routine CI was green on it. |

### 2.2 The packaging gap

The published `eggserve 0.5.2` long_description is **744 bytes** — the
39-line stub at `crates/eggserve-python/README.md`. The GitHub root
`README.md` is the real documentation (install, quick start for the CLI,
the Python facade, the Rust API, examples, and the documentation index).
A PyPI visitor reads the stub. The maintainer's instruction for this
milestone is explicit: the PyPI-facing README must be identical to the
GitHub one.

### 2.3 What this milestone does not do

It does not publish. The wheel version authority is `eggserve-server`
(Plan 339), so shipping the new description requires the next release
line, and PyPI does not allow a released file's metadata to be edited.
The packaging fix therefore lands in the tree and is gated; the
description on PyPI changes with the next wheel publication. §10 of the
closure record records that consequence as a named residual finding.

## 3. Current implementation evidence (2026-12-09, read-only)

### 3.1 F4 and F5 — the procedure text

`docs/release-process.md` numbered the maintainer procedure in ten steps
and none of them was a rehearsal or a soak:

- step 5 was "Manually dispatch the release workflow for the intended
  commit", with `publish_target: pypi` as the only documented dispatch;
- no step mentioned `.github/workflows/free-threaded-soak.yml`, which
  exists, dispatches against a release run's `release-wheel-set`
  artifact, and is the only producer of per-target contention records.

### 3.2 F7 — the requirement skew

`crates/eggserve-core/Cargo.toml:52` and `crates/eggserve-bin/Cargo.toml:33`
both declared `eggserve-h3 = { path = "../eggserve-h3", version = "0.5.0", optional = true }`
while `crates/eggserve-h3/Cargo.toml` publishes `0.5.2`. The skew is
caret-compatible, so `cargo publish` accepted it and the core+H3
registry-only fixture still resolved h3 `0.5.2`.

### 3.3 F8 — the stale workaround, and why removal is safe

Three setup-python steps carried `allow-prereleases: true`: the
`abi-proof` lane (`.github/workflows/release.yml:203`), the
`qualify-aarch64-glibc` lane (":248"), and the shared `post-publish`
step (":537"). The Plan 268 Track F comment said to remove the flag once
final 3.15 resolves.

The `actions/python-versions` manifest was read to settle the question
empirically rather than by assumption:

- `3.15.0`, `3.15.1`, `3.15.2`, and `3.15.3` are all `stable: true`;
  the release candidates (`3.15.0-rc.1` … `3.15.0-rc.3`) are not.
- The free-threaded assets live **inside** the stable entries:
  `3.14.11` carries `python-3.14.11-linux-24.04-x64-freethreaded.tar.gz`
  alongside the regular build, and `3.15.3` does the same. So the
  `3.14t` lanes that share the `post-publish` step resolve a stable
  entry too, and they never needed prerelease resolution.

Removing the flag is therefore safe for every lane that used it, and the
last release run already resolved `3.15.2` — a final release.

### 3.4 F11 — the ungated dispatch

`release.yml` declares only `workflow_dispatch`, with no ref or CI
constraint: the preflight recorded the SHA and the procedure's step 2
("verify the working tree is clean and routine CI is green") was a human
check with no mechanical counterpart.

### 3.5 The PyPI description, and the packaging constraint

`crates/eggserve-python/pyproject.toml` declares `readme = "README.md"`,
which resolves inside the crate directory — so the wheel's
`long_description` is the stub, not the root README.

A single-source-of-truth alternative was tried and **rejected by the
build backend**: pointing the manifest at the root README
(`readme = "../../README.md"`) fails `maturin build` with

    project.readme path `../../README.md` resolves outside allowed metadata root

so the crate must carry a copy. The copy is therefore made
byte-identical and mechanically gated.

The published state was measured, not assumed: the PyPI JSON API reports
`eggserve 0.5.2` with a 744-byte `description` and a
`description_content_type` of `text/markdown; charset=UTF-8; variant=GFM`.

## 4. Invariants that cannot regress

- **No serving outside the configured root**, and the safe defaults stay
  `docs/security-policy.md`-shaped: loopback bind, no symlinks, no
  dotfiles, no directory listing unless explicitly opted in. This
  milestone changes no serving code.
- **Static/path/filesystem authority stays in `eggserve-static`**, the H1
  runtime in `eggserve-server`, the QUIC dependency set behind
  `eggserve-h3`. The raised h3 floor moves no ownership boundary.
- **The production dependency graph stays ring-only and WebSocket-free**,
  and the `rustls` `0.23.46` caret floor is never rolled back.
- **The release workflow stays manual.** No push, tag, merge, or workflow
  dispatch publishes anything.
- **The wheel keeps `#[pymodule(gil_used = false)]`, `abi3-py311`, and
  the two declared ABI families** (`cp311-abi3`, `cp314-cp314t`).
  The `Development Status :: 3 - Alpha` classifier is out of scope.
- **The public Rust API does not change.** No version bump and no source
  change.

## 5. Non-goals

- No publication, no tag, no GitHub Release, and no version bump.
- No public API, capability, feature-gate, or support-tier change.
- No H3 promotion and no HTTP/2 tier change.
- No byte-reproducible wheel build. F12's alternative remedy — making the
  build reproducible with `SOURCE_DATE_EPOCH` and a fixed SBOM serial —
  is deliberately not attempted here; the procedure remedy is sufficient
  and much cheaper.
- No change to the `post-publish` smoke matrix or to the free-threaded
  tier.
- No new soak methodology: the soak workflow and its provenance contract
  are Milestone 332/334/335 assets, reused unchanged.

## 6. Work packages

### WP-A — The release procedure: rehearsal, soak, and the dispatch gate

Correct `docs/release-process.md`:

1. **F5**: the procedure gains a `publish_target: none` rehearsal step
   before the publishing dispatch. The rehearsal builds all 13 wheels on
   10 platform tags and exercises every build and qualification gate
   without uploading anything; its run id is recorded as rehearsal
   evidence.
2. **F4**: the procedure gains a free-threaded soak step, dispatched
   against the **publication run's** aggregate, after the `aggregate`
   job reports the 13 required entries and before the `pypi` environment
   is approved. The soak downloads that run's `release-wheel-set`
   artifact, so each per-target record names the exact `cp314-cp314t`
   wheel the publication uploads.
3. **F11**: the procedure's step 2 states that the release commit must be
   an ancestor of `main` and that the workflow's `preflight` job asserts
   it mechanically, so the human check has a mechanical counterpart.
4. The stale "3.15 via prerelease" prose in the same document is corrected
   (WP-B).

**Why the soak step binds to the publication run.** Milestone 342
recorded finding **F12** (Medium): the free-threaded contention evidence
bound to the rehearsal aggregate, because the publish run rebuilt the
wheel set and the build is not byte-reproducible. The measured delta was
two archive entries on Linux x86_64 and macOS arm64 (the embedded
CycloneDX SBOM's `serialNumber` and `metadata.timestamp`, plus the
`RECORD` derived from it) and, on Windows x86_64, a further 24 bytes of
PE COFF build stamp out of 3,120,128 in the native module.

F12 is not one of the five findings this milestone was asked to close,
but it is the direct consequence of writing the F4 step correctly, and
Milestone 342's own recommendation was to "make the procedure consume the
publish run's own aggregate". Leaving the soak pointed at the rehearsal
would write a procedure that reproduces the defect the finding names.
The remedy is therefore in scope **as part of WP-A**, and F12's
discharge is recorded explicitly in the closure record rather than
absorbed silently. The alternative remedy — a reproducible build — is
declared a non-goal above.

### WP-B — The CPython 3.15 prerelease workaround (F8)

Remove `allow-prereleases: true` from all three setup-python steps that
carried it, update the three comments that described the workaround, and
invert the guard in `scripts/check-release-workflow.py`: the check now
fails when the flag **reappears**, because a lane that silently accepts a
3.15 release candidate again is the regression to catch. The guard's
mutation self-test gains the matching case.

### WP-C — The ancestor-of-main dispatch gate (F11)

`release.yml`'s `preflight` job gains a full-history checkout
(`fetch-depth: 0`) and a first step that asserts
`git merge-base --is-ancestor HEAD origin/main`. The assertion runs
before the supply-chain audit and before any build, so a dispatch from a
commit `main` does not contain fails immediately rather than after
twenty minutes of builds. `scripts/check-release-workflow.py` gains a
matching structural guard with three mutation cases (the assertion
removed, the checkout made shallow, the comparison target changed), and
its success output names the new rule.

### WP-D — The intra-workspace `eggserve-h3` floor (F7)

Raise the requirement from `"0.5.0"` to `"0.5.2"` in
`crates/eggserve-core/Cargo.toml` and `crates/eggserve-bin/Cargo.toml`,
matching every other intra-workspace floor Milestone 338 raised. Because
a floor nobody checks is a floor that silently regresses,
`scripts/check-crate-topology.py` gains `check_plan343_h3_floor()`,
which compares each `eggserve-h3` requirement with the h3 crate's own
`[package] version` and fails when they disagree, with three mutation
self-test cases.

**Publication consequence.** `eggserve-core 0.5.2` and
`eggserve-bin 0.2.4` are already published with the old floor, and
published versions are immutable. The corrected floor therefore first
ships in the next release line, which the wheel version authority makes
a whole-line decision. This milestone makes the tree correct; it does not
cut that line. The consequence is recorded as a residual finding.

### WP-E — The PyPI description parity

1. The root `README.md` gains the wheel-specific facts the stub held and
   the GitHub README did not: the stable-ABI/`abi3-py311` declaration, the
   extension-backed CLI entry point, the "no second standalone executable"
   statement, and the from-source wheel build command. Nothing is lost
   when the stub is replaced.
2. `crates/eggserve-python/README.md` becomes a byte-identical copy of
   the root README (`cmp` clean, 6,985 bytes at the time of writing).
3. `scripts/check-python-release-metadata.py` gains
   `readme_parity_errors()`, called from the release preflight: the
   wheel's `readme` must resolve to a file whose bytes are identical with
   the repository README, must be Markdown so PyPI renders it like the
   GitHub page, and must not be inline content. Seven self-test cases
   cover the accepted shape, a divergent copy, the PEP 621 table form,
   inline content, a missing file, a non-Markdown suffix, and an invalid
   value.
4. `docs/release-contract.md` states the contract and the fact that the
   published `0.5.2` file still carries the old description; the next
   publication carries the new one.
5. `docs/python-packaging.md` annotates the crate tree entry.

## 7. Verification commands

### 7.1 Focused (per work package)

```sh
# WP-A — procedure text
grep -n 'publish_target: none\|free-threaded-soak\|ancestor' docs/release-process.md

# WP-B, WP-C — workflow and guard
python3 scripts/check-release-workflow.py
python3 scripts/check-release-workflow.py --self-test

# WP-D — floor and topology
python3 scripts/check-crate-topology.py
python3 scripts/check-crate-topology.py --self-test
cargo check -p eggserve-core --features http3,tls
cargo check -p eggserve-bin --features http3,tls

# WP-E — description parity
python3 scripts/check-python-release-metadata.py
python3 scripts/check-python-release-metadata.py --self-test
cmp README.md crates/eggserve-python/README.md
```

### 7.2 Broad

```sh
./scripts/verify.sh fast
python3 scripts/wheel-matrix.py validate
python3 scripts/wheel-matrix.py self-test
python3 scripts/check-release-wheel-set.py --self-test
python3 scripts/check-advisory-floors.py
bash scripts/check-supply-chain.sh
bash scripts/verify-cargo-packages.sh --mode all
```

### 7.3 The decisive packaging proof

Build the wheel locally and compare the embedded `long_description` with
the root README byte for byte — the only evidence that actually settles
the user's requirement:

```sh
cd crates/eggserve-python && maturin build --interpreter python3.12 --out /tmp/whl343
python3 - <<'PY'
import io, zipfile, pathlib
whl = next(pathlib.Path("/tmp/whl343").glob("*.whl"))
with zipfile.ZipFile(io.BytesIO(whl.read_bytes())) as zf:
    name = next(n for n in zf.namelist() if n.endswith(".dist-info/METADATA"))
    body = zf.read(name).partition(b"\n\n")[2]
root = pathlib.Path("README.md").read_bytes()
print("long_description == README.md + trailing newline:", body == root + b"\n")
PY
```

## 8. Static guards and documentation updates

| Guard | Change |
|---|---|
| `scripts/check-release-workflow.py` | the 3.15 assertion is inverted; a new preflight ancestor gate is asserted; three new mutation self-test cases; the docstring and success output name both rules |
| `scripts/check-crate-topology.py` | new `check_plan343_h3_floor()` rule, wired into `main()` and into the rule-inventory self-test, with three mutation cases |
| `scripts/check-python-release-metadata.py` | new `readme_parity_errors()` contract in the release preflight, with seven self-test cases |

Documentation updates:

- `docs/release-process.md` — the maintainer procedure (rehearsal, soak,
  dispatch gate), a new "Free-threaded contention evidence" section, and
  the corrected 3.15 prose.
- `docs/release-contract.md` — the description contract, and a corrected
  statement that the free-threaded family *is* carried by the published
  `0.5.2` PyPI set.
- `docs/python-packaging.md` — the crate tree annotation.
- `README.md` — the wheel-specific section.
- `CHANGELOG.md` — an Unreleased entry naming this milestone.

## 9. Acceptance and stop conditions

Acceptance:

- The procedure names the rehearsal, the publication-bound soak, and the
  dispatch gate, and each of them is mechanically backed.
- The 3.15 lanes resolve without prerelease resolution, and the guard
  fails if the flag returns.
- The preflight rejects a commit `main` does not contain.
- Every `eggserve-h3` requirement states the h3 crate's published
  version, and the topology gate proves it.
- The wheel's `long_description` is byte-identical with the repository
  README, and the release preflight fails if they diverge.
- Every local gate in §7.2 is green.

Stop conditions:

- A local gate fails and cannot be fixed inside this milestone.
- The maturin build shows the wheel's `long_description` is not the root
  README.
- The raise of the h3 floor breaks resolution for any feature
  combination.

## 10. Closure evidence required

1. The exact commands run, with their outcomes — never a claim of
   verification that was not run.
2. The local wheel build's `long_description` comparison against
   `README.md`.
3. The negative test: the parity gate must be shown to fail on a
   deliberately drifted copy.
4. The guard self-test outputs.
5. The residual findings, including the two publication consequences this
   milestone cannot discharge on its own (the h3 floor and the description
   both need the next release line).

