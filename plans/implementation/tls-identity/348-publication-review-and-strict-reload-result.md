# 348 — publication review and strict reload result

Status: implemented (closure: `plans/closure/tls-identity/348-publication-review-and-strict-reload-result.md`, closed). Review the unpublished eggnet-tls 0.2.7 leaf and merged
Plan 347 embedding adapters against the last published product line.

The strict reload handle intentionally ignores unvalidated raw replacements
and exposes a fallible validated update. The compatibility ServerHandle
currently converts even validated updates into raw updates, so both a
valid rotation and a refused downgrade can report success without swapping
the certificate. Preserve the policy; surface the actual result.

Deliverables:
- Add a fallible raw replacement to the leaf without changing its existing
  infallible compatibility method. Keep pinned strict snapshots immutable
  except through the fallible validated path.
- Make both ServerHandle update methods check the runtime ALPN and propagate
  the corresponding leaf result. Prove actual TCP/SNI rotation, refusal of
  a classical or raw replacement, old-session retention, and existing ALPN
  coherence.
- Refresh the TLS guide, shared crate README/metadata, release contract and
  procedure with accurate leaf versus product versions, opt-ins and limits.
  Keep the version selection and publication separate.

Gates: baseline failing real listener test; corrected leaf and listener
regressions, ordinary and strict TLS, H3, rustfmt/topology/metadata checks,
and exact extracted 0.2.7 package validation on Rust 1.89. Check registry
availability without publishing. Existing cross-platform evidence is
historical until the candidate's native jobs pass. No dependency upgrades,
product version change, default/tier change, publication, tag or deployment.

Readiness evidence: on the pre-fix main tree `c72791c`, the existing real
TCP strict SNI test routed through ServerHandle fails at the first rotated
certificate assertion (the old certificate is still served). The changed
listener test preserves the old live connection, checks the new certificate,
refuses validated classical and raw (classical or strict) replacement, and
confirms the strict identity remains live. The extracted unmodified leaf
archive passed 13 lean and 16 all-feature tests before the corrective change;
the changed package needs its own rehearsal.

The suggested coordinated patch line (not selected or published here) is
server/static/core/H3 and wheel 0.5.4, primitives/bin 0.2.6, and independently
published eggnet-tls 0.2.7. A disposable version-only rehearsal on main
updated the path floors and all three lockfiles, passed locked metadata
resolution, topology and Python release metadata checks, and preserved every
third-party package identity/checksum/dependency edge. This is metadata
evidence, not a complete product release rehearsal.

The full experimental core/H3 rustdoc build with warnings denied also exposed
pre-existing unresolved or private intra-doc links in the public core
documentation. Corrected those links without modifying executable code.
Both packages' combined-feature documentation now builds with warnings
denied; the Linux strict transport workflow retains that check. The leaf
package itself had already passed warning-denied all-feature rustdoc.
