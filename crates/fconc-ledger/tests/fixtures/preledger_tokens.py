#!/usr/bin/env python3
"""Mints the witness lines in preledger_tokens.json, which no real timestamp authority would sign.

They are all for the first forecast of archive/forecasts/rl-con-03.jsonl and come from a made-up authority with
worthless keys (tools/week1/fixture_pki.py). `verdict` is what tools/week1/witness.py says about each line when it
trusts that authority, and tests/preledger.rs demands the same of the Rust verifier. Usage: python3 -I <this file>
"""

import base64
import contextlib
import datetime as dt
import importlib.util
import json
from pathlib import Path
import random
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
TAPE = ROOT / "archive/forecasts/rl-con-03.jsonl"
NONCE = 1276
SECOND, MINUTE, HOUR = dt.timedelta(seconds=1), dt.timedelta(minutes=1), dt.timedelta(hours=1)


def load(name):
    spec = importlib.util.spec_from_file_location(name, ROOT / f"tools/week1/{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


pki = load("fixture_pki")
w = pki.w


class Key(pki.Key):
    """A 2048-bit key: the Rust verifier takes no shorter one."""

    def __init__(self, rng):
        p = q = 1
        while (p * q).bit_length() != 2048:
            p, q = pki.prime(1024, rng), pki.prime(1024, rng)
        self.n, self.e, self.d = p * q, 65537, pow(65537, -1, (p - 1) * (q - 1))


def main():
    with TAPE.open() as stream:
        row = json.loads(stream.readline())
    digest, registration = row["sha256"], row["registration"]
    recorded, cutoff = w.utc(registration["recorded_at"]), w.utc(registration["information_cutoff"])
    recorded = recorded.replace(microsecond=0)
    rng = random.Random(NONCE)
    root, tsa, middle, other = (Key(rng) for _ in range(4))
    stamping = {"eku": [w.TIMESTAMPING], "years": (2020, 2040)}
    trusted = pki.cert("Root", root, "Root", root, 1, ca=True, years=(2020, 2040))
    direct = pki.cert("TSA", tsa, "Root", root, 2, **stamping)
    # Each signer with the certificates it brings; the issuer's name and the serial number say which one signed.
    signers = {
        "direct": ("Root", 2, [direct]),
        "through an authority": ("Middle", 5, [pki.cert("TSA", tsa, "Middle", middle, 5, **stamping),
                                               pki.cert("Middle", middle, "Root", root, 4, ca=True, years=(2020, 2040))]),
        "through no authority": ("Middle", 5, [pki.cert("TSA", tsa, "Middle", middle, 5, **stamping),
                                               pki.cert("Middle", middle, "Root", root, 4, years=(2020, 2040))]),
        "not for timestamps": ("Root", 3, [pki.cert("TSA", tsa, "Root", root, 3, years=(2020, 2040))]),
        "expired": ("Root", 6, [pki.cert("TSA", tsa, "Root", root, 6, eku=[w.TIMESTAMPING], years=(2020, 2021))]),
        "foreign root": ("Root", 7, [pki.cert("TSA", tsa, "Root", other, 7, **stamping)]),
        "without its certificate": ("Root", 2, []),
    }
    lines = []

    def line(name, signer, at, *, key=tsa, accuracy=b"", nonce=NONCE, target=digest, **stated):
        issuer, serial, certs = signers[signer]
        token = pki.token(bytes.fromhex(target), nonce, key, issuer, serial, certs, gen=at, accuracy=accuracy)
        exact = w.stamp(at + (dt.timedelta(milliseconds=1500) if accuracy else dt.timedelta(0)))
        record = {"schema": w.SCHEMA, "registration_sha256": digest, "tsa": "fixture", "tsa_url": "fixture:tokens",
                  "nonce": str(NONCE), "requested_at": w.stamp(at), "token": base64.b64encode(token).decode(),
                  "gen_time": w.stamp(at), "t_hi": exact, "serial": "63", **stated}
        lines.append({"name": name, "record": record})

    line("on time", "direct", recorded + MINUTE)
    line("on time, through an authority", "through an authority", recorded + MINUTE)
    line("in the last second", "direct", cutoff - SECOND)
    line("at the cutoff", "direct", cutoff)
    line("an hour late", "direct", cutoff + HOUR)
    # One and a half seconds of accuracy: the token may have been made after the cutoff.
    accuracy = pki.seq(w.enc_int(1), w.enc(0x80, (500).to_bytes(2, "big")))
    line("too inexact near the cutoff", "direct", cutoff - 2 * SECOND, accuracy=accuracy)
    line("inexact and early enough", "direct", cutoff - 3 * SECOND, accuracy=accuracy)
    line("an hour late, with an earlier time beside it", "direct", cutoff + HOUR,
         gen_time=w.stamp(recorded + MINUTE), t_hi=w.stamp(recorded + MINUTE))
    line("before the forecast was written", "direct", recorded - MINUTE)
    line("for another forecast", "direct", recorded + MINUTE, target="ab" * 32)
    line("for another request", "direct", recorded + MINUTE, nonce=NONCE + 1)
    line("signed with another key", "direct", recorded + MINUTE, key=other)
    for signer in ("through no authority", "not for timestamps", "expired", "foreign root", "without its certificate"):
        line(signer, signer, recorded + MINUTE)

    @contextlib.contextmanager
    def trusting():
        with patch.object(w, "anchor", lambda *_: w.Cert(trusted)):
            yield

    scratch = HERE / "preledger_tokens.witness.tmp"
    for entry in lines:
        scratch.write_bytes(w.canonical(entry["record"]) + b"\n")
        try:
            with trusting():
                records = w.read_records(scratch)
            entry["verdict"] = w.status(TAPE, records=records, rows={0: row})[digest][0]
        except w.WitnessError as error:
            entry["verdict"], entry["why"] = "Refused", str(error).split(": ", 1)[-1]
        finally:
            scratch.unlink()
    out = {"made_by": Path(__file__).name, "forecast": digest, "root": base64.b64encode(trusted).decode(), "lines": lines}
    (HERE / "preledger_tokens.json").write_text(json.dumps(out, indent=1, sort_keys=True) + "\n")
    for entry in lines:
        print(f"{entry['verdict']:12} {entry['name']}  {entry.get('why', '')}")


if __name__ == "__main__":
    main()
