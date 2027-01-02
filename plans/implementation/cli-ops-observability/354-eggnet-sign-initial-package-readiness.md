# Plan 354: EggNet-Sign initial package readiness

Status: implemented and closed (closure:
`plans/closure/cli-ops-observability/354-eggnet-sign-initial-package-readiness.md`,
closed). The standalone `eggnet-sign 0.1.0` leaf was published independently
to crates.io on 2027-01-02 by Plan 357.

## Objective

Prepare the independent transport-neutral signature foundation at 0.1.0 for
review of an initial crates.io package. Preserve the verified source
implementation and the exact cryptographic algorithms, framing, explicit
verification policy, limits and provider dependency. This is not a TLS or
product release.

## Scope

- Allow only the public crates.io registry in package metadata, explicitly
  include the source, public-contract tests, six public NIST fixtures,
  license and README. No automated registry publication or changes to the
  product release workflow.
- Describe registry usage conditionally until publication. Keep the non-FIPS
  provider and independent-vector evidence claims precise.
- Add tests exercising the public API against independently specified exact
  framing in both provider directions, raw classical signature refusal,
  and bounded public API behavior. No production signature code changes.
- In the existing MSRV CI step, rehearse the locally generated archive with
  exact source, normalized manifest, registry lock identity and VCS checks,
  package tests and documentation, and a separate consumer using only the
  packaged source. Require all applicable native CI gates.

## Evidence and acceptance

- Rust 1.89 is the declared MSRV. The inherited MIT license is identical to the
  root license; the sole normal dependency remains exactly AWS-LC-RS 1.19.0
  with non-FIPS and alloc, default features disabled.
- The six existing public ACVP fixtures represent independent ML-DSA-65/87
  key generation, positive verification and negative verification. They are
  pure FIPS 204 with empty provider context, not full validation or FIPS
  certification.
- Packaged Cargo.lock registry identities must be a subset of the
  exact workspace lock; standalone consumer registry identities must match
  that packaged closure, including checksums.
- Fresh MSRV/lint/test/package and existing native gates must pass on the
  exact candidate before review. The owner must separately confirm registry
  availability, exact approved commit and package on a clean checkout before
  publication. No credentials are involved in preparation.

## Non-goals

No registry write, tag, release or product dependency, no real key generation
for deployment, no migration of protocol-native signatures, and no claim of
FIPS or CNSA compliance. Existing product defaults and the other lockfiles
remain unchanged.

## Publication outcome

Published independently on 2027-01-02: `eggnet-sign 0.1.0` is visible on
crates.io with checksum
`8d0b2e5db905b602ce863c9c15ffad6d0aac72391f4bb918443df04f31882194`, is not
yanked, and has a green registry-only consumer proof at stable and MSRV 1.89.
The exact-archive/VCS check passed before publication on the clean release
tree. Closure:
`plans/closure/cli-ops-observability/354-eggnet-sign-initial-package-readiness.md`.
