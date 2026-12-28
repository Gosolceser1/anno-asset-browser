"""Decoder child processes must release both ends of their pipes."""
import os
import subprocess
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import sound_decode_worker  # noqa: E402


class _Stream:
    def __init__(self):
        self.closed = 0

    def close(self):
        self.closed += 1


class _Process:
    def __init__(self, timeout=False):
        self.stdin = _Stream()
        self.stdout = _Stream()
        self.timeout = timeout
        self.waits = 0
        self.kills = 0

    def wait(self, timeout=None):
        self.waits += 1
        if self.timeout and self.waits == 1:
            raise subprocess.TimeoutExpired(["python"], timeout)
        return 0

    def kill(self):
        self.kills += 1


def worker(process):
    result = sound_decode_worker._Worker.__new__(sound_decode_worker._Worker)
    result.process = process
    return result


class WorkerCloseTests(unittest.TestCase):
    def test_closes_stdout_after_the_child_exits(self):
        process = _Process()
        worker(process).close()
        self.assertEqual(process.stdin.closed, 1)
        self.assertEqual(process.stdout.closed, 1)
        self.assertEqual(process.waits, 1)
        self.assertEqual(process.kills, 0)

    def test_closes_stdout_when_a_stuck_child_is_killed(self):
        process = _Process(timeout=True)
        worker(process).close()
        self.assertEqual(process.stdout.closed, 1)
        self.assertEqual(process.kills, 1)
        self.assertEqual(process.waits, 2)

    def test_pool_close_drops_every_worker(self):
        pool = sound_decode_worker.DecoderPool(workers=2)
        first, second = _Process(), _Process(timeout=True)
        pool._workers = [worker(first), worker(second)]
        pool.close()
        self.assertEqual(pool._workers, [])
        self.assertEqual(first.stdout.closed, 1)
        self.assertEqual(second.stdout.closed, 1)


if __name__ == "__main__":
    unittest.main()
