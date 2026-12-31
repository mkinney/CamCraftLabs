"""Tests of corpus_memory.py on a /proc of our own. Original code."""
import os
import signal
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import corpus_memory as memory  # noqa: E402


class Look(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.proc, self.killed = folder.name, []

    def machine(self, free_mib, processes, swap_mib=None):
        swap = "" if swap_mib is None else f"SwapTotal: 8388608 kB\nSwapFree: {swap_mib * 1024} kB\n"
        self.put("meminfo", f"MemTotal: 16000000 kB\nMemAvailable: {free_mib * 1024} kB\n{swap}")
        for pid, parent, mib, *swapped in processes:  # Without `swapped`, status has no VmSwap line.
            os.mkdir(os.path.join(self.proc, str(pid)))
            out = "".join(f"VmSwap:\t{size * 1024} kB\n" for size in swapped)
            self.put(f"{pid}/status", f"Name:\tx\nPPid:\t{parent}\nVmRSS:\t{mib * 1024} kB\n{out}")

    def put(self, name, text):
        with open(os.path.join(self.proc, name), "w", encoding="utf-8") as f:
            f.write(text)

    def look(self):
        return memory.look(7, self.proc, lambda pid, sig: self.killed.append((pid, sig)))

    def test_with_enough_memory_nothing_is_stopped(self):
        self.machine(4000, [(20, 7, 9000)])
        self.assertIsNone(self.look())
        self.assertEqual(self.killed, [])

    def test_the_largest_of_its_own_processes_is_stopped_and_named(self):
        self.machine(1000, [(20, 7, 3000), (21, 7, 9000), (22, 1, 12000)])
        self.assertEqual(self.look(), "MEMORY 1000 MiB free, SolidCraft has 9000 MiB, 3000 MiB: "
                                      "the largest one is stopped")
        self.assertEqual(self.killed, [(21, signal.SIGKILL)])

    def test_free_swap_is_room_until_both_are_nearly_used_up(self):
        self.machine(500, [(20, 7, 14000)], swap_mib=8000)
        self.assertIsNone(self.look())
        self.put("meminfo", "MemAvailable: 512000 kB\nSwapFree: 512000 kB\n")
        self.assertEqual(self.look(), "MEMORY 1000 MiB free, SolidCraft has 14000 MiB: "
                                      "the largest one is stopped")
        self.assertEqual(self.killed, [(20, signal.SIGKILL)])

    def test_what_a_process_has_in_swap_is_its_memory_too(self):
        self.machine(500, [(20, 7, 5000, 7000), (21, 7, 6000)], swap_mib=500)
        self.assertEqual(memory.children(7, self.proc), [(12000 * 1024, 20), (6000 * 1024, 21)])
        self.assertEqual(self.look(), "MEMORY 1000 MiB free, SolidCraft has 12000 MiB, 6000 MiB: "
                                      "the largest one is stopped")
        self.assertEqual(self.killed, [(20, signal.SIGKILL)])

    def test_another_programs_memory_stops_nothing(self):
        self.machine(1000, [(22, 1, 12000)])
        self.assertIsNone(self.look())
        self.assertEqual(self.killed, [])


if __name__ == "__main__":
    unittest.main()
