# eggserve

[![CI](https://github.com/eggstack/eggserve/actions/workflows/ci.yml/badge.svg)](https://github.com/eggstack/eggserve/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/eggserve-core.svg)](https://crates.io/crates/eggserve-core)
[![PyPI](https://img.shields.io/pypi/v/eggserve.svg)](https://pypi.org/project/eggserve/)
[![PyPI Downloads](https://static.pepy.tech/personalized-badge/eggserve?period=total&units=INTERNATIONAL_SYSTEM&left_color=BLACK&right_color=GREEN&left_text=downloads)](https://pepy.tech/projects/eggserve)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/eggstack/eggserve/blob/main/LICENSE)

EggServe is a hardened, HTTP-correct static file server, plus a reusable
static-serving library for Python and Rust. It is a secure alternative to
`python -m http.server` with the same mental model and safe defaults.

Safe defaults: loopback bind, path confinement, no symlinks, no dotfiles, no
directory listing. Broader behavior is always an explicit opt-in. See
[security policy](https://github.com/eggstack/eggserve/blob/main/docs/security-policy.md).

## Install

```sh
pip install eggserve          # Python library + CLI (CPython 3.11+)
cargo install --path crates/eggserve-bin   # CLI from source
```

### Python wheel

The published wheel supports CPython 3.11+ with the stable ABI
(`abi3-py311`) and ships an extension-backed `eggserve` CLI entry point.
It does not bundle a second standalone executable.

To build the wheel from source:

```sh
pip install maturin
cd crates/eggserve-python
maturin build --release --interpreter python3.11 -o dist
```

## Quick start

### CLI

```sh
eggserve --directory ./public                              # loopback, static only
eggserve --directory ./public --public --addr 0.0.0.0:8080 # explicit public bind
```

See [CLI reference](https://github.com/eggstack/eggserve/blob/main/docs/cli.md).

### Python

Static files with the familiar `http.server` shape:

```python
from functools import partial
from eggserve.server import SimpleHTTPRequestHandler, ThreadingHTTPServer

handler = partial(SimpleHTTPRequestHandler, directory="public")
with ThreadingHTTPServer(("127.0.0.1", 8000), handler) as server:
    server.serve_forever()
```

A custom handler on the same runtime (bounded, synchronous):

```python
from eggserve.server import BaseHTTPRequestHandler, ThreadingHTTPServer

class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        body = b"ok\n" if self.path == "/health" else b"not found\n"
        status = 200 if self.path == "/health" else 404
        self.send_response(status)
        self.send_header("Content-Type", "text/plain; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

with ThreadingHTTPServer(("127.0.0.1", 8000), Handler) as server:
    server.serve_forever()
```

A handler-only service without the `http.server` facade:

```python
from eggserve import lowlevel

def handler(request):
    if request.path == "/health":
        return lowlevel.Response.text(200, "ok\n")
    return lowlevel.Response.text(404, "not found\n")

server = lowlevel.Server(
    config=lowlevel.RuntimeConfig(bind="127.0.0.1", port=8000),
    handler=handler,
)
server.start()
server.wait_ready()
```

See [Python API](https://github.com/eggstack/eggserve/blob/main/docs/python-api.md) and the
[compatibility contract](https://github.com/eggstack/eggserve/blob/main/docs/python-http-server-compatibility.md) for
intentional `http.server` deviations.

### Rust

Use `eggserve-core` for compatibility, static, or multiprotocol
composition; use `eggserve-server` (+ `eggserve-primitives`) for a direct
H1 application service, optionally with Tower.

```toml
[dependencies]
eggserve-core = "0.5"
tokio = { version = "1", features = ["full"] }
```

Serve a confined static directory:

```rust,no_run
use eggserve_core::server::{RuntimeConfig, Server};

# async fn run() -> Result<(), Box<dyn std::error::Error>> {
let server = Server::builder()
    .runtime(RuntimeConfig::builder()
        .bind("127.0.0.1:8000".parse()?)
        .build()?)
    .static_service("public")?;
let handle = server.start().await?;
handle.ready().await?;
# Ok(())
# }
```

Serve a custom service instead:

```rust,no_run
use eggserve_core::primitives::canonical::{Response, ResponseBody, StatusCode};
use eggserve_core::server::{service_fn, Request, RuntimeConfig, Server, ServiceError};

# async fn run() -> Result<(), Box<dyn std::error::Error>> {
let server = Server::builder()
    .runtime(RuntimeConfig::builder()
        .bind("127.0.0.1:8000".parse()?)
        .build()?)
    .build()?;
let service = service_fn(|request: Request| async move {
    let body = b"ok\n";
    Response::builder()
        .status(StatusCode::OK)
        .body(ResponseBody::Bytes(body.to_vec()))
        .map_err(|e| ServiceError::internal(e.to_string()))
});
let handle = server.start_with_service(service).await?;
handle.ready().await?;
# Ok(())
# }
```

H1 is the supported transport; H2/H3 are opt-in and experimental.
Embedding detail (timeouts, response policy, Tower adapters, downstream
contracts) lives in [deployment](https://github.com/eggstack/eggserve/blob/main/docs/deployment.md),
[timeouts](https://github.com/eggstack/eggserve/blob/main/docs/timeout-reference.md),
[interop](https://github.com/eggstack/eggserve/blob/main/docs/http-interop.md),
[public API boundary](https://github.com/eggstack/eggserve/blob/main/docs/public-api-boundary.md), and
[downstream app servers](https://github.com/eggstack/eggserve/blob/main/docs/downstream-app-server.md).

## Examples

Runnable starting points in [examples/](https://github.com/eggstack/eggserve/tree/main/examples/):

- Python: static facade, custom handler, `lowlevel` service, HTTPS
- Rust: static server, custom service, streaming service, caller-owned stream
- CLI: local static server, explicit public bind, directory listing opt-in

## Documentation

- [CLI reference](https://github.com/eggstack/eggserve/blob/main/docs/cli.md) · [deployment](https://github.com/eggstack/eggserve/blob/main/docs/deployment.md) · [timeouts](https://github.com/eggstack/eggserve/blob/main/docs/timeout-reference.md) · [TLS](https://github.com/eggstack/eggserve/blob/main/docs/tls.md)
- [Python API](https://github.com/eggstack/eggserve/blob/main/docs/python-api.md) · [compatibility contract](https://github.com/eggstack/eggserve/blob/main/docs/python-http-server-compatibility.md)
- [HTTP primitives](https://github.com/eggstack/eggserve/blob/main/docs/http-primitives.md) · [migration guide](https://github.com/eggstack/eggserve/blob/main/docs/migration-guide.md)
- [Threat model](https://github.com/eggstack/eggserve/blob/main/docs/threat-model.md) · [non-goals](https://github.com/eggstack/eggserve/blob/main/docs/non-goals.md)
- [Architecture overview](https://github.com/eggstack/eggserve/blob/main/architecture/overview.md)
