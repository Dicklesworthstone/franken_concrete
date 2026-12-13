#!/usr/bin/env python3
"""Check MIS registration timing against the unscheduled publisher listing (ADR-FCST-01)."""

import argparse
from collections import Counter
import datetime as dt
import fcntl
from html.parser import HTMLParser
import json
from pathlib import Path
import re
import sys
from urllib.parse import urlsplit

sys.path.insert(0, str(Path(__file__).resolve().parent))
import capture
import witness

mis = capture.mis
LISTING = capture.MIS_LISTING


class MonthlyListing(HTMLParser):
    """Read links under the publisher's Monthly heading, including labels inside formatting tags."""

    def __init__(self):
        super().__init__()
        self.heading = self.label = self.href = None
        self.monthly = self.complete = self.archives = False
        self.links = []

    def handle_starttag(self, tag, attrs):
        if tag == "h3":
            self.complete |= self.monthly
            self.monthly = False
            self.heading = ""
        elif self.monthly and tag == "a":
            self.href = dict(attrs).get("href", "")
            self.label = ""

    def handle_data(self, data):
        if self.monthly and "Cement MIS Archives" in data:
            self.archives = True
        if self.heading is not None:
            self.heading += data
        if self.label is not None:
            self.label += data

    def handle_endtag(self, tag):
        if tag == "h3" and self.heading is not None:
            self.monthly = self.heading.strip() == "Monthly"
            self.heading = None
        elif tag == "a" and self.label is not None:
            self.links.append((self.href, self.label.strip()))
            self.label = None


def latest_period(raw):
    listing = MonthlyListing()
    listing.feed(raw.decode("utf-8"))
    listing.close()
    periods = {"pdf": set(), "xlsx": set()}
    for href, label in listing.links:
        path = urlsplit(href).path
        name = Path(path).name
        release = capture.mis_release(name)
        if release:
            period, format_name = release
            expected_month = mis.MONTHS[int(period[5:]) - 1]
            if label not in (expected_month, expected_month[:3]):
                raise ValueError(f"release label {label!r} disagrees with filename {name!r}")
            periods[format_name].add(period)
        elif (path == "/centers/nmic/mineral-industry-surveys"
              or (name.endswith(".zip") and re.fullmatch(r"[0-9]{4}(?:[-–][0-9]{4})?", label))):
            continue
        else:
            raise ValueError(f"unrecognized link in monthly cement release listing: {label!r}")
    # A partial page containing only old links cannot establish absence. Require the
    # end of the monthly section, the archive boundary, and unbroken runs in both formats.
    if not (listing.complete and listing.archives and all(periods.values())):
        raise ValueError("incomplete or unrecognized monthly cement release listing")
    for run in periods.values():
        indices = sorted(mis.month(period) for period in run)
        if indices[-1] - indices[0] + 1 != len(indices):
            raise ValueError("missing months within release listing")
    return max(max(run) for run in periods.values())


def absence_bound(row, captured):
    """Latest usable absence time, conservatively bounded by the HTTP representation's age."""
    if "http_date" not in row and "http_age" not in row and "request_cache_control" not in row:
        # Legacy polls predate the HTTP clock fields and retain the original local-clock basis.
        return mis.stamp(captured)
    if row.get("request_cache_control") != "no-cache":
        return None
    date = capture.refresh_time(row.get("http_date"))
    if date is None or mis.instant(date) > captured:
        return None
    bound = mis.instant(date)
    age = row.get("http_age")
    if age is not None:
        if not isinstance(age, str) or not re.fullmatch(r"[0-9]{1,10}", age):
            return None
        # Age is in whole seconds. Use the older edge of the reported second.
        bound = min(bound, captured - dt.timedelta(seconds=int(age) + 1))
    return mis.stamp(bound)


def observations(manifest):
    """Use only complete, successful GETs of the registered USGS cement listing."""
    with manifest.open("rb") as stream:
        fcntl.flock(stream, fcntl.LOCK_SH)
        rows = list(map(mis.parse_json, stream))
    polls = []
    for row in rows:
        if (row.get("source_id") != mis.SOURCE or row.get("schema") != capture.SCHEMA
                or row.get("url") != LISTING or row.get("fetch_outcome") != "Records"):
            continue
        if (row.get("lane") != "RL-CON-01/02" or row.get("final_url") != LISTING or row.get("method") != "GET"
                or row.get("request_sha256") is not None or row.get("http_status") != 200):
            raise ValueError("USGS listing poll has inconsistent source or request metadata")
        # Resolve objects relative to the supplied manifest, including for copied archives.
        relative = Path(row["path"])
        if (row.get("store") != "repo" or relative.parts[:2] != ("archive", "first-print")
                or relative.name != "landing.html" or ".." in relative.parts):
            raise ValueError("unexpected USGS listing object path or store")
        directory = manifest.parent.resolve()
        path = directory.joinpath(*relative.parts[2:]).resolve()
        if not path.is_relative_to(directory):
            raise ValueError("USGS listing path outside the capture archive")
        raw = path.read_bytes()
        if len(raw) != row["bytes"] or mis.sha(raw) != row["sha256"]:
            raise ValueError("USGS listing differs from its pinned length or SHA-256")
        captured = mis.instant(row["captured_at"])
        epoch = dt.datetime(1970, 1, 1, tzinfo=dt.timezone.utc)
        if (type(row.get("captured_unix_us")) is not int
                or row["captured_unix_us"] != (captured - epoch) // dt.timedelta(microseconds=1)):
            raise ValueError("USGS listing poll requires consistent capture timestamps")
        polls.append({"captured_at": mis.stamp(captured), "sha256": row["sha256"],
                      "latest_listed_period": latest_period(raw),
                      "absence_bound_at": absence_bound(row, captured)})
    polls.sort(key=lambda poll: (poll["captured_at"], poll["sha256"]))
    return polls


def bounds(polls, target):
    """Stop at the first listing reaching or passing target, even if a later listing regresses."""
    first = next((poll for poll in polls if poll["latest_listed_period"] >= target), None)
    absent = None
    furthest_period = ""
    for poll in polls:
        if first and poll["captured_at"] >= first["captured_at"]:
            break
        # A regressed index can be a partial listing. Keep the last usable observation.
        if poll["latest_listed_period"] < furthest_period:
            continue
        furthest_period = poll["latest_listed_period"]
        bound = poll["absence_bound_at"]
        if bound is not None and (absent is None or bound >= absent["absence_bound_at"]):
            absent = poll
    return absent, first


def report(tape, manifest=None):
    rows = witness.tape_rows(tape)
    if not rows or any(row["registration"]["lane"] not in mis.LANES for row in rows.values()):
        raise ValueError("expected a nonempty RL-CON-01 or RL-CON-02 registration tape")
    records = sorted(witness.read_records(witness.witness_path(tape)), key=lambda r: mis.instant(r["t_hi"]))
    states = witness.status(tape, rows=rows, records=records)
    if manifest is None:
        manifest = tape.resolve().parent.parent / "first-print/MANIFEST.jsonl"
    polls = observations(manifest) if manifest.is_file() else []
    return summarize(rows.values(), states, polls)


def summarize(rows, states, polls):
    """Classify already-replayed registrations using verified witness times and listing observations."""
    groups = {}
    for row in rows:
        reg = row["registration"]
        key = (reg["lane"], reg["target_period"])
        if key not in groups:
            absent, first = bounds(polls, key[1])
            groups[key] = {"lane": key[0], "target_period": key[1], "last_absent_poll": absent,
                           "first_poll_at_or_past_target": first, "timing": Counter()}
        group = groups[key]
        state, upper = states[row["sha256"]]
        if state != "Witnessed":
            disposition = "NoOnTimeWitness"
        else:
            end = mis.instant(upper) + witness.GEN_RESOLUTION
            absent = group["last_absent_poll"]
            if absent is not None and end <= mis.instant(absent["absence_bound_at"]):
                disposition = "WitnessedBeforeAbsentPoll"
            elif group["first_poll_at_or_past_target"] is not None:
                disposition = "HindcastOnly"
            else:
                disposition = "AwaitingAbsentPoll"
        group["timing"][disposition] += 1
    for group in groups.values():
        group["timing"] = {name: str(count) for name, count in group["timing"].items()}
    return {"targets": [groups[key] for key in sorted(groups)]}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("tape", type=Path)
    args = parser.parse_args()
    try:
        print(json.dumps(report(args.tape), sort_keys=True))
    except (OSError, ValueError, TypeError, KeyError) as err:
        parser.exit(getattr(err, "exit_class", 8), f"mis_poll: {err}\n")


if __name__ == "__main__":
    main()
