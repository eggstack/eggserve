"""Six-class ``http.server``-shaped compatibility facade (canonical owner).

This module owns the supported ``HTTPServer`` / ``ThreadingHTTPServer`` /
``HTTPSServer`` / ``ThreadingHTTPSServer`` / ``BaseHTTPRequestHandler`` /
``SimpleHTTPRequestHandler`` facade over the Rust-owned runtime. Static
resolution, socket ownership, framing, and streaming remain native
operations.

Subprocess convenience helpers (``ServeConfig``, ``ServerProcess``,
``StaticPolicy``, ``serve_directory``) are canonically owned by
``eggserve.subprocess`` and are only re-exported here for compatibility.
New code should import them from ``eggserve.subprocess`` (or
``eggserve.serve_directory`` for the top-level convenience).

The compatibility classes in this module are a narrow, bounded facade over
the Rust-owned runtime. They are not an ASGI/WSGI server or web framework.
"""

from __future__ import annotations

import ipaddress
import inspect
import io
import html
import mimetypes
import os
import socket
import threading
import time
from http import HTTPStatus
from email.message import Message
from functools import partial

# Compatibility re-exports: canonical owner is eggserve.subprocess.
# Kept near the module boundary so ownership is obvious; this module must
# not become the implementation home for subprocess convenience APIs.
from eggserve.subprocess import (
    ServeConfig,
    ServerProcess,
    StaticPolicy,
    _config_to_argv,
    _parse_bind,
    serve_directory,
)


__all__ = [
    "HTTPServer",
    "ThreadingHTTPServer",
    "HTTPSServer",
    "ThreadingHTTPSServer",
    "BaseHTTPRequestHandler",
    "SimpleHTTPRequestHandler",
]

# The handler-exception recovery path writes this body into a fresh
# ``_BodyWriter`` bounded by ``max_handler_response_bytes``, so the limit must
# always leave room for it.
_MIN_HANDLER_RESPONSE_BYTES = len(b"Internal Server Error")


class _HTTPMessage:
    """Small, immutable-ish, duplicate-preserving request header view."""

    def __init__(self, fields: list[tuple[str, str]]) -> None:
        self._fields = tuple((name, value) for name, value in fields)

    def get(self, name: str, default: str | None = None) -> str | None:
        values = self.get_all(name)
        return values[0] if values else default

    def __getitem__(self, name: str) -> str:
        value = self.get(name)
        if value is None:
            raise KeyError(name)
        return value

    def get_all(self, name: str) -> list[str]:
        lowered = name.lower()
        return [value for key, value in self._fields if key.lower() == lowered]

    def items(self) -> list[tuple[str, str]]:
        return list(self._fields)

    def raw_items(self) -> list[tuple[str, str]]:
        return list(self._fields)

    def keys(self) -> list[str]:
        return [name for name, _ in self._fields]

    def values(self) -> list[str]:
        return [value for _, value in self._fields]

    def _mime_message(self, header: str = "content-type") -> Message:
        message = Message()
        value = self.get(header)
        if value is not None:
            message[header] = value
        return message

    def get_content_type(self) -> str:
        return self._mime_message().get_content_type()

    def get_content_maintype(self) -> str:
        return self._mime_message().get_content_maintype()

    def get_content_subtype(self) -> str:
        return self._mime_message().get_content_subtype()

    def get_content_charset(self) -> str | None:
        return self._mime_message().get_content_charset()

    def get_param(self, param: str, failobj=None, header: str = "content-type"):
        return self._mime_message(header).get_param(param, failobj=failobj)

    def get_params(self, failobj=None, header: str = "content-type"):
        return self._mime_message(header).get_params(failobj=failobj)

    def __contains__(self, name: object) -> bool:
        return isinstance(name, str) and bool(self.get_all(name))

    def __iter__(self):
        return (name for name, _ in self._fields)

    def __len__(self) -> int:
        return len(self._fields)


class _BodyReader(io.RawIOBase):
    def __init__(self, body: object | None) -> None:
        self._body = body
        self._data: bytes | None = None
        self._offset = 0

    def _read_all(self) -> bytes:
        if self._data is None:
            self._data = b"" if self._body is None else bytes(self._body.read())
        return self._data

    def read(self, size: int = -1) -> bytes:
        data = self._read_all()
        if size is None or size < 0:
            result = data[self._offset:]
            self._offset = len(data)
        else:
            result = data[self._offset:self._offset + size]
            self._offset += len(result)
        return result

    def readinto(self, buffer) -> int:
        data = self.read(len(buffer))
        buffer[:len(data)] = data
        return len(data)

    def readline(self, limit: int = -1) -> bytes:
        data = self._read_all()
        end = data.find(b"\n", self._offset)
        stop = len(data) if end < 0 else end + 1
        if limit >= 0:
            stop = min(stop, self._offset + limit)
        result = data[self._offset:stop]
        self._offset = stop
        return result

    def readable(self) -> bool:
        return True

    def __iter__(self):
        return self

    def __next__(self) -> bytes:
        line = self.readline()
        if not line:
            raise StopIteration
        return line


class _BodyWriter(io.RawIOBase):
    def __init__(self, limit: int) -> None:
        self._limit = limit
        self._data = bytearray()

    def write(self, data) -> int:
        value = bytes(data)
        if len(self._data) + len(value) > self._limit:
            raise ValueError("handler response exceeds max_handler_response_bytes")
        self._data.extend(value)
        return len(value)

    def writelines(self, lines) -> None:
        for line in lines:
            self.write(line)

    def flush(self) -> None:
        return None

    def writable(self) -> bool:
        return True

    def bytes(self) -> bytes:
        return bytes(self._data)


class _HandlerResponse:
    def __init__(self, status: int, headers: list[tuple[str, str]], body: bytes) -> None:
        self.status = status
        self.headers = headers
        self.body = body


class BaseHTTPRequestHandler:
    """Bounded ``http.server``-shaped handler over EggServe's Rust runtime."""

    server_version = "eggserve"
    sys_version = ""
    protocol_version = "HTTP/1.1"
    error_message_format = "%(code)d - %(message)s"
    error_content_type = "text/plain; charset=utf-8"
    responses = {status.value: (status.phrase, status.description) for status in HTTPStatus}

    def __init__(self, request, client_address, server) -> None:
        self.request = request
        self.client_address = client_address
        self.server = server
        self.command = request.method
        self.path = request.path + (f"?{request.query}" if request.query else "")
        self.request_version = request.http_version
        self.headers = _HTTPMessage(getattr(request, "header_items", []))
        self.rfile = _BodyReader(request.body)
        self.wfile = _BodyWriter(server.max_handler_response_bytes)
        self.close_connection = False
        self.requestline = f"{self.command} {self.path} {self.request_version}"
        self._response_status: int | None = None
        self._response_headers: list[tuple[str, str]] = []
        self._headers_ended = False
        self._dispatch()

    def _dispatch(self) -> None:
        method = self.command
        if not method.isascii() or not method.replace("_", "A").isalnum():
            self.send_error(501, "Unsupported method")
            return
        callback = getattr(self, f"do_{method}", None)
        if callback is None:
            self.send_error(501, "Unsupported method")
            return
        try:
            result = callback()
            if inspect.isawaitable(result):
                raise TypeError("coroutine handlers are not supported")
            if self._response_status is None and not hasattr(self, "_native_response"):
                raise RuntimeError("handler did not send a response")
        except BaseException as exc:
            # Deliberate contract: every handler exception, including
            # SystemExit and KeyboardInterrupt, converts to a generic 500.
            # Handlers execute on runtime worker threads, so unwinding
            # cannot terminate the process. Only the exception type name is
            # logged; exception text is never logged because it may carry
            # untrusted request data.
            self.log_error("handler failed (%s)", type(exc).__name__)
            self._response_status = 500
            self._response_headers = [("Content-Type", self.error_content_type)]
            self._headers_ended = True
            self.wfile = _BodyWriter(self.server.max_handler_response_bytes)
            self.wfile.write(b"Internal Server Error")

    def send_response(self, code: int, message: str | None = None) -> None:
        self.send_response_only(code, message)
        self.log_request(code, "-")

    def send_response_only(self, code: int, message: str | None = None) -> None:
        if not isinstance(code, int) or not 100 <= code <= 599:
            raise ValueError("status code must be between 100 and 599")
        self._response_status = code

    def send_header(self, keyword: str, value: str) -> None:
        if self._headers_ended:
            raise ValueError("response headers are already ended")
        if keyword.lower() in {"connection", "keep-alive", "upgrade", "transfer-encoding"}:
            raise ValueError(f"runtime-owned header is not permitted: {keyword}")
        if any(c in keyword or c in value for c in ("\x00", "\r", "\n")):
            raise ValueError("header contains prohibited control characters")
        self._response_headers.append((keyword, value))

    def end_headers(self) -> None:
        if self._response_status is None:
            raise ValueError("send_response must precede end_headers")
        self._headers_ended = True

    def flush_headers(self) -> None:
        self.end_headers()

    def send_error(self, code: int, message: str | None = None, explain: str | None = None) -> None:
        try:
            short, long = self.responses[code]
        except (KeyError, TypeError):
            short, long = "???", "???"
        message = short if message is None else str(message)
        explain = long if explain is None else str(explain)
        entity_allowed = code >= 200 and code not in (204, 205, 304)
        body = b""
        if entity_allowed:
            limit = self.server.max_handler_response_bytes
            if len(self.error_message_format) + len(message) + len(explain) > limit:
                raise ValueError("handler error response exceeds max_handler_response_bytes")
            rendered = self.error_message_format % {
                "code": code,
                "message": html.escape(message, quote=False),
                "explain": html.escape(explain, quote=False),
            }
            body = rendered.encode("utf-8", "replace")
            if len(body) > limit:
                raise ValueError("handler error response exceeds max_handler_response_bytes")

        self.log_error("code %d, message %s", code, message)
        self.send_response_only(code, message)
        if entity_allowed:
            self.send_header("Content-Type", self.error_content_type)
            self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        if self.command != "HEAD" and entity_allowed:
            self.wfile.write(body)

    def version_string(self) -> str:
        return self.server_version if not self.sys_version else f"{self.server_version} {self.sys_version}"

    def date_time_string(self, timestamp: float | None = None) -> str:
        from email.utils import formatdate
        return formatdate(timestamp, usegmt=True)

    def log_date_time_string(self) -> str:
        now = time.localtime(time.time())
        return time.strftime("%d/%b/%Y %H:%M:%S", now)

    def address_string(self) -> str:
        return str(self.client_address[0])

    def log_request(self, code="-", size="-") -> None:
        return None

    def log_error(self, format, *args) -> None:
        self.log_message(format, *args)

    def log_message(self, format, *args) -> None:
        return None

    def _result(self) -> _HandlerResponse:
        native_response = getattr(self, "_native_response", None)
        if native_response is not None:
            return native_response
        if self._response_status is None or not self._headers_ended:
            raise RuntimeError("handler returned without a complete response")
        return _HandlerResponse(self._response_status, self._response_headers, self.wfile.bytes())


def _normalize_compat_server_address(server_address):
    """Validate and normalize a stdlib-shaped compatibility address.

    The empty host is the conventional IPv4 wildcard spelling used by
    ``http.server``. It is normalized before entering the native binding
    layer. An explicit constructor address is itself the public-bind
    acknowledgment (Plan 094): non-loopback IP literals, wildcards, and
    hostnames set ``public_intent`` so the native gate does not demand a
    second flag. Loopback literals stay quiet. Other hostnames and
    literals remain untouched so Rust performs the only resolution.
    """
    if not isinstance(server_address, tuple) or len(server_address) != 2:
        raise OSError("server_address must be a (host, port) tuple")
    host, port = server_address
    if not isinstance(host, str) or isinstance(port, bool) or not isinstance(port, int):
        raise OSError("invalid server address")
    if not 0 <= port <= 65535:
        raise OSError("invalid server address")
    if host == "":
        return "0.0.0.0", port, True
    try:
        # Non-loopback (including unspecified) needs public acknowledgment.
        public_intent = not ipaddress.ip_address(host).is_loopback
    except ValueError:
        # Hostname: the constructor already chose a non-literal host, so
        # treat that as explicit network-bind intent. Loopback hostnames
        # still bind loopback; public_intent does not expand the address.
        public_intent = True
    return host, port, public_intent


def _split_native_address(value):
    if value.startswith("["):
        host, port = value[1:].rsplit("]:", 1)
        return host, int(port)
    host, port = value.rsplit(":", 1)
    return host, int(port)


_STATIC_RESERVED_HEADERS = frozenset({
    "connection", "keep-alive", "proxy-authenticate", "proxy-authorization",
    "proxy-connection", "te", "trailer", "transfer-encoding", "upgrade",
    "content-length", "date", "server", "content-type", "content-range",
    "accept-ranges", "etag", "last-modified", "x-content-type-options",
})
_MAX_EXTRA_HEADERS = 32
_MAX_EXTRA_HEADER_BYTES = 8 * 1024


def _validate_static_metadata(default_content_type, extra_response_headers):
    if not isinstance(default_content_type, str):
        raise TypeError("default_content_type must be a string")
    if not default_content_type or any(c in default_content_type for c in ("\x00", "\r", "\n")):
        raise ValueError("default_content_type must be non-empty and contain no CR/LF/NUL")
    if extra_response_headers is None:
        return default_content_type, []
    if isinstance(extra_response_headers, (str, bytes)):
        raise TypeError("extra_response_headers must be a sequence of (name, value) pairs")
    result = []
    try:
        pairs = list(extra_response_headers)
    except TypeError as exc:
        raise TypeError("extra_response_headers must be a sequence of (name, value) pairs") from exc
    if len(pairs) > _MAX_EXTRA_HEADERS:
        raise ValueError(f"extra_response_headers must contain at most {_MAX_EXTRA_HEADERS} pairs")
    total_bytes = 0
    for pair in pairs:
        if not isinstance(pair, (tuple, list)) or len(pair) != 2:
            raise TypeError("extra_response_headers must contain (name, value) pairs")
        name, value = pair
        if not isinstance(name, str) or not isinstance(value, str):
            raise TypeError("extra response header names and values must be strings")
        if not name or any(c in name for c in ("\x00", "\r", "\n")):
            raise ValueError("invalid extra response header name")
        if any(c in value for c in ("\x00", "\r", "\n")):
            raise ValueError("invalid extra response header value")
        if not value.strip():
            raise ValueError("invalid extra response header value")
        if not all(c.isascii() and (c.isalnum() or c in "!#$%&'*+-.^_`|~") for c in name):
            raise ValueError("invalid extra response header name")
        if name.lower() in _STATIC_RESERVED_HEADERS:
            raise ValueError(f"extra response header is runtime-owned: {name}")
        # Canonicalize OWS (SP/HTAB) so validation and wire value agree — mirrors
        # Rust's `HeaderValue::new` trimming in `config::validate_static_metadata`.
        canonical_value = value.strip(" \t")
        total_bytes += len(name.encode()) + len(value.encode())
        if total_bytes > _MAX_EXTRA_HEADER_BYTES:
            raise ValueError(
                f"extra_response_headers must not exceed {_MAX_EXTRA_HEADER_BYTES} bytes"
            )
        result.append((name, canonical_value))
    return default_content_type, result


def _extensions_map_for(handler):
    """Return the extension map that applies to ``handler``.

    While serving, the map is the snapshot taken when the server was
    configured, so a later class-attribute mutation does not change the
    served Content-Type (Plan 337 work package E). ``guess_type`` is also
    part of the public stdlib-shaped surface and is commonly called unbound
    with a class as ``self``; that call has no server configuration, so it
    falls back to the class attribute.
    """
    server = getattr(handler, "server", None)
    static_config = getattr(server, "_static_config", None)
    if isinstance(static_config, dict) and "extensions_map" in static_config:
        return static_config["extensions_map"]
    return getattr(handler, "extensions_map", {})


class HTTPServer:
    """Serial ``http.server.HTTPServer``-compatible facade."""

    def __init__(self, server_address, RequestHandlerClass, bind_and_activate=True,
                 *, max_request_body_bytes=1024 * 1024, max_handler_response_bytes=16 * 1024 * 1024):
        self._init_compat(server_address, RequestHandlerClass, bind_and_activate,
                          max_workers=1, max_request_body_bytes=max_request_body_bytes,
                          max_handler_response_bytes=max_handler_response_bytes,
                          tls_certfile=None, tls_keyfile=None)

    def _init_compat(self, server_address, handler_class, bind_and_activate, *, max_workers,
                     max_request_body_bytes, max_handler_response_bytes,
                     tls_certfile, tls_keyfile):
        host, port, public_intent = _normalize_compat_server_address(server_address)
        factory = handler_class.func if isinstance(handler_class, partial) else handler_class
        if not isinstance(factory, type) or not issubclass(factory, BaseHTTPRequestHandler):
            raise TypeError("RequestHandlerClass must subclass BaseHTTPRequestHandler")
        if max_workers < 1:
            raise ValueError("max_workers must be greater than zero")
        if max_request_body_bytes <= 0:
            raise ValueError("max_request_body_bytes must be greater than zero")
        if max_handler_response_bytes < _MIN_HANDLER_RESPONSE_BYTES:
            raise ValueError(
                "max_handler_response_bytes must be at least "
                f"{_MIN_HANDLER_RESPONSE_BYTES} so handler error recovery can emit a response"
            )
        if getattr(factory, "protocol_version", None) != "HTTP/1.1":
            raise ValueError(
                "EggServe compatibility servers support only handler protocol_version='HTTP/1.1'"
            )
        self.RequestHandlerClass = handler_class
        self._handler_type = factory
        self._static_config = self._static_handler_config(handler_class, factory)
        self._native_fast_path = self._check_native_fast_path(handler_class, factory)
        self.allow_reuse_address = False
        self.max_handler_response_bytes = max_handler_response_bytes
        # Lifecycle state is guarded by one private re-entrant lock so a
        # concurrent start/close pair has exactly one deterministic winner
        # (Plan 331 work package D).
        self._lifecycle_lock = threading.RLock()
        self._closed = False
        self._bind_and_activate = bind_and_activate
        self._stop_event = threading.Event()
        # One completion event per ``serve_forever`` call: a serve loop that
        # exits must not release another call's close wait.
        self._serve_events = set()
        self._native = None
        self._bind = host
        self._public_bind = public_intent
        self._requested_port = port
        self._max_workers = max_workers
        self._max_request_body_bytes = max_request_body_bytes
        self._tls_certfile = tls_certfile
        self._tls_keyfile = tls_keyfile
        self.server_address = (host, port)
        self.server_name = socket.getfqdn(host)
        self.server_port = port
        if bind_and_activate:
            self.server_bind()
            self.server_activate()

    @staticmethod
    def _static_handler_config(handler_class, handler_type):
        if not issubclass(handler_type, SimpleHTTPRequestHandler):
            return None
        keywords = handler_class.keywords if isinstance(handler_class, partial) else {}
        directory = keywords.get("directory", getattr(handler_type, "directory", None))
        if directory is None:
            directory = os.getcwd()
        root = os.fspath(directory)
        if not os.path.isdir(root):
            raise NotADirectoryError(root)
        builtin = {
            "root": root,
            "directory_listing": bool(getattr(handler_type, "directory_listing", False)),
            "follow_symlinks": bool(getattr(handler_type, "follow_symlinks", False)),
            "allow_dotfiles": bool(getattr(handler_type, "allow_dotfiles", False)),
            "index_pages": tuple(getattr(handler_type, "index_pages", ("index.html", "index.htm"))),
            "extensions_map": dict(getattr(handler_type, "extensions_map", {})),
            "default_content_type": getattr(
                handler_type, "default_content_type", "application/octet-stream"
            ),
        }
        keywords = handler_class.keywords if isinstance(handler_class, partial) else {}
        builtin["extra_response_headers"] = _validate_static_metadata(
            builtin["default_content_type"],
            keywords.get("extra_response_headers", getattr(handler_type, "extra_response_headers", None)),
        )[1]
        return builtin

    @staticmethod
    def _check_native_fast_path(handler_class, handler_type):
        """Determine if the handler can bypass Python per-request dispatch.

        Returns True only for the exact eligibility contract:

        - the resolved type is exactly ``SimpleHTTPRequestHandler`` (no
          subclass); and
        - the handler is either the bare class, or a ``functools.partial``
          whose ``.func`` is exactly ``SimpleHTTPRequestHandler``, whose
          ``.args`` is empty, and whose keyword names are a subset of
          ``{"directory", "extra_response_headers"}``; and
        - all static-serving class attributes are at their supported defaults.

        Supported static metadata is captured natively, so it does not require
        Python per-request dispatch.

        Anything else falls back to the Python callback path. Unsupported
        partial ``args`` or partial ``keywords`` are never silently ignored;
        they make the handler ineligible.

        The eligibility decision is made once at server configuration time and
        does not change per request.
        """
        if handler_type is not SimpleHTTPRequestHandler:
            return False
        if isinstance(handler_class, partial):
            if handler_class.func is not SimpleHTTPRequestHandler:
                return False
            if handler_class.args:
                return False
            extra_kwargs = set(handler_class.keywords or {}) - {"directory", "extra_response_headers"}
            if extra_kwargs:
                return False
        elif handler_class is not SimpleHTTPRequestHandler:
            return False
        if getattr(handler_type, "directory_listing", False):
            return False
        if getattr(handler_type, "follow_symlinks", False):
            return False
        if getattr(handler_type, "allow_dotfiles", False):
            return False
        index_pages = getattr(handler_type, "index_pages", ("index.html", "index.htm"))
        if index_pages != ("index.html", "index.htm"):
            return False
        extensions_map = getattr(handler_type, "extensions_map", {})
        if extensions_map:
            return False
        return True

    def server_bind(self):
        return None

    def server_activate(self):
        """Create the native runtime for this facade.

        Exactly one native server is constructed per facade instance: a
        concurrent call observes the existing runtime instead of building a
        second one, and a call that races ``server_close`` is rejected with
        ``RuntimeError("server is closed")`` instead of resurrecting a
        closed server.
        """
        with self._lifecycle_lock:
            if self._native is not None:
                return
            if self._closed:
                raise RuntimeError("server is closed")
            self._activate_native()

    def _activate_native(self):
        if self._native is None:
            from eggserve._native import Server as _NativeServer
            root = "."
            if self._static_config is not None and not self._native_fast_path:
                from eggserve._native import (
                    ServerSecureRoot,
                    StaticPolicyWrapper,
                    StaticResponder,
                )
                config = self._static_config
                secure_root = ServerSecureRoot(
                    config["root"],
                    policy=StaticPolicyWrapper(
                        directory_listing=config["directory_listing"],
                        follow_symlinks=config["follow_symlinks"],
                        allow_dotfiles=config["allow_dotfiles"],
                    ),
                )
                self._static_responder = StaticResponder(secure_root)
                root = config["root"]
            elif self._static_config is not None:
                root = self._static_config["root"]
            callback = self._handle_request if not self._native_fast_path else None
            # When the fast path is active, the Rust runtime owns request
            # handling directly, so the compatibility facade's effective
            # concurrency is enforced through the native connection
            # admission limit. Callback-backed paths keep the existing
            # callback semaphore behavior untouched.
            native_kwargs = {}
            if callback is None:
                native_kwargs["max_connections"] = self._max_workers
            self._native = _NativeServer(
                root, bind=self._bind, port=self._requested_port, handler=callback,
                public=self._public_bind,
                max_python_callbacks=self._max_workers if callback is not None else 1,
                request_body_mode="reject" if self._static_config is not None else "buffer",
                max_request_body_bytes=0 if self._static_config is not None else self._max_request_body_bytes,
                tls_certfile=self._tls_certfile,
                tls_keyfile=self._tls_keyfile,
                default_content_type=(self._static_config or {}).get(
                    "default_content_type", "application/octet-stream"
                ),
                extra_response_headers=(self._static_config or {}).get(
                    "extra_response_headers", []
                ),
                **native_kwargs,
            )
            if self._bind_and_activate:
                self._native.start()
                self._native.wait_ready()
                self._publish_native_address()

    def _handle_request(self, request):
        client = request.remote_address or ("", 0)
        handler = self.RequestHandlerClass(request, client, self)
        result = handler._result()
        return result

    def _start(self):
        with self._lifecycle_lock:
            if self._closed:
                raise RuntimeError("server is closed")
            self.server_activate()
            native = self._native
            if native is not None and native.state == "created":
                native.start()
                native.wait_ready()
                self._publish_native_address()

    def _publish_native_address(self):
        host, port = _split_native_address(self._native.addr)
        self.server_address = (host, port)
        self.server_name = socket.getfqdn(host)
        self.server_port = port

    def serve_forever(self, poll_interval=0.5):
        del poll_interval
        # Each call owns its completion event, so one serve loop exiting
        # never releases another call's close wait (Plan 331 work package D).
        done = threading.Event()
        with self._lifecycle_lock:
            if self._closed:
                raise RuntimeError("server is closed")
            self._serve_events.add(done)
        try:
            self._start()
            native = self._native
            stop_event = self._stop_event
            stop_event.wait()
            if native is not None:
                native.wait()
        finally:
            done.set()
            with self._lifecycle_lock:
                self._serve_events.discard(done)

    def shutdown(self):
        with self._lifecycle_lock:
            native = self._native
            try:
                if native is not None:
                    native.shutdown()
            finally:
                # The stop event is released even when the native shutdown
                # fails, so a serve loop can never be stranded by that failure.
                self._stop_event.set()

    def server_close(self):
        with self._lifecycle_lock:
            # Mark closed first: a start that already passed the closed check
            # must not resurrect the server after this point.
            self._closed = True
            native = self._native
            self._native = None
            try:
                if native is not None:
                    native.shutdown()
            finally:
                self._stop_event.set()
                pending = list(self._serve_events)
        # Wait outside the lifecycle lock: a serve loop needs the lock to
        # release its completion event when it finishes. The total wait is
        # bounded once, not once per serve loop.
        deadline = time.monotonic() + 5.0
        for event in pending:
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                break
            event.wait(remaining)

    def handle_request(self):
        raise NotImplementedError("one-request mode is not exposed by the Rust runtime")

    def fileno(self):
        raise OSError("the native listener descriptor is not exposed")

    def __enter__(self):
        return self

    def __exit__(self, *args):
        self.server_close()
        return False


class ThreadingHTTPServer(HTTPServer):
    """Concurrent bounded-handler variant of :class:`HTTPServer`.

    ``max_workers`` bounds native callback admission, exactly like
    ``max_python_callbacks``; it does not create Python threads. Handlers run
    on native worker threads, so ``threading.current_thread()`` is not the
    caller's thread, thread-local cleanup does not happen at request end, and
    there are no daemon-thread semantics to rely on.
    """

    def __init__(self, server_address, RequestHandlerClass, bind_and_activate=True,
                 *, max_workers=8, max_request_body_bytes=1024 * 1024,
                 max_handler_response_bytes=16 * 1024 * 1024):
        self._init_compat(server_address, RequestHandlerClass, bind_and_activate,
                          max_workers=max_workers, max_request_body_bytes=max_request_body_bytes,
                          max_handler_response_bytes=max_handler_response_bytes,
                          tls_certfile=None, tls_keyfile=None)


class HTTPSServer(HTTPServer):
    """HTTP/1.1 TLS server using EggServe's rustls runtime."""

    def __init__(self, server_address, RequestHandlerClass, bind_and_activate=True,
                 *, certfile, keyfile=None, password=None, alpn_protocols=None,
                 max_request_body_bytes=1024 * 1024,
                 max_handler_response_bytes=16 * 1024 * 1024):
        if password is not None:
            raise ValueError("encrypted private-key passwords are not supported")
        protocols = ["http/1.1"] if alpn_protocols is None else list(alpn_protocols)
        if protocols != ["http/1.1"]:
            raise ValueError("only the 'http/1.1' ALPN protocol is supported")
        if not isinstance(certfile, (str, os.PathLike)):
            raise TypeError("certfile must be a path")
        key_path = certfile if keyfile is None else keyfile
        if not isinstance(key_path, (str, os.PathLike)):
            raise TypeError("keyfile must be a path")
        self._init_compat(server_address, RequestHandlerClass, bind_and_activate,
                          max_workers=1, max_request_body_bytes=max_request_body_bytes,
                          max_handler_response_bytes=max_handler_response_bytes,
                          tls_certfile=os.fspath(certfile), tls_keyfile=os.fspath(key_path))


class ThreadingHTTPSServer(HTTPSServer):
    """Bounded-concurrency TLS variant of :class:`HTTPSServer`."""

    def __init__(self, server_address, RequestHandlerClass, bind_and_activate=True,
                 *, certfile, keyfile=None, password=None, alpn_protocols=None,
                 max_workers=8, max_request_body_bytes=1024 * 1024,
                 max_handler_response_bytes=16 * 1024 * 1024):
        if password is not None:
            raise ValueError("encrypted private-key passwords are not supported")
        protocols = ["http/1.1"] if alpn_protocols is None else list(alpn_protocols)
        if protocols != ["http/1.1"]:
            raise ValueError("only the 'http/1.1' ALPN protocol is supported")
        if not isinstance(certfile, (str, os.PathLike)):
            raise TypeError("certfile must be a path")
        key_path = certfile if keyfile is None else keyfile
        if not isinstance(key_path, (str, os.PathLike)):
            raise TypeError("keyfile must be a path")
        self._init_compat(server_address, RequestHandlerClass, bind_and_activate,
                          max_workers=max_workers, max_request_body_bytes=max_request_body_bytes,
                          max_handler_response_bytes=max_handler_response_bytes,
                          tls_certfile=os.fspath(certfile), tls_keyfile=os.fspath(key_path))


class SimpleHTTPRequestHandler(BaseHTTPRequestHandler):
    """Secure static handler with a familiar stdlib-compatible shape.

    Filesystem resolution and response construction are delegated to the Rust
    ``SecureRoot``/``StaticResponder``. Policies -- including
    ``extensions_map`` -- are captured when the server is configured; later
    class-attribute mutation does not affect serving.
    """

    directory = None
    index_pages = ("index.html", "index.htm")
    directory_listing = False
    follow_symlinks = False
    allow_dotfiles = False
    extensions_map = {}
    default_content_type = "application/octet-stream"
    extra_response_headers = None

    def __init__(self, request, client_address, server, *, directory=None, extra_response_headers=None):
        # ``directory`` is captured by the server configuration. Accepting it
        # here preserves the standard constructor shape without allowing a
        # request to choose a root.
        del directory, extra_response_headers
        super().__init__(request, client_address, server)

    def _static_response(self):
        headers = {name.lower(): value for name, value in self.headers.items()}
        # MIME selection is display metadata only; Rust retains ownership of
        # path resolution, opening, and streaming.
        overrides = dict(self.server._static_config["extensions_map"])
        display_path = self.path.split("?", 1)[0]
        suffix = os.path.splitext(display_path.rsplit("/", 1)[-1])[1].lower()
        if suffix:
            overrides[suffix] = self.guess_type(display_path)
        return self.server._static_responder.respond(
            self.command,
            self.path,
            headers=headers,
            has_body=bool(getattr(self.request, "has_body", False)),
            index_pages=list(self.server._static_config["index_pages"]),
            mime_overrides=overrides,
            default_content_type=self.server._static_config["default_content_type"],
            extra_response_headers=self.server._static_config["extra_response_headers"],
        )

    def do_GET(self):
        self._native_response = self._static_response()

    def do_HEAD(self):
        self._native_response = self._static_response()

    def send_head(self):
        return self._static_response()

    def guess_type(self, path):
        suffix = os.fspath(path).rsplit("/", 1)[-1].rsplit(".", 1)[-1]
        key = f".{suffix.lower()}" if suffix else ""
        # The extension map is captured when the server is configured, so a
        # later class-attribute mutation is not observable and the class dict
        # is not read again on every request (Plan 337 work package E).
        extensions_map = _extensions_map_for(self)
        if key in extensions_map:
            return extensions_map[key]
        builtin = {
            ".html": "text/html; charset=utf-8",
            ".htm": "text/html; charset=utf-8",
            ".css": "text/css; charset=utf-8",
            ".js": "application/javascript; charset=utf-8",
            ".json": "application/json; charset=utf-8",
            ".txt": "text/plain; charset=utf-8",
            ".png": "image/png",
            ".jpg": "image/jpeg",
            ".jpeg": "image/jpeg",
            ".svg": "image/svg+xml",
        }.get(key)
        if builtin is not None:
            return builtin
        return mimetypes.guess_type(os.fspath(path), strict=False)[0] or self.default_content_type

    def list_directory(self, path):
        raise NotImplementedError(
            "EggServe listings are generated from resolver-filtered entries; "
            "raw filesystem paths are not exposed"
        )

    def translate_path(self, path):
        raise NotImplementedError(
            "EggServe does not expose an authoritative translated filesystem path"
        )


# --- Compatibility re-exports (canonical owner: eggserve.subprocess) ---
# ServeConfig, ServerProcess, StaticPolicy, serve_directory, _parse_bind,
# and _config_to_argv are imported at the top of this module. They remain
# accessible as eggserve.server attributes for compatibility; new code
# should import them from eggserve.subprocess.
__all_compat__ = (
    "ServeConfig",
    "ServerProcess",
    "StaticPolicy",
    "serve_directory",
)
assert all(name in globals() for name in __all_compat__), 'subprocess compat re-exports missing'
del __all_compat__
