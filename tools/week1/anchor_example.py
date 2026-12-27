#!/usr/bin/env python3
"""The same anchor as `fconc ledger anchor`, worked out by other code, and the timestamp of its example.

`text CELL SEQ LAST ROOT` prints the line for a ledger's checkpoint. `stamp` sends the digest of the example's line to
the timestamp authority, unless it has an answer, and keeps the answer; nothing but the digest leaves the machine.
The example is the ledger that `cargo run -p fconc-ledger --example durable_journal` makes, so its checkpoint stands in
the README. `test_anchor_example.py` holds the stored files to this code, and `crates/fconc-cli/tests/ledger_anchor.rs`
runs the command on them: if the two programs made one byte differently, the command would not take the answer.
"""
import argparse
import hashlib
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import witness

FOLDER = HERE.parents[1] / "fixtures/ledger"
EXAMPLE = ("1", "2", "a169693130c590529a01f775ae50759dd26a40b3998df56f3537bde86664551f",
           "e0e768578ed67bb754f86ad8ea4c19db3856db66bf60d42cbc72f49bb4ea075b")


def text(cell, seq, last, root):
    """The canonical line, as bytes without a newline."""
    return witness.canonical({"cell": cell, "last": last, "root": root, "schema": "ledger-anchor/1", "seq": seq})


def nonce(digest):
    """The number in the request, which follows from the digest."""
    return int.from_bytes(hashlib.sha256(b"fconc ledger anchor\0" + digest).digest()[:8], "big") >> 1


def request(line):
    digest = hashlib.sha256(line).digest()
    return witness.request(digest, nonce(digest))


def signed(line, answer):
    """What the answer says about the line: the authority's time, that time plus its accuracy, and the serial number."""
    digest = hashlib.sha256(line).digest()
    return witness.check_token(witness.token_from_response(answer), digest, nonce(digest), "digicert")


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = parser.add_subparsers(dest="action", required=True)
    show = sub.add_parser("text")
    for part in ("cell", "seq", "last", "root"):
        show.add_argument(part)
    sub.add_parser("stamp")
    args = parser.parse_args()
    if args.action == "text":
        print(text(args.cell, args.seq, args.last, args.root).decode())
        return
    line, kept = text(*EXAMPLE), FOLDER / "toy_anchor.tsr"
    if not kept.exists():
        answer = witness.post(witness.TSAS["digicert"][0], request(line))
        print(signed(line, answer))
        FOLDER.mkdir(exist_ok=True)
        (FOLDER / "toy_anchor.txt").write_bytes(line + b"\n")
        kept.write_bytes(answer)


if __name__ == "__main__":
    main()
