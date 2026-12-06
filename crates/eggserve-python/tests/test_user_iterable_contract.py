"""Plan 337 work package C: the user-iterable single-consumer rule.

``Response.stream`` accepts a plain Python iterable. The native one-shot
types raise a typed error when they are reused concurrently, but a plain
iterable has no such guard: two producers that share one iterator advance it
together and the payload is split between the two responses. The runtime
neither duplicates nor drops chunks and it raises nothing -- the caller owns
the iterable. This suite records that behaviour so the documentation cannot
drift into promising a guard that does not exist.
"""

import http.client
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
    def test_shared_iterable_is_split_between_two_responses(self):
        """One iterator, two concurrent responses: split, not duplicated.

        This is caller error and the runtime does not hide it: it also does
        not invent a typed error for it. The observable contract is that
        every chunk reaches exactly one of the two responses.
        """
        markers = [b"AAAA", b"BBBB", b"CCCC", b"DDDD"]
        shared = iter(markers)
        both_in_handler = threading.Barrier(2, timeout=5)

        def handler(request):
            # Both requests are inside the handler at the same time, so the
            # two producers really do advance one iterator.
            try:
                both_in_handler.wait()
            except threading.BrokenBarrierError:
                pass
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