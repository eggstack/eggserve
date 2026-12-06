"""Plan 337 work package B: closed-loop dispatch and permit accounting.

The async shim hands every request to the event loop that started the server.
If that loop is closed while a request is in flight, the dispatch has to fail
in a way the runtime can turn into a response, and it must not leave an
un-awaited coroutine behind. The ``max_async_tasks`` permit must also never be
stranded: the dispatch owns it until the streaming producer takes it over.
"""

import asyncio
import unittest
import warnings

from eggserve import lowlevel


class _StubRequest:
    """The minimum the async request wrapper reads from a sync request."""

    body = None


class _ClosedLoop:
    """A loop stand-in whose ``create_task`` fails the way a closed loop does."""

    def create_task(self, coro):
        # Close the coroutine so the failure does not leave an un-awaited
        # coroutine warning behind.
        coro.close()
        raise RuntimeError("event loop is closed")


class _FakeTask:
    """A task stand-in that records its done callback instead of running it."""

    def __init__(self):
        self._callbacks = []

    def add_done_callback(self, callback):
        self._callbacks.append(callback)

    def done(self):
        return False

    def cancel(self):
        return False

    def fire_done(self):
        for callback in list(self._callbacks):
            callback(self)
        self._callbacks.clear()


class _RecordingLoop:
    """A loop stand-in that accepts task creation and records the task."""

    def __init__(self):
        self.task = _FakeTask()

    def create_task(self, coro):
        coro.close()
        return self.task


def _server(handler, max_async_tasks=1):
    """Build an ``AsyncServer`` that is never started against a native port."""
    return lowlevel.AsyncServer(
        config=lowlevel.RuntimeConfig(port=0),
        handler=handler,
        max_async_tasks=max_async_tasks,
    )


class _ClosedLoopDispatchTests(unittest.TestCase):
    def test_closed_loop_dispatch_raises_a_typed_error(self):
        async def handler(req):
            return lowlevel.AsyncResponse.text(200, "x")

        srv = _server(handler)
        loop = asyncio.new_event_loop()
        loop.close()
        srv._loop = loop
        srv._sem = asyncio.Semaphore(1)
        shim = srv._make_sync_shim(loop)

        with warnings.catch_warnings(record=True) as caught:
            warnings.simplefilter("always")
            with self.assertRaises(RuntimeError) as ctx:
                shim(_StubRequest())

        message = str(ctx.exception)
        self.assertIn("event loop is closed", message)
        self.assertIn("async handler", message)
        # The dispatch must not leave an un-awaited coroutine behind.
        un_awaited = [
            str(w.message) for w in caught if "never awaited" in str(w.message)
        ]
        self.assertEqual(un_awaited, [])
        # The dispatch never took a permit, so the count is untouched.
        self.assertFalse(srv._sem.locked())


class _PermitAccountingTests(unittest.IsolatedAsyncioTestCase):
    async def test_bridge_that_cannot_start_releases_the_permit(self):
        async def handler(req):
            async def chunks():
                yield b"x"

            return lowlevel.AsyncResponse.stream(200, chunks())

        srv = _server(handler)
        sem = asyncio.Semaphore(1)
        srv._sem = sem
        self.assertFalse(sem.locked())

        with self.assertRaises(RuntimeError):
            await srv._dispatch_one(_StubRequest(), handler, sem, _ClosedLoop())

        # The producer never started, so the dispatch must give the permit
        # back exactly once.
        self.assertFalse(sem.locked())
        self.assertEqual(sem._value, 1)

    async def test_started_producer_owns_the_permit(self):
        async def handler(req):
            async def chunks():
                yield b"x"

            return lowlevel.AsyncResponse.stream(200, chunks())

        srv = _server(handler)
        sem = asyncio.Semaphore(1)
        srv._sem = sem
        loop = _RecordingLoop()

        await srv._dispatch_one(_StubRequest(), handler, sem, loop)

        # The producer owns the permit now; the dispatch must not have
        # released it (that would over-admit one concurrent handler).
        self.assertTrue(sem.locked())
        self.assertEqual(sem._value, 0)

        # When the producer finishes, its done callback returns the permit.
        loop.task.fire_done()
        self.assertFalse(sem.locked())
        self.assertEqual(sem._value, 1)


if __name__ == "__main__":
    unittest.main()