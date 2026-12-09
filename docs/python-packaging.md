# Python Packaging

eggserve is distributed as a Python wheel containing a PyO3 extension and the
Python façade. The `eggserve` and `python -m eggserve` entry points call the
extension-linked Rust CLI; the wheel does not contain a second standalone
server executable.

## Architecture

```
crates/eggserve-python/
├── Cargo.toml              # depends on eggserve-core + pyo3 (version mirrors eggserve-server; [profile.dist] mirrors workspace)
├── pyproject.toml          # maturin build backend (version mirrors eggserve-server)
├── src/lib.rs              # PyO3 native module (_native)
├── python/eggserve/
│   ├── __init__.py         # exports version, six facade classes, serve_directory (re-export)
│   ├── __main__.py         # python -m eggserve entrypoint
│   ├── _bin.py             # invokes the extension-backed CLI entry point
│   ├── server.py           # six-class compatibility facade (plus subprocess compat re-exports)
│   ├── lowlevel.py         # handler/runtime embedding surface (RuntimeConfig._native_kwargs)
│   ├── subprocess.py       # canonical subprocess/CLI convenience owner
│   └── test_server.py      # Python API tests (see tests/ for the full suite)
├── packaging-tests/        # standalone installed-wheel validation
│   ├── run_all.sh          # fresh venv + install + run all smoke tests
│   ├── test_imports.py     # import validation, version, native extension
│   ├── test_server_smoke.py # server lifecycle, callback, HEAD, range
│   ├── test_body_smoke.py  # request body support validation
│   ├── test_lifecycle_smoke.py # process lifecycle validation
│   └── test_cli_smoke.py   # CLI help, native entry point
└── README.md            # byte-identical copy of the repository README (the wheel long_description)
```

### How it works

1. **maturin** builds the Rust lib crate (with PyO3 bindings) and packages it into a platform-specific wheel
2. `pip install eggserve` installs the wheel, which places the native module and Python package in site-packages
3. `python -m eggserve` invokes `_bin.py`, which calls the native `_run_cli` entry point
4. All CLI arguments are forwarded directly to the extension-linked Rust CLI
5. Native primitives (path parsing, resolution, response planning) are available directly via the `_native` PyO3 module without subprocess overhead

### Native CLI entry point

The CLI runs in the Python process through the native extension, sharing the
Rust CLI implementation with the standalone Cargo binary. `ServerProcess` in
`eggserve.subprocess` remains available when an embedding application needs a
separate child process.

## Python API

In addition to CLI usage, eggserve exposes a minimal Python API:

```python
from eggserve.subprocess import ServeConfig, StaticPolicy
from eggserve import serve_directory

# Blocking serve with config
config = ServeConfig(directory="public", port=9000)
serve_directory(config.directory, bind=config.bind, port=config.port)
```

See [docs/python-api.md](python-api.md) for the full API reference.

## Building

### Prerequisites

- Rust toolchain (stable)
- CPython 3.11–3.15 with abi3 stable ABI (GIL-enabled; `>=3.11`); PyPy and
  free-threaded CPython 3.13t/3.15t are not supported
- Free-threaded CPython 3.14t is **Stable** on Linux x86_64 (glibc), macOS
  arm64, and Windows x86_64 only (`cp314-cp314t`; Plan 333, promoted by Plan
  332)
- maturin: `pip install "maturin>=1.14.1,<2.0"`

### Build a wheel

Build the extension-backed wheel directly; no binary staging step is needed.

```sh
cd crates/eggserve-python
maturin build --profile dist --interpreter python3.11 -o dist
```

This produces a platform-specific wheel in `target/wheels/`.

Free-threaded 3.14t wheels use the same command with a free-threaded
interpreter; never pass a GIL interpreter:

```sh
maturin build --profile dist --interpreter python3.14t -o dist
```

### Build for development

```sh
maturin develop
```

This installs the package in the current virtualenv in development mode.

## Platform support

The wheel is platform-specific because it contains a native extension. The
canonical target authority is `release/wheel-matrix.toml`; release builds
cover all 10 required targets:

| Platform family | Wheel target |
|---|---|
| Linux x86_64 (glibc) | `manylinux_2_17_x86_64` |
| Linux aarch64 (glibc) | `manylinux_2_17_aarch64` |
| Linux armv7 (glibc) | `manylinux_2_17_armv7l` |
| Linux x86_64 (musl) | `musllinux_1_2_x86_64` |
| Linux aarch64 (musl) | `musllinux_1_2_aarch64` |
| Linux armv7 (musl) | `musllinux_1_2_armv7l` |
| macOS x86_64 | `macosx_11_0_x86_64` |
| macOS arm64 | `macosx_11_0_arm64` |
| Windows x86_64 | `win_amd64` |
| Windows arm64 | `win_arm64` |

Each GIL wheel is an abi3 wheel (`cp311-abi3`), compatible with GIL-enabled
CPython 3.11–3.15. One wheel per platform serves all supported CPython minor
versions; the release proves the same wheel bytes on every minor
(build-once/test-many ABI proof). The free-threaded family adds one
`cp314-cp314t` wheel for CPython 3.14t on Linux x86_64 (glibc), macOS arm64,
and Windows x86_64 (**Stable**; Plans 333–334, promoted by Plan 332). It is a separate ABI and is not
covered by the abi3 proof: each target is built and smoked with its own
3.14t interpreter. ARM/Windows-ARM64 artifacts execute natively or under
matching QEMU userspaces (see `docs/release-process.md`).
manylinux i686, musllinux i686, and Windows x86 (`win32`) are declared
candidates only — not supported until build, binary-install, and smoke
evidence exist with no dependency-policy exception.

Routine CI builds and tests the Linux x86_64 wheel. Full matrix builds and
cross-platform qualification happen at release time via the release workflow.
The wheel smoke suite runs outside the checkout with `PYTHONPATH` unset and
requires the installed extension-backed CLI entry point.

`scripts/test-python-wheel.sh` supports two modes: `MODE=full` (default;
build, smoke, and the full test suite on the primary CI interpreter) and
`MODE=abi-smoke` (lighter lane for cross-interpreter proof: import, CLI
help, release smoke, and `scripts/abi_smoke.py` only). `WHEEL_PATH` reuses
an already-built wheel so the same bytes install across interpreter lanes.

## Versioning

The PyPI version is `eggserve-server`'s version. Its
`crates/eggserve-server/Cargo.toml` `[package] version` is the single
wheel-version authority (Plan 339), so one number names the product line on
crates.io and PyPI:

1. `crates/eggserve-server/Cargo.toml` (`version = "X.Y.Z"`) — the authority
2. `crates/eggserve-python/Cargo.toml` (`version = "X.Y.Z"`) — the extension crate
3. `pyproject.toml` (`version = "X.Y.Z"`) — Python distribution metadata
4. `python/eggserve/__init__.py` — derives from installed distribution
   metadata via `importlib.metadata.version("eggserve")`, so it cannot drift
   independently after installation; its only literal is the `"0.0.0"`
   import-time fallback for an absent distribution

The root `[workspace.package] version` is **not** a packaging surface: only
`eggnet-tls` inherits it, so it carries the TLS leaf's line.
`eggserve-primitives`, `eggserve-bin`, and `eggnet-tls` version independently by
design; the wheel follows the product crate, never the workspace table. Before
Plan 339 the gate compared against that table, which pinned the wheel to the
TLS substrate.

The excluded Maturin crate also mirrors the workspace `[profile.dist]`
(`inherits`, `opt-level`, `lto`, `codegen-units`, `strip`); the two profiles
must remain exactly equal.

A preflight check script (`scripts/check-python-release-metadata.py`) requires
the Python crate and `pyproject.toml` to equal `eggserve-server`'s version,
rejects a hard-coded `__version__` in the façade, and validates the
distribution profiles. Its `--print-version` prints that authority, which is
how the release workflow records the expected version, so the gate and the
workflow cannot disagree. The script uses only the Python standard library and
runs as the first step of the release workflow; it also runs in routine CI and
at the top of `scripts/test-python-wheel.sh` so drift fails before expensive
wheel builds.

## Entry points

| Command | What runs |
|---------|-----------|
| `eggserve` (from wheel) | `_bin.py` → native `_run_cli` |
| `python -m eggserve` | `_bin.py` → native `_run_cli` |
| `pipx run eggserve` | Installed wheel console script |

## Dependencies

The Python package has **no Python dependencies**. The only requirement is the platform-specific wheel containing the Rust extension.

The native extension depends on: `eggserve-core`, `eggserve-bin`, `tokio`, and `rustls` — all compiled into the wheel. HTTP serving, body handling, and filesystem confinement are provided by `eggserve-core`.

## Packaging Smoke Tests

Standalone tests in `packaging-tests/` validate the wheel works independently of the source checkout. These tests:

- Run from a temporary directory (not the source tree)
- Use `PYTHONPATH` unset to prevent source-tree contamination
- Validate all public imports, version metadata, native extension loading
- Exercise server lifecycle, callback handlers, HEAD/range responses
- Test HTTP client against a local server
- Verify CLI help output and the installed extension-backed entry point

### Running packaging smoke tests

```sh
cd crates/eggserve-python
maturin build --profile dist --interpreter python3.11 -o dist
cd packaging-tests
bash run_all.sh ../dist/*.whl python3.11
```

### What the tests validate

| Test file | What it checks |
|-----------|---------------|
| `test_imports.py` | All `__all__` names importable, version valid, native extension loads, no source-tree shadowing |
| `test_server_smoke.py` | Server start/stop, ephemeral port, context manager, callback handler, static fallback, HEAD, range (206), public-bind guard |
| `test_cli_smoke.py` | `python -m eggserve --help` exits 0, installed console script, native entry point, version consistency |
