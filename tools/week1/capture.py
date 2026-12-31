#!/usr/bin/env python3
"""Week-1 first-print capture (BD-002; plan §10.5, §33, ADR-DATA-02/-07; C080).

First prints of the lane statistics are revised later and cannot be rebuilt, so they are archived from Week 1.
This script fetches the lane sources (USGS MIS, BLS PPI, Census C30, StatCan, MSHA quarterly hours) and the
identity sources (MSHA, FRS, GHGRP RY2023, NEI, EIA-923), and appends one manifest row per file to
archive/first-print/MANIFEST.jsonl: source id, tier, licence, URL, HTTP metadata, byte length, SHA-256, BLAKE3,
capture time (UTC, with microseconds), a typed FetchOutcome and where the bytes are stored.

Content digests in new paths preserve revisions under the same publisher filename. Files up to GIT_LIMIT bytes are stored in the repository under archive/first-print/<date>/<source>/. Larger
files go to the object store (objects.py: a folder that is not scratch, by digest) and only their manifest row is
committed. Rows from before 2026-12-22 name that store `$BIG_SCRATCH/...`; it is read by digest all the same.

Each source's tier and licence come from registries/sources.toml, which cites the publisher's own terms. A source
whose terms do not let us keep a copy is refused here (rights). Stdlib only; BLAKE3 comes from the `b3sum` binary.

Usage:  python3 -I tools/week1/capture.py [--only SOURCE_ID ... | --register-r6]
MIS polls refresh the latest workbook and PDF separately. After collection begins, each poll also fetches
still-listed documents in the collection window that have no successful capture, including versioned URLs.
A catch-up records its actual receipt time. It cannot reconstruct a missing earlier observation.
An incomplete poll keeps the observations, names the failed sources and exits 4.
"""

import argparse
import datetime as dt
import email.utils
import errno
import fcntl
import hashlib
import http.client
from html.parser import HTMLParser
import importlib.util
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import time
import tomllib
import zipfile
import xml.etree.ElementTree as ET
from zoneinfo import ZoneInfo
import urllib.error
import urllib.parse
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[2]
ARCHIVE = ROOT / "archive" / "first-print"
MANIFEST = ARCHIVE / "MANIFEST.jsonl"
GIT_LIMIT = 8 * 1024 * 1024
UA = "Mozilla/5.0 (compatible; first-print-capture/0.1)"
SCHEMA = "first-print-capture/1"

# Reuse the same bounded XLSX decoder as the USGS/Census forecast readers, also under python -I.
_spec = importlib.util.spec_from_file_location("mis_preledger", pathlib.Path(__file__).with_name("mis_preledger.py"))
mis = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(mis)

_spec = importlib.util.spec_from_file_location("objects", pathlib.Path(__file__).with_name("objects.py"))
objects = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(objects)

_spec = importlib.util.spec_from_file_location("ppi_edition", pathlib.Path(__file__).with_name("ppi_edition.py"))
edition = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(edition)

REGISTRY = ROOT / "registries" / "sources.toml"
TIERS = {"T1PublicDomain": "T1", "T2OpenAttribution": "T2-OPEN"}  # the registry's name, the manifest's name
PPI = "BLS-01..08,14"  # one BLS answer holds nine sources; the registry's [[label]] row lists them


def rights(name, registry=None):
    """(tier, licence) of the source or label `name`; ValueError if the registry does not let us keep a copy."""
    doc = tomllib.loads(registry if registry is not None else REGISTRY.read_text())
    ids = next((row["sources"] for row in doc.get("label", []) if row["label"] == name), [name])
    rows = {row["source_id"]: row for row in doc["source"]}
    found = set()
    for sid in ids:
        row = rows.get(sid)
        if row is None:
            raise ValueError(f"{sid} is not in registries/sources.toml (FCONC-REF-250)")
        if not row["terms_sha256"] or not row["cache_for_reuse"].startswith("Granted") or row["tier"] not in TIERS:
            raise ValueError(f"the terms of {sid} do not let us keep a copy (FCONC-REF-275)")
        found.add((TIERS[row["tier"]], row["spdx_or_terms"]))
    if len(found) != 1:
        raise ValueError(f"the sources of {name} have different rights: {sorted(found)}")
    return found.pop()


BLS_SERIES = ["WPU1322", "WPU13220161", "WPU133", "WPU1331", "WPU1332", "WPU1333", "WPU1334", "WPU1335", "WPU1321"]
STATCAN_VECTORS = {  # the vectors R6 sampled (planning/research/R6_samples/STATCAN-CEMENT)
    # 16-10-0048-01 has no Canada row. These four are Newfoundland and Labrador cement and ready-mix, Manitoba cement
    # and Saskatchewan cement, nearly all suppressed; the national series is in 16-10-0047.
    "CA-01": [803590, 803591, 806350, 806810],
    "CA-02": [807733, 805430, 805431, 805889, 805890, 805891, 807271],  # 16-10-0048-01, provinces
    "CA-10": [74911, 783548, 783691],                      # 23-10-0216-01 rail carloadings, cement
}

# (source_id, lane, kind, target)
ATLAS = "https://geodata.bts.gov/api/download/v1/items/"
MIS_LISTING = "https://www.usgs.gov/centers/national-minerals-information-center/cement-statistics-and-information"
SOURCES = [
    ("USGS-14", "RL-CON-01/02", "usgs_mis", MIS_LISTING),
    (PPI, "RL-CON-03", "bls_v1", "https://api.bls.gov/publicAPI/v1/timeseries/data/"),
    ("CEN-08", "RL-CON-04", "census_c30", "https://www.census.gov/construction/c30/current/index.html"),
    ("CA-01", "RL-CON-07", "statcan", "https://www150.statcan.gc.ca/t1/wds/rest/getDataFromVectorsAndLatestNPeriods"),
    ("CA-02", "RL-CON-07", "statcan", "https://www150.statcan.gc.ca/t1/wds/rest/getDataFromVectorsAndLatestNPeriods"),
    ("CA-10", "RL-CON-07", "statcan", "https://www150.statcan.gc.ca/t1/wds/rest/getDataFromVectorsAndLatestNPeriods"),
    ("MSHA-01", "identity", "url", "https://arlweb.msha.gov/OpenGovernmentData/DataSets/Mines.zip"),
    # Quarterly employment and hours by mine and subunit, refreshed weekly; about 54 MB, so it goes to the local store.
    ("MSHA-02", "RL-CON-08", "url", "https://arlweb.msha.gov/OpenGovernmentData/DataSets/MinesProdQuarterly.zip"),
    ("EPA-01", "identity", "url", "https://ordsext.epa.gov/FLA/www3/state_files/national_combined.zip"),
    ("EPA-09", "identity", "url", "https://data.epa.gov/efservice/H_SUBPART_LEVEL_INFORMATION/REPORTING_YEAR/=/2023/JSON"),
    # The same reports as EPA-09 in the workbooks that EPA released, with the date the API leaves out.
    ("EPA-GHGRP-SUM", "identity", "url",
     "https://www.epa.gov/system/files/other-files/2024-10/2023_data_summary_spreadsheets.zip"),
    ("EPA-16", "identity", "url",
     "https://gaftp.epa.gov/air/nei/2023/data_summaries/eis_report_38234_2023NEI_facility_summary_21jul2026.zip"),
    ("EIA-02", "identity", "url", "https://www.eia.gov/electricity/data/eia923/xls/f923_2025.zip"),
    ("EIA-01", "identity", "url", "https://www.eia.gov/electricity/data/eia923/xls/f923_2026.zip"),
    # Where people live in each county, and where the towns are: the demand side of tools/twin/haul_table.py.
    ("CEN-CENPOP", "identity", "url",
     "https://www2.census.gov/geo/docs/reference/cenpop2020/county/CenPop2020_Mean_CO.txt"),
    ("CEN-GAZ", "identity", "url",
     "https://www2.census.gov/geo/docs/maps-data/data/gazetteer/2024_Gazetteer/2024_Gaz_place_national.zip"),
    # The streets of Bexar County, Texas, the middle of each block group and the homes built there since 2020: the
    # ground of tools/twin/ground_table.py. The last has the whole country (50 MB), so it goes to the local store.
    ("CEN-15", "identity", "url", "https://www2.census.gov/geo/tiger/TIGER2025/ROADS/tl_2025_48029_roads.zip"),
    ("CEN-CENPOP-BG", "identity", "url",
     "https://www2.census.gov/geo/docs/reference/cenpop2020/blkgrp/CenPop2020_Mean_BG48.txt"),
    ("CEN-ACS-BUILT", "identity", "url", "https://www2.census.gov/programs-surveys/acs/summary_file/2024/"
     "table-based-SF/data/5YRData/acsdt5y2024-b25034.dat"),
    # A sample of the railroads' waybills, about 65 MB a year, and the guide with its columns and the counties of its
    # regions: tools/twin/rail_table.py. STB samples more waybills since 2021.
    *(("TRN-06", "identity", "url", f"https://www.stb.gov/wp-content/uploads/PublicUseWaybillSample{year}.zip")
      for year in range(2021, 2025)),
    ("TRN-06", "identity", "url", "https://www.stb.gov/wp-content/uploads/2024-STB-Waybill-Reference-Guide.pdf"),
    # The docks, rail lines, waterways and truck roads of the National Transportation Atlas, and what USDA found that
    # trucks and barges charge for grain: tools/twin/route_net.py and tools/twin/route_table.py.
    ("TRN-DOCKS", "identity", "url", ATLAS + "db8bdecc473646cd859c625508334483/csv?layers=0"),
    ("TRN-11", "identity", "url", ATLAS + "e143f436d4774402aa8cca1e663b1d24/csv?layers=0"),
    ("TRN-11", "identity", "url", ATLAS + "54f40ddee0844fb285dafb13a6b2f623/csv?layers=0"),
    ("TRN-04", "identity", "url", ATLAS + "06037f2b23ff401aa1d379c2632a58f6/csv?layers=1"),
    ("TRN-04", "identity", "url", ATLAS + "5bc82e3026354c9d92cbb551b3b2e2d2/csv?layers=0"),
    ("TRN-FAF-NET", "identity", "url", ATLAS + "b33d6a096bb94ca6b5cf5d96bf68a682/shapefile?layers=0"),
    ("AMS-TRUCK", "identity", "url", "https://agtransport.usda.gov/resource/fxkn-2w9c.csv?$limit=50000"),
    ("AMS-TRUCK", "identity", "url", "https://www.ams.usda.gov/sites/default/files/media/GTOR4thQtr2024.pdf"),
    ("AMS-BARGE", "identity", "url", "https://agtransport.usda.gov/resource/7spn-fbua.csv?$limit=50000"),
]
# File names for addresses that do not end in one.
NAMES = {
    "https://data.epa.gov/efservice/H_SUBPART_LEVEL_INFORMATION/REPORTING_YEAR/=/2023/JSON":
        "H_SUBPART_LEVEL_INFORMATION_RY2023.json",
    ATLAS + "db8bdecc473646cd859c625508334483/csv?layers=0": "docks.csv",
    ATLAS + "e143f436d4774402aa8cca1e663b1d24/csv?layers=0": "rail_lines.csv",
    ATLAS + "54f40ddee0844fb285dafb13a6b2f623/csv?layers=0": "rail_nodes.csv",
    ATLAS + "06037f2b23ff401aa1d379c2632a58f6/csv?layers=1": "water_lines.csv",
    ATLAS + "5bc82e3026354c9d92cbb551b3b2e2d2/csv?layers=0": "water_nodes.csv",
    ATLAS + "b33d6a096bb94ca6b5cf5d96bf68a682/shapefile?layers=0": "faf_links.zip",
    "https://agtransport.usda.gov/resource/fxkn-2w9c.csv?$limit=50000": "truck_rates.csv",
    "https://agtransport.usda.gov/resource/7spn-fbua.csv?$limit=50000": "barge_rates.csv",
}
# Seconds between two requests, where a site's robots.txt asks for a wait.
CRAWL_DELAY = {"geodata.bts.gov": 60}
ASKED = {}  # when each of those sites was last asked


def now():
    t = dt.datetime.now(dt.timezone.utc)
    return t, t.strftime("%Y-%m-%dT%H:%M:%S.%fZ"), (t - dt.datetime(1970, 1, 1, tzinfo=dt.timezone.utc)) // dt.timedelta(microseconds=1)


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
    if url == MIS_LISTING:
        headers["Cache-Control"] = "no-cache"
    if content_type:
        headers["Content-Type"] = content_type
    req = urllib.request.Request(url, data=body, headers=headers, method="POST" if body is not None else "GET")
    transport_errors = (urllib.error.URLError, OSError, http.client.HTTPException)
    try:
        response = urllib.request.urlopen(req, timeout=600)
    except urllib.error.HTTPError as e:
        e.close()
        return {"http_status": e.code, "final_url": e.geturl()}, f"HTTP {e.code} {e.reason}"
    except transport_errors as e:
        return {"http_status": None, "final_url": url}, f"network: {e}"

    with response as r:
        # The atlas sends its files from a store whose addresses carry a signature that soon expires.
        final = r.geturl().partition("?")[0] if url.startswith(ATLAS) and r.geturl() != url else r.geturl()
        meta = {"http_status": r.status, "final_url": final,
                "last_modified": r.headers.get("Last-Modified"), "etag": r.headers.get("ETag"),
                "content_type": r.headers.get("Content-Type")}
        if url == MIS_LISTING:
            meta.update(http_date=r.headers.get("Date"), http_age=r.headers.get("Age"),
                        request_cache_control=headers["Cache-Control"])
        if r.status == 202:
            return meta, "HTTP 202: the site is still making the file; ask again in some minutes"
        # A bounded read can return EOF without raising IncompleteRead even when
        # Content-Length promised more bytes. Never publish a partial response.
        expected = r.headers.get("Content-Length") if not r.headers.get("Transfer-Encoding") else None
        if expected is not None and not re.fullmatch(r"[0-9]+", expected):
            return meta, "invalid response Content-Length"
        dest.parent.mkdir(parents=True, exist_ok=True)
        partial = dest.with_name(dest.name + ".partial")
        try:
            with partial.open("wb") as f:
                size = 0
                while True:
                    try:
                        chunk = r.read(1 << 20)
                    except transport_errors as e:
                        return meta, f"response interrupted: {e}"
                    if not chunk:
                        break
                    f.write(chunk)
                    size += len(chunk)
            if expected is not None and (expected.lstrip("0") or "0") != str(size):
                return meta, f"response length {size} differs from Content-Length {expected}"
            partial.replace(dest)
        finally:
            partial.unlink(missing_ok=True)
        return meta, None


def publish(staged, dest, digest):
    """Publish complete immutable bytes without replacing any earlier capture."""
    dest.parent.mkdir(parents=True, exist_ok=True)
    try:
        try:
            os.link(staged, dest)
        except OSError as err:
            if err.errno != errno.EXDEV:
                raise
            # Staging and the archive may be on different filesystems.
            with tempfile.NamedTemporaryFile(dir=dest.parent) as tmp:
                with staged.open("rb") as src:
                    shutil.copyfileobj(src, tmp)
                tmp.flush()
                os.fsync(tmp.fileno())
                os.link(tmp.name, dest)
    except FileExistsError:
        if sha256(dest) != digest:
            raise ValueError(f"existing archive object has unexpected bytes: {dest}")


def append_manifest(row):
    encoded = (json.dumps(row, sort_keys=True, ensure_ascii=False) + "\n").encode()
    MANIFEST.parent.mkdir(parents=True, exist_ok=True)
    with MANIFEST.open("a+b") as out:
        fcntl.flock(out, fcntl.LOCK_EX)
        if out.seek(0, os.SEEK_END):
            out.seek(-1, os.SEEK_END)
            if out.read(1) != b"\n":
                raise ValueError("manifest ends with an incomplete record")
        out.write(encoded)
        out.flush()
        os.fsync(out.fileno())


def atlas_period(url, outcome, last_modified):
    """The files of the transportation atlas hold no date of their own: each is a register, as it was when the atlas last
    changed it. None for any other capture. `verify_capture.py` reads the period by the same rule."""
    if not url.startswith(ATLAS) or outcome != "Records" or not last_modified:
        return None
    return {"valid_period": f"../{email.utils.parsedate_to_datetime(last_modified).date()}"}


def record(source_id, lane, url, name, body=None, content_type=None, check=None, note=None):
    """Fetch one observation. Capture time is when the response has finished arriving."""
    if name in {"", ".", ".."} or pathlib.Path(name).name != name:
        raise ValueError(f"invalid archive filename: {name!r}")
    tier, licence = rights(source_id)
    staging = objects.roots()[0]
    staging.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=staging, prefix=".staging-") as directory:
        staged = pathlib.Path(directory) / "response"
        meta, err = fetch(url, body, content_type, staged)
        t, iso, us = now()
        row = {"schema": SCHEMA, "source_id": source_id, "lane": lane, "tier": tier, "licence": licence,
               "url": url, "method": "POST" if body is not None else "GET",
               "request_sha256": hashlib.sha256(body).hexdigest() if body is not None else None,
               "captured_at": iso, "captured_unix_us": us, **meta}
        row.update({"valid_period": None, "published_at": None, "refreshed_at": None, "refreshed_at_basis": None})
        if err:
            refreshed, basis = refresh_time_with_basis(source_id, meta.get("last_modified"), None)
            row.update({"refreshed_at": refreshed, "refreshed_at_basis": basis,
                        "fetch_outcome": "QueryOrApiFailure", "detail": err, "store": None})
        else:
            size = staged.stat().st_size
            digest = sha256(staged)
            row.update({"bytes": size, "sha256": digest, "blake3": b3(staged)})
            outcome, detail, fields = check(staged) if check and size else inspect_payload(source_id, name, staged)
            refreshed, basis = refresh_time_with_basis(source_id, meta.get("last_modified"), fields)
            fields = atlas_period(url, outcome, meta.get("last_modified")) or fields
            row.update({"fetch_outcome": outcome, "detail": detail, **(fields or {}),
                        "refreshed_at": refreshed, "refreshed_at_basis": basis})
            source = re.sub(r"[^A-Za-z0-9._-]", "_", source_id)
            rel = pathlib.Path(t.date().isoformat(), source, digest, name)
            if size <= GIT_LIMIT:
                publish(staged, ARCHIVE / rel, digest)
                row.update({"store": "repo", "path": str((ARCHIVE / rel).relative_to(ROOT))})
            else:
                objects.put(staged, digest, name)
                row.update({"store": "local", "path": f"objects/{digest}/{name}"})
    if note:
        row["note"] = note
    append_manifest(row)
    print(f"{source_id:14} {row['fetch_outcome']:18} {row.get('bytes', 0):>12} {row.get('store')} {name}"
          + (f"  ({row['detail']})" if row.get("detail") else ""))
    return row


def json_check(ok):
    def check(path):
        try:
            j = json.loads(path.read_text(encoding="utf-8"))
        except (ValueError, UnicodeDecodeError) as e:
            return "QueryOrApiFailure", f"not JSON: {e}", None
        try:
            return ok(j)
        except (KeyError, IndexError, TypeError, AttributeError, ValueError) as e:
            return "QueryOrApiFailure", f"malformed API response: {e}", None
    return check


def bls_ok(j):
    if j.get("status") != "REQUEST_SUCCEEDED":
        return "QueryOrApiFailure", f"BLS status {j.get('status')}: {j.get('message')}", None
    series = j.get("Results", {}).get("series", [])
    empty = [s["seriesID"] for s in series if not s.get("data")]
    if empty or sorted(s["seriesID"] for s in series) != sorted(BLS_SERIES):
        return "QueryOrApiFailure", f"missing, duplicate or unexpected BLS series, or series without data: {empty}", None
    return "Records", None, bls_periods(series)


def bls_periods(series):
    periods, preliminary, published = {}, {}, {}
    for s in series:
        months = {}
        for point in s["data"]:
            period = point["period"]
            if period == "M13":  # annual average, not a release month
                continue
            if not re.fullmatch(r"M(?:0[1-9]|1[0-2])", period) or not re.fullmatch(r"[0-9]{4}", point["year"]):
                raise ValueError("invalid BLS reference month")
            key = f"{point['year']}-{period[1:]}"
            if key in months:
                raise ValueError("duplicate BLS reference month")
            months[key] = point
        if not months:
            raise ValueError("BLS series has no monthly observations")
        last = max(months)
        sid = s["seriesID"]
        periods[sid] = last
        preliminary[sid] = any(fn.get("code") == "P" for fn in months[last].get("footnotes", []) if fn)
        published[sid] = mis.pl.RELEASES.get(last)
    return {"valid_period": periods, "preliminary": preliminary, "published_at": published}


def statcan_ok(j, vectors):
    if not isinstance(j, list) or any(o.get("status") != "SUCCESS" for o in j):
        return "QueryOrApiFailure", "a vector did not return SUCCESS", None
    if sorted(str(o["object"]["vectorId"]) for o in j) != sorted(map(str, vectors)):
        return "QueryOrApiFailure", "missing, duplicate or unexpected StatCan vectors", None
    periods, releases = {}, {}
    for o in j:
        vector = str(o["object"]["vectorId"])
        points = o["object"].get("vectorDataPoint", [])
        if not points:
            return "QueryOrApiFailure", f"vector {vector} has no points", None
        by_period = {dt.date.fromisoformat(p["refPer"]): p for p in points}
        if len(by_period) != len(points):
            raise ValueError(f"duplicate reference period for vector {vector}")
        period = max(by_period)
        periods[vector] = period.isoformat()
        release = by_period[period].get("releaseTime")
        if release is not None:
            # WDS publishes releaseTime in Eastern time, including daylight-saving time.
            if "T" not in release:
                raise ValueError(f"missing release time for vector {vector}")
            t = dt.datetime.fromisoformat(release)
            if t.tzinfo is None:
                t = t.replace(tzinfo=ZoneInfo("America/Toronto"))
            release = t.astimezone(dt.timezone.utc).isoformat().replace("+00:00", "Z")
        releases[vector] = release
    return "Records", None, {"valid_period": periods, "published_at": releases}


def ghgrp_ok(rows):
    # The endpoint is scoped to RY2023. An empty response carries no evidence of a true zero.
    if not isinstance(rows, list) or not rows:
        return "QueryOrApiFailure", "expected nonempty RY2023 Subpart H records", None
    if any(not isinstance(r, dict) or str(r.get("reporting_year")) != "2023"
           or not r.get("facility_id") or not r.get("ghg_name") for r in rows):
        return "QueryOrApiFailure", "unexpected Subpart H record or reporting year", None
    return "Records", None, {"valid_period": "2023"}


def refresh_time(header):
    if header:
        try:
            t = email.utils.parsedate_to_datetime(header)
            if t.tzinfo is not None:
                return t.astimezone(dt.timezone.utc).isoformat().replace("+00:00", "Z")
        except (ValueError, TypeError, OverflowError):
            pass
    return None


def refresh_time_with_basis(source, header, fields):
    """Resolve refreshed_at and its provenance basis (DATA02-API-REFRESH, 2026-12-02).

    HTTP Last-Modified is authoritative when present. For BLS PPI and StatCan APIs, which omit
    Last-Modified, the owner ruling DATA02-API-REFRESH authorizes the publisher's own release
    timestamp recorded with its explicit basis. Other sources without Last-Modified fail closed.
    """
    http_ts = refresh_time(header)
    if http_ts is not None:
        return http_ts, "http_last_modified"
    if not fields:
        return None, None
    published = fields.get("published_at")
    if source in STATCAN_VECTORS and isinstance(published, dict):
        releases = [ts.strip() for ts in published.values() if isinstance(ts, str) and ts.strip()]
        if releases:
            return max(releases), "statcan_release_time"
    if source == "BLS-01..08,14" and isinstance(published, dict) and published:
        if all(isinstance(ts, str) and ts.strip() for ts in published.values()):
            return max(ts.strip() for ts in published.values()), "bls_ppi_release_schedule"
    return None, None


def mis_release(name):
    """Return the reporting month and format, including USGS's numbered attachment variants."""
    match = re.fullmatch(r"mis-([0-9]{4})(0[1-9]|1[0-2])-cemen(?:_[0-9]+)?\.(xlsx|pdf)", name)
    if match:
        return f"{match[1]}-{match[2]}", match[3]
    return None


def workbook_period(source, name, path):
    book = mis.sheets(path.read_bytes())
    if source == "CEN-08":
        head = next((r for r in book["Table1"] if r and r[0] == "Type of Construction"), [])
        latest = re.fullmatch(r"([A-Za-z]{3})\s+([0-9]{4})", head[1]) if len(head) > 1 else None
        if latest:
            month = [m[:3] for m in mis.MONTHS].index(latest[1]) + 1
            return f"{latest[2]}-{month:02d}"
    else:
        for row in book["Text"]:
            title = re.fullmatch(r"Cement in ([A-Za-z]+) ([0-9]{4})", row[0]) if row else None
            if title:
                month = mis.MONTHS.index(title[1]) + 1
                period = f"{title[2]}-{month:02d}"
                if mis_release(name) != (period, "xlsx"):
                    raise ValueError("MIS workbook title and filename disagree")
                return period
    raise ValueError("missing reporting period in workbook")


def inspect_payload(source, name, path):
    """Classify the payload and extract the latest reporting period (per series for APIs)."""
    if not path.stat().st_size:
        return "QueryOrApiFailure", "empty body", None
    if source in {"CEN-08", "USGS-14"} and name == "landing.html":
        links = release_links(source, path)
        if not links:
            return "QueryOrApiFailure", "publisher listing has no recognized release link", None
        if source == "USGS-14":
            latest = {}
            for href in links:
                period, kind = mis_release(pathlib.PurePosixPath(urllib.parse.urlsplit(href).path).name)
                latest[kind] = period
            return "Records", None, {"latest_listed_periods": latest}
        return "Records", None, None
    if source == "BLS-01..08,14" and name.endswith((".xlsx", ".htm")):
        try:
            for target, stamp in mis.pl.RELEASES.items():
                release = mis.instant(stamp)
                workbook, notice = edition.urls(target, release)
                if name == workbook.rsplit("/", 1)[1]:
                    edition.indices(mis.sheets(path.read_bytes()), target, release, mis.pl.SERIES)
                    return "Records", None, {"valid_period": target}
                if name == notice.rsplit("/", 1)[1]:
                    edition.check_notice(path.read_bytes(), target, release)
                    return "Records", None, {"valid_period": target, "published_at": stamp}
            raise ValueError("unknown dated PPI edition")
        except (ValueError, KeyError, IndexError, TypeError, AttributeError, ET.ParseError, zipfile.BadZipFile) as err:
            return "QueryOrApiFailure", f"invalid PPI edition: {err}", None
    if source == "BLS-01..08,14":
        return json_check(bls_ok)(path)
    if source in STATCAN_VECTORS:
        return json_check(lambda j: statcan_ok(j, STATCAN_VECTORS[source]))(path)
    if source == "EPA-09":
        return json_check(ghgrp_ok)(path)
    if name.endswith(".xlsx") and (source in {"USGS-01", "USGS-14"} or (source == "CEN-08" and name == "release.xlsx")):
        try:
            return "Records", None, {"valid_period": workbook_period(source, name, path)}
        except (ValueError, KeyError, IndexError, TypeError, AttributeError, ET.ParseError, zipfile.BadZipFile) as e:
            return "QueryOrApiFailure", f"invalid release workbook: {e}", None
    if name.lower().endswith((".pdf", ".xls")):
        with path.open("rb") as stream:
            header = stream.read(8)
        signature = b"%PDF-" if name.lower().endswith(".pdf") else bytes.fromhex("d0 cf 11 e0 a1 b1 1a e1")
        if not header.startswith(signature):
            return "QueryOrApiFailure", "response lacks the expected document signature", None
    if name.lower().endswith((".zip", ".xlsx")) and not zipfile.is_zipfile(path):
        return "QueryOrApiFailure", "response is not a ZIP container", None
    return "Records", None, None


class ListingParser(HTMLParser):
    def __init__(self):
        super().__init__()
        self.links = set()

    def handle_starttag(self, tag, attrs):
        if tag == "a":
            href = dict(attrs).get("href")
            if href:
                self.links.add(href.strip())


def release_links(source, path, *, since=None, stored=(), base_url=MIS_LISTING):
    parser = ListingParser()
    parser.feed(path.read_text(encoding="utf-8", errors="replace"))
    parser.close()
    found = []
    for href in sorted(parser.links):
        try:
            url = urllib.parse.urlsplit(href)
        except ValueError:
            continue
        if url.scheme and url.scheme.lower() not in {"http", "https"}:
            continue
        name = pathlib.PurePosixPath(url.path).name
        if source == "CEN-08":
            if name.lower() in {"release.xlsx", "release.xls"}:
                found.append(("", "census", href))
        else:
            release = mis_release(name)
            if release:
                found.append((*release, href))
    newest = {}
    for period, kind, _ in found:
        newest[kind] = max(period, newest.get(kind, ""))
    return [href for period, kind, href in found
            if period == newest[kind]
            or (since is not None and period >= since and urllib.parse.urljoin(base_url, href) not in stored)]


def mis_capture_history():
    """Return the beginning of prospective collection and URLs with a stored, successful response."""
    periods, stored = set(), set()
    try:
        stream = MANIFEST.open("rb")
    except FileNotFoundError:
        return None, stored
    with stream:
        fcntl.flock(stream, fcntl.LOCK_SH)
        for row in map(mis.parse_json, stream):
            if row.get("schema") != SCHEMA or row.get("source_id") != "USGS-14" or row.get("method") != "GET":
                continue
            url = row["url"]
            if url == MIS_LISTING and row.get("fetch_outcome") == "Records":
                # The listing is durable before the first download, including on an interrupted initial poll.
                listing = row.get("latest_listed_periods", {})
                if not isinstance(listing, dict) or any(
                        kind not in {"pdf", "xlsx"} or not isinstance(period, str)
                        or not re.fullmatch(r"[0-9]{4}-(?:0[1-9]|1[0-2])", period)
                        for kind, period in listing.items()):
                    raise ValueError("invalid latest_listed_periods on archived MIS listing")
                periods.update(listing.values())
                continue
            release = mis_release(pathlib.PurePosixPath(urllib.parse.urlsplit(url).path).name)
            if release:
                # Legacy manifests have only the document requests to establish their collection window.
                periods.add(release[0])
                digest = row.get("sha256")
                if (row.get("fetch_outcome") == "Records" and row.get("store") in {"repo", "local"}
                        and isinstance(digest, str) and mis.pl.DIGEST.fullmatch(digest)):
                    stored.add(url)
    return min(periods, default=None), stored


def poll_ppi_edition(target):
    """Capture the period-specific release and workbook, including independent failures."""
    for url in edition.urls(target, mis.instant(mis.pl.RELEASES[target])):
        yield record(PPI, "RL-CON-03", url, url.rsplit("/", 1)[1],
                     note="Source: U.S. Bureau of Labor Statistics, dated PPI release archive")


def wait_turn(url):
    """Sleep until the site's robots.txt allows the next request."""
    host = urllib.parse.urlsplit(url).hostname
    if host in ASKED:
        time.sleep(max(0, ASKED[host] + CRAWL_DELAY[host] - time.monotonic()))
    if host in CRAWL_DELAY:
        ASKED[host] = time.monotonic()


def poll_source(source_id, lane, kind, target):
    if kind == "url":
        wait_turn(target)
        yield record(source_id, lane, target, NAMES.get(target) or target.rstrip("/").split("/")[-1])
    elif kind == "bls_v1":
        year = now()[0].year
        body = json.dumps({"seriesid": BLS_SERIES, "startyear": str(year - 2), "endyear": str(year)}).encode()
        row = record(source_id, lane, target, f"bls_v1_ppi_{year - 2}_{year}.json", body, "application/json")
        yield row
        if row["fetch_outcome"] == "Records":
            latest = max(row["valid_period"][sid] for sid in mis.pl.SERIES)
            if latest in mis.pl.RELEASES:
                yield from poll_ppi_edition(latest)
    elif kind == "statcan":
        body = json.dumps([{"vectorId": v, "latestN": 36} for v in STATCAN_VECTORS[source_id]]).encode()
        yield record(source_id, lane, target, f"statcan_{source_id}_latest36.json", body, "application/json")
    elif kind in ("usgs_mis", "census_c30"):
        since, stored = mis_capture_history() if kind == "usgs_mis" else (None, ())
        page = record(source_id, lane, target, "landing.html",
                      note="the listing page, kept as evidence of what the poll found")
        yield page
        if page["fetch_outcome"] == "Records":
            page_path = (ROOT / page["path"] if page["store"] == "repo" else
                         objects.find(page))
            for href in release_links(source_id, page_path, since=since, stored=stored, base_url=page["final_url"]):
                url = urllib.parse.urljoin(page["final_url"], href)
                yield record(source_id, lane, url, pathlib.PurePosixPath(urllib.parse.urlsplit(url).path).name)
    else:
        raise ValueError(f"unsupported Week-1 source kind {kind}")


def capture(only):
    ARCHIVE.mkdir(parents=True, exist_ok=True)
    failed = set()
    for source in SOURCES:
        if not only or source[0] in only:
            for row in poll_source(*source):
                if row["fetch_outcome"] != "Records":
                    failed.add(source[0])
    return failed


def register_r6():
    """Adds manifest rows for the R6 research samples (captured 2026-11-28), the earliest first-print copies."""
    import csv
    ARCHIVE.mkdir(parents=True, exist_ok=True)
    cat = {r["source_id"]: r for r in csv.DictReader(open(ROOT / "planning/research/R6_public_data_catalog.csv"))}
    samples = [("USGS-01", "RL-CON-01/02", "USGS-MIS/mis-202608-cemen.xlsx"),
               ("BLS-01", "RL-CON-03", "BLS-PPI/bls_ppi_v1_2025_2026.json"),
               ("CEN-08", "RL-CON-04", "CEN-C30/release.xlsx"),
               ("CA-01", "RL-CON-07", "STATCAN-CEMENT/statcan_16100048_msm_cement_readymix_latest12.json"),
               ("CA-02", "RL-CON-07", "STATCAN-CEMENT/statcan_16100048_msm_cement_readymix_provinces_latest12.json"),
               ("CA-10", "RL-CON-07", "STATCAN-CEMENT/statcan_23100216_cement_tonnes_latest24.json")]
    for sid, lane, rel in samples:
        tier, licence = rights(sid)
        p = ROOT / "planning/research/R6_samples" / rel
        row = {"schema": SCHEMA, "source_id": sid, "lane": lane, "tier": tier, "licence": licence,
               "url": cat[sid]["url"], "method": None, "captured_at": cat[sid]["accessed"], "captured_unix_us": None,
               "bytes": p.stat().st_size, "sha256": sha256(p), "blake3": b3(p), "fetch_outcome": "Records",
               "store": "repo", "path": str(p.relative_to(ROOT)),
               "note": "R6 research sample; capture time is the catalog's 'accessed' date, not a recorded timestamp; "
                       "first committed in 32c7b76 and pushed to GitHub on 2026-11-29"}
        append_manifest(row)
        print(f"{sid:14} registered {rel} ({row['captured_at']})")


def main(argv=None):
    parser = argparse.ArgumentParser(description="Capture Week-1 publisher releases and identity sources.")
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--only", nargs="+", choices=[s[0] for s in SOURCES], metavar="SOURCE_ID",
                       help="poll only the named Week-1 sources")
    group.add_argument("--ppi-edition", choices=sorted(mis.pl.RELEASES), metavar="YYYY-MM",
                       help="capture the official BLS release and detailed workbook for a registered reference month")
    group.add_argument("--register-r6", action="store_true", help="register the dated R6 research samples")
    args = parser.parse_args(argv)
    subprocess.run(["b3sum", "--version"], capture_output=True, check=True)
    if args.ppi_edition:
        results = list(poll_ppi_edition(args.ppi_edition))
        return 0 if all(row["fetch_outcome"] == "Records" for row in results) else 4
    if args.register_r6:
        register_r6()
        return 0
    failed = capture(set(args.only or []))
    if failed:
        print("Incomplete poll; see manifest outcomes for " + ", ".join(sorted(failed)), file=sys.stderr)
        return 4
    return 0


if __name__ == "__main__":
    sys.exit(main())
