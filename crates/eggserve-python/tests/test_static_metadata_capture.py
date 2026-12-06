"""Plan 337 work package E: static metadata is captured at configuration.

The handler class docstring promises that later class-attribute mutation does
not affect serving. That promise was not true for the MIME type of the
requested suffix: ``guess_type()`` read the live class attribute on every
request, so a mutation after configuration changed the served Content-Type,
and the class dict was read again on every request. The extension map is now
read from the configuration snapshot, so the promise holds and the live read
is gone.
"""

import functools
import http.client
import os
import tempfile
import threading
import unittest

from eggserve.server import SimpleHTTPRequestHandler, ThreadingHTTPServer


class _ExtensionsMapCaptureTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        with open(os.path.join(self.tmp.name, "custom.blob"), "wb") as stream:
            stream.write(b"custom")

    def tearDown(self):
        self.tmp.cleanup()

    def _request(self, method, path):
        connection = http.client.HTTPConnection(*self.server.server_address, timeout=5)
        try:
            connection.request(method, path)
            response = connection.getresponse()
            body = response.read()
            return response, body
        finally:
            connection.close()

    def test_extensions_map_is_captured_at_configuration(self):
        class MapHandler(SimpleHTTPRequestHandler):
            extensions_map = {".blob": "application/x-map"}

        server = ThreadingHTTPServer(
            ("127.0.0.1", 0), functools.partial(MapHandler, directory=self.tmp.name)
        )
        server._start()
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        self.server = server
        try:
            response, _ = self._request("GET", "/custom.blob")
            self.assertEqual(response.getheader("Content-Type"), "application/x-map")

            # A mutation after configuration must not be observable.
            MapHandler.extensions_map = {".blob": "application/x-mutated"}
            try:
                response, _ = self._request("GET", "/custom.blob")
                self.assertEqual(
                    response.getheader("Content-Type"), "application/x-map"
                )
            finally:
                MapHandler.extensions_map = {".blob": "application/x-map"}
        finally:
            server.server_close()
            thread.join(5)


if __name__ == "__main__":
    unittest.main()