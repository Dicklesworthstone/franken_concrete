#!/usr/bin/env python3
"""Week-1 first-print capture (BD-002; plan §10.5, §33, ADR-DATA-02/-07; C080).

First prints of the lane statistics are revised later and cannot be rebuilt, so they are archived from Week 1.
This script fetches the four lane sources (USGS MIS, BLS PPI, Census C30, StatCan) and the identity sources
(MSHA, FRS, GHGRP RY2023, NEI, EIA-923), and appends one manifest row per file to
archive/first-print/MANIFEST.jsonl: source id, tier, licence, URL, HTTP metadata, byte length, SHA-256, BLAKE3,
capture time (UTC, with microseconds), a typed FetchOutcome and where the bytes are stored.

Files up to GIT_LIMIT bytes are stored in the repository under archive/first-print/<date>/<source>/. Larger
files go to a local store ($BIG_SCRATCH/franken_concrete/first-print/...) and only their manifest row is
committed: the digests then prove what was fetched, and BD-003's mirror decides where the bytes live.

Only T1 (US public domain) and T2-OPEN (Open Government Licence - Canada) sources are cached, as BD-002 requires
until BD-003's per-operation SourceRights exist. Stdlib only; BLAKE3 comes from the `b3sum` binary.

Usage:  python3 -I tools/week1/capture.py [--only SOURCE_ID ...] [--register-r6]
"""

import datetime as dt
import hashlib
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import urllib.error
import urllib.parse
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[2]
ARCHIVE = ROOT / "archive" / "first-print"
MANIFEST = ARCHIVE / "MANIFEST.jsonl"
GIT_LIMIT = 8 * 1024 * 1024
LOCAL_ROOT = pathlib.Path(os.environ.get("BIG_SCRATCH") or os.environ.get("TMPDIR") or "/tmp") / "franken_concrete" / "first-print"
UA = "Mozilla/5.0 (compatible; first-print-capture/0.1)"
SCHEMA = "first-print-capture/1"

PD = ("T1", "US public domain (federal work); cite publisher")
OGL = ("T2-OPEN", "Open Government Licence - Canada")

BLS_SERIES = ["WPU1322", "WPU13220161", "WPU133", "WPU1331", "WPU1332", "WPU1333", "WPU1334", "WPU1335", "WPU1321"]
STATCAN_VECTORS = {  # the vectors R6 sampled (planning/research/R6_samples/STATCAN-CEMENT)
    "CA-01": [803590, 803591, 806350, 806810],            # 16-10-0048-01 MSM, cement and ready-mix, Canada
    "CA-02": [807733, 805430, 805431, 805889, 805890, 805891, 807271],  # 16-10-0048-01, provinces
    "CA-10": [74911, 783548, 783691],                      # 23-10-0216-01 rail carloadings, cement
}

# (source_id, lane, (tier, licence), kind, target)
SOURCES = [
    ("USGS-14", "RL-CON-01/02", PD, "usgs_mis",
     "https://www.usgs.gov/centers/national-minerals-information-center/cement-statistics-and-information"),
    ("BLS-01..08,14", "RL-CON-03", PD, "bls_v1", "https://api.bls.gov/publicAPI/v1/timeseries/data/"),
    ("CEN-08", "RL-CON-04", PD, "census_c30", "https://www.census.gov/construction/c30/current/index.html"),
    ("CA-01", "RL-CON-07", OGL, "statcan", "https://www150.statcan.gc.ca/t1/wds/rest/getDataFromVectorsAndLatestNPeriods"),
    ("CA-02", "RL-CON-07", OGL, "statcan", "https://www150.statcan.gc.ca/t1/wds/rest/getDataFromVectorsAndLatestNPeriods"),
    ("CA-10", "RL-CON-07", OGL, "statcan", "https://www150.statcan.gc.ca/t1/wds/rest/getDataFromVectorsAndLatestNPeriods"),
    ("MSHA-01", "identity", PD, "url", "https://arlweb.msha.gov/OpenGovernmentData/DataSets/Mines.zip"),
    ("EPA-01", "identity", PD, "url", "https://ordsext.epa.gov/FLA/www3/state_files/national_combined.zip"),
    ("EPA-09", "identity", PD, "url", "https://data.epa.gov/efservice/H_SUBPART_LEVEL_INFORMATION/REPORTING_YEAR/=/2023/JSON"),
    ("EPA-16", "identity", PD, "url",
     "https://gaftp.epa.gov/air/nei/2023/data_summaries/eis_report_38234_2023NEI_facility_summary_21jul2026.zip"),
    ("EIA-02", "identity", PD, "url", "https://www.eia.gov/electricity/data/eia923/xls/f923_2025.zip"),
    ("EIA-01", "identity", PD, "url", "https://www.eia.gov/electricity/data/eia923/xls/f923_2026.zip"),
]


def now():
    t = dt.datetime.now(dt.timezone.utc)
    return t, t.strftime("%Y-%m-%dT%H:%M:%S.%fZ"), int(t.timestamp() * 1_000_000)


def b3(path):
    out = subprocess.run(["b3sum", "--no-names", str(path)], capture_output=True, text=True, check=True)
    return out.stdout.strip()


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def fetch(url, body=None, content_type=None, dest=None):
    """GET or POST; stream to `dest`. Returns (meta, error_text)."""
    headers = {"User-Agent": UA, "Accept": "*/*"}
    if content_type:
        headers["Content-Type"] = content_type
    req = urllib.request.Request(url, data=body, headers=headers, method="POST" if body is not None else "GET")
    try:
        with urllib.request.urlopen(req, timeout=600) as r:
            meta = {"http_status": r.status, "final_url": r.geturl(),
                    "last_modified": r.headers.get("Last-Modified"), "etag": r.headers.get("ETag"),
                    "content_type": r.headers.get("Content-Type")}
            dest.parent.mkdir(parents=True, exist_ok=True)
            tmp = dest.with_name(dest.name + ".partial")
            with open(tmp, "wb") as f:
                for chunk in iter(lambda: r.read(1 << 20), b""):
                    f.write(chunk)
            tmp.replace(dest)
            return meta, None
    except urllib.error.HTTPError as e:
        return {"http_status": e.code, "final_url": url}, f"HTTP {e.code} {e.reason}"
    except (urllib.error.URLError, TimeoutError, OSError) as e:
        return {"http_status": None, "final_url": url}, f"network: {e}"


def store_paths(date, source_id, name, size):
    rel = pathlib.Path(date) / re.sub(r"[^A-Za-z0-9._-]", "_", source_id) / name
    return rel


def record(source_id, lane, tierlic, url, name, body=None, content_type=None, check=None, note=None):
    """Fetch one file, place it, and append its manifest row. `check(path)` returns (outcome, detail, valid)."""
    t, iso, us = now()
    date = t.strftime("%Y-%m-%d")
    rel = store_paths(date, source_id, name, 0)
    staging = LOCAL_ROOT / rel
    meta, err = fetch(url, body, content_type, staging)
    row = {"schema": SCHEMA, "source_id": source_id, "lane": lane, "tier": tierlic[0], "licence": tierlic[1],
           "url": url, "method": "POST" if body is not None else "GET",
           "request_sha256": hashlib.sha256(body).hexdigest() if body is not None else None,
           "captured_at": iso, "captured_unix_us": us, **meta}
    if err:
        row.update({"fetch_outcome": "QueryOrApiFailure", "detail": err, "store": None})
    else:
        size = staging.stat().st_size
        row.update({"bytes": size, "sha256": sha256(staging), "blake3": b3(staging)})
        outcome, detail, valid = check(staging) if check else (("Records", None, None) if size > 0 else
                                                              ("QueryOrApiFailure", "empty body", None))
        row.update({"fetch_outcome": outcome, "detail": detail, "valid_period": valid})
        if size <= GIT_LIMIT:
            dest = ARCHIVE / rel
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(staging, dest)  # the staged copy stays in scratch (no deletions)
            if sha256(dest) != row["sha256"]:
                raise SystemExit(f"copy of {staging} does not match its digest")
            row.update({"store": "repo", "path": str(dest.relative_to(ROOT))})
        else:
            row.update({"store": "local", "path": f"$BIG_SCRATCH/franken_concrete/first-print/{rel}"})
    if note:
        row["note"] = note
    with open(MANIFEST, "a", encoding="utf-8") as f:
        f.write(json.dumps(row, sort_keys=True, ensure_ascii=False) + "\n")
    print(f"{source_id:14} {row['fetch_outcome']:18} {row.get('bytes', 0):>12} {row.get('store')} {name}"
          + (f"  ({row['detail']})" if row.get("detail") else ""))
    return row


def json_check(ok):
    def check(path):
        try:
            j = json.loads(path.read_text(encoding="utf-8"))
        except (ValueError, UnicodeDecodeError) as e:
            return "QueryOrApiFailure", f"not JSON: {e}", None
        return ok(j)
    return check


def bls_ok(j):
    if j.get("status") != "REQUEST_SUCCEEDED":
        return "QueryOrApiFailure", f"BLS status {j.get('status')}: {j.get('message')}", None
    series = j.get("Results", {}).get("series", [])
    empty = [s["seriesID"] for s in series if not s.get("data")]
    if empty or len(series) != len(BLS_SERIES):
        return "QueryOrApiFailure", f"series without data: {empty}; got {len(series)} of {len(BLS_SERIES)}", None
    latest = {s["seriesID"]: f"{s['data'][0]['year']}-{s['data'][0]['period']}"
              + (" P" if any(fn.get("code") == "P" for fn in s["data"][0].get("footnotes", []) if fn) else "")
              for s in series}
    return "Records", None, latest


def statcan_ok(j):
    if not isinstance(j, list) or any(o.get("status") != "SUCCESS" for o in j):
        return "QueryOrApiFailure", "a vector did not return SUCCESS", None
    latest = {}
    for o in j:
        pts = o["object"].get("vectorDataPoint", [])
        if not pts:
            return "QueryOrApiFailure", f"vector {o['object'].get('vectorId')} has no points", None
        p = max(pts, key=lambda d: d["refPer"])
        latest[str(o["object"]["vectorId"])] = f"{p['refPer']} released {p.get('releaseTime')}"
    return "Records", None, latest


def links(html_path, pattern, base):
    html = html_path.read_text(encoding="utf-8", errors="replace")
    found = sorted({urllib.parse.urljoin(base, m) for m in re.findall(r'href="([^"]+)"', html) if re.search(pattern, m)})
    return found


def capture(only):
    ARCHIVE.mkdir(parents=True, exist_ok=True)
    for source_id, lane, tl, kind, target in SOURCES:
        if only and source_id not in only:
            continue
        if kind == "url":
            record(source_id, lane, tl, target, target.rstrip("/").split("/")[-1] if "efservice" not in target
                   else "H_SUBPART_LEVEL_INFORMATION_RY2023.json",
                   check=json_check(lambda j: ("Records", None, None) if j else ("TrueZeroRecords", "empty array", None))
                   if target.endswith("/JSON") else None)
        elif kind == "bls_v1":
            body = json.dumps({"seriesid": BLS_SERIES, "startyear": "2024", "endyear": "2026"}).encode()
            record(source_id, lane, tl, target, "bls_v1_ppi_2024_2026.json", body, "application/json", json_check(bls_ok))
        elif kind == "statcan":
            body = json.dumps([{"vectorId": v, "latestN": 36} for v in STATCAN_VECTORS[source_id]]).encode()
            record(source_id, lane, tl, target, f"statcan_{source_id}_latest36.json", body, "application/json",
                   json_check(statcan_ok))
        elif kind in ("usgs_mis", "census_c30"):
            page = record(source_id, lane, tl, target, "landing.html",
                          note="the listing page, kept as evidence of what the poll found")
            if page["fetch_outcome"] != "Records":
                continue
            page_path = ROOT / page["path"]
            if kind == "usgs_mis":
                files = links(page_path, r"mis-\d{6}-cemen\.(xlsx|pdf)$", page["final_url"])
                newest = max((re.search(r"mis-(\d{6})", u).group(1) for u in files), default=None)
                files = [u for u in files if newest and f"mis-{newest}-" in u]
                if not files:
                    print(f"{source_id}: no MIS file linked; first print absent at this poll")
            else:
                files = [u for u in links(page_path, r"\.xlsx?$", page["final_url"])]
            for u in files:
                record(source_id, lane, tl, u, u.split("/")[-1])


def register_r6():
    """Adds manifest rows for the R6 research samples (captured 2026-11-28), the earliest first-print copies."""
    import csv
    ARCHIVE.mkdir(parents=True, exist_ok=True)
    cat = {r["source_id"]: r for r in csv.DictReader(open(ROOT / "planning/research/R6_public_data_catalog.csv"))}
    samples = [("USGS-01", "RL-CON-01/02", PD, "USGS-MIS/mis-202608-cemen.xlsx"),
               ("BLS-01", "RL-CON-03", PD, "BLS-PPI/bls_ppi_v1_2025_2026.json"),
               ("CEN-08", "RL-CON-04", PD, "CEN-C30/release.xlsx"),
               ("CA-01", "RL-CON-07", OGL, "STATCAN-CEMENT/statcan_16100048_msm_cement_readymix_latest12.json"),
               ("CA-02", "RL-CON-07", OGL, "STATCAN-CEMENT/statcan_16100048_msm_cement_readymix_provinces_latest12.json"),
               ("CA-10", "RL-CON-07", OGL, "STATCAN-CEMENT/statcan_23100216_cement_tonnes_latest24.json")]
    for sid, lane, tl, rel in samples:
        p = ROOT / "planning/research/R6_samples" / rel
        row = {"schema": SCHEMA, "source_id": sid, "lane": lane, "tier": tl[0], "licence": tl[1],
               "url": cat[sid]["url"], "method": None, "captured_at": cat[sid]["accessed"], "captured_unix_us": None,
               "bytes": p.stat().st_size, "sha256": sha256(p), "blake3": b3(p), "fetch_outcome": "Records",
               "store": "repo", "path": str(p.relative_to(ROOT)),
               "note": "R6 research sample; capture time is the catalog's 'accessed' date, not a recorded timestamp; "
                       "first committed in 32c7b76 and pushed to GitHub on 2026-11-29"}
        with open(MANIFEST, "a", encoding="utf-8") as f:
            f.write(json.dumps(row, sort_keys=True, ensure_ascii=False) + "\n")
        print(f"{sid:14} registered {rel} ({row['captured_at']})")


if __name__ == "__main__":
    args = sys.argv[1:]
    subprocess.run(["b3sum", "--version"], capture_output=True, check=True)
    if "--register-r6" in args:
        register_r6()
    else:
        only = set(args[args.index("--only") + 1:]) if "--only" in args else set()
        capture(only)
