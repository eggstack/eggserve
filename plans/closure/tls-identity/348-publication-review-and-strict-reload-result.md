# TLS Identity Milestone 348 — Closure Status

Status: **closed**. PR #26 is merged at `1f5b34d`, the strict reload result
correction is verified, and `eggnet-tls 0.2.7` is published with registry-only
consumer proof.

Source implementation plan:

- `plans/implementation/tls-identity/348-publication-review-and-strict-reload-result.md`

Source subsystem roadmap:

- `plans/subsystems/tls-identity-roadmap.md`

Repository baseline reviewed: `c72791c` (`main`, merge of PR #25).
Implementation commit: `adab78c` (PR #26 head); merge commit: `1f5b34d`.

## 1. Executive finding

The strict TLS reload contract is corrected. `TlsReloadHandle::try_replace`
now reports raw-snapshot rejection on strict handles instead of silently
ignoring it, and `ServerHandle::replace_tls_config` /
`replace_tls_server_config` propagate the actual leaf result after runtime
ALPN validation. Existing infallible compatibility methods are unchanged.

The real TCP/SNI listener regression proves a validated strict rotation swaps
the served certificate, old established connections retain their prior
session, and a classical or raw replacement is refused without changing the
live strict snapshot. Warning-denied documentation for the combined
experimental core/H3 surface also builds after the intra-doc link repair.

`eggnet-tls 0.2.7` was published to crates.io on 2026-12-29 with checksum
`c85f4412835948f2cbead10e8934f59a358d653dc64461e98c012b6cb3e42ac6`.

## 2. Requirement-to-evidence matrix

| Requirement | Evidence | Result |
|---|---|---|
| Fallible raw leaf replacement; legacy method preserved | `TlsReloadHandle::try_replace`; existing `replace` drops result; unit/integration tests | Pass |
| Strict handle rejects raw/classical replacement without swapping live snapshot | `crates/eggnet-tls/tests/pqc_provider.rs`; strict reload assertions | Pass |
| `ServerHandle` validates ALPN and propagates actual leaf result | `crates/eggserve-core/src/server/handle.rs`; `crates/eggserve-core/tests/tls_service_parity.rs` real TCP/SNI rotation | Pass |
| Old-session retention and refusal preserve live strict identity | `actual_tls_listener_rotates_strict_sni_identity_without_downgrade` | Pass |
| Docs/metadata reflect leaf vs product versions and limits | README, docs/tls.md, architecture/eggnet-tls.md, release contract/process; publication-state sweep in Plan 349 | Pass |
| Local leaf verification | `cargo test -p eggnet-tls --locked` (13 tests), `--features pqc` (16 tests), warning-denied docs both features, `cargo package --locked` | Pass |
| Hosted CI on corrected head `adab78c` | CI, shared PQC, strict transport, and exact package rehearsal all `success` | Pass |
| Registry availability without premature publication | `0.2.7` lookup returned "does not have a version" before publication | Pass |
| Leaf publication and registry-only consumers | published 2026-12-29T22:23:49Z; checksum matches; lean + `pqc` registry consumers build at stable and Rust 1.89 | Pass |
| No product version bump or publication in this milestone | product manifests stayed at the 0.5.3 line until Plan 349 | Pass |

## 3. Publication record

```text
crate:            eggnet-tls
version:          0.2.7
published_at:     2026-12-29T22:23:49.910241Z
checksum:         c85f4412835948f2cbead10e8934f59a358d653dc64461e98c012b6cb3e42ac6
features:         default=[], http2=[], pqc=["rustls/aws_lc_rs"]
rust_version:     1.89
```

Registry-only consumer commands:

```sh
cd /tmp/eggnet-tls-consumer-lean && cargo generate-lockfile && cargo check --locked
cd /tmp/eggnet-tls-consumer-pqc && cargo generate-lockfile && cargo check --locked
cd /tmp/eggnet-tls-consumer-lean && cargo +1.89 check --locked
cd /tmp/eggnet-tls-consumer-pqc && cargo +1.89 check --locked
```

All four passed against the published crate. The lean consumer compiled
without the `pqc` feature; the PQC consumer linked the explicit AWS-LC
feature.

## 4. Findings and follow-ups

- No blocking findings.
- Registry-only downstream qualification of the EggServe product crates that
  depend on `eggnet-tls 0.2.7` is carried by Milestone 349 (the 0.5.4
  patch-line publication), which is the plan that closes Milestone 347's
  remaining dependency.
