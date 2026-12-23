"""Tests of tools/no_network.py. The filter is stepped through on every system; the kernel applies it only on Linux."""
import pathlib
import signal
import subprocess
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import no_network as nn  # noqa: E402

TOOL = pathlib.Path(nn.__file__)
AF_INET, AF_INET6, AF_NETLINK = 2, 10, 16


def answer(rows, machine, number, argument=0):
    """What the filter returns for one call."""
    seen, at, value = {nn.MACHINE: machine, nn.NUMBER: number, nn.FIRST_ARGUMENT: argument}, 0, None
    while True:
        code, true, false, k = rows[at]
        at += 1
        if code == nn.LOAD:
            value = seen[k]
        elif code == nn.RETURN:
            return k
        else:
            at += true if (value == k if code == nn.EQUAL else value >= k) else false


def python(code, *before):
    return subprocess.run([*before, sys.executable, "-I", "-c", code], capture_output=True, text=True)


class Filter(unittest.TestCase):
    def test_only_local_sockets_pass(self):
        for machine, (kernel_number, socket) in nn.CALLS.items():
            rows = nn.filter_for(machine)
            ask = lambda number, argument=0: answer(rows, kernel_number, number, argument)
            with self.subTest(machine):
                self.assertEqual(ask(socket, nn.AF_UNIX), nn.ALLOW)
                for family in (0, AF_INET, AF_INET6, AF_NETLINK):
                    self.assertEqual(ask(socket, family), nn.KILL)
                self.assertEqual(ask(nn.IO_URING_SETUP), nn.KILL)
                self.assertEqual(ask(nn.OTHER_ABI + socket, nn.AF_UNIX), nn.KILL)
                for other in (0, 1, socket - 1, socket + 1, 59, 221, nn.IO_URING_SETUP - 1, nn.IO_URING_SETUP + 1):
                    self.assertEqual(ask(other, AF_INET), nn.ALLOW)
                self.assertEqual(answer(rows, kernel_number ^ 1, 0), nn.KILL)


OPEN = "import socket; socket.socket(socket.{}); print('open')"
SANDBOX = (sys.executable, "-I", str(TOOL))


@unittest.skipUnless(sys.platform == "linux", "the kernel's filter exists only on Linux")
class Kernel(unittest.TestCase):
    def test_a_network_socket_ends_the_program(self):
        for family in ("AF_INET", "AF_INET6"):
            self.assertEqual(python(OPEN.format(family)).stdout, "open\n")  # without the filter it opens
            p = python(OPEN.format(family), *SANDBOX)
            self.assertEqual((p.returncode, p.stdout), (-signal.SIGSYS, ""), p.stderr)

    def test_a_program_it_starts_is_ended_too(self):
        child = OPEN.format("AF_INET")
        p = python(f"import subprocess, sys; print(subprocess.run([sys.executable, '-I', '-c', {child!r}]).returncode)",
                   *SANDBOX)
        self.assertEqual((p.returncode, p.stdout), (0, f"{-signal.SIGSYS}\n"), p.stderr)

    def test_the_rest_works_as_before(self):
        self.assertEqual(python(OPEN.format("AF_UNIX"), *SANDBOX).stdout, "open\n")
        p = python("import sys; print(sum(range(10)), file=sys.stderr); sys.exit(7)", *SANDBOX)
        self.assertEqual((p.returncode, p.stderr), (7, "45\n"))


class Unavailable(unittest.TestCase):
    def test_without_a_filter_the_program_does_not_start(self):
        code = f"import sys; sys.path.insert(0, {str(TOOL.parent)!r}); import no_network as nn; nn.CALLS.clear(); " \
               "sys.exit(nn.main([sys.executable, '-c', 'print(1)']))"
        p = python(code)
        self.assertEqual((p.returncode, p.stdout), (125, ""), p.stderr)
        self.assertIn("was not started", p.stderr)

    def test_a_missing_program_is_reported(self):
        p = subprocess.run([*SANDBOX, "/no/such/program"], capture_output=True, text=True)
        self.assertEqual(p.returncode, 125)


if __name__ == "__main__":
    unittest.main()
