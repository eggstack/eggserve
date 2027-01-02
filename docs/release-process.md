# Release Process

eggserve releases are performed manually by a maintainer via a workflow
dispatch. The release cadence is a maintainer decision and is not triggered by
merges, pushes, tags, or CI state. No push, tag, or merge automatically
publishes to PyPI.

The release workflow builds, qualifies, and publishes wheels through a
controlled pipeline: preflight checks, a wide platform build matrix,
aggregate validation, and a single Trusted Publishing job. PyPI publication
uses OIDC via a protected `pypi` GitHub Environment — no long-lived tokens
are stored in repository secrets.

## Release workflow overview

The workflow is manually dispatched with a `publish_target` input
(`none` | `testpypi` | `pypi`) and follows this job graph:

All third-party GitHub Actions used by the workflow are pinned to immutable
commit SHAs; the pinned digests and the update procedure are maintained in
[the action pinning policy](action-pinning.md).

```
workflow_dispatch (publish_target: none|testpypi|pypi)  │
  ▼
preflight (version-sync check, wheel-matrix authority, source commit)
  │
  ▼
wide wheel build matrix (13 required entries on 10 platform tags across
two ABI families, from wheel-matrix.toml)
  │
  ├──▶ ABI proof: same x86_64 cp311-abi3 wheel on CPython 3.11–3.15
  │    (binary-only; GIL family only)
  ├──▶ free-threaded build+smoke: cp314-cp314t on the three declared
  │    targets with python3.14t and an explicit GIL-free assertion
  ├──▶ qualify-aarch64-glibc: manylinux wheel, native ARM64 Ubuntu
  ├──▶ qualify-aarch64-musl: musllinux wheel, native ARM64 Alpine container
  ├──▶ qualify-windows-arm64: win_arm64 wheel, native Windows ARM64
  │         (all three are required gates; see below)
  ▼
aggregate + validate complete wheel set (blocked until all gates pass)
  │
  ├──▶ optional TestPyPI publication
  │
  ▼
production approval (pypi environment)
  │
  ▼
publish-pypi (OIDC Trusted Publishing)
  │
  ▼
post-publication binary-only smoke checks
```

No matrix build job may independently publish its wheel. The publication job
receives only the already-built and already-qualified release artifact set.
Pre-publication qualification carries the mandatory release gate:
`aggregate` needs `preflight`, `build`, `abi-proof`,
`qualify-aarch64-glibc`, `qualify-aarch64-musl`, and `qualify-windows-arm64`
(Plan 268 Track E). Post-publication smoke is evidence only and cannot
protect an already-completed upload.

## Maintainer procedure

1. Synchronize the product crate versions and first-party floors, including
   the excluded Python crate `Cargo.toml` and `pyproject.toml`, which must
   agree with the `eggserve-server` product version. The root workspace
   package version belongs to the independently versioned neutral
   `eggnet-tls` leaf. Refresh the root, excluded Python, and fuzz lockfiles
   together. Keep the excluded Python crate `[profile.dist]` exactly equal
   to the workspace profile; `scripts/check-python-release-metadata.py`
   checks wheel metadata and profile alignment.
2. Verify the working tree is clean and routine CI is green **on the
   release commit**. The release commit must be an ancestor of `main`: the
   release workflow's `preflight` job asserts this mechanically with
   `git merge-base --is-ancestor`, so a dispatch from a commit `main` does
   not contain fails before any wheel is built (Plan 343, F11).
3. Run `bash scripts/install-cargo-tools.sh` followed by
   `bash scripts/check-supply-chain.sh`; the workflow preflight repeats both
   checks for the root and excluded Python lockfiles.
4. Run the release preflight locally or rely on the workflow preflight job.
5. **Rehearse the release without publishing.** Dispatch the workflow with
   `publish_target: none` and let it finish. The rehearsal builds all 13
   required wheels on 10 platform tags and exercises every build and
   qualification gate without uploading anything. Record the run id; its
   aggregate is *rehearsal* evidence and is not the published artifact set
   (Plan 343, F5).
6. **Dispatch the publication run** for the same commit with
   `publish_target: pypi`, and wait for the `aggregate` job to report the
   13 required entries. The publish job stays blocked until the protected
   `pypi` environment is approved, so the aggregate is complete while the
   run waits.
7. **Run the free-threaded contention soak against the publication run's
   aggregate** — not the rehearsal's:

   ```sh
   gh workflow run free-threaded-soak.yml \
     -f release_run_id=<publication-run-id> \
     -f commit=<release-commit-sha>
   ```

   The soak downloads that run's `release-wheel-set` artifact, so each
   per-target record names the exact `cp314-cp314t` wheel the publication
   uploads — the bytes a consumer installs (Plan 343, F4). Re-dispatch the
   soak if the artifact download reports that the run has not produced it
   yet; a cancelled lane is a hosted-runner capacity condition and needs a
   re-dispatch, not a waiver.
8. Approve the `pypi` environment only after the aggregate reports the 13
   required entries **and** the three free-threaded soak records are green
   (`qualified: true`, `problems: []`).
9. Confirm the publication job succeeds.
10. Review post-publication binary-only smoke checks.
11. Optionally create and push a repository tag.

### Stable Rust API version selection

Patch releases preserve source compatibility for the stable
`eggserve-core::primitives` surface. Before 1.0, an intentional breaking
stable Rust API change uses an explicit minor transition, with release notes
and migration guidance; experimental `server` APIs retain their separately
documented policy.

The historical initial release is `0.2.0`. The published `0.2.1` Rust patch
adds direct-server supervision and optional unlimited total connection
lifetime. Python defaults and wheel behavior stay the same; the existing
Python server timeout parameter honors the shared zero sentinel. The
registry-only downstream qualification is recorded in
`release/plan-272-downstream-embedding-qualification-closure.md`.
The published `0.2.2` patch repairs the experimental HTTP/Tower adapter
ownership boundary. Plans 274–275 and
`release/plan-275-http-tower-adapter-patch-publication-closure.md` record the
implementation, package, and registry-only Axum qualification. Workspace and
Python source metadata are synchronized; Python runtime behavior and wheel
publication remain unchanged.
The standalone `0.2.3` source candidate moved adapter authority to
`eggserve-server` with core compatibility re-exports, but per maintainer
direction it was folded into Plan 286 and never published alone. The
published `0.3.0` set (`eggserve-primitives 0.2.1`;
`eggserve-server`/`eggserve-static`/`eggserve-h3`/`eggserve-core 0.3.0`;
`eggserve-bin 0.2.1`) carries the server-owned adapters, the absolute-form
seam, external policy/admission ownership, and the TunnelIo KEEP decision;
exact checksums and registry-only consumer proof are recorded in
`release/plan-286-embedding-contract-publication-closure.md`. No Python
wheel publication was included.
The release metadata remains synchronized. Rust crates are published in
dependency order only after routine CI and the local layered package gate pass.
Crates.io publication is a manual maintainer action and must be confirmed
before claiming downstream registry consumers are unblocked. The current
published product line is the `0.5.x` Rust line (`eggnet-tls 0.2.8`;
`eggserve-primitives 0.2.7`;
`eggserve-server`/`eggserve-static`/`eggserve-h3`/`eggserve-core 0.5.5`;
`eggserve-bin 0.2.7`; wheel `eggserve 0.5.5`; Plan 357), published
2027-01-02 from tag `v0.5.5`; never roll back to `0.1.x`. The standalone
neutral leaf was published separately at `eggnet-tls 0.2.8` on 2027-01-02
([leaf record](#standalone-eggnet-tls-028-leaf-published-2027-01-02)) and was
not republished with the product crates; the independent initial leaf
`eggnet-sign 0.1.0` was also published separately on 2027-01-02
([leaf record](#standalone-eggnet-sign-010-leaf-published-2027-01-02)).
The previous product line (`eggnet-tls 0.2.7`; `eggserve-primitives 0.2.6`;
`eggserve-server`/`eggserve-static`/`eggserve-h3`/`eggserve-core 0.5.4`;
`eggserve-bin 0.2.6`; wheel `eggserve 0.5.4`; Plan 349) was published
2026-12-30 from tag `v0.5.4`, and the earlier `0.5.3` line
(`eggnet-tls 0.2.6`; `eggserve-primitives 0.2.5`;
`eggserve-server`/`eggserve-static`/`eggserve-h3`/`eggserve-core 0.5.3`;
`eggserve-bin 0.2.5`; wheel `eggserve 0.5.3`; Plan 345) was published
2026-12-10 from tag `v0.5.3`. The earlier `0.5.2` line
(`eggserve-primitives 0.2.4`;
`eggserve-server`/`eggserve-static`/`eggserve-h3`/`eggserve-core 0.5.2`;
`eggserve-bin 0.2.4`; wheel `eggserve 0.5.2`; Plan 342) was published
2026-12-09 from tag `v0.5.2`. The previous
corrective line (`eggserve-primitives 0.2.3`;
`eggserve-server`/`eggserve-static`/`eggserve-h3`/`eggserve-core 0.5.0`;
`eggserve-bin 0.2.3`; wheel `eggserve 0.2.5`; Plan 305) was published
2026-10-22 from tag `v0.5.0`; see
[The `0.5.5` patch line](#the-055-patch-line-055--027--028-plan-357),
[The `0.5.4` patch line](#the-054-patch-line-054--026--027-plan-349),
[The `0.5.3` patch line](#the-053-patch-line-053--025--026-plan-345), and
[The `0.5.2` patch line](#the-052-patch-line-052--024--026-plan-338).

The `0.4.0` line (`eggserve-primitives 0.2.2`;
`eggserve-server`/`eggserve-static`/`eggserve-h3`/`eggserve-core 0.4.0`;
`eggserve-bin 0.2.2`; wheel `eggserve 0.2.4`; Plan 300) remains resolvable
but **predates the post-tag corrective batch** (B1–B89 plus the CI fix), so
it does not carry those fixes. Consumers on the `0.4.0` line should move to
the `0.5.0` line; `eggserve-core = "0.4"` does not resolve it, so the
requirement must be widened to `"0.5"`. Exact checksums, the exact-SHA CI
run, and the registry-only consumer proof for the corrective line are
recorded in `plans/closure/direct-h1-runtime/305-corrective-040x-publication.md`.

### Standalone `eggnet-sign 0.1.0` leaf (published 2027-01-02)

`eggnet-sign 0.1.0` is the initial independent signature leaf, published to
crates.io on 2027-01-02 before the product line. It has no product dependency
edge and was not republished with the `0.5.5` product crates. It supplies
opt-in ML-DSA-65/87 application-frame signing and explicit policy
verification, separate from TLS, artifact format migration, and trust
lifecycle; see the [crate README](../crates/eggnet-sign/README.md). Its
checksum is `8d0b2e5db905b602ce863c9c15ffad6d0aac72391f4bb918443df04f31882194`
and it was qualified independently with
`bash scripts/verify-eggnet-sign-package.sh`. Records:
`plans/closure/cli-ops-observability/354-eggnet-sign-initial-package-readiness.md`
and
`plans/closure/cli-ops-observability/357-0-5-5-patch-line-publication.md`.

### Standalone `eggnet-tls 0.2.8` leaf (published 2027-01-02)

The root workspace version moved to 0.2.8 for the neutral TLS leaf only, and
Plan 357 published it on 2027-01-02 before the dependent product crates. The
additive RFC 10024 P384MLKEM1024 and TLS_AES_256_GCM_SHA384 strict TLS 1.3
TCP constructors, validated reload pinning of the selected strict profile,
and the Rustls `0.23.49` floor are described in the
[crate README](../crates/eggnet-tls/README.md). The leaf has no EggServe
product dependency and is released independently; it was **not** republished
with the `0.5.5` product crates. Its checksum is
`f839a542e6701248ff0bf378778b3eded7efb5962c75b44239cb4f214de8a34e`.
Records: `plans/closure/cli-ops-observability/357-0-5-5-patch-line-publication.md`
(Plan 353's feature closure remains pending).

### The `0.5.5` patch line (`0.5.5` / `0.2.7` / `0.2.8`, Plan 357)

Plan 357 published this additive patch line on 2027-01-02. The line is
**published**:

| Artifact | Published | Previous |
|---|---|---|
| `eggserve-server`, `eggserve-static`, `eggserve-h3`, `eggserve-core` | `0.5.5` | `0.5.4` |
| `eggserve-primitives`, `eggserve-bin` | `0.2.7` | `0.2.6` |
| `eggnet-tls` | `0.2.8` — published separately 2027-01-02, not republished | `0.2.7` |
| `eggnet-sign` | `0.1.0` — separate initial leaf, no product edge | — |
| wheel `eggserve` | `0.5.5` | `0.5.4` (13 files on 10 platform tags) |

What this line carries:

- Passive Core owner completion (`ServerHandle::wait_passive`, Plan 352).
- Explicit direct-H1 Upgrade denial close
  (`TunnelCapability::close_after_denial`, Plan 355), with the stable
  connection-overlap measurement gate (Plan 356).
- The standardized category-5 TCP key-establishment profile in
  `eggnet-tls 0.2.8` (Plan 353), with the Core `tls-pqc` adapter selecting
  HTTP ALPN and validated SNI reload pinning the selected profile. Resumption
  and early data remain disabled; the Rustls floor is `0.23.49`.
- The initial standalone application-signature leaf `eggnet-sign 0.1.0`
  (Plan 354).
- No feature-gate default, support-tier, or safe-default change: this is an
  additive patch line on the `0.5.x` series, H3 remains experimental, and
  ordinary ring-backed TLS/CLI/Python defaults are unchanged.

`eggnet-tls 0.2.8` was published separately on 2027-01-02
([leaf record](#standalone-eggnet-tls-028-leaf-published-2027-01-02)) and was
**not** republished on this line. The root `[workspace.package] version`
(`0.2.8`) is the `eggnet-tls` leaf line and the only inheritor of that table,
and every product crate requires `^0.2.8`. `eggnet-sign 0.1.0` has no product
dependency edge.

#### crates.io publication order (manual maintainer action)

Run from the release commit with a clean worktree, after routine CI and
`bash scripts/verify-cargo-packages.sh --mode all` are green:

```sh
cargo publish -p eggnet-tls --locked
cargo publish -p eggserve-primitives --locked
cargo publish -p eggserve-server --locked
cargo publish -p eggserve-static --locked
cargo publish -p eggserve-h3 --locked
cargo publish -p eggserve-core --locked
cargo publish -p eggserve-bin --locked
```

`eggnet-sign` is qualified and published separately with
`bash scripts/verify-eggnet-sign-package.sh` and is absent from the product
train. Each step must be confirmed by registry visibility before the next one
runs. Publication is not complete until a registry-only consumer resolves the
published set.

#### Release tag

Tag and release only after both registries report the new versions. The tag is
`v<rust-line>` (`v0.5.5`) and is a record, not a publication trigger.

### Standalone `eggnet-tls 0.2.7` leaf (published 2026-12-29)

The root workspace version moved to 0.2.7 for the neutral TLS leaf only,
and Plan 349 published it on 2026-12-29 from the corrected PR #26 source.
The additive opt-in hybrid policy, strict reload result contract, and
strict constructors are described in the [crate README](../crates/eggnet-tls/README.md).
The leaf has no EggServe product dependency and is released independently;
it was not republished with the `0.5.4` product crates (the earlier `0.5.3`
product line required `^0.2.6` and was not republished for this leaf).

The standalone leaf record is in
`plans/closure/tls-identity/348-publication-review-and-strict-reload-result.md`
and `plans/closure/cli-ops-observability/349-0-5-4-patch-line-publication.md`.
The next coordinated product release (Plan 357) chose new unused versions —
`0.5.5` / `0.2.7` / leaf `0.2.8` — synchronized the core/static/server/H3
line and primitives/bin line, intra-workspace minimum requirements, Python
manifest/pyproject metadata and maintained lockfiles, and reran the full
product gates. No wheel version derives from the leaf version. Do not
reuse an existing product artifact version.

### The `0.5.4` patch line (`0.5.4` / `0.2.6` / `0.2.7`, Plan 349)

Plan 349 published this patch line on 2026-12-30. The line is **published**:

| Artifact | Published | Previous |
|---|---|---|
| `eggserve-server`, `eggserve-static`, `eggserve-h3`, `eggserve-core` | `0.5.4` | `0.5.3` |
| `eggserve-primitives`, `eggserve-bin` | `0.2.6` | `0.2.5` |
| `eggnet-tls` | `0.2.7` — published separately 2026-12-29, not republished | `0.2.6` |
| wheel `eggserve` | `0.5.4` | `0.5.3` (13 files on 10 platform tags) |

What this line carries:

- The strict TLS reload result correction (Plan 348): validated strict
  certificate rotations propagate the actual swap result, and raw or
  classical replacements of a strict handle are rejected.
- The experimental opt-in Rust strict hybrid TCP and direct H3 adapters
  (Plan 347), using the shared `eggnet-tls 0.2.7` hybrid policy; H3 remains
  experimental and single-identity, and ordinary TLS, CLI, and Python
  defaults are unchanged.
- The opt-in static eepsite origin (Plan 346): the minimal-fingerprint policy
  suppresses `Date`, and `StaticEepsite` pairs it with confined static
  serving without a TCP listener.
- No public API, capability, feature-gate, or support-tier change: this is a
  patch line on the `0.5.x` series, and the safe defaults are unchanged
  (loopback bind, path confinement, no symlinks, no dotfiles, no directory
  listing).

`eggnet-tls 0.2.7` was published separately on 2026-12-29
([leaf record](#standalone-eggnet-tls-027-leaf-published-2026-12-29)) and was
**not** republished on this line. The root `[workspace.package] version`
(`0.2.7`) is the `eggnet-tls` leaf line and the only inheritor of that table,
and every product crate requires `^0.2.7`.

#### crates.io publication order (manual maintainer action)

Run from the release commit with a clean worktree, after routine CI and
`bash scripts/verify-cargo-packages.sh --mode all` are green:

```sh
cargo publish -p eggserve-primitives --locked
cargo publish -p eggserve-server --locked
cargo publish -p eggserve-static --locked
cargo publish -p eggserve-h3 --locked
cargo publish -p eggserve-core --locked
cargo publish -p eggserve-bin --locked
```

`eggnet-tls` is absent from that list on this line because it was already
published at `0.2.7` and is not republished. Each step must be confirmed by
registry visibility before the next one runs. Publication is not complete
until a registry-only consumer resolves the published set.

#### Release tag

Tag and release only after both registries report the new versions. The tag is
`v<rust-line>` (`v0.5.4`) and is a record, not a publication trigger.

### The `0.5.3` patch line (`0.5.3` / `0.2.5` / `0.2.6`, Plan 345)

The maintainer selected this patch line on 2026-12-09 and Plan 345 published
it on 2026-12-10. The line is **published**:

| Artifact | Published | Previous |
|---|---|---|
| `eggserve-server`, `eggserve-static`, `eggserve-h3`, `eggserve-core` | `0.5.3` | `0.5.2` |
| `eggserve-primitives`, `eggserve-bin` | `0.2.5` | `0.2.4` |
| `eggnet-tls` | `0.2.6` — unchanged, not republished | `0.2.6` |
| wheel `eggserve` | `0.5.3` | `0.5.2` (13 files on 10 platform tags) |

What this line carries:

- The two consequences Milestone 343 left open by construction: the
  corrected intra-workspace `eggserve-h3` floor, and the PyPI description
  that is now the GitHub README byte for byte. Published crate versions and
  published PyPI file metadata are immutable, so only a new publication can
  deliver them.
- Milestone 344's dependency review and compatible refresh: every
  first-party and third-party dependency was reviewed against the crates.io
  index, the advisory databases, and the declared MSRV, and nothing needed a
  safety or correctness change.
- No public API, capability, feature-gate, or support-tier change: this is a
  patch line on the `0.5.x` series, and the safe defaults are unchanged
  (loopback bind, path confinement, no symlinks, no dotfiles, no directory
  listing).

`eggnet-tls` was **not** republished on this line. The root
`[workspace.package] version` (`0.2.6`) is the `eggnet-tls` leaf line and the
only inheritor of that table, the published `0.2.6` already carries the
Milestone 324 bounded identity-PEM read, and every dependent still requires
`^0.2.6`.

#### crates.io publication order (manual maintainer action)

Run from the release commit with a clean worktree, after routine CI and
`bash scripts/verify-cargo-packages.sh --mode all` are green:

```sh
cargo publish -p eggserve-primitives --locked
cargo publish -p eggserve-server --locked
cargo publish -p eggserve-static --locked
cargo publish -p eggserve-h3 --locked
cargo publish -p eggserve-core --locked
cargo publish -p eggserve-bin --locked
```

`eggnet-tls` is absent from that list on this line because it is already
published at `0.2.6` and is not republished. Each step must be confirmed by
registry visibility before the next one runs. Publication is not complete
until a registry-only consumer resolves the published set.

#### Release tag

Tag and release only after both registries report the new versions. The tag is
`v<rust-line>` (`v0.5.3`) and is a record, not a publication trigger.

### The `0.5.2` patch line (`0.5.2` / `0.2.4` / `0.2.6`, Plan 338)

The maintainer selected this patch line on 2026-12-08 and Plan 342 published
it on 2026-12-09. The line is **published**:

| Artifact | Published | Previous |
|---|---|---|
| `eggserve-server`, `eggserve-static`, `eggserve-h3`, `eggserve-core` | `0.5.2` | `0.5.0` (`eggserve-static 0.5.1`) |
| `eggserve-primitives`, `eggserve-bin` | `0.2.4` | `0.2.3` |
| `eggnet-tls` | `0.2.6` | `0.2.0` |
| wheel `eggserve` | `0.5.2` | `0.2.5` (ten `cp311-abi3` wheels) |

Two facts earlier records got wrong, recorded honestly here:

- `eggnet-tls` was published at `0.2.0` until this release, although the
  workspace has carried a `0.2.x` leaf line since `v0.4.0`. The published
  `0.2.0` predates the Milestone 324 bounded identity-PEM read, so the
  dependent manifests require `eggnet-tls = "0.2.6"` and the publication
  had to upload it **first** — otherwise `cargo publish` rejects the
  dependents rather than letting a consumer silently resolve the pre-fix
  crate. It is now published at `0.2.6`.
- The Stable `cp314-cp314t` family was absent from the PyPI `0.2.5` set; the
  `0.5.2` wheel publication carries it — the first PyPI upload of the
  free-threaded family.
- The wheel version marches `eggserve-server` (Plan 339): the metadata gate
  reads that crate's `[package] version` and the workflow takes its expected
  version from `--print-version`. Nothing was ever published at `0.2.6`, so no
  published artifact is renumbered — the `0.5.2` publication moved
  `0.2.5` → `0.5.2`. The root `[workspace.package] version` (`0.2.6`, the
  `eggnet-tls` leaf line) is not a packaging surface.

#### crates.io publication order (manual maintainer action)

Run from the release commit with a clean worktree, after routine CI and
`bash scripts/verify-cargo-packages.sh --mode all` are green:

```sh
cargo publish -p eggnet-tls --locked
cargo publish -p eggserve-primitives --locked
cargo publish -p eggserve-server --locked
cargo publish -p eggserve-static --locked
cargo publish -p eggserve-h3 --locked
cargo publish -p eggserve-core --locked
cargo publish -p eggserve-bin --locked
```

Each step must be confirmed by registry visibility before the next one runs;
`eggserve-h3` may be published after `eggserve-core` if the H3 lane is the
last gate to clear, but nothing may precede `eggnet-tls`, `eggserve-primitives`,
or `eggserve-server`. Publication is not complete until a registry-only
consumer resolves the published set.

#### PyPI publication (workflow dispatch)

```sh
gh workflow run release.yml -f publish_target=pypi --ref <release-commit-ref>
```

Approve the protected `pypi` environment only after `preflight`, `build`,
`abi-proof`, `qualify-aarch64-glibc`, `qualify-aarch64-musl`, and
`qualify-windows-arm64` are all green and `aggregate` reports the 13 required
entries. Then verify the post-publication smoke jobs.

#### Release tag

Tag and release only after both registries report the new versions. The tag is
`v<rust-line>` (`v0.5.2` for the previous line) and is a record, not a
publication trigger.

## Preflight version-sync check

The workflow runs a preflight job before any platform builds:

- Checks out the exact selected ref and records the commit SHA.
- Runs `scripts/check-python-release-metadata.py` to verify that the Python
  crate `Cargo.toml` and `pyproject.toml` both equal `eggserve-server`'s
  `[package] version` (the wheel-version authority, Plan 339), that
  `__init__.py` derives `__version__` from
  `importlib.metadata.version("eggserve")` rather than hard-coding it, and that
  `[profile.dist]` is exactly equivalent between the workspace and the
  excluded Maturin crate.
- Validates `abi3-py311`, `requires-python >=3.11` with advertised 3.11–3.15
  classifiers, the declared `cp311` + `cp314t` families, the free-threading
  Stable classifier, and matrix-owned interpreters for both families.
- Validates the wheel-target authority (`scripts/wheel-matrix.py validate`,
  `self-test`, and `scripts/check-release-wheel-set.py --self-test`) and
  emits the build matrix from `release/wheel-matrix.toml`, so the workflow
  carries no second platform list.
- Exposes the expected package version as a job output for downstream matrix
  jobs, taking it from
  `python3 scripts/check-python-release-metadata.py --print-version` so the
  workflow never re-derives the version from a manifest.

A metadata mismatch prevents all platform builds.

## Wide platform wheel matrix

Release wheels are built for all 13 required entries declared in
`release/wheel-matrix.toml` — 10 GIL targets plus the three free-threaded
cp314t targets (the single authority; the workflow matrix is
generated from it in preflight):

| Platform family | Wheel target | Build method |
|---|---|---|
| Linux x86_64 (glibc) | `manylinux_2_17_x86_64` | manylinux `2_17` baseline + `--compatibility pypi`; same-arch container, build-host native smoke |
| Linux aarch64 (glibc) | `manylinux_2_17_aarch64` | manylinux `2_17` baseline + `--compatibility pypi`; cross-built, never executed on the x86_64 build host — deferred to `qualify-aarch64-glibc` (native ARM64 Ubuntu) |
| Linux armv7 (glibc) | `manylinux_2_17_armv7l` | manylinux `2_17` baseline + `--compatibility pypi`; cross-build + QEMU smoke under matching ARMv7 glibc userspace (`sh -c`) |
| Linux x86_64 (musl) | `musllinux_1_2_x86_64` | musllinux `1_2` baseline + `--compatibility pypi`; pre-publish composition gate only, runtime proof is Alpine post-publication smoke |
| Linux aarch64 (musl) | `musllinux_1_2_aarch64` | musllinux `1_2` baseline + `--compatibility pypi`; cross-built, never installed on glibc — deferred to `qualify-aarch64-musl` (native ARM64 Alpine container) |
| Linux armv7 (musl) | `musllinux_1_2_armv7l` | musllinux `1_2` baseline + `--compatibility pypi`; cross-build + QEMU smoke under matching ARMv7 musl userspace (`sh -c`, minimal Alpine has no bash) |
| macOS x86_64 | `macosx_11_0_x86_64` | native hosted runner (`manylinux: auto`, ignored on non-Linux; `--compatibility pypi` separately). The build job pins `MACOSX_DEPLOYMENT_TARGET: "11.0"` — maturin otherwise defaults x86_64 to 10.12 (aarch64 already floors at 11.0), emitting a tag outside the matrix authority (Plan 269 Track F); the pin is structure-guarded by `scripts/check-release-workflow.py` |
| macOS arm64 | `macosx_11_0_arm64` | native hosted runner (same split policy) |
| Windows x86_64 | `win_amd64` | native hosted runner (same split policy) |
| Windows arm64 | `win_arm64` | cross-built, never executed on the x86_64 Windows build host — deferred to `qualify-windows-arm64` (required gate; native Windows ARM64 runner) |

The manifest keeps the container/platform baseline (`manylinux`) and the
maturin PyPI policy (`compatibility`) as separate controls (Plan 268
Track A). The action's `manylinux:` input receives only the baseline
(`2_17`, `musllinux_1_2`, or `auto`); `pypi` travels only as
`--compatibility pypi` in the build args. `scripts/wheel-matrix.py`
rejects `pypi` as a baseline, musl targets carrying a manylinux baseline,
and cross-built targets claiming build-host native smoke; see
`scripts/check-release-workflow.py` for the workflow-structure guard.

Matrix `tier = "required"` is a release-aggregation property — the entry must
appear in every release aggregate and its absence fails the release — not a
user-facing support level. The user support tier lives in the wheel
classifier and `docs/toolchain-support.md`; for the free-threaded family that
tier is **Stable** (Plan 334; promoted by Plan 332), even though its
three `cp314t` entries are `required` in the matrix.

Each wheel is built with exact Rust **1.98.1** and
`--profile dist --locked --interpreter python3.11 --compatibility pypi --out dist`
and validated for platform/ABI/version correctness, wheel composition (no second
standalone binary), and runtime smoke (import, CLI help, real fixture serving).

### Stable-ABI proof (build-once, test-many)

One `cp311-abi3` artifact per platform serves GIL-enabled CPython 3.11–3.15;
no per-minor wheels are produced. The free-threaded `cp314-cp314t` family is
deliberately outside this proof: each of its three targets is built and
smoked with its own 3.14t interpreter, and import asserts the GIL stays
disabled. The release proves reuse with the exact
built bytes: the `abi-proof` job downloads the Linux x86_64 wheel artifact
and installs it with `--only-binary=:all:` on CPython 3.11, 3.12, 3.13,
3.14, and 3.15, running import, CLI/module help, `scripts/release_smoke.py`,
and the compact native fixture (`scripts/abi_smoke.py`) on each, recording
the wheel filename and interpreter version. Final CPython 3.15 resolves
from the pinned setup-python action without prerelease resolution, so the
3.15 lanes (abi-proof, AArch64 glibc, and post-publish max) no longer
request `allow-prereleases`; the flag was removed in Plan 343 (F8) and
`scripts/check-release-workflow.py` now fails if it reappears.

### Architecture-aware qualification

- Linux AArch64 glibc executes natively on the ARM64 hosted runner on both
  CPython 3.11 (minimum) and CPython 3.15 (maximum); only the
  `manylinux_2_17_aarch64` wheel is
  installed there (binary-only). A musllinux install on glibc Ubuntu is not
  qualification. This lane is the representative evidence for 64-bit
  Raspberry Pi and Le Potato-class userspaces (userspace/architecture claims
  only, never board-specific kernel/device claims).
- Linux AArch64 musl executes natively on the ARM64 hosted runner inside a
  matching AArch64 Alpine/musl container (`python:3.11-alpine`,
  binary-only install of only the `musllinux_1_2_aarch64` wheel; import,
  CLI/module help, release + ABI smokes; Alpine/musl identity recorded).
- The Windows ARM64 wheel executes natively on the Windows ARM64 hosted
  runner as a required gate (no `continue-on-error`): `win_arm64` stays a
  required published artifact, so its native qualification must succeed
  before aggregation (Plan 268 Track E). Support remains functional
  (trusted/local-content only), not hardened.
- ARMv7 glibc and musl wheels execute under matching ARMv7 runtime
  environments via QEMU (never AArch64 compat mode alone): glibc under
  `arm32v7/python:3.11-bookworm`, musl under `arm32v7/python:3.11-alpine`,
  both via `sh -c` (minimal Alpine has no bash), binary-only install, both
  smokes. Post-publication ARMv7 lanes run explicit pinned
  `docker/setup-qemu-action` (`linux/arm/v7`) before any Docker invocation
  and follow the same matching-userspace + `sh` pattern.
- `scripts/qualify-python-wheel-target.sh` provides a repeatable rootless
  real-device path (local wheel or published package) for maintainer-run SBC
  proof; volunteer hardware is never a mandatory per-PR gate.

## Aggregate and validate

After all matrix jobs succeed:

1. Download every required artifact from the workflow run.
2. Place all wheels in one clean directory.
3. Run the release wheel-set validator (`scripts/check-release-wheel-set.py`,
   which loads its required set from the same `release/wheel-matrix.toml`).
4. Verify all wheels share the expected version and one of the two declared
   tag triples (`cp311-abi3` or `cp314-cp314t`).
5. Produce a human-readable manifest with SHA-256 hashes plus the matrix
   authority revision, so a published artifact set can be reconstructed.
6. Upload the aggregate set as workflow evidence.

The aggregate step rejects the release if any required target is missing,
duplicated, mis-tagged, undeclared, or a generic `linux_*` wheel, or if
manylinux/musllinux families are conflated. Declared `candidate` targets
never silently count as supported.

### Free-threaded contention evidence

The free-threaded contention soak is part of the release procedure, not an
optional extra. It runs against the **publication run's** aggregate —
after the `aggregate` job reports the 13 required entries and before the
`pypi` environment is approved — so each per-target record names the exact
`cp314-cp314t` wheel the publication uploads, which is the artifact a
consumer installs. A record taken against the `publish_target: none`
rehearsal describes a rebuild of the same source commit, not the published
bytes, and the wheel build is not byte-reproducible.

## PyPI Trusted Publishing (OIDC)

Production publication uses PyPI Trusted Publishing through GitHub Actions
OIDC. No long-lived `PYPI_API_TOKEN` or PyPI password is stored in
repository secrets.

- Only the final publication job receives `id-token: write`.
- Production publication uses the protected `pypi` GitHub Environment with
  required reviewer approval.
- The publication job performs no compilation — it uploads only the
  validated aggregate artifacts.
- The official `pypa/gh-action-pypi-publish` action is used, pinned to a
  specific version.

### TestPyPI staging path

TestPyPI uses a separate `testpypi` GitHub Environment and Trusted Publisher
registration. TestPyPI publication is optional and intended for first
implementation validation or mechanism changes.

For TestPyPI qualification:

1. Publish the complete validated artifact set.
2. Install from TestPyPI with `--only-binary=:all:` on representative
   platforms.
3. Run import, CLI, and server smoke checks.
4. Confirm pip selected the expected wheel rather than building locally.

## Post-publication smoke checks

After a successful PyPI upload, run binary-only installation and smoke checks
across the published matrix in parallel:

- Linux x86_64 (glibc, manylinux) on CPython 3.11 (minimum) and 3.15 (maximum)
- Free-threaded CPython 3.14t post-publish lanes on Linux x86_64 glibc,
  macOS arm64, and Windows x86_64; each imports the installed wheel under
  `-X gil=0` and asserts `sys._is_gil_enabled() is False`.
- Linux AArch64 (glibc, manylinux, native hosted runner)
- Linux ARMv7 (glibc, QEMU ARMv7 userspace)
- Linux x86_64 (musl, Alpine container)
- Linux AArch64 (musl, Alpine container on the ARM64 runner)
- Linux ARMv7 (musl, QEMU ARMv7 Alpine userspace)
- macOS arm64
- Windows x86_64
- Windows ARM64 (native hosted runner)

Each target installs from the published index with `--only-binary=:all:`
(where supported by the platform), which fails rather than falling back to
an sdist/local build. Each verifies `eggserve.__version__` matches
the expected release version, confirms `eggserve._native` imports, and runs
the release smoke test (real loopback server serving exact fixture bytes)
plus the compact native fixture.

Install in a clean environment without source/build dependencies. Verify pip
resolves a wheel without local compilation. Capture the resolved wheel
filename as release evidence.

Post-publication smoke failure must be surfaced prominently. Recovery uses a
new version when artifact contents must change.

## Release concurrency

The release workflow uses a concurrency group to prevent two production
release runs from racing. Concurrent dispatches queue rather than cancelling
an in-progress publication.

## Known limitations

- **Windows**: functionally qualified on the manual platform workflow, but not
  hardened for untrusted content. Two open-descendant root-rename cases are
  explicitly skipped because NTFS rejects that external path operation.
- **Follow-symlinks**: weaker than default symlink-denied mode. Uses
  canonicalize-based resolution outside the descriptor-relative hardening
  guarantee.
- **HTTP/2, redirects, retries, cookies, proxy, and multi-range responses**:
  outside scope. HTTP/1.1 with single byte ranges only.
- **Python wheels**: GIL-enabled CPython 3.11–3.15 with abi3 stable ABI
  (`>=3.11`, one `cp311-abi3` wheel per platform) plus free-threaded CPython
  3.14t at **Stable** (`cp314-cp314t` on Linux x86_64 glibc, macOS arm64, and
  Windows x86_64 only; Plan 333). 3.13t/3.15t, `abi3t`, PyPy, ARMv7, Windows
  arm64, and musl free-threaded builds are unsupported.

## crates.io publication

Core crate must be published before the binary crate, because the binary
depends on it by path (registry resolves the latest published version).

```sh
cargo publish -p eggserve-core --locked --dry-run
cargo publish -p eggserve-core --locked

# Wait for the new version to appear on the crates.io index.

cargo publish -p eggserve-bin --locked --dry-run
cargo publish -p eggserve-bin --locked
```

Versions are immutable on crates.io. If a version has been successfully
published and needs correction, a new version number is required. Do not retry
publication of changed contents under an existing version.

crates.io publication is independent of PyPI publication and is not required
to happen in the same transaction.

## Distribution builds

The `dist` profile produces stripped, size-optimized release artifacts for
distribution. Use it for manual release builds only — not for routine CI or
development:

```sh
cargo build --profile dist --locked -p eggserve-bin              # default CLI (no TLS)
cargo build --profile dist --locked -p eggserve-bin --features tls  # TLS CLI
```

The dist profile uses `opt-level = "z"`, fat LTO, single codegen unit,
and symbol stripping. Release builds pin Rust 1.98.1; floating `stable` remains
available in compatibility CI and platform qualification. See `Cargo.toml` and
`.github/workflows/release.yml` for the exact configuration.

## Post-publication tag

After publication, optionally create a tag:

```sh
git tag "vX.Y.Z"
git push origin "vX.Y.Z"
```

The tag is a historical marker only. A GitHub Release may be created manually
if desired.
