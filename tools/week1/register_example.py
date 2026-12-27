#!/usr/bin/env python3
"""The same lines as `fconc forecast register`, worked out by other code, and the timestamps of its example.

`lines ARTIFACT LANE PERIOD` prints the forecast lines that the command must make. `stamp` sends the digest of each
line that has no answer yet to the timestamp authority and keeps the answer as `<digest>.tsr` in a folder; nothing but
the digest leaves the machine. `test_register_example.py` holds the example's stored answers to these lines, and
`crates/fconc-cli/tests/forecast_register.rs` runs the command on the same files: if the two programs made one byte
differently, the command would not find the answers.
"""
import argparse
import hashlib
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import datetime as dt
import witness

ROOT = HERE.parents[1]
TERMS = ROOT / "archive/forecasts/terms.json"
EXAMPLE = (ROOT / "fixtures/forecast/round_guess.json", "RL-CON-04", "2026-11")
TOKENS = ROOT / "fixtures/forecast/round_guess"


def cutoff(rule, period, release):
    """The last moment at which a forecast for the period can count."""
    if rule == "T-2d":
        return witness.utc(release) - dt.timedelta(days=2)
    year, part = period.split("-")
    first = 3 * int(part[1]) - 2 if part[0] == "Q" else int(part)
    last = first + 2 if part[0] == "Q" else first
    if rule == "M+0d":
        return dt.datetime(int(year), first, 1, tzinfo=dt.timezone.utc)
    after = dt.datetime(int(year) + last // 12, last % 12 + 1, 1, tzinfo=dt.timezone.utc)
    return after + dt.timedelta(days={"M+45d": 44, "Q+15d": 14}[rule])


def lines(artifact, lane, period):
    """One canonical line for each forecast of the file, as bytes without a newline."""
    given = json.loads(artifact.read_bytes())
    (terms,) = [entry for entry in json.loads(TERMS.read_bytes())["lanes"] if entry["lane"] == lane]
    release = terms["releases"].get(period, given.get("posted_release_at"))
    end = cutoff(terms["cutoff_rule"], period, release)
    recorded = witness.utc(given["recorded_at"])
    out = []
    for row in given["forecasts"]:
        registration = {
            **{key: terms[key] for key in ("basis", "cutoff_rule", "lane", "measurand", "resolution", "score", "unit")},
            **{key: given[key] for key in ("build_sha256", "forecaster", "input_snapshot_sha256", "learning_protocol")},
            "counted": "Late" if recorded >= end else "Unwitnessed",
            "information_cutoff": witness.stamp(end),
            "input_captured_at": witness.stamp(witness.utc(given["input_captured_at"])),
            "input_origin": "ObservedPublic",
            "posted_release_at": release and witness.stamp(witness.utc(release)),
            "quantiles": [{**quantile, "weight": "1"} for quantile in row["quantiles"]],
            "recorded_at": witness.stamp(recorded),
            "schema": "FMT-PRELEDGER-1", "series": row["series"], "size_receipt": None, "target_period": period,
            "witness_token": None, "world": "Shadow",
        }
        digest = hashlib.sha256(witness.canonical(registration)).hexdigest()
        out.append(witness.canonical({"registration": registration, "sha256": digest}))
    return out


def nonce(digest):
    """The number in the request, which follows from the digest."""
    return int.from_bytes(hashlib.sha256(b"fconc forecast register\0" + digest).digest()[:8], "big") >> 1


def request(digest):
    return witness.request(digest, nonce(digest))


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = parser.add_subparsers(dest="action", required=True)
    for action in ("lines", "stamp"):
        command = sub.add_parser(action)
        command.add_argument("artifact", type=Path)
        command.add_argument("lane")
        command.add_argument("period")
        if action == "stamp":
            command.add_argument("folder", type=Path)
    args = parser.parse_args()
    for line in lines(args.artifact, args.lane, args.period):
        if args.action == "lines":
            print(line.decode())
            continue
        digest = bytes.fromhex(json.loads(line)["sha256"])
        path = args.folder / f"{digest.hex()}.tsr"
        if not path.exists():
            answer = witness.post(witness.TSAS["digicert"][0], request(digest))
            print(path, witness.check_token(witness.token_from_response(answer), digest, nonce(digest), "digicert"))
            args.folder.mkdir(exist_ok=True)
            path.write_bytes(answer)


if __name__ == "__main__":
    main()
