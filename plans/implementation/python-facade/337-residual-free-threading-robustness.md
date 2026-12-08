# Python Facade Milestone 337 — Residual free-threading robustness

Status: ready for handoff (hard dependency: Milestone 330; soft dependency:
Milestone 331)

Repository baseline: merged `main` `e6843eb` (PR #9), free-threaded family
**Beta**. Milestone 331 owns the highest-severity one-shot and lifecycle state
machines; this milestone closes the residuals the 2026-12-06 post-merge audit
found outside 331's work packages.

Source roadmap:

- `plans/subsystems/python-facade-roadmap.md#7` (milestones)

Long-term requirements:

- `plans/000-long-term-specification.md#2`
- `plans/001-terminology-and-domain-model.md` (`Response`, `Tunnel`)
- `plans/002-long-term-roadmap.md` (phase 4)

Applicable ADRs: none.

Primary class: invariant (no silent wrong result; concurrent misuse either
works or raises a typed error).

## 1. Objective

Close the concurrency and lifecycle gaps that are real under 3.14t but are not
the BodySource state machine, the facade `_native` state machine, or the
`AsyncServer.track()` affinity rule owned by Milestone 331:

1. `ServerProcess` start/stop/wait check-then-act.
2. Closed-loop callbacks that strand `max_async_tasks` permits.
3. The undocumented single-consumer rule for plain user iterables passed to
   `Response.stream`.
4. Three native robustness gaps: the tunnel `recv` in-flight flag, the
   poisoned-mutex restore, and `Response.body()` file clones.
5. Two documentation mismatches: the "Threading" server's actual concurrency
   and the live `extensions_map` read.

No tier change, no new platform, no public API removal, no new dependency.

## 2. Why this milestone is ready

- Every finding has a concrete file/line and an interleaving recorded in the
  2026-12-06 audit.
- None requires a public API change if the preferred shapes are followed
  (private lock, private state, documentation plus a regression test).
- Milestone 331 defines the shared one-shot helper and the facade lifecycle
  state machine; this milestone consumes those shapes rather than inventing a
  second one.

## 3. Current implementation evidence

### 3.1 `ServerProcess` is check-then-act

`crates/eggserve-python/python/eggserve/subprocess.py:252-259` (`start`),
`:271-281` (`stop`), `:283-288` (`wait`). There is no lock. Two concurrent
`start()` calls can both see `self._process is None` and orphan one child;
`stop()` racing `wait()` can double-signal or raise "server is not running"
for a process that was running. Blast radius is one instance; the module has
no global mutable handle.

### 3.2 A closed start loop strands async permits

`lowlevel.py:858-875` calls `asyncio.run_coroutine_threadsafe(..., loop)`
and only catches `concurrent.futures.TimeoutError`. If the loop is closed,
`RuntimeError` escapes synchronously; the producer task's done-callback
(`:999-1008`) may never run, so the transferred `max_async_tasks` permit is
never released. `shutdown()` itself requires the start loop
(`:809-818`) and then cannot run.

### 3.3 Plain user iterables have no single-consumer guard

`server.py:641-644` passes the handler's return value through unchanged. Two
concurrent requests sharing one generator/list iterator cause two producer
threads to advance it concurrently with no typed error. The native one-shot
types do raise (`RequestBodyConsumedError`, `Already borrowed`,
`concurrent Tunnel.recv is not supported`), but a plain user iterable does
not. `docs/python-api.md` and `docs/python-http-server-compatibility.md`
state the native rule and separately say handler/iterable safety is the
caller's responsibility; the "response bodies stay one-shot" sentence reads
as a guarantee for user iterables too.

### 3.4 Tunnel `recv` flag is not panic-safe

`tunnel_bridge.rs:286-335`: `recv_in_flight` is set with
`compare_exchange`, then reset with a plain `store(false)` after the
closure. A panic inside the detached wait unwinds past the store and leaves
the flag `true` forever, so every later `recv` raises "concurrent
Tunnel.recv is not supported". No reachable panic was demonstrated; this is
robustness.

### 3.5 Poisoned-mutex restore drops the body

`body_bridge.rs:488-560` and `lib.rs:296-320` restore with
`if let Ok(mut guard) = self.inner.lock()`. On a poisoned lock the owned
body is dropped and the slot stays `None`/`Empty`; the next caller sees
`Consumed` or empty with no signal that poisoning, not consumption, lost the
state. The guards are short and hold no panicking code, so this is nearly
unreachable; the fix is to make the failure mode explicit.

### 3.6 `Response.body()` clones share the OS file offset

`response_bridge.rs:230-270` borrows and `File::try_clone()`s
`FileFull`/`FileRange`. `try_clone` dups the descriptor, so the open-file
description and its offset are shared; two threads calling `read_all` on
clones can tear the stream. The type documents itself as `Send`-only and not
a cross-thread sharing contract (`response_bridge.rs:27-34`), so this is
user-error territory, but the failure is silent bytes rather than a typed
error.

### 3.7 `extensions_map` is read live

`server.py:785-802`: `_static_response` snapshots most static config, but
`guess_type` reads `self.extensions_map` (a class attribute) live. The
class docstring says later class-attribute mutation "does not affect serving".
Only the requested suffix reflects the mutation; under 3.14t the concurrent
class-dict read is also a data race.

### 3.8 "Threading" servers create no Python threads

`server.py:703+` and `:738+` only set `max_workers`; concurrency is the
native `max_python_callbacks`/`max_connections` admission. Handlers run on
Rust worker threads. The docs describe bounded callback concurrency, which is
accurate, but a reader coming from `http.server.ThreadingHTTPServer` may
assume daemon threads, `threading.current_thread`, and join cleanup. No
Python thread bookkeeping exists to audit.

## 4. Invariants that must not regress

- Milestone 331's one-shot helper, `BodySource` state machine, facade
  `_native` state machine, and `track()` affinity rule are not redesigned
  here.
- Native one-shot types keep their typed errors; no fallback to empty bytes.
- `max_python_callbacks`, stream-producer admission, and the 16-chunk bridge
  are unchanged.
- No public API removal; a required public change is a stop condition.
- No `unsafe`; no new dependency; both wheel families behave identically.
- No tier statement changes (Milestone 332).

## 5. Scope

### In scope

- `subprocess.py` instance lifecycle.
- The async shim's closed-loop path and permit accounting.
- The user-iterable contract (guard or documented rule plus a regression test).
- Tunnel `recv` flag, poisoned-mutex restore, `Response.body()` clone
  offset.
- `extensions_map` read and the "Threading" documentation.

### Explicitly out of scope

- BodySource/read_chunk/trailers state machines (Milestone 331).
- Facade close/serve and `track()` (Milestone 331).
- GIL-shaped test counters (Milestone 331).
- Runtime worker-count changes (a separate decision; 331 measures only).
- Tier promotion, provenance, release tooling (332/335).

## 6. Required production changes

### Crates and ownership

`crates/eggserve-python` only; no workspace crate changes.

### Config and policy

None. The private lock/state additions do not change any configuration field.

### Protocol and compatibility

No wire change. New error messages must use existing stable codes where one
exists; a new private condition may add one documented code.

### Runtime and concurrency

- `ServerProcess`: one private lock or state enum around
  `start`/`stop`/`wait`; exactly one child per instance.
- Async shim: catch `RuntimeError` from a closed loop, release the permit if
  it was transferred, and raise a typed error that names the closed loop.
- User iterable: prefer a documented single-consumer rule plus a regression
  test; add a guard only if it can be done without changing the public shape.
- Tunnel `recv`: replace the manual store with a drop guard so every exit
  path resets the flag.
- Poisoned restore: record a poisoned slot explicitly or fail closed with a
  typed error; never silently drop the body.
- `Response.body()`: either document the offset-sharing rule precisely or
  return an independent handle; choose the non-public-change option first.

### Frontend or operator surface (CLI / Python)

No CLI change. Docstrings and stubs state the lifecycle and single-consumer
rules.

### Security and confinement

No change. Fail-closed behavior only; no new path or body exposure.

## 7. Ordered work packages

### Work package A — `ServerProcess` lifecycle

Intent: one child, deterministic stop/wait.

Required changes:

- Serialize `start`/`stop`/`wait` and define the double-start outcome
  (second call raises or returns the same process; pick one and document it).
- Make `stop` idempotent and `wait` after `stop` return the exit status
  rather than "not running".

Acceptance evidence: a two-thread start test creates exactly one child; a
stop/wait race test has no double signal and no misleading error.

### Work package B — Closed-loop async permits

Intent: no leaked permit and no uncaught `RuntimeError`.

Required changes:

- Handle the closed-loop `RuntimeError` in the shim, release any transferred
  permit, and surface a typed error.
- Ensure the producer done-callback still runs or the permit is released by
  the failure path.

Acceptance evidence: a test closes the loop with an in-flight request and
asserts a typed error plus a permit count return to zero.

### Work package C — User-iterable contract

Intent: no silent corruption and no overbroad doc claim.

Required changes:

- State the single-consumer rule for user iterables explicitly in
  `docs/python-api.md` and `docs/python-http-server-compatibility.md`.
- Add a regression test that sharing one iterable across two concurrent
  `Response.stream` requests is caller error (assert the documented outcome;
  do not promise a typed error if none is added).
- If a cheap guard is possible (for example a private in-flight marker), add
  it; otherwise the documentation plus test is the deliverable.

Acceptance evidence: the docs no longer read as a guarantee; the test records
the actual behavior.

### Work package D — Native robustness

Intent: every exit path resets state; no silent loss.

Required changes:

- Tunnel `recv`: a drop guard resets `recv_in_flight` on success, error, and
  unwind.
- Poisoned restore: use `PoisonError::into_inner` only if the body state is
  provably consistent; otherwise fail closed with a typed error and never
  drop the body silently.
- `Response.body()`: document the shared-offset rule or return an independent
  handle; prefer documentation if the handle change would alter the public
  shape.

Acceptance evidence: a simulated panic through the `recv` wait leaves the
flag false; a poisoned-slot unit test asserts the documented outcome; the
clone-offset behavior is documented or sealed.

### Work package E — Documentation truth

Intent: the class docstrings match the runtime.

Required changes:

- `extensions_map`: either snapshot it at configuration or change the
  docstring to say the requested suffix is read live.
- `ThreadingHTTP(S)Server`: state that concurrency is native callback
  admission, not Python threads; name the consequences (`current_thread`,
  thread-local cleanup, daemon semantics).
- Stubs: add the lifecycle/single-consumer notes where the type is declared.

Acceptance evidence: a doc grep shows no "does not affect serving" claim next
to a live read; the stub notes exist.

## 8. Failure, cancellation, restart, and contention semantics

- A closed loop is an expected lifecycle failure, not a crash: typed error,
  permit released, no uncaught thread exception.
- A double `start` never leaves an untracked child.
- A panic in a detached wait never bricks the object.
- A poisoned lock never silently converts "state unknown" into "consumed".

## 9. Compatibility and migration

- No public API removal. Additive private state only.
- Sequential behavior is unchanged.
- Both wheel families keep identical semantics.
- If a correct fix needs a public API change, stop and report (Section 14).

## 10. Required tests

### Focused unit tests

- `ServerProcess` double start and stop/wait races.
- Closed-loop in-flight request: typed error and permit return.
- Shared user iterable across two `Response.stream` requests.
- Tunnel `recv` panic/exit-path flag reset.
- Poisoned-slot outcome.
- `Response.body()` clone behavior (documented or sealed).

### Integration tests

- Full Python suite on the GIL and free-threaded lanes.
- `ThreadingHTTP(S)Server` under `max_workers>1` with a shared handler
  counter protected by the test's own lock.

### Restart and recovery tests

- `ServerProcess` restart after stop; no orphan.

### Security and negative tests

- No silent empty/torn success on any path; errors are stable and do not leak
  payloads.

### Migration and compatibility tests

- Both wheel families pass; free-threaded-only tests skip on the GIL lane.

## 11. Required verification commands

```bash
cargo fmt --all -- --check
cargo clippy --manifest-path crates/eggserve-python/Cargo.toml --lib -- -D warnings
cargo check --manifest-path crates/eggserve-python/Cargo.toml --locked
PYTHON=python3.14 bash scripts/test-python-wheel.sh
PYTHON=python3.14t bash scripts/test-python-wheel.sh
./scripts/verify.sh fast
```

Run the focused test files first on the interpreter that owns the failure.

## 12. Documentation updates

- `docs/python-api.md`: user-iterable rule, closed-loop behavior,
  `Response.body()` clone rule, `ServerProcess` lifecycle.
- `docs/python-http-server-compatibility.md`: Threading-server concurrency.
- `lowlevel.py`/`server.py`/`subprocess.py` docstrings and stubs.

## 13. Acceptance criteria

1. `ServerProcess` creates at most one child and stop/wait is deterministic.
2. A closed loop produces a typed error and releases every transferred permit.
3. The user-iterable single-consumer rule is documented and tested; no doc
   sentence overpromises.
4. Tunnel `recv` resets its flag on every exit path.
5. A poisoned slot never silently drops the body.
6. `Response.body()` clone behavior is documented or sealed.
7. `extensions_map` and Threading-server documentation match the code.
8. No public API removal, new dependency, or `unsafe`; both families pass.

## 14. Stop conditions

Stop and report when:

- the only correct fix changes a public API shape;
- the fix requires a runtime worker-shape change;
- a finding turns out to be unreachable by construction (record it, do not
  add dead defensive code);
- the user-iterable guard would require intercepting arbitrary Python
  objects.

## 15. Closure evidence required

- The failing-before/passing-after test for each work package.
- Exact command outcomes on both interpreters.
- A list of any finding left documented-only, with rationale.
- Residual findings classified by severity.

## 16. Handoff notes

- Do not duplicate Milestone 331's state machines; read 331 before editing
  `lib.rs`, `body_bridge.rs`, `server.py`, or `lowlevel.py`.
- Prefer a private lock plus documented outcome over a new public API.
- The tunnel `recv` guard landed in 330; this milestone only makes its reset
  panic-safe.
- Keep the 2-worker runtime note (B86) untouched; 331 measures it.
