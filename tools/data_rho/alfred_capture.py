#!/usr/bin/env python3
"""GATE-DATA-RHO-01 archive audit, RL-CON-03 (plan P2 §10.7, P5B §33.4 OPEN-DATA-RHO; IR-19): first-print
coverage of the lane's BLS PPI series in ALFRED, captured through the FRED API.

Run: python3 -I tools/data_rho/alfred_capture.py            (network; needs FRED_API_KEY)

The key comes from the FRED_API_KEY environment variable, or a .env file (FRED_API_KEY=...) at the checkout root.
It is never printed or written: request URLs are recorded without it, and a response that contains it is refused.

For each series it fetches the vintage dates and the initial-release observations (output_type 4, "Initial Release
Only"). The raw responses are FRED API output, so they stay in the local store ($BIG_SCRATCH/franken_concrete/alfred,
not committed); the committed manifest pins each by sha256 and size and records what was derived from it:
- the first-print coverage: FRED's initial-release view lists only reference months first published after ALFRED
  began tracking the series, so coverage runs from the first such month to the newest one captured;
- gaps, each with its reason: a month inside that coverage with no numeric initial release; or a month first
  released in the same vintage as the following month, whose own first print is therefore not separately archived
  (ALFRED may have missed a release, or the publisher combined them; this audit cannot tell, so it counts the month
  as a gap, which understates coverage rather than overstating it);
- late first prints: other initial releases more than 60 days after the reference month's end, which stay covered.

This product uses the FRED® API but is not endorsed or certified by the Federal Reserve Bank of St. Louis. The
underlying series are the U.S. Bureau of Labor Statistics' Producer Price Indexes.
"""

import datetime as dt
import hashlib
import json
import os
import pathlib
import sys
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[2]
SERIES = ["WPU1322", "WPU1331", "WPU1332", "WPU1333", "WPU1334", "WPU1335"]
API = "https://api.stlouisfed.org/fred/series/"
UA = "Mozilla/5.0 (compatible; first-print-capture/0.1)"
LATE_DAYS = 60
MANIFEST = ROOT / "archive" / "forecasts" / "data_rho" / "alfred_rl-con-03.json"


def api_key():
    key = os.environ.get("FRED_API_KEY", "").strip()
    env = ROOT / ".env"
    if not key and env.is_file():
        for line in env.read_text().splitlines():
            name, _, value = line.partition("=")
            if name.strip() == "FRED_API_KEY":
                key = value.strip().strip('"').strip("'")
    if not key:
        sys.exit("FRED_API_KEY is not set (environment or .env at the checkout root)")
    return key


def fetch(path, params, key):
    """GET one FRED API endpoint; returns (url without the key, body bytes)."""
    query = "&".join(f"{k}={v}" for k, v in params) + "&file_type=json"
    shown = f"{API}{path}?{query}"
    req = urllib.request.Request(f"{shown}&api_key={key}", headers={"User-Agent": UA})
    with urllib.request.urlopen(req, timeout=120) as r:
        body = r.read()
    if key.encode() in body:
        sys.exit(f"refused: the response to {shown} contains the API key")
    return shown, body


def month_end(date):
    y, m = int(date[:4]), int(date[5:7])
    nxt = dt.date(y + (m == 12), m % 12 + 1, 1)
    return nxt - dt.timedelta(days=1)


def months(start, end):
    y, m = int(start[:4]), int(start[5:7])
    out = []
    while f"{y:04d}-{m:02d}" <= end[:7]:
        out.append(f"{y:04d}-{m:02d}")
        y, m = (y + 1, 1) if m == 12 else (y, m + 1)
    return out


def derive(vintages, observations):
    first_vintage = vintages[0]
    numeric = {o["date"][:7]: o for o in observations if o["value"] not in (".", "")}
    start = min(o["date"][:7] for o in observations)
    end = max(o["date"][:7] for o in observations)
    span = months(start, end)
    gaps, late = [], []
    for i, mo in enumerate(span):
        obs = numeric.get(mo)
        if obs is None:
            gaps.append({"month": mo, "reason": "no numeric initial release"})
            continue
        nxt = numeric.get(span[i + 1]) if i + 1 < len(span) else None
        if nxt is not None and nxt["realtime_start"] == obs["realtime_start"]:
            gaps.append({"month": mo, "reason": f"first released with {span[i + 1]} on {obs['realtime_start']}; "
                                                "not separately archived"})
            continue
        lag = (dt.date.fromisoformat(obs["realtime_start"]) - month_end(mo + "-01")).days
        if lag > LATE_DAYS:
            late.append({"month": mo, "first_released": obs["realtime_start"], "days_after_month_end": lag})
    return {
        "vintages": len(vintages),
        "first_vintage": first_vintage,
        "last_vintage": vintages[-1],
        "coverage": {"from_month": start, "to_month": end},
        "months_covered": len(months(start, end)) - len(gaps),
        "gaps": gaps,
        "late_first_prints": late,
    }


def main():
    key = api_key()
    stamp = dt.datetime.now(dt.timezone.utc)
    store = pathlib.Path(os.environ.get("BIG_SCRATCH") or os.environ.get("TMPDIR") or "/tmp")
    store = store / "franken_concrete" / "alfred" / stamp.strftime("%Y-%m-%d")
    store.mkdir(parents=True, exist_ok=True)
    rows = []
    for series in SERIES:
        captured = {}
        parsed = {}
        for kind, path, params in (
            ("vintagedates", "vintagedates", [("series_id", series)]),
            ("initial_release", "observations", [("series_id", series), ("realtime_start", "1776-07-04"),
                                                 ("realtime_end", "9999-12-31"), ("output_type", "4")]),
        ):
            url, body = fetch(path, params, key)
            local = store / f"{series}.{kind}.json"
            local.write_bytes(body)
            captured[kind] = {"url": url, "local_path": str(local), "bytes": len(body),
                              "sha256": hashlib.sha256(body).hexdigest()}
            parsed[kind] = json.loads(body)
        derived = derive(parsed["vintagedates"]["vintage_dates"], parsed["initial_release"]["observations"])
        rows.append({"series": series, "captures": captured, "derived": derived})
        d = derived
        print(f"{series}: {d['vintages']} vintages {d['first_vintage']}..{d['last_vintage']}; first prints "
              f"{d['coverage']['from_month']}..{d['coverage']['to_month']}, {d['months_covered']} months, "
              f"gaps {[g['month'] for g in d['gaps']] or 'none'}, late "
              f"{[x['month'] for x in d['late_first_prints']] or 'none'}")
    manifest = {
        "schema": "DATA-RHO-ALFRED-1",
        "lane": "RL-CON-03",
        "captured_at": stamp.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "notice": "This product uses the FRED® API but is not endorsed or certified by the Federal Reserve Bank of "
                  "St. Louis. Underlying data: U.S. Bureau of Labor Statistics Producer Price Indexes.",
        "raw_store": "local only ($BIG_SCRATCH/franken_concrete/alfred); FRED API output is not committed",
        "late_days": LATE_DAYS,
        "series": rows,
    }
    MANIFEST.parent.mkdir(parents=True, exist_ok=True)
    text = json.dumps(manifest, indent=1, ensure_ascii=False) + "\n"
    if key in text:
        sys.exit("refused: the manifest would contain the API key")
    MANIFEST.write_text(text)
    print(f"manifest: {MANIFEST.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
