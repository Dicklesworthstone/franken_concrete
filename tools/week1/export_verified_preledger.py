"""Emit exact verified pre-ledger JSONL for the Rust replay example, pinned by caller SHA-256."""
import argparse
import functools
import hashlib
import sys
from pathlib import Path

# Support python3 -I without importing from the caller's working directory.
sys.path.insert(0, str(Path(__file__).resolve().parent))
from preledger import DIGEST, Refusal, canonical, load_snapshot, read_tape


def export(tape, expected, output):
    if not DIGEST.fullmatch(expected):
        raise ValueError("expected tape SHA-256 must be 64 lowercase hex digits")
    rows = read_tape(tape, functools.lru_cache(maxsize=16)(load_snapshot))
    if not rows:
        raise Refusal(222, "empty forecast tape")
    # read_tape checked each canonical line against its original bytes and preserves order.
    # Reuse that verified snapshot, even if another process replaces the path after verification.
    digest = hashlib.sha256()
    for row in rows.values():
        digest.update(canonical(row) + b"\n")
    if digest.hexdigest() != expected:
        raise Refusal(222, "forecast tape differs from the expected SHA-256")
    for row in rows.values():
        output.write(canonical(row) + b"\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("tape", type=Path)
    parser.add_argument("expected_sha256")
    args = parser.parse_args()
    try:
        export(args.tape, args.expected_sha256, sys.stdout.buffer)
    except Refusal as err:
        print(err, file=sys.stderr)
        sys.exit(err.exit_class)
    except (OSError, ValueError, TypeError, KeyError, ArithmeticError) as err:
        parser.exit(2, f"{err}\n")
