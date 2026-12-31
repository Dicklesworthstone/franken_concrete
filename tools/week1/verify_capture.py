#!/usr/bin/env python3
"""Offline verification and clock extraction for the append-only Week-1 raw capture manifest.

    python3 -I tools/week1/verify_capture.py --snapshot <raw SHA-256>
    python3 -I tools/week1/verify_capture.py --all [--require-dates]

Writes one JSON line per raw capture, including repeat observations of identical bytes. SHA-256 and
byte length are checked against the manifest. Poll failures without a response retain their diagnostic and observation time. The result separates the publisher period, publisher
release, HTTP refresh, and actual capture instant. A date-only R6 sample has no capture instant.
No network is used. Files too large for git are read from the object store by digest (objects.py). One that is gone and has
a loss record there is given as `lost`, with the cause and what replaces it, and is no error.
--require-dates additionally requires an evidenced reporting period and HTTP refresh time.
"""
import argparse
import datetime as dt
import fcntl
import importlib.util
import json
from pathlib import Path
import sys

_spec = importlib.util.spec_from_file_location("capture", Path(__file__).with_name("capture.py"))
capture = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(capture)
pl = capture.mis.pl


def object_path(row):
    stored = row.get("path")
    if not isinstance(stored, str):
        raise pl.Refusal(272, "capture has no stored object")
    if row.get("store") == "repo":
        root = capture.ROOT
        rel = Path(stored)
        prefixes = (capture.ARCHIVE, root / "planning/research/R6_samples")
    elif row.get("store") == "local" and stored.startswith(("objects/", "$BIG_SCRATCH/franken_concrete/first-print/")):
        if not pl.DIGEST.fullmatch(str(row.get("sha256"))):
            raise pl.Refusal(222, "capture has no SHA-256")
        path = capture.objects.find(row)
        if path is None:
            raise pl.Refusal(272, f"object unavailable at {stored}")
        return path
    else:
        raise pl.Refusal(272, "unrecognized capture store")
    path = (root / rel).resolve()
    if rel.is_absolute() or ".." in rel.parts or not any(path.is_relative_to(p.resolve()) for p in prefixes):
        raise pl.Refusal(222, "manifest path outside capture storage")
    if not path.is_file():
        raise pl.Refusal(272, f"object unavailable at {stored}")
    return path


class MetadataError(ValueError):
    exit_class = 3


def verify(row, require_dates):
    source = row["source_id"]
    if "store" in row and row["store"] is None:
        if row.get("fetch_outcome") != "QueryOrApiFailure":
            raise MetadataError("FCONC-REF-276: a poll without a response object cannot establish this outcome")
        if any(row.get(key) is not None for key in ("path", "bytes", "sha256", "blake3")):
            raise pl.Refusal(272, "unstored failure claims an archived object")
        detail = row.get("detail")
        if not isinstance(detail, str) or not detail.strip():
            raise MetadataError("FCONC-REF-276: unstored poll failure has no diagnostic")
        if row.get("captured_unix_us") is None:
            raise MetadataError("FCONC-REF-273: poll failure is missing its observation time")
        outcome, fields = "QueryOrApiFailure", {}
    else:
        path = object_path(row)
        digest = row["sha256"]
        if not pl.DIGEST.fullmatch(digest) or path.stat().st_size != row["bytes"] or capture.sha256(path) != digest:
            raise pl.Refusal(222, "capture bytes differ from the length or SHA-256 in the manifest")
        outcome, detail, fields = capture.inspect_payload(source, path.name, path)
        fields = capture.atlas_period(row.get("url") or "", outcome, row.get("last_modified")) or fields
        if row["fetch_outcome"] != outcome:
            raise MetadataError(f"FCONC-REF-276: recorded {row['fetch_outcome']}, observed {outcome}: {detail}")
    refreshed, refreshed_basis = capture.refresh_time_with_basis(source, row.get("last_modified"), fields)
    dates = {
        "valid_period": None,
        "published_at": None,
        "refreshed_at": refreshed,
        "refreshed_at_basis": refreshed_basis,
        **(fields or {}),
    }
    # Legacy rows may contain a combined period/flag or period/release string. Derive those views
    # from the archived bytes. For the newer writer the separated fields must agree on replay.
    if "refreshed_at" in row or row["store"] is None:
        check_keys = [k for k in dates if k not in {"refreshed_at_basis", "latest_listed_periods"} or k in row]
        if any(dates[k] != row.get(k) for k in check_keys):
            raise MetadataError("FCONC-REF-273: manifest clocks or period metadata differ from archived evidence")
    if require_dates and (not dates["valid_period"] or refreshed is None or refreshed_basis is None):
        raise MetadataError("FCONC-REF-273: reporting period or publisher/HTTP refresh time unavailable")

    micros = row.get("captured_unix_us")
    recorded, capture_date = None, None
    if micros is None:
        capture_date = dt.date.fromisoformat(row["captured_at"]).isoformat()
    else:
        recorded = row["captured_at"]
        t = pl.instant(recorded)
        epoch = dt.datetime(1970, 1, 1, tzinfo=dt.timezone.utc)
        if type(micros) is not int or micros != (t - epoch) // dt.timedelta(microseconds=1):
            raise MetadataError("FCONC-REF-273: capture timestamps disagree")
    return {"sha256": row.get("sha256"), "bytes": row.get("bytes"), "source_id": source, "path": row.get("path"),
            "store": row["store"], "fetch_outcome": outcome, "detail": detail, **dates,
            "recorded_at": recorded, "capture_date": capture_date}


def run(digest=None, require_dates=False):
    # Read a consistent prefix. Release the lock before hashing any large source files.
    try:
        with capture.MANIFEST.open("rb") as stream:
            fcntl.flock(stream, fcntl.LOCK_SH)
            rows = [r for r in map(pl.parse_json, stream)
                    if r.get("schema") == capture.SCHEMA and (digest is None or r.get("sha256") == digest)]
    except FileNotFoundError as e:
        raise pl.Refusal(272, "raw capture manifest unavailable") from e
    if not rows:
        raise pl.Refusal(272, "no matching raw capture in manifest")
    exit_class, losses = 0, capture.objects.losses()
    for row in rows:
        lost = losses.get(row.get("sha256")) if row.get("store") == "local" else None
        try:
            if lost and capture.objects.find(row) is None:
                # What is said about it is the record of its loss (objects.py lose). It is no error a second time.
                result = {"sha256": row["sha256"], "source_id": row["source_id"], "path": row["path"], "lost": lost["cause"],
                          "replaced_by": lost["replaced_by"]}
            else:
                result = verify(row, require_dates)
        except (pl.Refusal, MetadataError) as e:
            result = {"sha256": row.get("sha256"), "source_id": row.get("source_id"), "path": row.get("path"),
                      "error": str(e), "exit": e.exit_class}
            exit_class = max(exit_class, e.exit_class)
        print(json.dumps(result, sort_keys=True, allow_nan=False))
    return exit_class


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--snapshot", metavar="SHA256")
    group.add_argument("--all", action="store_true")
    parser.add_argument("--require-dates", action="store_true")
    args = parser.parse_args()
    if args.snapshot is not None and not pl.DIGEST.fullmatch(args.snapshot):
        parser.error("--snapshot requires a lowercase SHA-256")
    try:
        return run(args.snapshot, args.require_dates)
    except pl.Refusal as e:
        print(str(e), file=sys.stderr)
        return e.exit_class
    except (OSError, KeyError, ValueError, TypeError) as e:
        print(f"invalid capture manifest or unreadable object: {e}", file=sys.stderr)
        return 8


if __name__ == "__main__":
    sys.exit(main())
