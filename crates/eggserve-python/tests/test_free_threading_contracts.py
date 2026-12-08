"""Plan 331: concurrency contracts that must hold on both wheel families.

These tests run on the GIL-enabled and the free-threaded wheel family. They
prove that concurrent use of the documented one-shot surfaces either works or
raises a typed error -- never a silent empty or short result -- and that the
compatibility facade lifecycle and the async task-registration affinity rule
are deterministic.

Free-threaded-only assertions live in ``test_free_threaded.py``; nothing here
depends on the GIL being held, so a pass on the GIL lane means the same code
path was exercised there too.
"""

import asyncio
import http.client
import os
import sys
import sysconfig
import tempfile
import threading
import time
import unittest

from eggserve import lowlevel
from eggserve._native import (
    BodySourceError,
    RequestBodyConsumedError,
    Response,
    SecureRoot,
    StaticPolicy,
)
from eggserve.server import BaseHTTPRequestHandler, HTTPServer

FREE_THREADED = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def _http_get(addr, path="/", timeout=10):
    host, port = addr.split(":")
    connection = http.client.HTTPConnection(host, int(port), timeout=timeout)
    try:
        connection.request("GET", path, headers={"Connection": "close"})
        response = connection.getresponse()
        return response.status, response.read()
    finally:
        connection.close()


def _http_post(addr, body, path="/", timeout=10):
    host, port = addr.split(":")
    connection = http.client.HTTPConnection(host, int(port), timeout=timeout)
    try:
        connection.request(
            "POST", path, body=body, headers={"Connection": "close"}
        )
        response = connection.getresponse()
        return response.status, response.read()
    finally:
        connection.close()


class _FacadeLifecycleTests(unittest.TestCase):
    """The compatibility facade owns exactly one native runtime per instance."""

    @staticmethod
    def _handler():
        class Handler(BaseHTTPRequestHandler):
            def do_GET(self):
                self.send_response(200)
                self.send_header("Content-Length", "2")
                self.end_headers()
                self.wfile.write(b"ok")

        return Handler

    def test_concurrent_activation_constructs_one_native_server(self):
        """Concurrent activation must not build a second native runtime."""
        import eggserve._native as native

        real_server = native.Server
        constructions = []
        lock = threading.Lock()

        def counting_server(*args, **kwargs):
            with lock:
                constructions.append(1)
            return real_server(*args, **kwargs)

        server = HTTPServer(
            ("127.0.0.1", 0), self._handler(), bind_and_activate=False
        )
        native.Server = counting_server
        try:
            barrier = threading.Barrier(4)
            errors = []

            def activate():
                try:
                    barrier.wait(timeout=5)
                    server.server_activate()
                except BaseException as exc:  # noqa: BLE001 - asserted below
                    errors.append(exc)

            threads = [threading.Thread(target=activate) for _ in range(4)]
            for thread in threads:
                thread.start()
            for thread in threads:
                thread.join(10)
                self.assertFalse(thread.is_alive(), "activation did not finish")
            self.assertEqual(errors, [], "activation raised unexpectedly")
            self.assertEqual(len(constructions), 1, constructions)
            self.assertIsNotNone(server._native)
        finally:
            native.Server = real_server
            try:
                server.server_close()
            except Exception:  # noqa: BLE001 - cleanup only
                pass

    def test_close_during_activation_leaves_no_running_server(self):
        """A close that races an activation has one deterministic outcome."""
        for _ in range(10):
            server = HTTPServer(
                ("127.0.0.1", 0), self._handler(), bind_and_activate=False
            )
            barrier = threading.Barrier(2)
            errors = []

            def activate():
                try:
                    barrier.wait(timeout=5)
                    server.server_activate()
                except BaseException as exc:  # noqa: BLE001 - asserted below
                    errors.append(exc)

            def close():
                try:
                    barrier.wait(timeout=5)
                    server.server_close()
                except BaseException as exc:  # noqa: BLE001 - asserted below
                    errors.append(exc)

            threads = [
                threading.Thread(target=activate),
                threading.Thread(target=close),
            ]
            for thread in threads:
                thread.start()
            for thread in threads:
                thread.join(10)
                self.assertFalse(thread.is_alive(), "racing call did not finish")
            # No native server survives the close.
            self.assertIsNone(server._native)
            # The only permitted failure is the documented closed-server error.
            for exc in errors:
                self.assertIn("server is closed", str(exc), errors)

    def test_one_serve_exit_does_not_release_another_completion_event(self):
        """Each ``serve_forever`` call owns its own completion event."""
        server = HTTPServer(
            ("127.0.0.1", 0), self._handler(), bind_and_activate=False
        )
        first = threading.Thread(target=server.serve_forever, daemon=True)
        first.start()
        try:
            deadline = time.monotonic() + 5
            while time.monotonic() < deadline and len(server._serve_events) != 1:
                time.sleep(0.01)
            self.assertEqual(len(server._serve_events), 1, "serve call did not register")
            owned = next(iter(server._serve_events))

            # A concurrent close makes a second serve call fail immediately.
            # Its exit must not release the first call's completion event.
            failures = []

            def failing_serve():
                with server._lifecycle_lock:
                    server._closed = True
                try:
                    server.serve_forever()
                except RuntimeError as exc:
                    failures.append(exc)

            second = threading.Thread(target=failing_serve, daemon=True)
            second.start()
            second.join(10)
            self.assertFalse(second.is_alive(), "second serve call did not finish")
            self.assertEqual(len(failures), 1, failures)
            self.assertIn("server is closed", str(failures[0]))
            self.assertFalse(
                owned.is_set(),
                "one serve exit released another call's completion event",
            )
        finally:
            server.shutdown()
            first.join(10)
            try:
                server.server_close()
            except Exception:  # noqa: BLE001 - cleanup only
                pass


class _AsyncAffinityTests(unittest.TestCase):
    """``AsyncServer.track`` is loop-thread-only and says so."""

    def test_track_from_a_foreign_thread_raises(self):
        async def handler(request):
            return Response.text(200, "ok")

        async def main():
            config = lowlevel.RuntimeConfig(port=0)
            server = lowlevel.AsyncServer(
                config=config, handler=handler, max_async_tasks=2
            )
            await server.start()
            try:
                task = asyncio.create_task(asyncio.sleep(0))
                failures = []

                def foreign():
                    try:
                        server.track(task)
                    except BaseException as exc:  # noqa: BLE001 - asserted below
                        failures.append(exc)

                worker = threading.Thread(target=foreign)
                worker.start()
                worker.join(10)
                self.assertFalse(worker.is_alive(), "foreign call did not finish")
                self.assertEqual(len(failures), 1, failures)
                self.assertIsInstance(failures[0], RuntimeError)
                self.assertIn("track()", str(failures[0]))
                await task
            finally:
                await server.shutdown()

        asyncio.run(main())


class _InterpreterStateTests(unittest.TestCase):
    """The handler observes the interpreter's actual GIL state."""

    def test_handler_observes_the_interpreter_gil_state(self):
        observed = []
        lock = threading.Lock()

        def handler(request):
            probe = getattr(sys, "_is_gil_enabled", None)
            with lock:
                observed.append(probe() if probe is not None else None)
            return Response.text(200, "ok")

        config = lowlevel.RuntimeConfig(port=0, max_python_callbacks=4)
        server = lowlevel.Server(config=config, handler=handler)
        server.start()
        server.wait_ready()
        try:
            status, body = _http_get(server.addr)
        finally:
            try:
                server.shutdown()
            finally:
                server.wait()
        self.assertEqual((status, body), (200, b"ok"))
        self.assertEqual(len(observed), 1, observed)
        if FREE_THREADED:
            self.assertIs(
                observed[0],
                False,
                "the free-threaded lane must keep the GIL disabled inside a handler",
            )
        elif observed[0] is not None:
            self.assertIs(observed[0], True)


class _OneShotSurfaceTests(unittest.TestCase):
    """One-shot request-body surfaces fail typed under contention."""

    @staticmethod
    def _server(handler, **config_kwargs):
        config = lowlevel.RuntimeConfig(
            port=0,
            request_body_mode="buffer",
            max_request_body_bytes=4096,
            **config_kwargs,
        )
        server = lowlevel.Server(config=config, handler=handler)
        server.start()
        server.wait_ready()
        return server

    def test_concurrent_read_chunk_is_typed_and_never_duplicates(self):
        state = {}
        done = threading.Event()

        def handler(request):
            results = []
            order = []
            lock = threading.Lock()
            barrier = threading.Barrier(4)

            def pull():
                barrier.wait(timeout=5)
                try:
                    value = ("ok", request.body.read_chunk())
                except BaseException as exc:  # noqa: BLE001 - asserted below
                    value = ("err", exc)
                with lock:
                    order.append(value)

            threads = [threading.Thread(target=pull, daemon=True) for _ in range(4)]
            for thread in threads:
                thread.start()
            for thread in threads:
                thread.join(10)
            with lock:
                results.extend(order)
            state["results"] = results
            done.set()
            return Response.text(200, "ok")

        server = self._server(handler)
        try:
            status, body = _http_post(server.addr, b"payload")
        finally:
            try:
                server.shutdown()
            finally:
                server.wait()
        self.assertEqual((status, body), (200, b"ok"))
        self.assertTrue(done.wait(5), "handler did not finish")
        results = state["results"]
        self.assertEqual(len(results), 4, results)

        chunks = []
        for kind, value in results:
            if kind == "err":
                # A racing pull must be typed, never an untyped crash.
                self.assertIsInstance(
                    value, (RequestBodyConsumedError, BodySourceError), results
                )
                continue
            if value is None:
                # EOF is a legitimate incremental outcome.
                continue
            self.assertTrue(value, "a successful chunk read must not be empty")
            chunks.append(value)

        self.assertTrue(chunks, "no caller observed the body")
        # Successful reads are successive chunks of one body, so in completion
        # order they must form a prefix of it: never a gap, never a duplicate.
        joined = b"".join(chunks)
        self.assertEqual(joined, b"payload"[: len(joined)], results)

    def test_concurrent_iterator_pull_is_typed(self):
        """A racing ``BodyChunkIterator.__next__`` is typed, never a hang."""
        state = {}
        done = threading.Event()

        def handler(request):
            iterator = request.body.iter_chunks()
            results = []
            barrier = threading.Barrier(2)

            def pull():
                barrier.wait(timeout=5)
                try:
                    results.append(("ok", next(iterator)))
                except BaseException as exc:  # noqa: BLE001 - asserted below
                    results.append(("err", exc))

            threads = [threading.Thread(target=pull, daemon=True) for _ in range(2)]
            for thread in threads:
                thread.start()
            for thread in threads:
                thread.join(10)
            state["results"] = results
            done.set()
            return Response.text(200, "ok")

        server = self._server(handler)
        try:
            status, body = _http_post(server.addr, b"payload")
        finally:
            try:
                server.shutdown()
            finally:
                server.wait()
        self.assertEqual((status, body), (200, b"ok"))
        self.assertTrue(done.wait(5), "handler did not finish")
        results = state["results"]
        self.assertEqual(len(results), 2, results)
        self.assertTrue(any(kind == "ok" for kind, _ in results), results)
        for kind, value in results:
            if kind != "err":
                continue
            # A racing pull either observes PyO3's structural borrow error or,
            # after the other thread consumed the last chunk, StopIteration.
            if isinstance(value, StopIteration):
                continue
            self.assertIsInstance(value, RuntimeError, results)
            self.assertIn("borrow", str(value).lower(), results)


class _BodySourceTests(unittest.TestCase):
    """``BodySource`` never returns a silent empty result under contention."""

    @staticmethod
    def _body_source(directory, name="hello.txt"):
        root = SecureRoot(directory, StaticPolicy())
        resource = root.resolve_path("/" + name)
        resolved = resource.file
        plan = resolved.plan_response("GET")
        return resolved.body_for_plan(plan)

    def test_sequential_read_all_is_stable(self):
        with tempfile.TemporaryDirectory() as directory:
            with open(os.path.join(directory, "hello.txt"), "wb") as handle:
                handle.write(b"hello world")
            body = self._body_source(directory)
            self.assertEqual(body.read_all(), b"hello world")
            # A sequential re-read is still supported: reads seek explicitly.
            self.assertEqual(body.read_all(), b"hello world")

    def test_concurrent_read_all_never_returns_silent_empty_bytes(self):
        """An overlapping read either returns the whole body or fails typed.

        The payload is large enough that the native read releases the GIL for
        long enough for a second thread to enter the same body, so the race
        is genuinely exercised instead of accidentally serialized. Without the
        guard the losing caller observes an empty body and no error at all --
        the silent lost read this milestone removes.
        """
        payload = bytes(range(256)) * 8192  # 2 MiB
        outcomes = []
        with tempfile.TemporaryDirectory() as directory:
            with open(os.path.join(directory, "big.bin"), "wb") as handle:
                handle.write(payload)
            for _ in range(20):
                body = self._body_source(directory, "big.bin")
                results = []
                lock = threading.Lock()
                barrier = threading.Barrier(4)

                def reader():
                    barrier.wait(timeout=5)
                    try:
                        value = ("ok", body.read_all())
                    except BaseException as exc:  # noqa: BLE001 - asserted below
                        value = ("err", exc)
                    with lock:
                        results.append(value)

                threads = [threading.Thread(target=reader) for _ in range(4)]
                for thread in threads:
                    thread.start()
                for thread in threads:
                    thread.join(30)
                    self.assertFalse(thread.is_alive(), "reader did not finish")
                outcomes.extend(results)

        successes = [value for kind, value in outcomes if kind == "ok"]
        failures = [value for kind, value in outcomes if kind == "err"]
        self.assertTrue(successes, "no caller observed the body")
        # A silent empty or short read is the defect: the loser took the
        # `Empty` placeholder and read zero bytes without an error.
        for value in successes:
            self.assertEqual(value, payload, "a concurrent read returned wrong bytes")
        # A losing caller must fail with the typed concurrent-misuse error
        # rather than an empty body.
        for value in failures:
            self.assertIsInstance(value, BodySourceError, failures)
            self.assertEqual(value.args[1], "body_in_use", failures)
        # The guard has to actually fire, otherwise the race was never
        # exercised and this test proves nothing.
        self.assertTrue(failures, "the concurrent-misuse guard never fired")


if __name__ == "__main__":
    unittest.main()
