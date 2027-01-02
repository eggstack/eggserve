# Shared Eggstack TLS policy before downstream adoption

Decision: extend the existing published `eggnet-tls` crate in place. It has no EggServe HTTP runtime dependency and already owns bounded server identity/SNI, verification, and reload. Do not introduce a competing crate or make Eggress depend on EggServe. Keep the implementation and version of the reusable portable qualification contract here. Downstreams remain responsible for the TLS they actually terminate or originate.

## First upstream release candidate

- Add an AWS-LC-backed provider-policy API without changing existing ring behavior when the new API is not selected. Keep the AWS-LC Cargo feature separate from the application default: the crate stays usable for minimal consumers and stock downstream builds can deliberately enable the qualified hybrid profile.
- Reuse the established rustls group implementation. Prefer X25519MLKEM768 with classical interoperability for ordinary public use. Treat strict mode as a separate policy: TLS 1.3, only the hybrid group, no resumption or early data. If a profile cannot be honored or conflicts with a supplied provider, reject configuration; never silently use a classical-only provider for strict mode. Require configuration through policy-aware constructors or validated adapters; a provider factory alone does not impose protocol versions or session rules.
- Construct providers per config, with no process-global installation. Use the same provider for key loading/validation, certificate verification, and the resulting handshake, including rebuilt SNI snapshots. Preserve roots, name verification, ALPN, client-auth mode, and revocation behavior. No new certificate management, QUIC dependency, proxy policy, or HTTP behavior in the shared crate.
- Hybrid exchange is not post-quantum certificate authentication, FIPS validation, or CNSA 2.0 compliance. Private-PKI ML-DSA authentication is a separate qualification.

## Reusable contract and release gates

1. Prove actual negotiated hybrid group, classical-peer compatibility under Prefer, and refusal under Require; test with both provider implementations linked and with an ambient ring default. Test legacy feature-minimal compilation and behavior. Require must not reuse an incompatible prior session and must refuse incompatible protocol versions.
2. Retain accepted private-CA and valid mTLS cases and reason-specific failures for wrong hostname, unknown root and missing/invalid client certificate where the surface supports it. Test SNI reload with unchanged policy and concurrent old/new configurations. Check TLS/TCP in the shared crate; re-run the same behavioral contract on downstream QUIC/TLS adapters, with negotiated-group evidence rather than a successful HTTP response alone.
3. Verify MSRV, stock and slim builds, platform build matrix, package source rehearsal, and a disposable registry-style consumer of the exact release candidate before publishing. Do not add a moving Git dependency to downstream releases.

## Adoption order

- Eggress: after shared crate qualification, wire TLS it owns (HTTPS proxy listener, reverse-proxy listener and outbound TLS as applicable) with trust/proxy routing regression checks. Then qualify QUIC/H3 CONNECT independently. Opaque CONNECT payload TLS belongs to client/destination and must not be altered. Don't claim QUIC mTLS if that surface doesn't authenticate client certificates.
- EggServe: consume the same release in its TCP TLS and separately in its experimental H3 adapter. Include SNI/reload and existing client-auth tests. Caller-owned plaintext HTTP/1 and the static eepsite origin are not TLS surfaces; this is independent of EggServe #21.
- EggFetch: rebase its already-qualified per-client approach onto the shared crate only after preserving the exact stock artifact, compatibility, and HTTP/3 contract. No EggFetch change is required to begin the crate work.

Status: the shared provider and strict SNI implementation are merged to main
(PRs #22 and #23), and `eggnet-tls 0.2.7` was published on 2026-12-29.
`eggnet-tls 0.2.8` was published on 2027-01-02 with the RFC 10024
P384MLKEM1024 / TLS_AES_256_GCM_SHA384 category-5 TCP profile and the
Rustls 0.23.49 floor; publication evidence is recorded in
`plans/closure/cli-ops-observability/357-0-5-5-patch-line-publication.md`.
The earlier 0.2.7 package rehearsal passed on the qualified source; see the
[package rehearsal](https://github.com/eggstack/eggserve/actions/runs/50943599777)
and [post-merge native qualification](https://github.com/eggstack/eggserve/actions/runs/50948637211).
Publication remained a separate maintainer-controlled action after the exact
candidate's package and CI checks passed.
