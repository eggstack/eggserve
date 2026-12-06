# Python Facade Milestone 337 — Closure Status

Status: closed

Source implementation plan:

- `plans/implementation/python-facade/337-residual-free-threading-robustness.md`

Source subsystem roadmap:

- `plans/subsystems/python-facade-roadmap.md` (Milestone 337)

Executed 2026-12-06 on branch `feat/auto-20261128-fb4f0bec`. Implemented and
closed in commit `15773ea`
("Plan 337: close the residual free-threading robustness findings").

## 1. Outcome

The five residual findings that sit outside Milestone 331's state machines
are closed. A closed event loop can no longer strand an async dispatch
permit or leak an un-awaited coroutine. `ServerProcess` has a defined
outcome for a double start, for a stop, and for a `wait()` after a stop.
`Tunnel.recv` clears its in-flight flag on every exit path, including an
unwind. The `Response.body()` file-clone rule is documented rather than
guessed at. Two documentation sentences that promised more than the code
kept now match the runtime.

No public API was removed, no dependency was added, no `unsafe` was
introduced, and the support tier is unchanged at **Beta**. Milestone 332
owns the only Beta→Stable decision.

## 2. Commits

| Commit | Content |
|---|---|
| `d626984` | Plan 337 plan set and registry/roadmap records (planning phase) |
| `15773ea` | Plan 337: the residual robustness findings |

## 3. Requirement-to-evidence matrix

| Plan requirement | Evidence | Result |
|---|---|---|
| WP-A `ServerProcess`: one child, deterministic stop/wait | `subprocess.py`: private `threading.Lock`, cached `_returncode`, `_stop_started` flag; `start()` raises the existing `RuntimeError("server is already running")` for a second start while the child is live and permits a restart after completion; `stop()` is idempotent and sends at most one terminate per child; `wait()` returns the cached exit status after a stop and on repeated calls; blocking waits happen outside the lock | pass |
| WP-B closed-loop async permits | `lowlevel.py`: `_PermitTransfer`; ownership transfers only after `loop.create_task` succeeds, so a bridge that cannot start returns the permit; the shim closes the coroutine and raises a typed `RuntimeError("event loop is closed; the async handler could not be dispatched")` | pass |
| WP-C user-iterable contract | `docs/python-api.md` and `docs/python-http-server-compatibility.md` state the single-consumer rule for plain iterables; `test_user_iterable_contract.py` asserts the actual outcome (the payload is split, never duplicated, never dropped) | pass |
| WP-D native robustness | `tunnel_bridge.rs`: `RecvInFlightGuard` claims the flag by compare-exchange and resets it on drop; `response_bridge.rs`: the `FileFull`/`FileRange` shared-offset rule is documented; the poisoned-slot outcome is covered by the `RequestBodyLease` tests in Milestone 331's `body_bridge.rs` | pass |
| WP-E documentation truth | `server.py`: `extensions_map` is read from the configuration snapshot; `SimpleHTTPRequestHandler` and `ThreadingHTTPServer` docstrings state the capture and the native-admission rules; `docs/python-http-server-compatibility.md` matches | pass |

## 4. Failing-before / passing-after

Each new test was run against the previous implementation with the test in
place, so every assertion below is a real observed failure, not a
constructed one.

```
# WP-A, against the previous ServerProcess
FAIL: test_double_start_raises_and_creates_exactly_one_child
AssertionError: 2 != 1
ERROR: test_wait_is_idempotent
RuntimeError: server is not running
Ran 7 tests ... FAILED (failures=1, errors=3)

# WP-B, against the previous async shim
FAIL: test_closed_loop_dispatch_raises_a_typed_error
AssertionError: 'event loop is closed' not found in 'Event loop is closed'
FAIL: test_bridge_that_cannot_start_releases_the_permit
AssertionError: True is not false          # the stranded permit
Ran 3 tests ... FAILED (failures=2)

# WP-E, against the previous guess_type
FAIL: test_extensions_map_is_captured_at_configuration
AssertionError: 'application/x-mutated' != 'application/x-map'
Ran 1 test ... FAILED (failures=1)
```

After the change, the staged tree of this commit passes the full Python
suite on both wheel families, each against a wheel built from that same
tree:

```
Ran 885 tests in 121.899s
OK (skipped=8)                      # GIL cp311-abi3 lane
Ran 885 tests in 123.891s
OK                                   # free-threaded cp314t lane
```

## 5. Design decisions worth recording

- **The permit transfer is recorded by the bridge, not by the dispatch.**
  The dispatch used to set a local flag before calling the bridge, so a
  bridge that failed to start left the flag set and the permit stranded.
  The bridge now marks the transfer only after `create_task` returns, so
  the failure path releases the permit.
- **`Response.body()` is documented, not resealed.** `File::try_clone`
  duplicates the OS handle but the clones share one open file
  description and therefore one offset. Returning independent handles
  would have changed the public response shape, which the plan forbids,
  so the rule is documented: serialize file-body reads externally.
- **A plain user iterable gets no guard.** The plan explicitly allows the
  documentation-plus-test deliverable when a guard would require
  intercepting arbitrary Python objects. The test asserts the documented
  outcome rather than a typed error that does not exist.
- **`extensions_map` is snapshotted, not documented as a live read.** The
  class docstring already promised capture for the other policies, so
  matching the code to the promise was the smaller and more honest
  change. It also removes a per-request class-dict read.

## 6. Gate log

Run on 2026-12-06. "Export" means the committed tree was extracted with
`git archive` to a temporary directory and an empty `[workspace]` table was
appended to a **copy** of the excluded crate's manifest.

| Command | Result |
|---|---|
| `cargo check --manifest-path crates/eggserve-python/Cargo.toml --locked` (export) | pass |
| `cargo clippy --manifest-path crates/eggserve-python/Cargo.toml --lib -- -D warnings` (export) | pass |
| `cargo test --manifest-path crates/eggserve-python/Cargo.toml --lib` (export, host embed link flags) | 9 passed, 0 failed |
| `rustfmt --edition 2021 --check` on the four touched Rust files | pass |
| GIL lane full suite against this commit's own wheel | 885 tests, OK (skipped=8) |
| free-threaded 3.14t lane full suite against this commit's own wheel | 885 tests, OK |

## 7. Deviations

1. **`test_server_process_lifecycle.py` uses a fake child process.** The
   test asserts the lifecycle contract -- one child, one terminate, a
   cached exit status -- without spawning real subprocesses, so the
   assertions are deterministic and do not depend on process scheduling.
2. **One docstring lost its double-backtick markup and was restored.**
   The `ServerProcess` class docstring was rewritten without the
   surrounding `` `` `` markup the rest of the module uses; the markup was
   restored so the diff stays limited to the content change.
3. **The `docs/python-api.md` and `docs/python-http-server-compatibility.md`
   edits span two milestones.** The `extensions_map` capture note, the
   plain-iterable rule, and the `ThreadingHTTPServer` native-admission
   bullet belong to this milestone and are committed in `15773ea`; the
   `BodySource` rule, the facade-lifecycle paragraph, the `track()`
   affinity, and the runtime-envelope paragraph belong to Milestone 331
   and are committed in `03d9e99`.

## 8. Deferred evidence

The per-target contention evidence and the Beta→Stable decision belong to
**Milestone 332**. This milestone closes findings; it does not promote.

## 9. Not done

No publication, no version bump, no tag, no merge, and no change to the
support tier.
