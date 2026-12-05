"""Emit exact verified pre-ledger JSONL for the Rust replay example, pinned by caller SHA-256."""
import argparse
import hashlib
import sys
from pathlib import Path

# Support python3 -I without importing from the caller's working directory.
sys.path.insert(0, str(Path(__file__).resolve().parent))
from preledger import DIGEST, Refusal, canonical
from witness import read_records, status, tape_rows, witness_path


def read_pinned_tape(tape, expected_sha256):
    """Reproduce the lane's complete batches and return rows in the original wire order."""
    if not DIGEST.fullmatch(expected_sha256):
        raise ValueError("expected tape SHA-256 must be 64 lowercase hex digits")
    try:
        rows = tape_rows(tape)
    except (ValueError, TypeError, KeyError) as err:
        # Lane readers load their own Refusal classes. Preserve their wire refusal and exit code.
        if hasattr(err, "exit_class"):
            raise
        raise Refusal(222, f"invalid forecast tape: {err}") from err
    if not rows:
        raise Refusal(222, "empty forecast tape")
    # All lane readers compare canonical bytes with the source. Hash this verified snapshot
    # and export the same rows even if the tape is replaced after the reader closes it.
    digest = hashlib.sha256()
    for row in rows.values():
        digest.update(canonical(row) + b"\n")
    if digest.hexdigest() != expected_sha256:
        raise Refusal(222, "forecast tape differs from the expected SHA-256")
    return rows


def export(tape, expected, output, witness_sha256=None):
    rows = read_pinned_tape(tape, expected)
    if witness_sha256 is not None:
        if not DIGEST.fullmatch(witness_sha256):
            raise ValueError("expected witness SHA-256 must be 64 lowercase hex digits")
        try:
            records = read_records(witness_path(tape))
            if not records:
                raise ValueError("missing or empty witness sidecar")
            states = status(tape, records=records, rows=rows)
            sidecar = b"".join(canonical(record) + b"\n" for record in records)
            if hashlib.sha256(sidecar).hexdigest() != witness_sha256:
                raise ValueError("witness sidecar differs from the expected SHA-256")
        except (ValueError, KeyError, TypeError, ArithmeticError) as err:
            raise Refusal(222, f"invalid forecast witnesses: {err}") from err
        # Frame the exact sidecar and tape for the importer only after both pins and all tokens verify.
        header = {"witness_bytes": str(len(sidecar)), "witness_records": str(len(records)),
                  "witnessed_before_cutoff": str(sum(state == "Witnessed" for state, _ in states.values()))}
        output.write(canonical(header) + b"\n")
        output.write(sidecar)
    for row in rows.values():
        output.write(canonical(row) + b"\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("tape", type=Path)
    parser.add_argument("expected_sha256")
    parser.add_argument("--witness-sha256", help="emit a framed export including the pinned timestamp sidecar")
    args = parser.parse_args()
    try:
        export(args.tape, args.expected_sha256, sys.stdout.buffer, args.witness_sha256)
    except (OSError, ValueError, TypeError, KeyError, ArithmeticError) as err:
        parser.exit(getattr(err, "exit_class", 2), f"{err}\n")
