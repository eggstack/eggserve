# CLI, ops, and observability Milestone 357 — independent leaves and 0.5.5 patch-line publication

Status: implemented (closure:
`plans/closure/cli-ops-observability/357-0-5-5-patch-line-publication.md`,
closed).

Repository baseline: `6540a71f40016ded304cb2ccb10775beaddf2c56` (`main`,
merge of PR #35 `work/category5-core-tcp`). The tree carries Plans 352–356
and the reviewed 0.5.4 dependency closure.

Source roadmap:

- `plans/subsystems/cli-ops-observability-roadmap.md` (Milestone 357)

Long-term requirements:

- `plans/000-long-term-specification.md` (release discipline; no broad
  dependencies; security floors)
- `plans/003-planning-process.md` §2.4 (implementation-plan contents), §2.5
  (closure-record contents — a publication milestone requires registry-only
  consumer proof and exact-SHA hosted CI), §4 (dependency classes)

Applicable ADRs: none.

Primary class: infrastructure (release publication).

## 1. Objective

Publish the independent `eggnet-sign 0.1.0` leaf, publish the neutral
`eggnet-tls 0.2.8` leaf, then publish the maintainer-selected `0.5.5`
product patch line — six Rust crates on crates.io and the `eggserve` wheel on
PyPI — and close the release record with registry-only consumer proof.

| Artifact | Selected | Most recently published at selection |
|---|---|---|
| `eggnet-sign` | `0.1.0` — **published 2027-01-02** (independent leaf) | — |
| `eggnet-tls` | `0.2.8` — **published 2027-01-02** | `0.2.7` |
| `eggserve-server`, `eggserve-static`, `eggserve-h3`, `eggserve-core` | `0.5.5` — **published 2027-01-02** | `0.5.4` |
| `eggserve-primitives`, `eggserve-bin` | `0.2.7` — **published 2027-01-02** | `0.2.6` |
| wheel `eggserve` | `0.5.5` — **published 2027-01-02** | `0.5.4` (13 files on 10 platform tags) |

Facts that constrain the sequence:

- **`eggnet-sign` is independent.** It has no product dependency edge and
  was published separately, before the product train, with its own exact
  package qualification (`scripts/verify-eggnet-sign-package.sh`).
- **The TLS leaf publishes first in the product train.** The 0.2.8 source
  adds the RFC 10024 P384MLKEM1024 / TLS_AES_256_GCM_SHA384 strict TLS 1.3
  TCP constructors and raises the Rustls resolution to 0.23.49. Every product
  crate requires `^0.2.8`, so the leaf must already be visible on crates.io
  before the product crates can be published.
- **The wheel version marches `eggserve-server`** (Plan 339): the wheel is
  `0.5.5`, and the excluded Python crate's `Cargo.toml` and
  `pyproject.toml` move with it. The root `[workspace.package] version`
  stays `0.2.8` as the leaf line.
- **The line carries Plans 352–356**: passive Core owner completion
  (`ServerHandle::wait_passive`), the RFC 10024 category-5 TCP
  key-establishment profile, the initial application-signature leaf, the
  explicit H1 Upgrade denial close (`TunnelCapability::close_after_denial`),
  and the stable connection-overlap measurement gate. Ordinary TLS, CLI, and
  Python defaults are unchanged; H3 remains experimental.
- **This is an additive patch line.** No feature-gate default, support tier,
  or safe default changes.

## 2. Registry reality after publication (2027-01-02)

Read live from the crates.io and PyPI APIs:

| Registry | Crate / project | Published version |
|---|---|---|
| crates.io | `eggnet-sign` | `0.1.0` (initial independent leaf) |
| crates.io | `eggnet-tls` | `0.2.8` (previous `0.2.7`) |
| crates.io | `eggserve-core` / `eggserve-server` / `eggserve-h3` / `eggserve-static` | `0.5.5` (previous `0.5.4`) |
| crates.io | `eggserve-primitives` / `eggserve-bin` | `0.2.7` (previous `0.2.6`) |
| PyPI | `eggserve` | `0.5.5` (13 files on 10 platform tags; previous `0.5.4`) |

The new product versions `0.5.5` / `0.2.7`, the leaf versions `0.1.0` /
`0.2.8`, and the PyPI `0.5.5` release were confirmed unused before the bump
and are now published.

## 3. Publication order

| Order | Crate | Requires (intra-workspace) |
|---|---|---|
| 0 | `eggnet-sign 0.1.0` | none — independent leaf — **published 2027-01-02T07:50:27Z** |
| 1 | `eggnet-tls 0.2.8` | none — **published 2027-01-02T07:55:42Z** |
| 2 | `eggserve-primitives 0.2.7` | none — **published 2027-01-02T08:02:20Z** |
| 3 | `eggserve-server 0.5.5` | `primitives ^0.2.7` — **published 2027-01-02T08:02:26Z** |
| 4 | `eggserve-static 0.5.5` | `primitives ^0.2.7`, `server ^0.5.5` — **published 2027-01-02T08:02:32Z** |
| 5 | `eggserve-h3 0.5.5` | `primitives ^0.2.7`, `server ^0.5.5`, `eggnet-tls ^0.2.8` — **published 2027-01-02T08:02:41Z** |
| 6 | `eggserve-core 0.5.5` | `primitives ^0.2.7`, `server ^0.5.5`, `static ^0.5.5`, `eggnet-tls ^0.2.8`, `h3 ^0.5.5` (optional) — **published 2027-01-02T08:02:48Z** |
| 7 | `eggserve-bin 0.2.7` | `primitives ^0.2.7`, `server ^0.5.5`, `static ^0.5.5`, `core ^0.5.5`, `h3 ^0.5.5` (optional), `eggnet-tls ^0.2.8` — **published 2027-01-02T08:02:57Z** |

Each step was confirmed visible on the crates.io API and sparse index before
the next one ran. `eggnet-sign` is qualified and published separately and is
not a product dependency.

## 4. Leaf publication evidence (WP-A and WP-B, completed)

`eggnet-sign 0.1.0`:

- `bash scripts/verify-eggnet-sign-package.sh` verified exact archive
  contents (16 files), normalized manifest, registry lock identities and VCS
  source, and ran packaged tests, warning-denied rustdoc, and an isolated
  consumer.
- Published 2027-01-02T07:50:27.21741Z with crate checksum
  `8d0b2e5db905b602ce863c9c15ffad6d0aac72391f4bb918443df04f31882194`;
  visible on the crates.io API and sparse index, not yanked.
- Registry-only consumer proof (`/tmp/eggnet-sign-registry-proof`) builds at
  stable and MSRV 1.89. Extracted registry source matches commit `6540a71`.

`eggnet-tls 0.2.8`:

- Published 2027-01-02T07:55:42.71292Z with crate checksum
  `f839a542e6701248ff0bf378778b3eded7efb5962c75b44239cb4f214de8a34e`;
  visible on the crates.io API and sparse index, not yanked.
- Registry-only lean and `pqc` consumers
  (`/tmp/eggnet-tls-registry-proof/{lean,pqc}`) build at stable and MSRV
  1.89 resolving `rustls 0.23.49`.
- Extracted registry source matches commit `6540a71`; local layered package
  verification passed.

## 5. Invariants that cannot regress

- Safe defaults stay loopback bind, path confinement, no symlinks, no
  dotfiles, no directory listing.
- Static/path/filesystem authority stays in `eggserve-static`, the H1
  runtime in `eggserve-server`, the QUIC dependency set behind
  `eggserve-h3`.
- The production dependency graph stays ring-only and WebSocket-free. The
  `rustls` `0.23.46` caret floor is never rolled back (resolved at
  `0.23.49` on this line).
- The three maintained lockfiles change only the first-party package versions
  and the root/Python `rustls 0.23.48 → 0.23.49` resolution; every other
  third-party identity and checksum stays unchanged.
- The wheel keeps `#[pymodule(gil_used = false)]`, `abi3-py311`, and the
  two declared ABI families (`cp311-abi3`, `cp314-cp314t`).
- No feature-gate default, support-tier, or safe-default change; H3 remains
  experimental.
- Publication stays manual and gated: no tag or merge publishes.

## 6. Work packages

### WP-A — Publish `eggnet-sign 0.1.0` (completed)

Qualify the exact archive independently on a clean tree, verify the version is
unused, dry-run, publish, confirm registry visibility and checksum, and prove a
registry-only consumer at stable and MSRV.

### WP-B — Publish `eggnet-tls 0.2.8` (completed)

Verify reviewed source and Rustls 0.23.49 resolution, confirm the version is
unused, dry-run, publish, confirm registry visibility and checksum, and prove
registry-only lean/PQC consumers at stable and MSRV.

### WP-C — Version bump, lockfiles, and metadata review (completed)

The product versions, intra-workspace floors (`eggnet-tls ^0.2.8`,
`primitives ^0.2.7`, `server/static/h3/core ^0.5.5`, `bin ^0.2.7`), Python
crate and `pyproject.toml` `0.5.5`, maintained lockfiles, crate metadata
review, changelog, registry, roadmap, and leaf documentation were merged in
PR #35 at release commit `6540a71`. The excluded Python crate is marked
`publish = false`.

### WP-D — Full release gates (completed)

Run the complete local pre-release suite: metadata sync and self-tests,
wheel-matrix validate/self-test, release-wheel-set self-test,
release-workflow structure guard and self-test, crate topology and self-test,
advisory floors, supply-chain audit/deny for both lockfiles, the independent
`eggnet-sign` package gate, and
`bash scripts/verify-cargo-packages.sh --mode all`. Require exact-SHA hosted
CI green on the release commit.

### WP-E — Release rehearsal and crates.io publication (completed)

Dispatch `release.yml` with `publish_target: none` on the release commit and
require the aggregate to report 13 entries on 10 platform tags. Then publish
the product crates in dependency order with registry visibility confirmed
between steps, recording each checksum. The two leaf versions were published
and confirmed before their dependents.

### WP-F — PyPI publication and free-threaded soak (completed)

Dispatch `release.yml` with `publish_target: pypi` on the release commit.
Wait for the aggregate to report the 13 required entries, run the
free-threaded contention soak against the **publication run's** aggregate,
approve the protected `pypi` environment only after the aggregate and the
three soak records are green, confirm publication succeeds, and review the
post-publication smoke lanes (including the three GIL-free assertions).

### WP-G — Tag, consumer proof, documentation sweep, closure (completed)

After both registries reported the new versions: create and push the annotated
tag `v0.5.5`, create the GitHub Release, run the registry-only consumer
fixtures (direct, direct+Tower, direct+TLS, core, core+H2, core+H3,
core+PQC, h3+PQC, separate leaf proofs, plus a fresh-venv wheel install),
update the publication-state documents, close Milestone 354 and this
milestone, and record all evidence in the closure record.

## 7. Verification commands

```sh
python3 scripts/check-python-release-metadata.py
python3 scripts/check-python-release-metadata.py --self-test
python3 scripts/check-crate-topology.py
python3 scripts/check-advisory-floors.py
python3 scripts/wheel-matrix.py validate
python3 scripts/wheel-matrix.py self-test
python3 scripts/check-release-wheel-set.py --self-test
python3 scripts/check-release-workflow.py
python3 scripts/check-release-workflow.py --self-test
bash scripts/install-cargo-tools.sh
bash scripts/check-supply-chain.sh
bash scripts/verify-eggnet-sign-package.sh
bash scripts/verify-cargo-packages.sh --mode all
```

## 8. Acceptance and stop conditions

Acceptance:

- `eggnet-sign 0.1.0` is visible on crates.io with the recorded checksum and
  a registry-only consumer builds at stable and MSRV 1.89.
- `eggnet-tls 0.2.8` is visible on crates.io with the recorded checksum and
  registry-only lean/PQC consumers build at stable and MSRV 1.89.
- Every product crate in §3 is visible on crates.io at its published version
  with recorded checksums.
- The wheel set on PyPI is thirteen files on ten platform tags at `0.5.5`,
  with the GitHub README as the description.
- The three free-threaded soak records are green and name the publication
  run's wheel bytes.
- Registry-only consumer fixtures resolve the published set.
- Tag `v0.5.5` and the GitHub Release exist.
- The closure record carries the requirement-to-evidence matrix, exact
  commands and outcomes, and any unresolved findings.

Stop conditions:

- Any routine gate fails on the release baseline: stop before publishing.
- The rehearsal aggregate is not 13 entries on 10 platform tags: stop.
- The soak is not green, or its records do not name the publication run:
  stop before approving the `pypi` environment.
- A crates.io publication fails: stop; do not publish a dependent whose
  dependency is not visible.
- Any crate version, floor, or published description drifts from this plan:
  stop and record a finding.

## 9. Closure evidence required

Per `plans/003-planning-process.md` §2.5: implementation commits and PRs, a
requirement-to-evidence matrix, exact commands and outcomes, compatibility
evidence, security and contention evidence, documentation and operational
evidence, known limitations, unresolved findings by severity, and the
recommendation. Registry-only consumer proof and exact-SHA hosted CI are
required for publication.
