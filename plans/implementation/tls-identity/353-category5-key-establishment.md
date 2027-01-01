# 353 — Category-5 key establishment

Status: active. Baseline: merged main 2e126d265e925126f35dbd4187ea263acf4814ee.

Owns only the neutral TLS leaf, source docs and the necessary shared Rustls
version and lock qualification. The workspace's 30 deprecated Rustls
fixture constructors now retrieve the preinstalled fixture ring provider
with the supported get_default API and specify the safe default protocol
versions explicitly. Rustls deprecated ring::default_provider itself;
its Ring and verification table are private, so reconstructing the
provider is not an equivalent public API. Existing fixture initialization
is unchanged; no product provider policy changes. Preserve
existing ring-backed defaults,
the explicit 768 policy and all downstream interfaces. Add identical
P384MLKEM1024 (RFC 10024) and TLS_AES_256_GCM_SHA384 constraints to the
direct client and server constructors and the validated SNI server builder.
No resumption, early data, classical/768 or pure draft group fallback;
validated reload pins the original strict policy. No custom KEM, certificate
signature change, FIPS, CNSA, QUIC, release, tag or publication claim.

The exact Rustls 0.23.49 source exports SECP384R1MLKEM1024 and retains the
0.23.48 default provider groups. The crate declaration lists Rust 1.71;
the workspace retains Rust 1.89. The official crates.io index supplies
the 0.23.49 checksum. Root and excluded wheel lock updates preserve other
package identities; CI must independently resolve both lockfiles and
verify unchanged bytes. Fuzz has no TLS graph. Existing eggnet-sign and its
AWS-LC 1.19.0 pin are not modified.

Qualification: real loopback and bounded wire transcript tests on the
public constructors, exact group/suite/version observed on both ends;
both-direction rejection of classical-only, 768-only, pure ML-KEM1024
and AES128-only peers; wrong hostname, unrelated trust, client-auth
failure, positive resumption control and strict repeated full handshakes;
validated reload rejects raw or different-policy replacement. Conventional
certificate fixtures qualify confidentiality only, not post-quantum PKIX.
Native Linux/Windows/macOS, MSRV, lean feature lane, formatting, topology,
existing workspace tests and supply-chain gates remain required. Record
exact results in closure before acceptance.
