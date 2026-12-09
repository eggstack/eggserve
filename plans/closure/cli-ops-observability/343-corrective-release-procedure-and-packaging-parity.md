# CLI, ops, and observability Milestone 343 — Closure Status

Status: closed — the five findings Milestone 342's readiness review left
open (**F4, F5, F7, F8, F11**) are discharged, and **F12** is discharged
with them: the release procedure now names the rehearsal and the
publication-bound contention soak, the stale CPython 3.15 prerelease
workaround is gone, every `eggserve-h3` requirement states the h3 crate's
published version, the release dispatch asserts that the release commit is
an ancestor of `main`, and the wheel's PyPI description is the GitHub
README, byte for byte.

Nothing was published. No version, source file, or public API changed; the
only manifest change is the two intra-workspace requirement floors this
milestone was asked to correct.

Source implementation plan:

- `plans/implementation/cli-ops-observability/343-corrective-release-procedure-and-packaging-parity.md`

Source subsystem roadmap:

- `plans/subsystems/cli-ops-observability-roadmap.md` (Milestone 343)

Predecessor closures:

- `plans/closure/cli-ops-observability/342-0-5-2-patch-line-publication.md`
  (the publication whose findings this pass discharges; that record now
  carries an additive correction block naming the discharges)

Repository baseline reviewed: `c29f2d7` (`main`, merge of PR #16) — the
tree that carries the published `0.5.2` line.

Implementation commits or pull requests:

- `a895be8` — the implementation: the release procedure, the release
  workflow's dispatch gate and 3.15 interpreter resolution, the
  intra-workspace `eggserve-h3` floor, the packaging metadata, and the
  three guards that keep all of it honest.
- the registration commit that carries this record, the registry rows, the
  roadmap entries, the changelog entry, and the additive correction blocks
  on the Milestone 342 records.

## 1. Executive finding

The corrective pass Milestone 342 deliberately deferred is done. **F5** and
**F4** are discharged in the release procedure: `docs/release-process.md`
now names a `publish_target: none` rehearsal before the publishing
dispatch, and a free-threaded contention soak that consumes the
**publication run's** aggregate rather than the rehearsal's, so a
contention record names the bytes the publication uploads. That last
point discharges **F12** with them, because the wheel build is not
byte-reproducible and Milestone 342's own recommendation was to "make the
procedure consume the publish run's own aggregate".

**F8** is discharged: `allow-prereleases: true` is gone from all three
setup-python steps that carried it, and the workflow guard is inverted so
that the flag's return is the regression it now catches. **F11** is
discharged: the release workflow's `preflight` job asserts that the
release commit is an ancestor of `main` before any wheel is built.
**F7** is discharged: both `eggserve-h3` requirements state the h3
crate's published `0.5.2`, and a new topology rule keeps the
requirement and the crate's own version in agreement.

The packaging requirement is met. The wheel's `long_description` is now
the GitHub README — measured, not asserted: a locally built wheel's
embedded description is the root README byte for byte, plus the single
trailing newline the metadata format requires. maturin refuses an
out-of-tree `readme` path, so the crate carries a copy and the copy is
mechanically gated: the release preflight fails when the copy and the
root README diverge, and that failure was demonstrated on a deliberately
drifted copy.

Two consequences remain, and both are consequences of immutability rather
than of unfinished work: published crate versions and published PyPI file
metadata cannot be edited. The corrected `eggserve-h3` floor and the new
description therefore ship with the **next release line**, which the wheel
version authority makes a maintainer decision. They are recorded in §7.

## 2. Requirement-to-evidence matrix

The requirement column states the plan's acceptance condition. The
evidence column states what was actually observed. Nothing in this table
claims a verification that was not run.

| Requirement | Evidence | Result |
|---|---|---|
| The procedure names the `publish_target: none` rehearsal | `docs/release-process.md` step 5: "**Rehearse the release without publishing.**" with the dispatch and the record of the run id | pass |
| The procedure names the free-threaded contention soak | `docs/release-process.md` step 7, with the exact `gh workflow run free-threaded-soak.yml -f release_run_id=… -f commit=…` invocation | pass |
| The soak binds to the published bytes, not a rebuild | `docs/release-process.md` step 7 and the new "Free-threaded contention evidence" section: the soak consumes the publication run's `release-wheel-set` artifact, and the approval of the `pypi` environment is gated on the three records being green | pass |
| The 3.15 lanes resolve without prerelease resolution | `allow-prereleases: true` removed from `.github/workflows/release.yml` (the abi-proof lane, the AArch64-glibc lane, and the shared post-publish step); `grep -n 'allow-prereleases:' .github/workflows/release.yml` → no match | pass |
| The 3.15 lanes *can* resolve without it | the `actions/python-versions` manifest read directly: `3.15.0`…`3.15.3` are `stable: true` and the release candidates are not; the free-threaded archives live inside the stable entries (`3.14.11` and `3.15.3` both carry `-freethreaded` assets) | pass |
| The guard fails if the flag returns | `python3 scripts/check-release-workflow.py --self-test` → "OK reintroduced prerelease resolution fails"; the guard now matches a real YAML key (`(?m)^\s*allow-prereleases\s*:`), not the substring, so the comments that name the flag do not trip it | pass |
| The dispatch is gated on `main` | `release.yml`'s `preflight` job: `fetch-depth: 0`, then `git merge-base --is-ancestor "$head_sha" origin/main`, before the supply-chain audit and before any build | pass |
| The gate is guarded | `python3 scripts/check-release-workflow.py` → "release commit asserted to be an ancestor of main"; `--self-test` → "OK ancestor assertion removal fails" and "OK shallow preflight checkout fails" | pass |
| Every `eggserve-h3` requirement states the published version | `crates/eggserve-core/Cargo.toml:52` and `crates/eggserve-bin/Cargo.toml:33` now read `version = "0.5.2"`, matching `crates/eggserve-h3/Cargo.toml`'s own `[package] version` | pass |
| The floor cannot drift again | `python3 scripts/check-crate-topology.py` → exit 0; `--self-test` → "ok plan343-good", "ok plan343-stale-h3-floor-regressed", "ok plan343-missing-h3-manifest", "ok live-plan343" (93 checks passed) | pass |
| The raised floor still resolves and packages | `cargo check -p eggserve-core --features http3,tls` → `Finished dev profile`; `cargo check -p eggserve-bin --features http3,tls` → `Finished dev profile`; `bash scripts/verify-cargo-packages.sh --mode all` → "Layered crates passed local-registry package verification." | pass |
| The wheel's description is the GitHub README | a local `maturin build` produced `eggserve-0.5.2-cp311-abi3-manylinux_2_34_x86_64.whl`; its `METADATA` carries `Description-Content-Type: text/markdown; charset=UTF-8; variant=GFM` and the description body equals `README.md` byte for byte (6,986 bytes = the README's 6,985 bytes plus the format's trailing newline) | pass |
| The description cannot drift | `python3 scripts/check-python-release-metadata.py` → "Release preflight passed (version: 0.5.2)"; `--self-test` → "self-test: 31 checks, 0 failure(s)", including the seven new README-parity cases | pass |
| The gate actually fails on drift | the deliberate-drift test: one line appended to the crate README → the preflight exits 1 with "the wheel readme (…) is not byte-identical with the GitHub README (…); the PyPI description would diverge from the repository documentation"; the file was restored and `cmp` is clean | pass |
| A single-source-of-truth packaging was tried before the copy | `maturin build` with `readme = "../../README.md"` → "💥 maturin failed … `project.readme` path `../../README.md` resolves outside allowed metadata root"; the manifest was reverted to `readme = "README.md"` | pass |
| The published PyPI description is the stub, and stays the stub | the PyPI JSON API for `eggserve 0.5.2`: `description` is 744 bytes and `description_content_type` is `text/markdown; charset=UTF-8; variant=GFM` — the old stub. PyPI does not allow a released file's metadata to be edited, so the new description reaches PyPI with the next wheel publication | pass — recorded as a residual (§7, R1) |
| The Plan 342 records are updated, not rewritten | additive `> **Correction — Milestone 343 (2026-12-09).**` blocks on the Milestone 342 closure record and implementation plan; the accepted text, the run ids, the checksums, and the §7 findings table are unchanged | pass |
| The milestone is registered | implementation plan, this closure record, the registry rows (next-number 343 → 344, the plan table, the subsystem cell, the blocked-work bullet, the closure table), the roadmap section and §12 row, and the changelog entry | pass |
| The release workflow stays manual | no push, tag, merge, `cargo publish`, or workflow dispatch publishes anything; this milestone dispatched no workflow | pass |
| No version, source, or public API change | `git diff --stat c29f2d7 a895be8`: the workflow, the three guard scripts, the two crate manifests, the root README, the crate README, and three documents. No `Cargo.toml` version, no lockfile, no source file | pass |

## 3. Commands actually run

All run on 2026-12-09 on Linux x86_64 at the baseline `c29f2d7` plus the
implementation commit `a895be8`. The outcome recorded is the one
observed.

| Command | Outcome |
|---|---|
| `python3 scripts/check-python-release-metadata.py` | "Release preflight passed (version: 0.5.2)"; exit 0 |
| `python3 scripts/check-python-release-metadata.py --self-test` | "self-test: 31 checks, 0 failure(s)" (24 before this milestone; seven README-parity cases added) |
| `python3 scripts/check-release-workflow.py` | "Release workflow structure OK:" with "no 3.15 prerelease resolution (final 3.15 resolves)" and "release commit asserted to be an ancestor of main"; exit 0 |
| `python3 scripts/check-release-workflow.py --self-test` | every case OK, including the three new ones: "reintroduced prerelease resolution fails", "ancestor assertion removal fails", "shallow preflight checkout fails" |
| `python3 scripts/check-crate-topology.py` | exit 0 |
| `python3 scripts/check-crate-topology.py --self-test` | "self-test: 93 checks passed", including "plan343-good", "plan343-stale-h3-floor-regressed", "plan343-missing-h3-manifest", "live-plan343" |
| `python3 scripts/wheel-matrix.py validate` | "Wheel matrix valid: 13 required targets on 10 platform tags"; exit 0 |
| `python3 scripts/wheel-matrix.py self-test` | exit 0 |
| `python3 scripts/check-release-wheel-set.py --self-test` | exit 0 |
| `python3 scripts/check-advisory-floors.py` | "ok [root] … ok [python] … ok [fuzz]"; exit 0 |
| `bash scripts/check-supply-chain.sh` | "advisories ok, bans ok, licenses ok, sources ok"; exit 0 (both lockfiles) |
| `bash scripts/verify-cargo-packages.sh --mode all` | "Layered crates passed local-registry package verification."; exit 0 |
| `cargo check -p eggserve-core --features http3,tls` | "Finished `dev` profile"; exit 0 |
| `cargo check -p eggserve-bin --features http3,tls` | "Finished `dev` profile"; exit 0 |
| `./scripts/verify.sh fast` | exit 0 — workspace tests, the H2/H3 clippy lanes, the excluded Python crate's check and clippy, the fuzz bins' check and clippy, and `cargo fmt --check`; the platform-compile coverage is opt-in and was skipped |
| `cd crates/eggserve-python && maturin build --interpreter python3.12 --locked --out /tmp/whl343` | "📦 Built wheel for abi3 Python ≥ 3.11 to /tmp/whl343/eggserve-0.5.2-cp311-abi3-manylinux_2_34_x86_64.whl" |
| the `METADATA` comparison (script in the implementation plan §7.3) | `long_description == README.md + "\\n"` → True; `Description-Content-Type: text/markdown; charset=UTF-8; variant=GFM` |
| the deliberate-drift negative test | the preflight exits 1 with "the wheel readme … is not byte-identical with the GitHub README …"; the file was restored and `cmp README.md crates/eggserve-python/README.md` is clean |
| the `maturin` out-of-tree `readme` experiment | "💥 maturin failed … `project.readme` path `../../README.md` resolves outside allowed metadata root" |

**Not run in this milestone**: `./scripts/verify.sh full` (it needs Python
3.14 and maturin for the wheel matrix), `./scripts/verify.sh deep`, the
installed-wheel test suite, the fuzz replay, the races suite, and the proxy
interop lane. None of them is affected by this milestone's changes — no
Rust source, no runtime behavior, no wheel content — and they are recorded
as not run rather than carried forward.

## 4. Evidence detail

### 4.1 F4 and F5 — the procedure, before and after

The maintainer procedure had ten steps and no rehearsal and no soak. It
now has eleven, and the three that matter are:

- **step 5 — the rehearsal.** `publish_target: none` builds all 13
  wheels on 10 platform tags and exercises every build and qualification
  gate without uploading anything. The step states plainly that its
  aggregate is *rehearsal* evidence and not the published artifact set.
- **step 7 — the soak.** It names the exact dispatch and states why the
  publication run's aggregate and not the rehearsal's: the soak downloads
  that run's `release-wheel-set` artifact, so each per-target record
  names the exact `cp314-cp314t` wheel the publication uploads.
- **step 8 — the approval.** The `pypi` environment is approved only
  after the aggregate reports the 13 required entries **and** the three
  soak records are green (`qualified: true`, `problems: []`).

A new "Free-threaded contention evidence" section states the same
contract outside the numbered list, and records why: a record taken
against the rehearsal describes a rebuild of the same source commit, and
the wheel build is not byte-reproducible.

### 4.2 F7 — the floor

`crates/eggserve-core/Cargo.toml:52` and `crates/eggserve-bin/Cargo.toml:33`
now read:

    eggserve-h3 = { path = "../eggserve-h3", version = "0.5.2", optional = true }

matching `crates/eggserve-h3/Cargo.toml`'s own `[package] version`. The
new topology rule `check_plan343_h3_floor()` reads the h3 crate's
version and compares it with each dependent's stated requirement, so the
floor cannot drift again; three mutation cases prove the rule fails
closed. The dependency graph is otherwise untouched: the local-registry
package verification and both `cargo check` runs are green.

### 4.3 F8 — what made the removal safe

The flag was removed on evidence, not on the plan's say-so. The
`actions/python-versions` manifest was read directly:

| Version | `stable` | Free-threaded assets |
|---|---|---|
| `3.15.3` | true | yes (`python-3.15.3-linux-24.04-x64-freethreaded.tar.gz` and the other platforms) |
| `3.15.2`, `3.15.1`, `3.15.0` | true | — |
| `3.15.0-rc.1` … `3.15.0-rc.3`, the betas, the alphas | false | — |
| `3.14.11` | true | yes |
| `3.14.5-rc.1`, the earlier RCs | false | — |

Final 3.15 is a stable entry, so `setup-python` resolves it without
prerelease permission, and the free-threaded archives live *inside* the
stable `3.14`/`3.15` entries, so the `3.14t` lanes that share the
`post-publish` setup-python step never needed the flag either. The
Milestone 342 release run had already resolved `3.15.2`, a final
release, with the flag present.

### 4.4 F11 — the dispatch gate

The `preflight` job now checks out the full history and makes the
ancestor assertion its first step, before the supply-chain audit and
before any wheel is built:

    head_sha="$(git rev-parse HEAD)"
    git fetch --no-tags origin +refs/heads/main:refs/remotes/origin/main
    if ! git merge-base --is-ancestor "$head_sha" origin/main; then
      … exit 1
    fi

The procedure's step 2 states the same requirement in prose, so the
human check the milestone finding named now has a mechanical counterpart:
a dispatch from a commit `main` does not contain fails in the first
minute instead of after twenty minutes of builds.

### 4.5 The PyPI description

**The constraint.** `crates/eggserve-python/pyproject.toml` declares
`readme = "README.md"`, which resolves inside the crate directory, so
the wheel's `long_description` is that file. A single source of truth
would be better, and it was tried: `readme = "../../README.md"` fails
the build backend with "resolves outside allowed metadata root". The
copy is therefore the mechanism, and the gate is what keeps it honest.

**The copy.** `crates/eggserve-python/README.md` is now byte-identical
with the root `README.md` (`cmp` clean: 6,985 bytes each — 6,979
characters, the difference being the README's multi-byte UTF-8
punctuation). The root
README gained the facts the stub carried and the GitHub README did not:
the stable-ABI `abi3-py311` declaration, the extension-backed CLI entry
point, the "no second standalone executable" statement, and the
from-source wheel build command.

**The proof.** A locally built wheel's metadata was read back:

    Name: eggserve
    Version: 0.5.2
    Summary: A hardened, Rust-backed static file server with native Python bindings
    Description-Content-Type: text/markdown; charset=UTF-8; variant=GFM
    root README: bytes 6985 chars 6979
    long_description: bytes 6986 chars 6980
    long_description == root README + b"\n": True
    long_description == root README: False

The single extra byte is the trailing newline the RFC822-style metadata
body requires; the content is identical.

**The gate.** `scripts/check-python-release-metadata.py` gains
`readme_parity_errors()`, called from the release preflight: the
wheel's `readme` must resolve to a file whose bytes are identical with
the repository README, must be Markdown, and must not be inline content.
Seven self-test cases cover the accepted shape, a divergent copy, the
PEP 621 table form, inline content, a missing file, a non-Markdown
suffix, and an invalid value. The negative test is in §3: a deliberately
drifted copy makes the preflight exit 1.

**What PyPI still shows.** The published `eggserve 0.5.2` carries the
old 744-byte stub, and PyPI does not allow a released file's metadata to
be edited. The project page renders the latest release's description, so
the new description reaches PyPI with the **next wheel publication**.
This is recorded as R1 in §7.

## 5. Known limitations

1. **The PyPI description is fixed in the tree, not on PyPI.** The
   published `eggserve 0.5.2` still shows the 744-byte stub (§4.5, R1).
2. **The corrected `eggserve-h3` floor is fixed in the tree, not in the
   published crates.** `eggserve-core 0.5.2` and `eggserve-bin 0.2.4`
   are published with the old `"0.5.0"` requirement, and published
   versions are immutable (R1).
3. **The wheel build is still not byte-reproducible.** This milestone
   fixed the *procedure* so the contention evidence names the published
   bytes; the alternative remedy — a reproducible build with
   `SOURCE_DATE_EPOCH` and a fixed SBOM serial — remains available as a
   separate milestone (R2).
4. **`verify.sh full`, `verify.sh deep`, the installed-wheel suite,
   the fuzz replay, the races suite, and the proxy interop lane were not
   run** (§3). This milestone changed no Rust source and no wheel content,
   so none of them exercises anything it changed; they are recorded as
   not run, not as passing.
5. **The soak-before-approval ordering depends on the aggregate artifact
   being downloadable while the publication run waits for the protected
   environment.** The aggregate job uploads `release-wheel-set` before
   the publish job waits, so the artifact exists at that point; the
   procedure tells the maintainer to re-dispatch the soak if the download
   reports that the run has not produced it yet.

## 6. Deviations

1. **F12 was included although it was not in the named set.** The five
   findings this milestone was asked to close are F4, F5, F7, F8, and
   F11. F12 — the free-threaded contention evidence binding to the
   rehearsal aggregate instead of the published bytes — is discharged as
   a *consequence* of writing the F4 step correctly: a procedure that
   dispatched the soak against the rehearsal would reproduce the defect
   F12 names. The alternative remedy, a reproducible build, is declared a
   non-goal in the plan. The inclusion is stated here, in the plan's WP-A,
   and in the Milestone 342 correction block rather than absorbed
   silently.
2. **The README content grew.** The root `README.md` gained a "Python
   wheel" section carrying the stable-ABI declaration, the
   extension-backed CLI entry point, the "no second standalone
   executable" statement, and the from-source build command — the facts
   the old stub held and the GitHub README did not. The two documents are
   then identical, as required; the canonical document gained the facts
   rather than the copy losing them.
3. **The guard matches a YAML key, not a substring.** The inverted 3.15
   check looks for `(?m)^\s*allow-prereleases\s*:` rather than the
   bare string, because the workflow's comments legitimately name the
   flag they no longer use. A substring match would have failed the
   guard against its own documentation.
4. **A stale statement in `docs/release-contract.md` was corrected.**
   The release contract still described the free-threaded family as "not
   by the current PyPI `0.2.5` set" in a parenthetical that read, after
   the `0.5.2` publication, as if the family were still unpublished —
   while the table two paragraphs below listed the three `cp314-cp314t`
   wheels in the published `0.5.2` set. The statement is now precise.
   This was not one of the five findings; it was corrected because the
   document was already being edited for the description contract and
   the two sentences contradicted each other.

## 7. Unresolved findings, classified by severity

Severity uses the repository's audit vocabulary (High / Medium / Low /
Informational).

| ID | Finding | Severity | State | Action |
|---|---|---|---|---|
| R1 | **Two corrections cannot reach the registries without a new release line.** The published `eggserve 0.5.2` wheel still carries the 744-byte description, and the published `eggserve-core 0.5.2` / `eggserve-bin 0.2.4` still state the old `eggserve-h3` requirement. Published crate versions and published PyPI file metadata are immutable, and the wheel version authority is `eggserve-server`, so the next publication is a whole-line decision for the maintainer. | Medium | open by construction — not a defect in this milestone's work | The tree is correct and gated. The next release line carries both corrections: the description reaches PyPI with the next wheel publication, and the corrected h3 floor reaches crates.io with the next publication of `eggserve-core` and `eggserve-bin`. Nothing in this milestone can change that. |
| R2 | **The wheel build is not byte-reproducible.** Two archive entries differ between two builds of the same source commit (the embedded CycloneDX SBOM's `serialNumber` and `metadata.timestamp`, plus the `RECORD` derived from it), and on Windows the native module differs by 24 bytes of PE COFF build stamp out of 3,120,128. | Low | open — mitigated, not fixed | This milestone removes the *need* for reproducibility by making the contention evidence bind to the published bytes. The build-side remedy (`SOURCE_DATE_EPOCH`, a fixed SBOM serial) remains a separate milestone and is deliberately a non-goal here. |

### Severity summary

- **High:** none.
- **Medium:** R1 — the two registry-facing consequences of immutability.
- **Low:** R2 — the non-reproducible build.
- **Informational:** none.

All five inherited findings (F4, F5, F7, F8, F11) and F12 are discharged.

## 8. Recommendation

**Closed.** The corrective pass is complete and every finding it was
asked to close is discharged.

- The release procedure is complete and mechanically backed: a rehearsal
  that publishes nothing (F5), a contention soak bound to the bytes the
  publication uploads (F4, and F12 with it), and a dispatch that refuses
  a commit `main` does not contain (F11).
- The stale CPython 3.15 prerelease workaround is gone (F8), the guard now
  fails if it returns, and the removal was justified from the upstream
  version manifest rather than assumed.
- Every `eggserve-h3` requirement states the crate's published version
  (F7), and a topology rule keeps it that way.
- The wheel's PyPI description is the GitHub README, byte for byte, proven
  by a locally built wheel and gated against drift.
- Three guards gained a rule each, and each rule has mutation self-tests
  that prove it fails closed.
- `verify.sh fast`, the two-lockfile supply-chain gate, the layered
  package verification, and every release gate in the tree are green.

One item remains for a maintainer decision rather than for engineering:
**R1** — the next release line must exist for the corrected description
and the corrected `eggserve-h3` floor to reach the registries. No
publication is proposed or performed by this milestone.

