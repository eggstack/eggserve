# TLS Identity Milestone 347 — Closure Status

Status: **closed**. The experimental opt-in strict hybrid TCP and direct H3
embedding adapters ship in the published `0.5.4` product line against the
published `eggnet-tls 0.2.7`, with registry-only product package proof.

Source implementation plan:

- `plans/implementation/tls-identity/347-strict-hybrid-transport-integration.md`

Source subsystem roadmap:

- `plans/subsystems/tls-identity-roadmap.md`

Repository baseline: `c72791c` (`main`, merge of PR #25). PR #25 head:
`06ef86d`; commits `8932a60` (transport adapters), `16c5895` (resolver and
rustfmt output), and `06ef86d` (QUIC identifier vs TLS error variant).

## 1. Executive finding

The explicit strict hybrid TCP and direct H3 adapters are integrated and
qualified through the shared `eggnet-tls 0.2.7` policy. The strict TCP path
uses `eggserve_core::tls::require_hybrid_tcp_config`, the validated SNI reload
path uses `TlsServerConfig::builder().require_hybrid()` with
`ServerHandle::replace_tls_server_config`, and the direct H3 path uses
`eggserve_h3::quic::require_hybrid_quic_config`. Ordinary TLS, HTTP/3, CLI,
and Python defaults are unchanged; H3 remains experimental and
single-identity.

Product publication completed Plan 347's remaining dependency: the six
`0.5.4`/`0.2.6` product crates are published on crates.io with every product
floor on `eggnet-tls ^0.2.7`, and registry-only fixtures resolve and build
the opt-in `tls-pqc` and `pqc` package features against the live registry.

## 2. Requirement-to-evidence matrix

| Requirement | Evidence | Result |
|---|---|---|
| Explicit strict single-identity TCP adapter | `crates/eggserve-core/src/tls.rs` `require_hybrid_tcp_config`; real loopback TCP test `strict_hybrid_tcp_serves_http_and_refuses_classical_only` (`crates/eggserve-core/tests/tls_service_parity.rs`) | Pass |
| Validated SNI live reload preserves strict policy | `TlsServerConfig::require_hybrid`; `ServerHandle::replace_tls_server_config`; `strict_hybrid_sni_reload_preserves_policy` (`crates/eggnet-tls/tests/pqc_provider.rs`); `actual_tls_listener_rotates_strict_sni_identity_without_downgrade` (`crates/eggserve-core/tests/tls_service_parity.rs`); raw/classical replacement refused (Plan 348) | Pass |
| Strict H3 adapter with positive and negative coverage | `crates/eggserve-h3/src/quic.rs` `require_hybrid_quic_config`; `strict_hybrid_serves_h3_and_rejects_classical_or_untrusted_clients` (`crates/eggserve-h3/tests/strict_pqc.rs`); single identity, `h3` ALPN, no mTLS, no 0-RTT, no live SNI reload | Pass |
| Shared `eggnet-tls 0.2.7` policy and honest registry floors | all product manifests require `eggnet-tls = "0.2.7"`; `python3 scripts/check-crate-topology.py` pass; `eggnet-tls 0.2.7` published 2026-12-29 checksum `c85f4412835948f2cbead10e8934f59a358d653dc64461e98c012b6cb3e42ac6` | Pass |
| Ordinary TLS/H3 behavior and defaults unchanged | default TLS/H3 tests and the release rehearsal suite pass; ordinary TLS, CLI, and Python defaults state no PQC switch; H3 tier remains experimental | Pass |
| Normal CI, shared PQC qualification, and strict transport qualification | exact-SHA runs on release commit `1c9e92a`: CI `52638713581`, shared PQC `52638713155`, strict hybrid transport `52638713300` — all `success` | Pass |
| Resolved lockfiles | `cargo metadata --locked` on root, Python, and fuzz manifests | Pass |
| Registry-only product package proof | fixtures in `/tmp/eggserve-registry-proof-054`: `core-pqc` (`eggserve-core = { version = "=0.5.4", features = ["tls-pqc"] }`) and `h3-pqc` (`eggserve-h3 = { version = "=0.5.4", features = ["pqc"] }`) resolve live registry packages and build `--locked`; lockfiles contain only `registry+https://github.com/rust-lang/crates.io-index` sources | Pass |
| Publication record | Plan 349 published `eggserve-primitives 0.2.6`, `eggserve-server`/`static`/`h3`/`core 0.5.4`, and `eggserve-bin 0.2.6` on 2026-12-30; closure `plans/closure/cli-ops-observability/349-0-5-4-patch-line-publication.md` | Pass |

## 3. Registry-only product package proof

Run from the release commit `1c9e92a` on 2026-12-30 in `/tmp/eggserve-registry-proof-054`:

```sh
cd /tmp/eggserve-registry-proof-054/core-pqc && cargo generate-lockfile && cargo build --locked
cd /tmp/eggserve-registry-proof-054/h3-pqc && cargo generate-lockfile && cargo build --locked
```

Both commands exited 0. The `core-pqc` fixture resolves `eggserve-core 0.5.4`
(`93176b82ea9a2d385a23995bb5480d119368423328929735a0cc1f850a8a59ca`),
`eggserve-primitives 0.2.6`
(`dece49a3aa9d0d31293ef8cfad9383479e4443797e804cb24f25948c7a36384d`),
`eggserve-server 0.5.4`
(`cdab9456549ee6115cdaf336a89f0269d76b31d15f0e4db594426a805fd9d70e`),
`eggserve-static 0.5.4`
(`f0b07c9566d1bfbcfb9a91492ff10f2368595adee6a6289b08744bf910de3f51`),
and `eggnet-tls 0.2.7`
(`c85f4412835948f2cbead10e8934f59a358d653dc64461e98c012b6cb3e42ac6`).
The `h3-pqc` fixture resolves `eggserve-h3 0.5.4`
(`4482c486493f7d609138bf9f77cb7c1ab95d2aa1e655802d15b270a23a9f51ca`),
`eggserve-primitives 0.2.6`, `eggserve-server 0.5.4`, and `eggnet-tls 0.2.7`.
`eggserve-core 0.5.4` is also the package that exposes the strict TCP
constructor and reload surface; `eggserve-h3 0.5.4` exposes the strict QUIC
constructor.

## 4. Known limitations

- H3 remains **experimental**; no tier promotion is claimed here, and its
  upstream `hyperium/h3#338` and `#262` remainder remains open.
- The strict policy requires TLS 1.3 with X25519MLKEM768, disables
  resumption and early data, and makes no post-quantum signature, FIPS, or
  CNSA 2.0 claim. There is no CLI or Python PQC switch.
- The registry-only proof is package-resolution and compile-level. Runtime
  positive/negative evidence is the in-tree native loopback tests executed
  by routine and strict transport CI.

## 5. Findings and recommendation

No open findings. Milestone 347 is **closed**; the remaining registry-only
product package condition recorded in Plan 348's closure is discharged by the
fixtures in §3 and by the published `0.5.4`/`0.2.7` registry set.
