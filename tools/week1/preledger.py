#!/usr/bin/env python3
"""Write and verify the RL-CON-03 unwitnessed forecast tape (plan §10.5, BD-002a)."""

import argparse
import datetime as dt
import fcntl
import functools
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import sys
import tempfile
from decimal import Decimal, localcontext, ROUND_HALF_EVEN

HERE = Path(__file__).resolve().parent
_binding = importlib.util.spec_from_file_location("inference_binding", HERE / "inference_binding.py")
binding = importlib.util.module_from_spec(_binding)
_binding.loader.exec_module(binding)
ROOT = HERE.parents[1]
MANIFEST = ROOT / "archive/first-print/MANIFEST.jsonl"
LANE = "RL-CON-03"
SERIES = ("WPU1322", "WPU1331", "WPU1332", "WPU1333", "WPU1334", "WPU1335")
LEVELS = ("0.1", "0.5", "0.9")
EMPIRICAL = "bls-12m-empirical-log-mom-v1"
SEASONAL = "bls-null0-seasonal-naive-log-mom-v1"
DIGEST = re.compile(r"[0-9a-f]{64}")
# Posted PPI release times (UTC) by reference month, from BLS's schedule
# (https://www.bls.gov/schedule/news_release/ppi.htm, read 2026-12-01). Every release is at 08:30 ET: 13:30 UTC under
# EST and 12:30 UTC under EDT (2027-03-14 to 2027-11-07). A registration's cutoff is two days before its target's
# release, so a release time the row could choose would let a registration made after the release claim a later
# cutoff and count (PX-FCST-01). A target missing here refuses until its posted time is added.
RELEASES = {
    "2026-10": "2026-11-13T13:30:00Z", "2026-11": "2026-12-15T13:30:00Z", "2026-12": "2027-01-14T13:30:00Z",
    "2027-01": "2027-02-12T13:30:00Z", "2027-02": "2027-03-12T13:30:00Z", "2027-03": "2027-04-14T12:30:00Z",
    "2027-04": "2027-05-13T12:30:00Z", "2027-05": "2027-06-11T12:30:00Z", "2027-06": "2027-07-15T12:30:00Z",
    "2027-07": "2027-08-10T12:30:00Z", "2027-08": "2027-09-10T12:30:00Z", "2027-09": "2027-10-15T12:30:00Z",
    "2027-10": "2027-11-12T13:30:00Z", "2027-11": "2027-12-15T13:30:00Z",
}


class Refusal(ValueError):
    """Wire refusal code and exit class for the Week-1 script."""
    def __init__(self, code, message):
        self.exit_class = {175: 3, 222: 8, 272: 8}[code]
        super().__init__(f"FCONC-REF-{code}: {message}")


def sha(data):
    return hashlib.sha256(data).hexdigest()


def canonical(obj):
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), allow_nan=False).encode("ascii")


def unique(pairs):
    obj = dict(pairs)
    if len(obj) != len(pairs):
        raise Refusal(175, "duplicate JSON key")
    return obj


def parse_json(data):
    return json.loads(data, object_pairs_hook=unique)


def instant(s):
    if not isinstance(s, str) or not re.fullmatch(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d{1,6})?Z", s, re.ASCII):
        raise ValueError("expected UTC timestamp YYYY-MM-DDThh:mm:ss[.ffffff]Z")
    return dt.datetime.fromisoformat(s[:-1] + "+00:00")


def stamp(d):
    return d.astimezone(dt.timezone.utc).isoformat(timespec="microseconds").replace("+00:00", "Z")


def month(s):
    if not isinstance(s, str) or not re.fullmatch(r"[0-9]{4}-(0[1-9]|1[012])", s) or s[:4] == "0000":
        raise ValueError("expected YYYY-MM")
    return int(s[:4]) * 12 + int(s[5:]) - 1


def load_snapshot(digest, *, root=ROOT, manifest=MANIFEST):
    """Resolve an exact capture; date-only research samples cannot establish an information cutoff."""
    if not isinstance(digest, str) or not DIGEST.fullmatch(digest):
        raise ValueError("expected lowercase SHA-256 of BLS snapshot")
    with manifest.open("rb") as stream:
        rows = [r for r in map(parse_json, stream)
                if r.get("sha256") == digest and r.get("lane") == LANE and r.get("store") == "repo"
                and r.get("source_id") == "BLS-01..08,14" and r.get("schema") == "first-print-capture/1"
                and r.get("fetch_outcome") == "Records" and r.get("captured_unix_us") is not None]
    if not rows:
        raise Refusal(272, "no timestamped successful BLS capture for digest")
    row = min(rows, key=lambda r: instant(r["captured_at"]))
    captured = instant(row["captured_at"])
    micros = (captured - dt.datetime(1970, 1, 1, tzinfo=dt.timezone.utc)) // dt.timedelta(microseconds=1)
    if row["captured_unix_us"] != micros:
        raise ValueError("inconsistent capture timestamps")
    path = (root / row["path"]).resolve()
    if not path.is_relative_to(root.resolve()):
        raise ValueError("snapshot path outside capture repository")
    raw = path.read_bytes()
    if len(raw) != row["bytes"] or sha(raw) != digest:
        raise Refusal(222, "capture bytes differ from manifest")
    obj = parse_json(raw)
    if obj["status"] != "REQUEST_SUCCEEDED":
        raise ValueError("unsuccessful BLS result")
    history = {}
    for series in obj["Results"]["series"]:
        key = series["seriesID"]
        if key not in SERIES:
            continue
        if key in history:
            raise ValueError(f"duplicate series {key}")
        points = {}
        for obs in series["data"]:
            if obs["period"] == "M13":  # BLS annual average
                continue
            if not re.fullmatch(r"M(0[1-9]|1[012])", obs["period"]):
                raise ValueError("invalid BLS monthly period")
            t = month(obs["year"] + "-" + obs["period"][1:])
            v = obs["value"]
            if t in points or not isinstance(v, str) or not re.fullmatch(r"[0-9]+(?:\.[0-9]+)?", v):
                raise ValueError(f"duplicate period or invalid index in {key}")
            points[t] = Decimal(v)
            if points[t] <= 0:
                raise ValueError(f"nonpositive index in {key}")
        history[key] = points
    if set(history) != set(SERIES):
        raise ValueError("required WPU series missing")
    return captured, history


def predictions(target, points):
    """Forecast exactly the next month. Gaps cannot masquerade as one-month changes."""
    if not points or max(points) != target - 1 or any(t not in points for t in range(target - 13, target)):
        raise ValueError("need 13 consecutive indices ending one month before target")
    with localcontext() as ctx:
        ctx.prec, ctx.rounding = 50, ROUND_HALF_EVEN
        changes = [(points[t] / points[t - 1]).ln() for t in range(target - 12, target)]
        # Inverse empirical CDF of twelve trailing log changes: ceil(12*q) for each level.
        ordered = sorted(changes)
        values = {EMPIRICAL: [ordered[i] for i in (1, 5, 10)], SEASONAL: [changes[0]] * 3}
        for protocol, qs in values.items():
            rounded = [v.quantize(Decimal("0.000000000001")) for v in qs]
            values[protocol] = [format(v.normalize(), "f") if v else "0" for v in rounded]
        return values


def registrations(snapshot, target, release, recorded, build, load):
    target_month = month(target)
    if month(release.strftime("%Y-%m")) <= target_month:
        raise ValueError("posted release must follow the reference month")
    cutoff = release - dt.timedelta(days=2)
    captured, history = load(snapshot)
    if captured > recorded or captured >= cutoff:
        raise ValueError("input unavailable at registration or cutoff")
    if not isinstance(build, str) or not DIGEST.fullmatch(build):
        raise ValueError("invalid build digest")
    rows = []
    for key in SERIES:
        for protocol, qs in predictions(target_month, history[key]).items():
            p = {
                "schema": "FMT-PRELEDGER-1", "lane": LANE, "target_period": target, "series": key,
                "measurand": "ln(PPI[t]/PPI[t-1])", "unit": "1", "basis": "BLS-WPU-first-print",
                "resolution": "BLS first published monthly PPI release, both indices from that vintage",
                "world": "Shadow", "input_origin": "ObservedPublic", "forecaster": "week1-bls-script",
                "learning_protocol": protocol, "build_sha256": build,
                "input_snapshot_sha256": snapshot, "input_captured_at": stamp(captured),
                "posted_release_at": stamp(release), "information_cutoff": stamp(cutoff),
                "recorded_at": stamp(recorded), "score": "QuantileScore",
                "quantiles": [{"level": q, "value": v, "weight": "1"} for q, v in zip(LEVELS, qs)],
                "size_receipt": None, "witness_token": None,
                "counted": "Late" if recorded >= cutoff else "Unwitnessed",
            }
            rows.append({"registration": p, "sha256": sha(canonical(p))})
    posted = RELEASES.get(target)
    if posted is None or instant(posted) != release:
        raise Refusal(222, f"posted release {stamp(release)} is not BLS's published time for {target} ({posted})")
    return rows


def key(row):
    p = row["registration"]
    return p["target_period"], p["learning_protocol"], p["series"]


def bind(rows, test_spec, receipt):
    if test_spec is not None:
        for row in rows:
            registration = row["registration"]
            registration["test_spec"] = test_spec
            registration["size_receipt"] = receipt
            row["sha256"] = sha(canonical(registration))
    return rows


def check_binding(test_spec, receipt, source):
    binding.check(test_spec, receipt, source, protocols=(EMPIRICAL, SEASONAL), series=SERIES,
                  canonical=canonical, parse=parse_json)


def read_binding(directory, receipt_digest, spec_bytes):
    if not isinstance(receipt_digest, str) or not DIGEST.fullmatch(receipt_digest):
        raise ValueError("invalid inference-size receipt digest")
    data = (directory / (receipt_digest + ".json")).read_bytes()
    if sha(data) != receipt_digest:
        raise ValueError("inference-size receipt digest mismatch")
    receipt = parse_json(data)
    harness = receipt["script_sha256"]
    if not isinstance(harness, str) or harness not in binding.HARNESSES:
        raise ValueError("unrecognized forecast-size harness digest")
    source = (directory / (harness + ".py")).read_bytes()
    check_binding(parse_json(spec_bytes), data, source)


def day1_timeline(lane=LANE):
    """Verified lane authority, ordered by the instant each TSA upper bound is available."""
    module = importlib.util.spec_from_file_location("witness", HERE / "witness.py")
    witness = importlib.util.module_from_spec(module)
    module.loader.exec_module(witness)
    day1 = witness.reader(lane, "FCST-DAY1-1")
    path = ROOT / day1.TAPE
    try:
        rows = day1.read_tape(path, root=ROOT)
        # If a seal has several valid tokens, use the earliest provable bound.
        records = sorted(witness.read_records(witness.witness_path(path)), key=lambda r: instant(r["t_hi"]))
        states = witness.status(path, rows=rows, records=records)
        base, amendment = rows[(lane,)], rows[(lane, "amendment")]
        times = []
        for row in (base, amendment):
            status, upper = states[row["sha256"]]
            if status != "Witnessed":
                raise ValueError("missing pre-cutoff witness for Day-1 record or amendment")
            times.append(instant(upper) + witness.GEN_RESOLUTION)
        return [(times[0], base["registration"]), (max(times), day1.testspec(rows, lane))]
    except (ValueError, OSError, KeyError, TypeError) as err:
        raise Refusal(222, f"invalid witnessed Day-1 authority for {lane}: {err}") from err


def effective_spec(timeline, recorded):
    """The initial seal takes effect first, followed by the witnessed nuisance amendment."""
    return next((spec for start, spec in reversed(timeline) if start <= recorded), None)


def check_seal(spec, digest, effective):
    if canonical(spec) != canonical(effective) or digest != effective["size_receipt"]["sha256"]:
        raise Refusal(222, "test specification or size receipt differs from the effective witnessed Day-1 record")


def read_tape(path, load, *, authority=day1_timeline):
    """Check canonical bytes, recompute both forecasts and reject duplicate or incomplete batches."""
    existing = {}
    if not path.exists():
        return existing

    @functools.lru_cache(maxsize=16)
    def reproduce(snapshot, target, release, recorded, build):
        return {key(r): r for r in registrations(snapshot, target, instant(release), instant(recorded), build, load)}

    verify_binding = functools.lru_cache(maxsize=16)(read_binding)
    sealed_timeline = functools.lru_cache(maxsize=1)(authority)
    accepted_binding = None
    first_release = None
    batches = {}
    with path.open("rb") as stream:
        for n, line in enumerate(stream, 1):
            try:
                row = parse_json(line)
                p = row["registration"]
                batch = (p["input_snapshot_sha256"], p["target_period"], p["posted_release_at"],
                         p["recorded_at"], p["build_sha256"])
                k = key(row)
                receipt = p["size_receipt"]
                expected = reproduce(*batch).get(k)
                sealed = effective_spec(sealed_timeline(), instant(p["recorded_at"])) if receipt is not None else None
                if receipt is not None:
                    if sealed is None and accepted_binding is None and first_release is not None and instant(p["recorded_at"]) >= first_release:
                        raise ValueError("Day-1 test first attached after a prior scheduled resolution")
                    if p.get("counted") != "Unwitnessed":
                        raise ValueError("a bound batch must precede its information cutoff")
                    spec = p["test_spec"]
                    spec_bytes = canonical(spec)
                    if sealed is None:
                        verify_binding(path.parent / "inference-size", receipt, spec_bytes)
                    else:
                        check_seal(spec, receipt, sealed)
                    if expected:
                        expected = bind([{"registration": dict(expected["registration"])}], spec, receipt)[0]
                    batch += (receipt, spec_bytes)
                current_binding = batch[5:] or None
                if sealed is None and accepted_binding is not None and accepted_binding != current_binding:
                    raise ValueError("registered test specification or size receipt changed")
                accepted_binding = current_binding
                release = instant(p["posted_release_at"])
                first_release = min(first_release, release) if first_release is not None else release
                if canonical(row) + b"\n" != line or k in existing or row != expected:
                    raise ValueError("duplicate, noncanonical, or unreproducible row")
                batches[batch] = batches.get(batch, 0) + 1
                existing[k] = row
            except Refusal:
                raise
            except (ValueError, OSError, TypeError, KeyError, AttributeError) as err:
                raise Refusal(222, f"invalid pre-ledger row {n}: {err}") from err
    if any(n != len(SERIES) * 2 for n in batches.values()):
        raise Refusal(222, "incomplete forecast batch")
    return existing


def append(tape, snapshot, target, release, now, *, load=load_snapshot, test_spec=None, size_receipt=None, day1=False):
    """Serialize writers and atomically publish a complete pair of forecasts across six series."""
    tape = tape.resolve()
    tape.parent.mkdir(parents=True, exist_ok=True)
    writer = Path(__file__).read_bytes()
    if day1 or (isinstance(test_spec, dict) and test_spec.get("schema") == "FCST-DAY1-1"):
        build = sha(canonical({name: sha((HERE / name).read_bytes())
                               for name in ("preledger.py", "day1_testspec.py", "witness.py")}))
    elif test_spec is None:
        build = sha(writer)
    else:
        # Commit to both program components with unambiguous boundaries; the receipt pins its own harness.
        build = sha(canonical({"preledger.py": sha(writer),
                               "inference_binding.py": sha((HERE / "inference_binding.py").read_bytes())}))
    load = functools.lru_cache(maxsize=16)(load)
    with tape.with_name(tape.name + ".lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        authority = functools.lru_cache(maxsize=1)(day1_timeline)
        existing = read_tape(tape, load, authority=authority)
        if day1 and (test_spec is not None or size_receipt is not None):
            raise ValueError("--day1 takes its specification and receipt from the sealed archive")
        if (test_spec is None) != (size_receipt is None):
            raise ValueError("--test-spec and --size-receipt must be supplied together")
        receipt_digest = sha(size_receipt) if size_receipt is not None else None
        wants_binding = day1 or size_receipt is not None
        timeline = authority() if wants_binding else ()
        prior = existing.get((target, EMPIRICAL, SERIES[0]))
        recorded = instant(prior["registration"]["recorded_at"]) if prior else now()
        sealed = effective_spec(timeline, recorded)
        if day1:
            if sealed is None:
                raise Refusal(222, "no witnessed Day-1 record effective at registration")
            test_spec, receipt_digest = sealed, sealed["size_receipt"]["sha256"]
        if sealed is not None:
            check_seal(test_spec, receipt_digest, sealed)
        elif size_receipt is not None:
            receipt = parse_json(size_receipt)
            harness = receipt.get("script_sha256") if isinstance(receipt, dict) else None
            if not isinstance(harness, str) or harness not in binding.HARNESSES:
                raise ValueError("unrecognized forecast-size harness digest")
            archived = tape.parent / "inference-size" / (harness + ".py")
            source = archived.read_bytes() if archived.exists() else (HERE / "forecast_size.py").read_bytes()
            check_binding(test_spec, size_receipt, source)
            # The legacy rehearsal can span a cutoff or seal; take the commit clock after its work.
            if prior is None:
                recorded = now()
                sealed = effective_spec(timeline, recorded)
                if sealed is not None:
                    check_seal(test_spec, receipt_digest, sealed)
        rows = bind(registrations(snapshot, target, release, recorded, build, load), test_spec, receipt_digest)
        if prior is not None:
            p = prior["registration"]
            if (p["input_snapshot_sha256"] != snapshot or p["posted_release_at"] != stamp(release)
                    or p["size_receipt"] != receipt_digest or p.get("test_spec") != test_spec):
                raise Refusal(222, "target already registered with different inputs")
            return 0
        previous = next(reversed(existing.values()), None)
        if previous is not None:
            p = previous["registration"]
            if sealed is None and p["size_receipt"] is not None and (p["size_receipt"] != receipt_digest or p["test_spec"] != test_spec):
                raise Refusal(222, "a continuing tape must preserve its registered inference design")
        if wants_binding:
            if sealed is None and previous is not None and previous["registration"]["size_receipt"] is None:
                first_release = min(instant(r["registration"]["posted_release_at"]) for r in existing.values())
                if instant(rows[0]["registration"]["recorded_at"]) >= first_release:
                    raise Refusal(222, "a Day-1 test cannot first be attached after a prior scheduled resolution")
            if rows[0]["registration"]["counted"] == "Late":
                raise Refusal(222, "test specification cannot be attached at or after the information cutoff")
            if sealed is None:
                directory = tape.parent / "inference-size"
                binding.publish(directory, sha(source) + ".py", source)
                binding.publish(directory, receipt_digest + ".json", size_receipt)
        tmp = None
        try:
            with tempfile.NamedTemporaryFile(dir=tape.parent, prefix=".preledger-", delete=False) as stream:
                tmp = Path(stream.name)
                for row in existing.values():
                    stream.write(canonical(row) + b"\n")
                for row in rows:
                    stream.write(canonical(row) + b"\n")
                stream.flush()
                os.fsync(stream.fileno())
            os.replace(tmp, tape)
            directory = os.open(tape.parent, os.O_RDONLY | os.O_DIRECTORY)
            try:
                os.fsync(directory)
            finally:
                os.close(directory)
        finally:
            if tmp is not None:
                tmp.unlink(missing_ok=True)
    return len(rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="cmd", required=True)
    write = sub.add_parser("record", help="record two uncounted forecast protocols for all six WPU series")
    write.add_argument("--target", required=True, help="next unpublished reference month (YYYY-MM)")
    write.add_argument("--snapshot", required=True, help="SHA-256 from the first-print capture manifest")
    write.add_argument("--release-at", required=True, help="posted BLS release time for this target, UTC")
    write.add_argument("--day1", action="store_true", help="bind the witnessed BLS Day-1 specification and size receipt")
    write.add_argument("--test-spec", type=Path, help="explicit effective BLS TestSpec JSON (paired with --size-receipt)")
    write.add_argument("--size-receipt", type=Path, help="exact size receipt named by the effective specification")
    write.add_argument("tape", type=Path)
    sub.add_parser("verify", help="replay forecasts and verify hashes").add_argument("tape", type=Path)
    args = parser.parse_args()
    if args.cmd == "verify":
        if not args.tape.is_file():
            parser.error("tape file does not exist")
        rows = read_tape(args.tape, functools.lru_cache(maxsize=16)(load_snapshot))
        if not rows:
            raise Refusal(222, "empty forecast tape")
        print(json.dumps({"verified_rows": len(rows), "skill_count": 0}))
    else:
        added = append(args.tape, args.snapshot, args.target, instant(args.release_at),
                       lambda: dt.datetime.now(dt.timezone.utc),
                       test_spec=parse_json(args.test_spec.read_bytes()) if args.test_spec else None,
                       size_receipt=args.size_receipt.read_bytes() if args.size_receipt else None, day1=args.day1)
        print(json.dumps({"added_rows": added, "skill_count": 0}))


if __name__ == "__main__":
    try:
        main()
    except Refusal as exc:
        print(f"preledger: {exc}", file=sys.stderr)
        sys.exit(exc.exit_class)
    except (OSError, ValueError, TypeError, KeyError, ArithmeticError) as exc:
        sys.exit(f"preledger: {exc}")
