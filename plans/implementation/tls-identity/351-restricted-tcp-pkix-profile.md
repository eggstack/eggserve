# 351 — Restricted TCP certificate profile

Status: active. Hard dependency: 350.

Add an opt-in no-certificate-policy subset of draft-jenkins-cnsa2-pkix-profile-08
and draft-becker-cnsa2-tls-profile-07. Preserve the algorithm-only draft API and
the existing default and hybrid API/graphs. Reuse the existing x509-parser
0.18.1 dependency without verification features; keep AWS-LC cryptography and
WebPKI path, hostname, handshake signature, and revocation verification.
Bounds, malformed/duplicate extensions, ML-DSA-87 algorithm fields, key usage,
EKU, CA constraints, key identifiers, root self-signatures and CRL fields
must be checked at configuration or before peer authentication. Refuse
unsupported certificate policies and policy constraints. Require direct,
all-reasons URI CDPs for non-root certificates. Inspect offered certificate
chains without ignoring malformed extras. TLS 1.3 only with no resumption or
early data; client authentication is mandatory when selected.

Qualify via native MSRV/lean/hybrid CI and real loopback TLS (including mTLS)
using independently signed disposable fixtures and negative certificates,
roots, CRLs, extra chains and peer-role cases. Preserve the dedicated
downstream provider-floor rehearsal. Record exact evidence and any missing
cases in closure only after qualification.

Out of scope: complete RFC 5280 policy-tree processing, operational CRL
distribution and OCSP, key provisioning, certificate issuance conformance,
FIPS validation or NSS approval, SNI/reload, QUIC and publication.
