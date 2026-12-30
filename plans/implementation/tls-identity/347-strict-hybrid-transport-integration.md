# 347 — strict hybrid transport integration
Status: implemented (closure: `plans/closure/tls-identity/347-strict-hybrid-transport-integration.md`, closed); implements the downstream EggServe part of [shared TLS policy](../../shared-eggnet-tls-pqc.md).
 
Scope: explicitly selected experimental Rust TCP and H3 embeddings only. Reconcile staged strict single-identity TCP, validated SNI live reload, and strict H3 adapter. Keep ordinary TLS, HTTP/3, CLI and Python defaults unchanged. Consume the workspace `eggnet-tls` 0.2.7 with honest registry floors; no temporary Git dependency. Preserve all transport bounds and client trust policy. H3 remains experimental; no H3 mTLS or live SNI reload claims.

Gates: exact pinned native loopback TCP, live SNI rotation and H3 positive/negative tests; ordinary TLS and H3 compatibility; normal CI and resolved lockfiles. Registry-only packaging for dependent crates is deferred until the separately reviewed shared crate is published; no release or tag in this work.
