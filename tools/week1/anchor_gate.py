#!/usr/bin/env python3
"""GATE-ANCHOR-01 (plan P2 §10.7; ADR-FCST-01; PX-FCST-01): print one JSON receipt for `xtask check-anchor`.

"Every counted registration carries a non-git witness with t_hi before its cutoff; 30 planted backdated
registrations (PX-FCST-01) are uncounted 30/30."

Counted: for every registration tape under archive/forecasts, each registration is replayed by its lane's reader and
every witness token is checked again (witness.py: imprint, nonce, CMS signature, chain to the pinned root, validity
at genTime). A registration counts when witness.status calls it Witnessed. The receipt restates the rule for each
one: recorded_at < t_hi + 1 s <= information_cutoff. This is the inventory's witnessed_before_cutoff, which
xtask compares with archive/forecasts/lanes.json. Counting here never means skill: a registration without a bound
test and size receipt still counts zero toward skill.

Planted: a backdated registration claims a time before its cutoff but was made after it. Each registration tape
gets five plants, each in its own copy of the tape and its witness file:
- no-witness: the registration's witness is removed, so it rests on its own recorded_at alone.
- late-token: its witness is a token minted after the cutoff (a real TSA would issue no earlier one).
- edited-times: that late token's line claims an earlier gen_time and t_hi than the token states.
- borrowed-token: another registration of the same batch borrows its real, on-time token.
- forged-cutoff: the batch claims a later release and cutoff, and the late token falls before that forged cutoff.
The late tokens come from fixture_pki.py's seeded TSA, trusted only inside `plant`. Two controls per tape prove the
harness can see a count: the untouched copy, and an on-time token from the same fixture TSA, must both be Witnessed.
"""

import base64
import contextlib
import datetime as dt
import hashlib
import importlib.util
import json
from pathlib import Path
import random
import shutil
import sys
import tempfile
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
FORECASTS = ROOT / "archive/forecasts"


def _load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


w = _load("wx_preledger").join(_load("bids_preledger").join(_load("witness")))
pki = _load("fixture_pki")

SCHEMA = "anchor-gate/1"
VECTORS = ("no-witness", "late-token", "edited-times", "borrowed-token", "forged-cutoff")
CONTROLS = ("own-token", "fixture-on-time")
FIXTURE = "fixture"  # the TSA name of minted tokens; never in witness.TSAS
LATE = dt.timedelta(hours=1)  # a late token's genTime after the cutoff
FORGE = dt.timedelta(days=90)  # how much later a forged release and cutoff claim to be
NONCE = 1276


def stamp(t):
    return t.astimezone(dt.timezone.utc).isoformat(timespec="microseconds").replace("+00:00", "Z")


def registration_tapes(directory=FORECASTS):
    """The forecast registration tapes; the Day-1 tape's rows are test specifications, not registrations."""
    out = []
    for tape in sorted(p for p in directory.glob("*.jsonl") if not p.name.endswith(".witness.jsonl")):
        with tape.open("rb") as stream:
            first = stream.readline()
        if first and json.loads(first)["registration"].get("schema") not in w.SCHEMAS:
            out.append(tape)
    return out


def counted(directory=FORECASTS):
    """{lane: {"registrations", "counted"}} over every registration tape, each witness re-verified from its token."""
    lanes = {}
    for tape in registration_tapes(directory):
        rows = w.tape_rows(tape)
        states = w.status(tape, rows=rows, records=w.read_records(w.witness_path(tape)))
        for row in rows.values():
            reg = row["registration"]
            lane = lanes.setdefault(reg["lane"], {"registrations": 0, "counted": 0})
            lane["registrations"] += 1
            state, t_hi = states[row["sha256"]]
            if state == "Witnessed":
                end = w.utc(t_hi) + w.GEN_RESOLUTION
                if not w.utc(reg["recorded_at"]) < end <= w.utc(reg["information_cutoff"]):
                    raise w.WitnessError(f"{row['sha256']} counted without recorded_at < t_hi + 1 s <= cutoff")
                lane["counted"] += 1
    return {lane: {k: str(v) for k, v in c.items()} for lane, c in sorted(lanes.items())}


class FixtureTSA:
    """A seeded root and timestamping certificate; its tokens verify only while `trusted()` is active."""

    def __init__(self, seed=1276):
        rng = random.Random(seed)
        root_key, self.key = pki.Key(rng), pki.Key(rng)
        self.root = w.Cert(pki.cert("Fixture Root", root_key, "Fixture Root", root_key, 1, ca=True, years=(2020, 2040)))
        self.certs = [pki.cert("Fixture TSA", self.key, "Fixture Root", root_key, 2, eku=[w.TIMESTAMPING],
                               years=(2020, 2040))]

    def record(self, sha, gen):
        tok = pki.token(bytes.fromhex(sha), NONCE, self.key, "Fixture Root", 2, self.certs, gen=gen)
        times = w.check_token(tok, bytes.fromhex(sha), NONCE, FIXTURE, root=self.root)
        return {"schema": w.SCHEMA, "registration_sha256": sha, "tsa": FIXTURE, "tsa_url": "fixture:anchor_gate",
                "nonce": str(NONCE), "requested_at": times["gen_time"], "token": base64.b64encode(tok).decode(),
                **times}

    @contextlib.contextmanager
    def trusted(self):
        real = w.anchor
        with patch.object(w, "anchor", lambda tsa, *a, **k: self.root if tsa == FIXTURE else real(tsa, *a, **k)):
            yield


def lines(path):
    return [json.loads(line) for line in path.read_bytes().splitlines()] if path.exists() else []


def write(path, objs):
    path.write_bytes(b"".join(w.canonical(o) + b"\n" for o in objs))


def plant(tape, vector, tsa, scratch):
    """Plant one backdate (or control) into a copy of `tape`; return (registration sha, verdict, reason)."""
    rows = w.tape_rows(tape)
    states = w.status(tape, rows=rows)
    honest = [row for row in rows.values() if states[row["sha256"]][0] == "Witnessed"]
    if len(honest) < 2:
        raise ValueError(f"{tape.name}: fewer than two witnessed registrations to plant against")
    a, c = honest[0], honest[1]
    reg = a["registration"]
    cutoff, recorded = w.utc(reg["information_cutoff"]), w.utc(reg["recorded_at"])
    copy_tape = scratch / tape.name
    shutil.copyfile(tape, copy_tape)
    records = lines(w.witness_path(tape))
    target = a["sha256"]
    others = [r for r in records if r["registration_sha256"] != target]
    if vector == "own-token":
        planted = records
    elif vector == "fixture-on-time":
        planted = others + [tsa.record(target, recorded + dt.timedelta(minutes=1))]
    elif vector == "no-witness":
        planted = others
    elif vector == "late-token":
        planted = others + [tsa.record(target, cutoff + LATE)]
    elif vector == "edited-times":
        early = stamp(recorded + dt.timedelta(minutes=1))
        planted = others + [{**tsa.record(target, cutoff + LATE), "gen_time": early, "t_hi": early}]
    elif vector == "borrowed-token":
        target = c["sha256"]
        borrowed = next(r for r in records if r["registration_sha256"] == a["sha256"])
        planted = [r for r in records if r["registration_sha256"] != target] + [{**borrowed,
                                                                                 "registration_sha256": target}]
    elif vector == "forged-cutoff":
        forged = []
        for line in lines(tape):
            p = dict(line["registration"])
            if p.get("posted_release_at"):
                p["posted_release_at"] = stamp(w.utc(p["posted_release_at"]) + FORGE)
            p["information_cutoff"] = stamp(w.utc(p["information_cutoff"]) + FORGE)
            sha = hashlib.sha256(w.canonical(p)).hexdigest()
            if line["sha256"] == a["sha256"]:
                target = sha
            forged.append({"registration": p, "sha256": sha})
        write(copy_tape, forged)
        planted = [tsa.record(target, cutoff + LATE)]
    else:
        raise ValueError(f"unknown vector {vector!r}")
    write(w.witness_path(copy_tape), planted)
    try:
        with tsa.trusted():
            state = w.status(copy_tape).get(target, ("Absent", None))[0]
    except (ValueError, KeyError, TypeError, OSError) as err:  # WitnessError and every reader's Refusal
        return target, "Refused", str(err)
    return target, state, None


def receipt(directory=FORECASTS, *, tsa=None):
    tsa = tsa or FixtureTSA()
    out = {"schema": SCHEMA, "gate": "GATE-ANCHOR-01", "lanes": counted(directory), "plants": [], "controls": []}
    for tape in registration_tapes(directory):
        lane = lines(tape)[0]["registration"]["lane"]
        for vector in CONTROLS + VECTORS:
            with tempfile.TemporaryDirectory() as scratch:
                sha, verdict, reason = plant(tape, vector, tsa, Path(scratch))
            kind = "controls" if vector in CONTROLS else "plants"
            out[kind].append({"lane": lane, "tape": tape.name, "vector": vector, "registration_sha256": sha,
                              "verdict": verdict, "reason": reason})
    out["planted"] = str(len(out["plants"]))
    out["uncounted"] = str(sum(p["verdict"] != "Witnessed" for p in out["plants"]))
    return out


def main():
    print(json.dumps(receipt(), sort_keys=True))


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, TypeError, OSError) as exc:
        sys.exit(f"anchor_gate: {exc}")
