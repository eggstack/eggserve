# Python Facade Milestone 331 — Closure Status

Status: closed

Source implementation plan:

- `plans/implementation/python-facade/331-free-threading-concurrency-contract-hardening.md`

Source subsystem roadmap:

- `plans/subsystems/python-facade-roadmap.md` (Milestone 331)

Executed 2026-12-06 on branch `feat/auto-20261128-fb4f0bec` in worktree
`.worktrees/feat-auto-20261128-fb4f0bec`. Baseline `origin/main` `5fdd7da`;
the milestone is implemented in commit `03d9e99`
("Plan 331: make the free-threaded concurrency contracts fail typed").

## 1. Outcome

The five concurrency contracts the 2026-11-16 audit found are closed, and
the one that could return wrong data now fails loudly. `BodySource` has an
explicit `Ready`/`Busy`/`Consumed` interior with a drop-safe restore; a
second concurrent `read_all()`/`read_range()` raises `BodySourceError` with
the new stable code `body_in_use` instead of returning empty bytes. The
request-body bridge moved onto one shared take/restore lease and sets its
incremental-mode flag only after the take succeeds. The compatibility
facade serializes its lifecycle with one private `threading.RLock`, so a
close/start race has one deterministic winner and never resurrects a closed
server or leaks a native runtime. `AsyncServer.track()` is enforced as
loop-thread-only.

No public API, default, dependency, admission budget, or the 2-worker
runtime shape changed. The support tier is unchanged at **Beta**; Milestone
332 owns the only Beta→Stable decision.

## 2. Commits

| Commit | Content |
|---|---|
| `d626984` | Plan 331 amendment and the 335/336/337 plan set (planning phase) |
| `18f4b9e` | Plan 332 work packages A–C: provenance-bound soak evidence |
| `8b21615` | Plan 335: the post-publish free-threaded release lane |
| `03d9e99` | Plan 331: the concurrency contract hardening (this milestone) |
| `15773ea` | Plan 337: the residual robustness findings |

## 3. Requirement-to-evidence matrix

| Plan requirement | Evidence | Result |
|---|---|---|
| WP-A `BodySource` state machine, typed concurrent error | `crates/eggserve-python/src/lib.rs`: `BodySlotState { Ready, Busy, Consumed }`, `BodySlot::acquire`, `BodySlotLease` with a `Drop` restore; `body_slot_error_to_pyerr` maps `Busy` to `BodySourceError(message, "body_in_use")` | pass |
| WP-A sequential re-reads unchanged | `body_slot_sequential_reads_return_same_bytes`; `test_free_threading_contracts._BodySourceTests.test_sequential_read_all_is_stable` | pass |
| WP-B one shared take/restore helper, no pre-take mode mutation | `crates/eggserve-python/src/server/body_bridge.rs`: `RequestBodyLease::take`; `read_chunk`/`trailers` use it; `incremental` is set after the take succeeds | pass |
| WP-B `RequestBodyConsumedError` preserved for a consumed body | `RequestBodySlotError::Consumed` → `crate::RequestBodyConsumedError` | pass |
| WP-C single-consumer regression tests | `test_free_threading_contracts._OneShotSurfaceTests.test_concurrent_read_chunk_is_typed_and_never_duplicates`, `test_concurrent_iterator_pull_is_typed` | pass |
| WP-D facade lifecycle determinism | `server.py`: `_lifecycle_lock`, `server_activate`/`_activate_native`, `_start`, `serve_forever`, `shutdown`, `server_close`; `_serve_events` per call | pass |
| WP-E async bridge affinity | `lowlevel.py`: `AsyncServer.track` raises `RuntimeError` unless called from the loop that started the server | pass |
| WP-F in-handler GIL probe | `test_free_threading_contracts._InterpreterStateTests.test_handler_observes_the_interpreter_gil_state` | pass |
| WP-G runtime envelope measurement | Section 6 below | pass (no deadlock, no starvation) |

## 4. Failing-before / passing-after

The failing-before tree was `git archive HEAD` plus the new test and doc
overlay, without the Rust change. Both lanes failed with the exact
silent-empty-body defect:

```
FAIL: test_concurrent_read_all_never_returns_silent_empty_bytes
AssertionError: b'' != b'\x00\x01...\xff' : a concurrent read returned wrong bytes
Ran 873 tests in 122.266s
FAILED (failures=1, skipped=8)      # macOS 3.14.2 (GIL)
Ran 873 tests in 127.826s
FAILED (failures=1)                 # macOS 3.14.5t (free-threaded)
```

After the change, the staged tree of this commit passes on both wheel
families, each against a wheel built from that same tree:

```
Ran 873 tests in 122.098s
OK (skipped=8)                      # GIL cp311-abi3 lane
Ran 873 tests in 124.438s
OK                                   # free-threaded cp314t lane
```

The eight skipped tests are the free-threaded-only assertions, which skip
on the GIL lane by design; the two lanes are otherwise identical.

## 5. Contracts documented but unchanged

- **`BodySource` metadata during a read.** `kind` reports `"busy"` and
  `length`/`range` report `None` while a detached read owns the body. This
  is a nonblocking state report, not a change to the read contract, and it
  is documented in `docs/python-api.md`.
- **PyO3's `BodyChunkIterator` borrow check.** The concurrent-pull failure
  is PyO3's own non-frozen borrow `RuntimeError`. Per the plan's handoff
  note, it is deliberately not "fixed" by freezing the class with a
  hand-rolled lock.
- **`Tunnel.recv` contention.** Milestone 330 already owns the guard; this
  milestone asserts it and does not re-implement it.
- **Shutdown cannot kill Python code.** Unchanged; the existing limitation
  still holds and is still documented.

## 6. Runtime envelope (work package G)

Measured, not assumed. The harness drove mixed body uploads and streamed
responses against a live server with `max_python_callbacks=8`, at 1, 2, 4,
8, 16, and 32 concurrent clients, 40 requests each, on both wheel
families.

| Clients | 3.14t completed | 3.14t overload (503) | 3.14t errors | GIL completed | GIL overload | GIL errors |
|---|---|---|---|---|---|---|
| 1 | 40 | 0 | 0 | 40 | 0 | 0 |
| 2 | 80 | 0 | 0 | 80 | 0 | 0 |
| 4 | 160 | 0 | 0 | 160 | 0 | 0 |
| 8 | 320 | 0 | 0 | 320 | 0 | 0 |
| 16 | 444 | 196 | 0 | 591 | 49 | 0 |
| 32 | 763 | 517 | 0 | 925 | 355 | 0 |

Findings:

- The observed peak concurrent callbacks stayed at or below the configured
  limit on both families. The envelope is admission-bounded.
- Past the limit, requests were refused with a deterministic 503 (the
  documented admission refusal), not queued and not hung.
- No measurement showed a stuck handler, a starved producer, a deadlock,
  or a byte mismatch.
- Throughput and latency are recorded in the closure as observations, not
  as a gate. The plan explicitly excludes a CI timing gate.

Because no deadlock or starvation was proven, the plan's stop condition did
not fire and the 2-worker runtime shape is unchanged. The measurement is a
closure record, not a CI timing gate.

## 7. Gate log

Run on 2026-12-06. "Export" means the committed tree was extracted with
`git archive` to a temporary directory and an empty `[workspace]` table was
appended to a **copy** of the excluded crate's manifest; the repository
manifest is unchanged.

| Command | Result |
|---|---|
| `cargo check --manifest-path crates/eggserve-python/Cargo.toml --locked` (export) | pass |
| `cargo clippy --manifest-path crates/eggserve-python/Cargo.toml --lib -- -D warnings` (export) | pass |
| `cargo test --manifest-path crates/eggserve-python/Cargo.toml --lib` (export, host embed link flags) | 9 passed, 0 failed |
| `rustfmt --edition 2021 --check` on the four touched Rust files | pass |
| GIL lane full suite against this commit's own wheel | 873 tests, OK (skipped=8) |
| free-threaded 3.14t lane full suite against this commit's own wheel | 873 tests, OK |
| `git diff --check` | clean |

## 8. Deviations

1. **Nested worktree.** `cargo check/clippy/test --manifest-path
   crates/eggserve-python/Cargo.toml` cannot run from this worktree: Cargo
   resolves the outer checkout and reports "current package believes it's
   in a workspace when it's not". Every Rust gate in this milestone ran
   from an export with an empty `[workspace]` table appended to a copy.
2. **Test linking on macOS.** The crate enables PyO3's `extension-module`
   feature, so a standalone test executable on macOS leaves the CPython
   symbols unresolved. The lib test was therefore linked with the
   installed Python 3.14 embed flags
   (`-C link-arg=-L<LIBDIR> -C link-arg=-lpython3.14 -C link-arg=-Wl,-rpath,<LIBDIR>`).
   This is a host-environment linker invocation, not a repository change,
   and no manifest or source file was modified to accommodate it.
3. **Two assertions were rewritten, not added.** The original
   "exactly one winner" concurrency assertions were over-strict: they
   assumed a specific interleaving that the implementation does not
   promise. They now assert the real contracts -- no silent empty or short
   result, no duplicated payload, and a typed error on the losing side --
   and the exactly-one-winner/typed-loser property is asserted in the Rust
   unit tests where the interleaving is deterministic.
4. **Package-wide `cargo fmt` drift is pre-existing.** `cargo fmt --check`
   over the whole excluded crate reports formatting differences in
   `registration.rs`, `server.rs`, `server/async_handler.rs`,
   `server/errors.rs`, `server/lifecycle.rs`, `server/request_bridge.rs`,
   and `server/static_responder.rs`. The same drift is present in a
   pristine `git archive HEAD` export, so it is not introduced by this
   milestone. The files this milestone touches are rustfmt-clean, and the
   drift is recorded here rather than fixed in passing, because those files
   are outside the milestone's scope. It is a candidate for its own
   formatting-only milestone.
5. **The `docs/python-api.md` and `docs/python-http-server-compatibility.md`
   edits span two milestones.** The `extensions_map` capture note, the
   plain-iterable rule, and the `ThreadingHTTPServer` native-admission
   bullet belong to Plan 337 and are committed in `15773ea`; the
   `BodySource` rule, the facade-lifecycle paragraph, the `track()`
   affinity, and the runtime-envelope paragraph belong to this milestone
   and are committed in `03d9e99`.

## 9. Deferred evidence

The per-target contention evidence and the Beta→Stable decision belong to
**Milestone 332**. This milestone asserts the contracts, not the tier.

## 10. Not done

No publication, no version bump, no tag, no merge, and no change to the
support tier.
