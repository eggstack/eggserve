# 350 — experimental draft TCP algorithm and private-trust profile

Status: active

Scope: additive opt-in neutral leaf API behind the existing `pqc` feature.
Implement a separate typed TCP configuration for TLS 1.3, pure ML-KEM-1024,
AES-256-GCM-SHA384, ML-DSA-87 CertificateVerify and path signatures. Explicit
provider, bounded provider-aware PEM identities, exact key matching, explicit
CA roots and nonempty CRLs, WebPKI hostname/chain validation and CRL expiry,
required mTLS when requested, no early data or session resumption.

Do not change existing hybrid/legacy constructors, defaults, feature graph,
SNI/reload surface, published package versions or higher-level transport
integration. This is neither a full PKIX profile validator nor a compliance
claim. Full PKIX anchor/self-signature, certificate extension and policy,
certificate distribution/OCSP lifecycle and actual QUIC qualification remain
separate work. No new cryptographic implementation, dependency, or unsafe
code.

Prior feasibility: [isolated native TCP provider rehearsal
52696388004](https://github.com/eggstack/eggserve/actions/runs/52696388004)
passed both frozen provider profiles: Rustls 0.23.46/AWS-LC 1.20 and Rustls
0.23.48/AWS-LC 1.19. Positive TCP and mTLS; typed negative cases for group,
cipher, signature, versions, wrong host/root, revoked/expired/missing CRL,
classically signed ML-DSA leaf and missing client identity. That rehearsal
did not qualify this new API, full PKIX or production deployment.

Acceptance: workspace formatting/topology/metadata and default regressions;
native 1.89 lean and pqc tests on Linux/macOS/Windows; dedicated disposable
local-only Rust TCP positive and typed negative tests against this exact
candidate, with CRLs and key matching. A separate locked floor rehearsal
must check the actual candidate with Rustls 0.23.46/AWS-LC 1.20. No
publication, tag, deployment or merge is authorized here; closure requires
actual evidence tied to the exact qualified head.
