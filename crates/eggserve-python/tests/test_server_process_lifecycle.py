"""Real-child regression tests for ServerProcess lifecycle concurrency."""

from __future__ import annotations

import subprocess
import sys
import threading
import unittest
from unittest.mock import patch

from eggserve.subprocess import ServeConfig, ServerProcess


_REAL_POPEN = subprocess.Popen
_CHILD_CODE = "import time; time.sleep(30)"


class _RecordingProcess:
    """Count signals while delegating lifecycle operations to a real child."""

    def __init__(self, process: subprocess.Popen) -> None:
        self._process = process
        self.terminate_calls = 0
        self.kill_calls = 0

    @property
    def pid(self) -> int:
        return self._process.pid

    @property
    def returncode(self) -> int | None:
        return self._process.returncode

    def poll(self) -> int | None:
        return self._process.poll()

    def wait(self, timeout: float | None = None) -> int:
        return self._process.wait(timeout=timeout)

    def communicate(
        self, timeout: float | None = None
    ) -> tuple[bytes | None, bytes | None]:
        return self._process.communicate(timeout=timeout)

    def terminate(self) -> None:
        self.terminate_calls += 1
        self._process.terminate()

    def kill(self) -> None:
        self.kill_calls += 1
        self._process.kill()


class _PopenHarness:
    """Replace EggServe's command with a controlled real Python child."""

    def __init__(self, child_code: str = _CHILD_CODE) -> None:
        self.child_code = child_code
        self.children: list[_RecordingProcess] = []
        self._patcher = patch(
            "eggserve.subprocess.subprocess.Popen", side_effect=self._spawn
        )

    def __enter__(self) -> _PopenHarness:
        self._patcher.start()
        return self

    def __exit__(self, exc_type, exc_value, traceback) -> None:
        self._patcher.stop()
        for child in self.children:
            if child.poll() is None:
                child._process.kill()
                child.wait(timeout=5)

    def _spawn(self, *args, **kwargs) -> _RecordingProcess:
        process = _REAL_POPEN(
            [sys.executable, "-c", self.child_code],
            stdin=subprocess.DEVNULL,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        child = _RecordingProcess(process)
        self.children.append(child)
        return child


class TestServerProcessLifecycle(unittest.TestCase):
    def test_double_start_raises_and_creates_exactly_one_child(self) -> None:
        with _PopenHarness() as harness:
            server = ServerProcess(ServeConfig())
            barrier = threading.Barrier(2)
            result_lock = threading.Lock()
            outcomes: list[BaseException | None] = []

            def start_together() -> None:
                try:
                    barrier.wait(timeout=5)
                    server.start()
                except BaseException as exc:
                    outcome: BaseException | None = exc
                else:
                    outcome = None
                with result_lock:
                    outcomes.append(outcome)

            threads = [threading.Thread(target=start_together) for _ in range(2)]
            for thread in threads:
                thread.start()
            for thread in threads:
                thread.join(timeout=10)

            self.assertTrue(all(not thread.is_alive() for thread in threads))
            self.assertEqual(len(harness.children), 1)
            self.assertEqual(sum(outcome is None for outcome in outcomes), 1)
            errors = [outcome for outcome in outcomes if outcome is not None]
            self.assertEqual(len(errors), 1)
            self.assertIsInstance(errors[0], RuntimeError)
            self.assertEqual(str(errors[0]), "server is already running")
            self.assertTrue(server.is_running)
            server.stop(timeout=5)

    def test_stop_is_idempotent(self) -> None:
        with _PopenHarness() as harness:
            server = ServerProcess(ServeConfig())
            server.start()
            child = harness.children[0]

            server.stop(timeout=5)
            server.stop(timeout=5)

            self.assertEqual(child.terminate_calls, 1)
            self.assertIsNotNone(child.poll())
            self.assertFalse(server.is_running)
            self.assertIsNone(server.pid)

    def test_wait_after_stop_returns_exit_status(self) -> None:
        with _PopenHarness() as harness:
            server = ServerProcess(ServeConfig())
            server.start()
            server.stop(timeout=5)

            self.assertEqual(len(harness.children), 1)
            self.assertIs(type(server.wait()), int)

    def test_wait_before_start_raises(self) -> None:
        server = ServerProcess(ServeConfig())
        self.assertIsNone(server.pid)
        with self.assertRaises(RuntimeError):
            server.wait()

    def test_wait_is_idempotent(self) -> None:
        child_code = "import time; time.sleep(0.1); raise SystemExit(23)"
        with _PopenHarness(child_code) as harness:
            server = ServerProcess(ServeConfig())
            server.start()

            first_code = server.wait()
            second_code = server.wait()

            self.assertEqual(first_code, 23)
            self.assertEqual(second_code, first_code)
            self.assertFalse(server.is_running)
            self.assertIsNone(server.pid)
            self.assertEqual(len(harness.children), 1)

    def test_stop_and_wait_race_has_no_double_signal_and_no_misleading_error(self) -> None:
        with _PopenHarness() as harness:
            server = ServerProcess(ServeConfig())
            server.start()
            child = harness.children[0]
            barrier = threading.Barrier(2)
            result_lock = threading.Lock()
            errors: list[BaseException] = []
            exit_codes: list[int] = []

            def stop_together() -> None:
                try:
                    barrier.wait(timeout=5)
                    server.stop(timeout=5)
                except BaseException as exc:
                    with result_lock:
                        errors.append(exc)

            def wait_together() -> None:
                try:
                    barrier.wait(timeout=5)
                    code = server.wait()
                    with result_lock:
                        exit_codes.append(code)
                except BaseException as exc:
                    with result_lock:
                        errors.append(exc)

            threads = [
                threading.Thread(target=stop_together),
                threading.Thread(target=wait_together),
            ]
            for thread in threads:
                thread.start()
            for thread in threads:
                thread.join(timeout=10)

            self.assertTrue(all(not thread.is_alive() for thread in threads))
            self.assertEqual(errors, [])
            self.assertEqual(len(exit_codes), 1)
            self.assertIs(type(exit_codes[0]), int)
            self.assertEqual(server.wait(), exit_codes[0])
            self.assertEqual(child.terminate_calls, 1)

    def test_restart_after_stop_leaves_no_orphan(self) -> None:
        with _PopenHarness() as harness:
            server = ServerProcess(ServeConfig())
            server.start()
            first_child = harness.children[0]
            server.stop(timeout=5)
            self.assertIsNotNone(first_child.poll())

            server.start()
            self.assertEqual(len(harness.children), 2)
            live_children = sum(
                child.poll() is None for child in harness.children
            )
            self.assertEqual(live_children, 1)
            self.assertIsNotNone(server.pid)
            self.assertTrue(server.is_running)
            server.stop(timeout=5)


if __name__ == "__main__":
    unittest.main()
