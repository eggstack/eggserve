"""Concurrent response iteration is the caller's synchronization boundary.

Plain Python iterators are not guarded by the native one-shot ownership checks.
Synchronized iteration must preserve each chunk across the two responses.
"""

import http.client
import sys
import threading
import unittest

from eggserve import lowlevel
from eggserve._native import Response


def _start(handler, **config_kwargs):
    config = lowlevel.RuntimeConfig(port=0, **config_kwargs)
    server = lowlevel.Server(config=config, handler=handler)
    server.start()
    server.wait_ready()
    return server


def _stop(server):
    try:
        server.shutdown()
    except Exception:
        pass
    try:
        server.wait()
    except Exception:
        pass


def _request(addr, path="/"):
    host, port = addr.split(":")
    connection = http.client.HTTPConnection(host, int(port), timeout=10)
    try:
        connection.request("GET", path, headers={"Connection": "close"})
        response = connection.getresponse()
        return response.status, response.read()
    finally:
        connection.close()


class _SharedUserIterableTests(unittest.TestCase):
    def test_synchronized_shared_iterable_is_split_between_two_responses(self):
        """Caller-synchronized iteration preserves every chunk exactly once."""
        markers = [b"AAAA", b"BBBB", b"CCCC", b"DDDD"]

        class LockedIterator:
            def __init__(self):
                self.iterator = iter(markers)
                self.lock = threading.Lock()

            def __iter__(self):
                return self

            def __next__(self):
                with self.lock:
                    return next(self.iterator)

        self._assert_shared_iterable_split(markers, LockedIterator())

    @unittest.skipUnless(
        getattr(sys, "_is_gil_enabled", lambda: True)(),
        "an unsynchronized shared list iterator is not safe without the GIL",
    )
    def test_gil_serialized_shared_list_iterator(self):
        """Retain the ordinary CPython list-iterator behavior regression."""
        markers = [b"AAAA", b"BBBB", b"CCCC", b"DDDD"]
        self._assert_shared_iterable_split(markers, iter(markers))

    def _assert_shared_iterable_split(self, markers, shared):
        both_in_handler = threading.Barrier(2, timeout=5)

        def handler(request):
            # Start both responses from concurrently admitted handlers.
            both_in_handler.wait()
            return Response.stream(200, shared)

        server = _start(handler, max_python_callbacks=16)
        results = [None, None]
        try:

            def run(index):
                results[index] = _request(server.addr, "/stream")

            threads = [
                threading.Thread(target=run, args=(index,), daemon=True)
                for index in range(2)
            ]
            for thread in threads:
                thread.start()
            for thread in threads:
                thread.join(20)
            stuck = [thread for thread in threads if thread.is_alive()]
            self.assertEqual(stuck, [], "request threads did not finish")
        finally:
            _stop(server)

        self.assertEqual([status for status, _ in results], [200, 200])
        combined = results[0][1] + results[1][1]
        # Nothing is duplicated and nothing is lost: every marker appears
        # exactly once across the two responses.
        self.assertEqual(len(combined), len(markers) * len(markers[0]))
        for marker in markers:
            self.assertEqual(combined.count(marker), 1)


if __name__ == "__main__":
    unittest.main()