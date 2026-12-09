# CLI, Ops, and Observability Milestone 341 — Closure Status

Status: closed

Source implementation plan:

- `plans/implementation/cli-ops-observability/341-breaking-dependency-upgrades.md`

Source subsystem roadmap:

- `plans/subsystems/cli-ops-observability-roadmap.md`

Repository baseline reviewed: `fa8d5c3` (the Plan 340 closure commit) on
`plan/340-341-dependency-currency`, which is stacked on the Plan 339 branch
`dfcce4c`; `main` is `feb32b0` and PR #12 is still open.

Implementation state: four commits, one per work package, each independently
revertable:

| WP | Commit | Package |
|---|---|---|
| D | `8a0859e` | `tokio-tungstenite 0.26.2 -> 0.30.0` |
| B | `06a8405` | `phf 0.11.3 -> 0.14.0` |
| C | `fe72d35` | `rcgen 0.13.2 -> 0.14.12` |
| A | `31e5636` | `pyo3 0.29.3 -> 0.30.1` |

Nothing was published, tagged, or version-bumped.

## 1. Executive finding

All four upgrades Milestone 325 deferred are adopted. Three of them needed no
source change at all; the fourth needed one field rename. Every gate in the
plan's verification table passes, the wheel contract is unchanged, and no
support tier moved.

The total source delta is two lines: `CertifiedKey::key_pair` became
`signing_key` at the two `generate_simple_self_signed` call sites.

The milestone also closes a Milestone 340 residual: `generic-array 0.14.7` is
gone from the root closure because `tungstenite 0.30` hashes through `sha1
0.11`/`hybrid-array` instead. Only `matchit 0.8.4` remains parent-constrained
(by the `axum` dev-dependency).

## 2. Requirement-to-evidence matrix

| Work package | Acceptance | Evidence | Result |
|---|---|---|---|
| WP-D `tokio-tungstenite` | Fixture still proves the generic handoff; production core stays WebSocket-free | `cargo test -p eggserve-core --test tunnel_upgrade`: 9/9 including `ws_interop_proves_generic_handoff_sufficient`; `cargo tree -p eggserve-core -e normal` has zero `tungstenite` matches | Pass |
| WP-B `phf` | Same 55 extensions map to the same values; unknown falls back to `application/octet-stream` | `MIME_MAP` still holds 55 entries and the macro input is byte-identical; `cargo test -p eggserve-static`: 373 unit + 4 corpus + 7 listing tests pass | Pass |
| WP-C `rcgen` | Every TLS-bearing suite builds and passes with no weakened assertion and no pre-generated fixture | 13 `eggnet-tls`, 14 `eggserve-server downstream_embedding`, 93 core TLS suites, 5 `http2_runtime`, 16 `http3_runtime`, 9 `tunnel_upgrade`, 12 `app_server_consumer`, 9 `alt_svc_advertisement` — all pass | Pass |
| WP-A `pyo3` | Preserve the GIL-free module declaration, `abi3-py311`, `extension-module`, both ABI families, stubs/`py.typed`, and the excluded crate's clippy lane | `#[pymodule(gil_used = false)]` compiles unchanged; both wheels build at `0.5.2`; 885 installed-wheel tests pass; free-threaded import reports `gil_enabled: False`; `cargo clippy --manifest-path ... --lib -- -D warnings` exit 0 | Pass |
| WP-E | Full gate sequence after each package, versions and deferrals recorded | §5; no package was descoped | Pass |
| Non-goals | No dependency added or removed by declaration, no tier change, no publication | Only four version requirements changed; H3 stays experimental; the free-threaded family stays Stable | Pass |

## 3. Work-package evidence

### 3.1 WP-D — `tokio-tungstenite 0.30.0` (dev only)

The fixture compiled unchanged: `handshake::derive_accept_key`,
`WebSocketStream::from_raw_socket(io, Role::Server, None)`, `connect_async`,
`Message::Text("ws-echo".into())`, and `into_text()` all keep their shapes in
0.30. The resolved closure got simpler: `generic-array`, `ppv-lite86`,
`rand_chacha`, `utf-8`, `version_check`, `wasip2`, `wit-bindgen`, and
`zerocopy`/`zerocopy-derive` all left the root lockfile, and `rand 0.8.8` /
`0.9.5`, `rand_core 0.6.4` / `0.9.5`, `getrandom 0.3.4`, and `r-efi 5.3.0`
went with them.

### 3.2 WP-B — `phf 0.14.0` (production, one call site)

`MIME_MAP` in `crates/eggserve-static/src/mime.rs` compiles unchanged with
`phf = { version = "0.14", features = ["macros"] }`; the 55-entry macro
input was not touched. `phf_generator 0.14` generates through `fastrand`
instead of `rand 0.8`, so `rand 0.8.8`/`rand_core 0.6.4` leave every closure.

Because `eggserve-static` is a path dependency of the wheel and the fuzz
harness, the bump propagates into both dependent lockfiles; that propagation
is part of this commit, not a later refresh. `serde`/`serde_core`/
`serde_derive` appear as resolver-only entries in those two locks —
`cargo tree -i serde` finds no normal edge, so the production graphs stay
serde-free.

### 3.3 WP-C — `rcgen 0.14.12` (dev only)

The observed fixture shape survived the major: `KeyPair::generate()`,
`CertificateParams::new(vec![...])`, `params.self_signed(&key_pair)`, and
`rcgen::date_time_ymd` are unchanged, so the ~17 fixture files needed no edit.
The single break was `CertifiedKey::key_pair` becoming `signing_key`, fixed at
both `generate_simple_self_signed` call sites.

rcgen 0.14 adds an X.509 parsing chain to the dev closure only
(`x509-parser`, `asn1-rs`, `der-parser`, `oid-registry`, `nom`,
`rusticata-macros`, `num-bigint`/`num-integer`, `time-macros`,
`synstructure`, `displaydoc`, `lazy_static`, `minimal-lexical`) and moves
`pem 3.0.6 -> 4.0.0`, `yasna 0.5.2 -> 0.6.0`, and `base64 0.22.1 -> 0.23.1`.
`cargo deny` still reports `advisories ok, bans ok, licenses ok, sources ok`,
and the production ring-only check (`cargo tree -e no-dev -p eggserve-bin
--features tls`) still has zero `aws-lc`/`openssl`/`native-tls` matches.

### 3.4 WP-A — `pyo3 0.30.1` (production, wheel)

The bridge compiled unchanged. It relies on none of the surfaces 0.30 removed
or changed: no `#[pyclass]` type is extracted through the `FromPyObject`
implementation 0.30 stopped emitting, and there is no `PyBuffer`,
`PyClassInitializer`, `Py<T>::from_borrowed_ptr`, untyped-buffer, or
`PyBytes::new_with_writer` use. `#[pymodule(gil_used = false)]` still selects
the GIL-free module definition, and `abi3-py311`, `extension-module`, and
`generate-import-lib` keep their meaning.

Wheel evidence:

| Check | Result |
|---|---|
| `maturin build --profile dist --locked --interpreter python3.11 --compatibility linux` | `eggserve-0.5.2-cp311-abi3-linux_x86_64.whl` |
| `maturin build --profile dist --locked --interpreter python3.14t --compatibility linux` | `eggserve-0.5.2-cp314-cp314t-linux_x86_64.whl` |
| Installed-wheel suite (`scripts/test-python-wheel.sh`) | `Ran 885 tests`, `OK (skipped=8)` |
| Free-threaded import, `-X gil=0 -W error::RuntimeWarning` | `gil_enabled: False`, version `0.5.2` |
| `scripts/check-python-release-metadata.py` | `Release preflight passed (version: 0.5.2)` |

## 4. Consolidated lockfile inventory

**Root** — changed: `base64 0.22.1 -> 0.23.1`, `block-buffer 0.10.4 -> 0.12.2`,
`crypto-common 0.1.7 -> 0.2.2`, `digest 0.10.7 -> 0.11.3`,
`pem 3.0.6 -> 4.0.0`, `phf/phf_generator/phf_macros/phf_shared 0.11.3 ->
0.14.0`, `rcgen 0.13.2 -> 0.14.12`, `sha1 0.10.7 -> 0.11.0`,
`tokio-tungstenite 0.26.2 -> 0.30.0`, `tungstenite 0.26.2 -> 0.30.0`,
`yasna 0.5.2 -> 0.6.0`.
Added: the `x509-parser` chain (§3.3) plus `hybrid-array 0.4.15`,
`const-oid 0.10.3`.
Removed: `generic-array 0.14.7`, `ppv-lite86 0.2.21`,
`rand_chacha 0.9.0`, `utf-8 0.7.6`, `version_check 0.9.5`,
`wasip2 1.0.4`, `wit-bindgen 0.57.1`, `zerocopy 0.8.66`,
`zerocopy-derive 0.8.66`, `rand 0.8.8`/`0.9.5`, `rand_core 0.6.4`/`0.9.5`,
`getrandom 0.3.4`, `r-efi 5.3.0`.

**Wheel** — `pyo3`, `pyo3-build-config`, `pyo3-ffi`, `pyo3-macros`,
`pyo3-macros-backend` `0.29.3 -> 0.30.1`; the four `phf` crates
`0.11.3 -> 0.14.0`; added `fastrand 2.5.0` and resolver-only
`serde`/`serde_core`/`serde_derive 1.0.230`; removed `rand 0.8.8`,
`rand_core 0.6.4`.

**Fuzz** — the four `phf` crates `0.11.3 -> 0.14.0`; added
`fastrand 2.5.0` and resolver-only `serde`/`serde_core`/`serde_derive
1.0.230`; removed `rand 0.8.8`, `rand_core 0.6.4`.

**`release/fixtures/plan-286-advanced`** — `rcgen 0.13.2 -> 0.14.12`,
`pem 3.0.6 -> 4.0.0`, `yasna 0.5.2 -> 0.6.0`, `base64 0.22.1 -> 0.23.1`,
plus the `x509-parser` chain. The fixture compiles and links against the
published `eggserve-server 0.3.0` it pins.

## 5. Commands actually run

All run on 2026-12-09 on Linux x86_64 (cargo 1.99.1, rustc 1.89.0,
Python 3.14.10 / 3.14.3t / 3.11.18, maturin present).

| Command | Outcome |
|---|---|
| `cargo update -p tokio-tungstenite` / `-p phf` / `-p rcgen` | resolved the four upgrades |
| `cargo metadata --locked` (root, wheel, fuzz) | all three resolve |
| `cargo +1.89 check --workspace --all-targets` (default, `http2,tls`, `http3,tls`) | exit 0 each |
| `cargo clippy --manifest-path crates/eggserve-python/Cargo.toml --lib -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo test -p eggserve-static` | 373 + 4 + 7 pass |
| `cargo test -p eggserve-core --test tunnel_upgrade` | 9 pass |
| `cargo test -p eggnet-tls` | 13 pass |
| `cargo test -p eggserve-server --test downstream_embedding` | 14 pass |
| core TLS suites (`tls_identity`, `tls_service_parity`, `request_body_tls`, `trusted_proxy`, `listener_ownership`, `production_controls`) | 93 pass |
| `cargo test -p eggserve-core --features http2,tls --test http2_runtime` | 5 pass |
| `cargo test -p eggserve-core --features http3,tls --test http3_runtime` | 16 pass |
| `cargo test -p eggserve-core --test app_server_consumer --test alt_svc_advertisement` | 12 + 9 pass |
| `bash scripts/test-python-wheel.sh` | `Ran 885 tests`, `OK (skipped=8)` |
| `maturin build` for `cp311-abi3` and `cp314-cp314t` | both build at `0.5.2` |
| `python3 scripts/check-python-release-metadata.py` | `Release preflight passed (version: 0.5.2)` |
| `bash scripts/check-supply-chain.sh` | `advisories ok, bans ok, licenses ok, sources ok` |
| `python3 scripts/check-advisory-floors.py` | `ok` for root, Python, fuzz |
| `python3 scripts/check-crate-topology.py` | pass |
| `cargo tree -p eggserve-core -e normal` | zero `tungstenite` matches |
| `cargo tree -e no-dev -p eggserve-bin --features tls` | zero `aws-lc`/`openssl`/`native-tls` matches |
| `PYTHON=python3.14 ./scripts/verify.sh fast` | exit 0 |
| `PYTHON=python3.14 ./scripts/verify.sh full` | exit 0, including `Layered crates passed local-registry package verification.` |

## 6. Findings

- **Milestone 340's `generic-array` residual is resolved**, not carried: the
  `tungstenite` 0.30 hash path removes it from the root closure. Only
  `matchit 0.8.4` stays parent-constrained by `axum`.
- **Lockfile propagation is part of the owning work package.** `phf` reaches
  the wheel and fuzz closures through `eggserve-static`, so WP-B carries all
  three lockfiles; splitting that would leave a `--locked` build broken
  between commits.
- **`rcgen` grew the dev closure.** The X.509 parsing chain is new, dev-only,
  and license/bans clean. It is a finding under
  `docs/dependency-policy.md`, not a reason to decline the upgrade.
- **`pyo3` 0.30 needed no bridge change.** The GIL-free module definition and
  both ABI families are intact, so the Plans 333/334 tier statement does not
  need re-derivation.
- **The `Development Status :: 3 - Alpha` classifier is unchanged** — it was
  explicitly out of scope for this milestone.

## 7. Non-goals respected

No dependency was added, replaced, or removed by declaration. No public API,
capability, support tier, product version, or release state changed. H3 stays
experimental; the free-threaded family stays Stable. Nothing was published or
tagged.

## 8. Residuals

- The branch is stacked on the Plan 339 branch because both edit
  `plans/registry.md`; it needs a retarget to `main` once PR #12 merges.
- `matchit 0.8.4` (available 0.8.6) remains constrained by the `axum`
  dev-dependency and moves only with an `axum` upgrade.
- `aws-lc-rs` as a production provider remains a policy question
  (`docs/dependency-policy.md`), unchanged by these four upgrades.
