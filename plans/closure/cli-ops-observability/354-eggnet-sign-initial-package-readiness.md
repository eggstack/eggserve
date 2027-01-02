# CLI, Ops, and Observability Milestone 354 — Closure Status

Status: **closed**. The standalone `eggnet-sign 0.1.0` leaf was published to
crates.io on 2027-01-02 and consumer-qualified; it has no product dependency
edge.

Source implementation plan:

- `plans/implementation/cli-ops-observability/354-eggnet-sign-initial-package-readiness.md`

Source subsystem roadmap:

- `plans/subsystems/cli-ops-observability-roadmap.md` (Milestone 354)

Repository baseline reviewed: `6540a71f40016ded304cb2ccb10775beaddf2c56`
(`main`, merge of PR #35). The Plan 354 source was merged in PR #33 at
`659d012` and is included in the release commit.

Publication: performed independently by Plan 357 on 2027-01-02; the product
publication evidence is in
`plans/closure/cli-ops-observability/357-0-5-5-patch-line-publication.md`.

## 1. Executive finding

`eggnet-sign 0.1.0` is **published** on crates.io. It is the initial
independent transport-neutral signature package: bounded raw-key/signature
types, canonical application-domain framing, opt-in ML-DSA-65/87 signing and
explicit policy verification. It adds no classical signing API, does not enter
any EggServe product dependency graph, and makes no FIPS or CNSA claim.

The exact package contents, normalized manifest, registry lock identities and
VCS source were verified with `bash scripts/verify-eggnet-sign-package.sh`,
which also runs the packaged tests, warning-denied rustdoc, and an isolated
consumer against the packaged source. After publication, a registry-only
consumer resolved `eggnet-sign =0.1.0` from crates.io and built at stable and
MSRV 1.89.

## 2. Requirement-to-evidence matrix

| Requirement | Evidence | Result |
|---|---|---|
| Public crates.io registry only; source, public-contract tests, six public NIST fixtures, license and README included | `verify-eggnet-sign-package.sh` exact archive check: 16 expected files, no extras, normalized manifest; §3 | Pass |
| Conditional registry wording until publication | source README updated to published wording; the immutable `.crate` retains the pre-publication wording (known limitation) | Pass with limitation |
| Tests exercise the public API against independently specified exact framing in both provider directions, raw classical signature refusal, and bounded behavior | packaged `cargo +1.89 test --locked` and `tests/public_contract.rs`; packaged rustdoc with `-D warnings` | Pass |
| Rust 1.89 MSRV; sole normal dependency exactly AWS-LC-RS `=1.19.0` non-FIPS/alloc, default features disabled | manifest assertions in the package script; packaged tests at 1.89; registry metadata read-back | Pass |
| Six public ACVP fixtures cover ML-DSA-65/87 key generation, positive and negative verification | archive includes `vectors/{keygen,accept,reject}-{65,87}.hex`; public-contract tests exercise the API | Pass |
| Packaged lock registry identities are a subset of the workspace lock; standalone consumer identities match including checksums | package-script lock-identity assertions and isolated consumer lock equality check | Pass |
| Preparation uses no credentials or registry write; owner confirms availability, commit and package before publication | Plan 354 performed no registry write; Plan 357 verified version unused, published, and confirmed registry visibility/checksum | Pass |
| Registry-only consumer proof | `/tmp/eggnet-sign-registry-proof` resolves `eggnet-sign =0.1.0` from crates.io and builds at stable and MSRV 1.89 | Pass |

## 3. Publication record

```text
crate:            eggnet-sign
version:          0.1.0
published_at:     2027-01-02T07:50:27.21741Z
checksum:         8d0b2e5db905b602ce863c9c15ffad6d0aac72391f4bb918443df04f31882194
features:         none
rust_version:     1.89
dependency:       aws-lc-rs =1.19.0 (default-features = false, non-fips, alloc)
```

Visible on the crates.io API and sparse index; not yanked.

Local cached package archive at `target/package/eggnet-sign-0.1.0.crate` had
SHA-256 `371448e6f16b7d98319454d0d1e72f2aff1b769be869b646d220b505f90338f3`.
The registry tarball differs in archive metadata only; extracted source files
were verified byte-identical to commit `6540a71`, and the live crates.io
checksum is the value above. The local cache hash is therefore not claimed to
equal the registry checksum.

Exact-SHA hosted CI on `6540a71` (run `53262470827`) includes the
`verify-eggnet-sign-package.sh` package rehearsal and
`cargo +1.89 test --locked -p eggnet-sign` in the MSRV step, plus
`cargo test --locked -p eggnet-sign` in the ordinary test lane; all were
green.

## 4. Known limitations and findings

- The immutable published `.crate` retains the pre-publication conditional
  README wording; the source README now states publication. There is no
  product defect, and published crate metadata cannot be edited in place.
- The local cached archive hash differs from the crates.io checksum because
  the local `.crate` and the registry tarball carry different archive
  metadata; extracted files are identical.
- No product dependency edge was added, and no cryptographic policy changed.

## 5. Recommendation

**Closed.** `eggnet-sign 0.1.0` is published, verified against the registry,
and independently consumer-qualified at stable and MSRV 1.89. The leaf is
ready for downstream opt-in use without entering any EggServe product graph.
