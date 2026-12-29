# CLI, Ops, and Observability Milestone 349 — Closure Status

Status: **active** — the `eggnet-tls 0.2.7` leaf publication is complete and
the `0.5.4` product line is prepared. Publication evidence is completed in
§6 when both registries report the new versions.

Source implementation plan:

- `plans/implementation/cli-ops-observability/349-0-5-4-patch-line-publication.md`

Source subsystem roadmap:

- `plans/subsystems/cli-ops-observability-roadmap.md`

Repository baseline reviewed: `1f5b34d` (`main`, merge of PR #26). The
tree carries Plan 346's static eepsite origin, Plan 347's experimental strict
hybrid transport adapters, Plan 348's strict reload result fix, and the
reviewed 0.5.3 dependency closure.

Implementation state: the version bump, intra-workspace floors, three
lockfile updates, metadata review, plan and closure records, registry and
roadmap entries, and changelog entry are on the release branch. The
`eggnet-tls 0.2.7` leaf is published; the product line is not yet published,
tagged, or released.

## 1. Executive finding

`eggnet-tls 0.2.7` is published from the corrected source (PR #26 merged at
`1f5b34d`) with crates.io checksum
`c85f4412835948f2cbead10e8934f59a358d653dc64461e98c012b6cb3e42ac6`.
Registry-only lean and `pqc` consumers compile against the published crate at
stable and MSRV 1.89.

The product line moves to `server`/`static`/`h3`/`core 0.5.4`,
`primitives`/`bin 0.2.6`, and wheel `0.5.4`, requiring the published
`eggnet-tls ^0.2.7`. Every intra-workspace floor states its dependency's
new published version. The three maintained lockfiles change only the
first-party package versions; every third-party package identity and checksum
is unchanged. The root `[workspace.package] version` stays `0.2.7` as the
leaf line, and the wheel version marches `eggserve-server`.

## 2. Requirement-to-evidence matrix

| Requirement | Evidence | Result |
|---|---|---|
| Review and merge PR #26 | merged `1f5b34d`; head `adab78c` passed CI, shared PQC, strict transport, and package rehearsal; strict reload tests pass | Pass |
| `eggnet-tls 0.2.7` unused and published from corrected source | crates.io API pre-check `unused`; published 2026-12-29T22:23:49Z; checksum matches local package `c85f44…` | Pass |
| Registry-only leaf consumers (lean + `pqc`) | temp consumers resolve `=0.2.7` from crates.io; `cargo check --locked` green at stable and Rust 1.89 | Pass |
| Version bump to `0.5.4` / `0.2.6` / leaf `0.2.7` | manifest reads; `python3 scripts/check-python-release-metadata.py --print-version` → `0.5.4`; preflight passes | Pass |
| Intra-workspace floors match published versions | `python3 scripts/check-crate-topology.py` (including `check_plan343_h3_floor`; self-test 98 checks) | Pass |
| Lockfiles resolve with unchanged third-party graph | `cargo metadata --locked` on all three manifests; diff moves only first-party version lines | Pass |
| crates.io metadata reviewed | description/license/repository/homepage/readme/keywords/categories/MSRV/include/docs.rs features checked; excluded Python crate marked `publish = false` | Pass |
| Release gates | §4 local gate table | Pass |
| Exact-SHA hosted CI on release commit | the CI run on the release commit | Pending |
| Rehearsal aggregate (13 entries on 10 platform tags) | `publish_target: none` release run | Pending |
| Six product crates published in dependency order | §6.1 | Pending |
| Wheel set on PyPI at `0.5.4` with README description | §6.2 | Pending |
| Free-threaded soak bound to publication run's aggregate | §6.3 | Pending |
| Post-publication smoke lanes | §6.4 | Pending |
| Registry-only product consumer proofs | §6.5 | Pending |
| Tag `v0.5.4` and GitHub Release | §6.6 | Pending |
| Documentation/publication-state sweep | §6.7 | Pending |

## 3. Leaf publication record

```text
crate:            eggnet-tls
version:          0.2.7
published_at:     2026-12-29T22:23:49.910241Z
checksum:         c85f4412835948f2cbead10e8934f59a358d653dc64461e98c012b6cb3e42ac6
features:         default=[], http2=[], pqc=["rustls/aws_lc_rs"]
rust_version:     1.89
```

Local verification before publication:

- `cargo test -p eggnet-tls --locked` — 3 unit + 10 integration tests green.
- `cargo test -p eggnet-tls --features pqc --locked` — 3 unit + 10
  integration + 3 PQC tests green.
- `RUSTDOCFLAGS='-D warnings' cargo doc -p eggnet-tls --no-deps [--features pqc] --locked`
  — both green.
- `cargo package --locked -p eggnet-tls` — 10 files, sha256 `c85f44…`.

## 4. Local release gates

Executed on 2026-12-29 after the version bump and leaf doc-state
corrections, on Linux x86_64:

| Gate | Outcome |
|---|---|
| `python3 scripts/verify-conformance-matrix.py` | pass |
| `python3 scripts/check-crate-topology.py` (`--self-test`: 98 checks) | pass |
| `python3 scripts/check-python-release-metadata.py` (`--print-version`: `0.5.4`; `--self-test`: 31 checks) | `Release preflight passed (version: 0.5.4)` |
| `python3 scripts/check-advisory-floors.py` | ok root / Python / fuzz |
| `python3 scripts/wheel-matrix.py validate` / `self-test` | valid: 13 required targets on 10 platform tags |
| `python3 scripts/check-release-wheel-set.py --self-test` | pass |
| `python3 scripts/check-release-workflow.py` / `--self-test` | pass |
| `cargo metadata --format-version 1 --locked` (root, Python, fuzz) | resolve with unchanged third-party graph |
| `bash scripts/install-cargo-tools.sh` | pinned `cargo-audit 0.23.0`, `cargo-deny 0.21.0` |
| `bash scripts/check-supply-chain.sh` | `advisories ok, bans ok, licenses ok, sources ok` |
| `./scripts/verify.sh full` (first 37 steps) | pass in a private network namespace — see host-port note |
| `ALLOW_DIRTY=true bash scripts/verify-cargo-packages.sh --mode all` | exit 0 — `Layered crates passed local-registry package verification.` |

Host-port note: the first local `./scripts/verify.sh full` attempt failed
in `cargo test -p eggserve-core --no-default-features --features tower`:
`default_construction_uses_global_compat_path` binds the server default
`127.0.0.1:8000` and the host has an unrelated `granian` process on
`0.0.0.0:8000`. The unrelated process was not stopped. The full suite was
re-run unchanged as the normal user inside a private network namespace
(`sudo unshare -n`, loopback raised) so the test bound its own loopback:
all steps through `test-python-wheel.sh` passed, including the previously
blocked core test, the H2+TLS and H3+TLS lanes, the examples, the
installed-wheel suite, and every clippy/fmt/MSRV lane. The final
`verify-cargo-packages.sh` step needed crates.io access, which the
network namespace isolates, so it was run on the host and passed (exit 0).
No test was edited, skipped, or waived; hosted CI runs the same suite on a
clean runner without the port collision.

## 5. Lockfile evidence

Only the first-party package entries moved:
`Cargo.lock` (6 entries), `crates/eggserve-python/Cargo.lock` (6 entries),
`fuzz/Cargo.lock` (4 entries). All three `cargo metadata --locked` checks
pass.

## 6. Publication evidence

_pending execution_

## 7. Known limitations and unresolved findings

_pending closure_
