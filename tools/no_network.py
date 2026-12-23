#!/usr/bin/env python3
"""Run a program without a network (plan §28.7, GATE-OT-01 (c); Linux only).

    python3 -I tools/no_network.py PROGRAM [ARGUMENT ...]

The kernel ends the program, and every program it starts, the moment one of them opens a socket that is not local
(AF_UNIX). It dies of SIGSYS, which a shell shows as exit 159. Nothing else changes: same files, same user, same output,
and the program's own exit.

Local sockets stay allowed, because `fconc doctor` asks the sealer over one. So this keeps an honest program off the
network. It is no prison for a hostile one, which could ask another process on the machine to send something.

Exit 125: the filter could not be installed, and the program was not started.
"""
import ctypes
import os
import platform
import sys

CALLS = {"x86_64": (0xC000003E, 41), "aarch64": (0xC00000B7, 198)}  # the kernel's number for the machine; socket()
IO_URING_SETUP = 425  # on every machine; it can open sockets without calling socket()
OTHER_ABI = 0x40000000  # x86-64's second way to number the calls
AF_UNIX = 1
LOAD, EQUAL, AT_LEAST, RETURN = 0x20, 0x15, 0x35, 0x06  # the filter's instructions
ALLOW, KILL = 0x7FFF0000, 0x80000000
NUMBER, MACHINE, FIRST_ARGUMENT = 0, 4, 16  # places in what the filter sees
NO_NEW_PRIVS, SET_SECCOMP, MODE_FILTER = 38, 22, 2


def filter_for(machine):
    """The filter as (instruction, jump if true, jump if false, operand); a jump counts from the next line."""
    kernel_number, socket = CALLS[machine]
    return [
        (LOAD, 0, 0, MACHINE),
        (EQUAL, 0, 7, kernel_number),
        (LOAD, 0, 0, NUMBER),
        (AT_LEAST, 5, 0, OTHER_ABI),
        (EQUAL, 4, 0, IO_URING_SETUP),
        (EQUAL, 0, 2, socket),
        (LOAD, 0, 0, FIRST_ARGUMENT),
        (EQUAL, 0, 1, AF_UNIX),
        (RETURN, 0, 0, ALLOW),
        (RETURN, 0, 0, KILL),
    ]


class Line(ctypes.Structure):
    _fields_ = [("code", ctypes.c_ushort), ("true", ctypes.c_ubyte), ("false", ctypes.c_ubyte), ("k", ctypes.c_uint32)]


class Program(ctypes.Structure):
    _fields_ = [("length", ctypes.c_ushort), ("lines", ctypes.POINTER(Line))]


def close_the_network():
    """Installs the filter in this process, for good."""
    if sys.platform != "linux" or platform.machine() not in CALLS:
        raise OSError(f"no filter for {sys.platform} on {platform.machine()}")
    rows = filter_for(platform.machine())
    program = Program(len(rows), (Line * len(rows))(*(Line(*row) for row in rows)))
    prctl = ctypes.CDLL(None, use_errno=True).prctl
    zero = ctypes.c_ulong(0)
    for what, value, last in ((NO_NEW_PRIVS, 1, zero), (SET_SECCOMP, MODE_FILTER, ctypes.byref(program))):
        if prctl(ctypes.c_int(what), ctypes.c_ulong(value), last, zero, zero) != 0:
            raise OSError(ctypes.get_errno(), f"prctl {what}: {os.strerror(ctypes.get_errno())}")


def main(argv):
    if not argv:
        print(__doc__, file=sys.stderr)
        return 2
    try:
        os.closerange(3, max(65536, os.sysconf("SC_OPEN_MAX")))  # a connection that somebody left open would be a way out
        close_the_network()
        os.execvp(argv[0], argv)
    except OSError as e:
        print(f"no_network: {argv[0]} was not started: {e}", file=sys.stderr)
        return 125


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
