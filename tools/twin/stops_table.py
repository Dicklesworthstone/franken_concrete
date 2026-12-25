#!/usr/bin/env python3
"""Build archive/twin/stops.json: how real cement kilns stop and start again, hour by hour (plan §44.33, BD-120).

    python3 -I tools/twin/stops_table.py --check | --write | --extract | --fetch
    python3 -I tools/twin/stops_table.py [--plant ID] [--hours N] [--year YYYY]

Three cement plants in New York were in a cap-and-trade programme for nitrogen oxides, and so had to report every hour
of their kilns to EPA: whether it burned fuel, and how much gas left the stack. EPA publishes those filings
(EPA-CAMPD). No other record in this archive shows a kiln by the hour.

- Catskill had one kiln. Its record runs from April 2003 to October 2010, when the kiln stopped for good, and lacks
  eleven months of 2005 and 2006. Glens Falls had one kiln with two stacks, on record from July to September 2002 and
  from May to September of 2003 to 2018. Its filings of 2016 to 2018 also list April, as 720 hours without fuel each.
  That is no record: the plant's yearly report leaves too few idle hours for it in 2016, and the kiln "starts" at
  midnight on 1 May each time. So April is left out. Ravena's stack served two kilns until 2016. An hour without fuel
  there means that both stood, so its stops are not those of a kiln, and only its hours are used, as a check.
- `lengths` counts the stops of the two single kilns by the hours that they lasted, and `lasted` lists them with the
  year in which they began. `slump` are those of 2009 and 2010, when little cement was sold. A stop at an end of the
  record is left out, as its length is unknown.
- `again` is the chance that a kiln stops again within so many hours of a start (Kaplan and Meier's estimate).
- `back` says how long after a start the gas flow was back at half and at nine tenths of its level, and how many hours
  of full flow the start cost in all. The level is the median of the 48 hours that ended 6 hours before the stop. Gas
  is not clinker: a kiln that is being heated burns fuel and makes none. A plant files a substitute for an hour that
  its meter missed. Such an hour is not used, so the flow may have been back a little sooner (`gaps` counts these
  starts).
- `records` holds every year on record, in one part or two, with the hour and the length of each stop. A stop that the
  start or end of a part cuts off is there with the hours that the part shows.

`checks` sets the table beside numbers it was not made from:
- `totals`: each filing also states the hours that the unit ran in the quarter.
- `ravena`: the plant's hours of a year in this record and in its greenhouse gas report (EPA-09).
- `country`: the part of each year that US stacks with one kiln ran, from their greenhouse gas reports, and Glens Falls
  among them. `idle` counts the stacks that did not run at all; the other numbers leave them out.
- `shared`: the same for the years in which Glens Falls is in both. `warm` is the part of May to September that it ran,
  by the filings, and `cold` that of the other months, which is what the report has beyond the filings.

`stacks` holds the hours of every kiln stack with a CO2 monitor, 2010 to 2023, from the greenhouse gas reports: the
year, the hours, and their part of the year in percent, which is null where a report covers only a part of the year.
`archive/twin/extract-stops` holds the hours, the filings' own totals, the stacks, and the digest of every file. The
files themselves name people, so they stay in the object store. `--fetch` gets them again.
"""

import argparse
import calendar
import collections
import csv
import datetime as dt
import hashlib
import importlib.util
import io
import itertools
import json
import math
from pathlib import Path
import re
import statistics
import sys
import time
import urllib.request
import xml.etree.ElementTree as ET
import zipfile

HERE = Path(__file__).resolve().parent


def _load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


st = _load("shock_table")
pt = st.pt
ROOT, Refusal = pt.ROOT, pt.Refusal
TABLE = ROOT / "archive/twin/stops.json"
ANSWERS = ROOT / "fixtures/twin/stops_answers.json"
ASKED = ({}, {"plant": "3000006"}, {"plant": "3000585"}, {"hours": "1"}, {"hours": "48"},
         {"hours": "1094", "year": "2018"}, {"year": "2005"}, {"plant": "2300284", "hours": "11", "year": "2008"})
EXTRACT = ROOT / "archive/twin/extract-stops"
FILES, HOURS, TOTALS, STACKS = (EXTRACT / name for name in ("files.csv", "hours.psv", "totals.csv", "stacks.csv"))
FILINGS = "https://api.epa.gov/easey/bulk-files/"
REPORTS = "https://data.epa.gov/efservice/H_CEMS_DETAILS/REPORTING_YEAR/=/"
AGENT = "Mozilla/5.0 (compatible; first-print-capture/0.1)"
CAPTURED = {"EPA-CAMPD": "2026-12-25T00:30:26.159679Z", "EPA-09": "2026-12-25T00:28:33.397232Z"}
CREDIT = ("U.S. Environmental Protection Agency, Clean Air Markets Division and Greenhouse Gas Reporting Program; "
          "U.S. Geological Survey, Mineral Industry Surveys. Computed from their data by this project")

# The plants in EPA's files: the unit that is a kiln, the stacks that carry its gas, the months on record, and a name.
KILNS = {"880043": ("Catskill", "1", ("1",), range(1, 13)),
         "880052": ("Glens Falls", "01070", ("MS1N", "MS1S"), range(5, 10))}
REPORTED = "1000290"  # Glens Falls in the greenhouse gas reports
TWINS = ("880044", "41000", "1005360")  # Ravena: its unit here, and its number in the greenhouse gas reports
# Names of units that are one kiln, though they have a comma or an "and" in them.
ONE = {"American Cement Company, Sumterville", "Lehigh Cement Co. LLC, York, PA 17404", "kiln and in line raw mill"}
SLUMP = (2009, 2010)
SUMMER = 24 * 153  # the hours of May to September
CLASSES = ((1, 2), (3, 5), (6, 11), (12, 23), (24, 47), (48, 167), (168, 335), (336, None))
STOOD = ((1, 2), (3, 11), (12, 47), (48, None))
WITHIN = (24, 72, 168)
# The level before a stop: 48 hours, but not the last 6, and at least 24 of them measured.
BEFORE, LAST, ENOUGH = 48, 6, 24
WATCHED = 72  # hours after a start in which the flow may come back
MEASURED = {"01", "02", "03", "04"}  # EPA's codes for a monitor, its spare, and the reference method; others are filled


# --- from EPA's files to the extract

def filing(text):
    """The hours and the stated totals of a filing in EPA's old format: records 300, 220 and 307, by their columns."""
    runs, flows, totals = {}, {}, []
    for line in text.splitlines():
        kind, unit = line[:3], line[3:9].strip()
        if kind == "300":
            runs[unit, old_day(line[9:15]), int(line[15:17])] = hundredths(line[17:21])
        elif kind == "220" and line[55:57].strip().zfill(2) in MEASURED:
            flow = line[38:48].strip() or line[28:38].strip()
            flows[unit, old_day(line[15:21]), int(line[21:23])] = thousands(flow)
        elif kind == "307":
            totals.append((unit, "hours", line[57:61].strip()))
    return runs, flows, totals


def new_filing(data):
    """The same of a filing in XML."""
    runs, flows, totals = {}, {}, []
    for _, e in ET.iterparse(io.BytesIO(data)):
        unit = e.findtext("UnitID") or e.findtext("StackPipeID")
        if e.tag == "HourlyOperatingData":
            at = unit, e.findtext("Date"), int(e.findtext("Hour"))
            runs[at] = hundredths(e.findtext("OperatingTime"))
            for m in e.iter("MonitorHourlyValueData"):
                if m.findtext("ParameterCode") == "FLOW" and m.findtext("MODCCode") in MEASURED:
                    flows[at] = thousands(m.findtext("AdjustedHourlyValue") or m.findtext("UnadjustedHourlyValue"))
            e.clear()
        elif e.tag == "SummaryValueData" and e.findtext("ParameterCode") == "OPHOURS":
            totals.append((unit, "hours", e.findtext("CurrentReportingPeriodTotal")))
    return runs, flows, totals


def old_day(digits):
    return f"20{digits[:2]}-{digits[2:4]}-{digits[4:]}"


def hundredths(text):
    return round(100 * float(text or 0))


def thousands(text):
    """A flow in standard cubic feet an hour, to the nearest thousand, which is how fine the meters are."""
    return round(float(text) / 1000)


def listed():
    with FILES.open(encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def stored(row):
    return pt.OBJECTS / row["sha256"] / row["path"].rsplit("/", 1)[-1]


def fetch():
    for row in listed():
        path = stored(row)
        if path.exists():
            continue
        request = urllib.request.Request(row["path"], headers={"User-Agent": AGENT})
        with urllib.request.urlopen(request, timeout=120) as r:
            raw = r.read()
        if hashlib.sha256(raw).hexdigest() != row["sha256"]:
            raise Refusal(f"{row['path']}: EPA now serves other bytes than on {CAPTURED[row['source']][:10]}")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(raw)
        print(f"{path.name}: {len(raw)} bytes")
        time.sleep(1.5)


def extract():
    """Copy the hours, the totals and the stacks out of the stored files. Nothing else of them is kept."""
    kept = {(plant, unit) for plant, (_, unit, stacks, _) in KILNS.items() for unit in (unit, *stacks)} | {TWINS[:2]}
    runs, flows, totals, stacks = {}, {}, [], []
    for row in listed():
        path = stored(row)
        if not path.exists() or pt.sha256(path) != row["sha256"]:
            raise Refusal(f"{path} is not the stored file; get it with --fetch")
        if row["source"] == "EPA-09":
            stacks += stack_rows(json.loads(path.read_bytes()))
            continue
        plant = path.name[:6]
        year, quarter = re.search(r"/(\d{4})/q(\d)/", row["path"]).groups()
        with zipfile.ZipFile(path) as z:
            for name in z.namelist():
                data = z.read(name)
                r, f, t = new_filing(data) if name.endswith(".xml") else filing(data.decode("latin-1"))
                for found, new in ((runs, r), (flows, f)):
                    found.update({(plant, *at): v for at, v in new.items() if (plant, at[0]) in kept})
                totals += [(plant, unit, year, quarter, hours) for unit, _, hours in t if (plant, unit) in kept]
    days = sorted({at[:3] for at in runs})
    lines = ["facility|unit|day|run_hundredths|flow_thousand_scfh"]
    for day in days:
        run = [runs.get((*day, h), "") for h in range(24)]
        flow = [flows.get((*day, h), "") if day[0] in KILNS else "" for h in range(24)]
        lines.append("|".join((*day, *(short(x) for x in (run, flow)))))
    HOURS.write_text("\n".join(lines) + "\n", encoding="utf-8")
    write_csv(TOTALS, ("facility", "unit", "year", "quarter", "hours"), sorted(totals))
    write_csv(STACKS, ("year", "facility_id", "facility", "stack", "units", "from", "to", "hours"), sorted(stacks))


def short(day):
    """Twenty-four values, or the one that they all are."""
    return str(day[0]) if len(set(day)) == 1 else ",".join(map(str, day))


def write_csv(path, head, rows):
    with path.open("w", encoding="utf-8", newline="") as f:
        csv.writer(f, lineterminator="\n").writerows([head, *rows])


def stack_rows(rows):
    """One row for each stack and year of EPA's table, which has one for each quarter."""
    found = {}
    for r in rows:
        key = str(r["reporting_year"]), str(r["facility_id"]), r["cml_name"]
        same = (r["facility_name"], r["unit_names"], r["cems_methodology_start_date"], r["cems_methodology_end_date"],
                r["cml_total_operating_hours"])
        if found.setdefault(key, same) != same:
            raise Refusal(f"EPA's rows of stack {key} do not agree")
    return [(year, facility, name, stack, *rest) for (year, facility, stack), (name, *rest) in found.items()]


# --- from the extract to the table

def read_hours(path=HOURS):
    """{(facility, unit): {hour since 2000: (hundredths of it with fuel, gas flow or None)}}."""
    found = collections.defaultdict(dict)
    with path.open(encoding="utf-8") as f:
        next(f)
        for line in f:
            plant, unit, day, run, flow = line.rstrip("\n").split("|")
            first = hour_of(dt.date.fromisoformat(day))
            run, flow = (x.split(",") if "," in x else [x] * 24 for x in (run, flow))
            for h in range(24):
                if run[h]:
                    found[plant, unit][first + h] = int(run[h]), int(flow[h]) if flow[h] else None
    return dict(found)


ZERO = dt.date(2000, 1, 1)


def hour_of(day):
    return 24 * (day - ZERO).days


def day_of(hour):
    return ZERO + dt.timedelta(days=hour // 24)


def stretches(hours):
    """[(burning, first hour, length, whether the record shows its start, and its end)], in order."""
    out = []
    for h in sorted(hours):
        on = hours[h][0] > 0
        if out and out[-1][1] + out[-1][2] == h:
            if out[-1][0] == on:
                out[-1][2] += 1
                continue
            out[-1][4] = True
            out.append([on, h, 1, True, False])
        else:
            out.append([on, h, 1, False, False])
    return [tuple(s) for s in out]


def in_class(classes, hours):
    return next(c for c in classes if c[0] <= hours and (c[1] is None or hours <= c[1]))


def chance_again(runs, within):
    """Kaplan and Meier: the chance of a stop so soon after a start. `runs` are (hours, whether they ended)."""
    left = 1.0
    for hour in range(1, within + 1):
        at_risk = sum(n >= hour for n, _ in runs)
        left *= 1 - sum(n == hour and ended for n, ended in runs) / at_risk if at_risk else 1
    return 1 - left


def full_flow(kiln, hours):
    """The gas of a kiln by hour, None where a stack's meter missed it."""
    plant, (_, _, stacks, _) = kiln
    if len(stacks) == 1:
        return {h: flow for h, (_, flow) in hours[plant, stacks[0]].items()}
    each = [hours[plant, s] for s in stacks]
    return {h: None if any(x.get(h, (0, None))[1] is None for x in each) else sum(x[h][1] for x in each)
            for h in each[0]}


def starts(kiln_hours, flow):
    """Each start after a stop whose length is known: hours stood, the flow after it, and whether it held."""
    out = []
    parts = stretches(kiln_hours)
    for before, stop, after in zip(parts, parts[1:], parts[2:]):
        if stop[0] or not (stop[3] and stop[4]):
            continue
        level = [flow[h] for h in range(stop[1] - LAST - BEFORE, stop[1] - LAST)
                 if kiln_hours.get(h, (0,))[0] > 0 and flow.get(h) is not None]
        if len(level) < ENOUGH:
            continue
        level = statistics.median(level)
        seen = [flow.get(h) for h in range(after[1], after[1] + min(after[2], WATCHED))]
        part = [None if f is None else f / level for f in seen]
        half, back = (next((k for k, f in enumerate(part) if f is not None and f >= share), None)
                      for share in (0.5, 0.9))
        out.append({"stood": stop[2], "half": half, "back": back,
                    "gap": back is not None and None in part[:back],
                    "again": back is None and after[4] and after[2] <= WATCHED,
                    "lost": None if back is None else sum(1 - f for f in filled(part[:back + 1])[:-1])})
    return out


def filled(part):
    """The list with each missing value put at the mean of its neighbours, or at the next one where it begins."""
    known = [k for k, f in enumerate(part) if f is not None]
    out = []
    for k, f in enumerate(part):
        if f is None:
            around = [part[i] for i in (max((i for i in known if i < k), default=None),
                                        min((i for i in known if i > k), default=None)) if i is not None]
            f = sum(around) / len(around)
        out.append(f)
    return out


def records_of(name, hours):
    """The parts of each year that the record holds without a break: their hours, those with fuel, and their stops."""
    out = []
    for year, some in itertools.groupby(sorted(hours), key=lambda h: day_of(h).year):
        parts = stretches({h: hours[h] for h in some})
        pieces = []
        for on, first, length, begins, _ in parts:
            if not begins:
                pieces.append([])
            pieces[-1].append((on, first, length))
        for piece in pieces:
            start, size = piece[0][1], sum(n for *_, n in piece)
            stops = [[str(h - start), str(n)] for on, h, n in piece if not on]
            out.append({"kiln": name, "year": str(year), "from": str(day_of(start)), "hours": str(size),
                        "ran": str(sum(n for on, _, n in piece if on)), "stops": stops})
    return out


def spread(parts):
    """The mean, and the values that 5, 25, 50, 75 and 95 of 100 stay below, in percent."""
    parts = sorted(parts)
    return {"stacks": str(len(parts)), "mean": st.percent(statistics.fmean(parts), 1),
            "percentiles": [st.percent(parts[(len(parts) - 1) * p // 100], 1) for p in (5, 25, 50, 75, 95)]}


def whole_year(row):
    return row["from"] == f"{row['year']}-01-01" and row["to"] == f"{row['year']}-12-31"


def hours_of_year(year):
    return 8784 if calendar.isleap(int(year)) else 8760


def read_stacks(path=STACKS):
    """The rows of the stacks. EPA has no hours for a few of them, and those are left out."""
    with path.open(encoding="utf-8", newline="") as f:
        return [r for r in csv.DictReader(f) if r["hours"]]


def one_kiln(row):
    """Whether the plant named one unit for the stack."""
    return row["units"] in ONE or not re.search(r"[,&+;]| and ", row["units"])


def part_of_year(row):
    return int(row["hours"]) / hours_of_year(row["year"])


def check_country(hours, stacks):
    """The part of each year that stacks with one kiln ran, and Glens Falls among them."""
    summers = collections.Counter(day_of(h).year for h, (run, _) in on_record("880052", hours).items() if run > 0)
    years, shared = [], collections.defaultdict(list)
    for year in sorted({r["year"] for r in stacks}):
        some = [r for r in stacks if r["year"] == year and one_kiln(r) and whole_year(r)]
        ran = [part_of_year(r) for r in some if int(r["hours"]) > 0]
        [mine] = [part_of_year(r) for r in some if r["facility_id"] == REPORTED]
        years.append({"year": year, "idle": str(len(some) - len(ran)), **spread(ran),
                      "glens_falls": st.percent(mine, 1)})
        if int(year) in summers:
            all_hours, summer = hours_of_year(year), summers[int(year)]
            shared["mean"].append(statistics.fmean(ran))
            shared["glens_falls"].append(mine)
            shared["warm"].append(summer / SUMMER)
            shared["cold"].append((mine * all_hours - summer) / (all_hours - SUMMER))
            last = year
    return years, {"years": [years[0]["year"], last],
                   **{k: st.percent(statistics.fmean(v), 1) for k, v in shared.items()}}


def quartiles(values):
    values = sorted(values)
    return [str(values[(len(values) - 1) * p // 4]) for p in (1, 2, 3)]


def check_totals(hours):
    """Each filing's own count of the quarter's hours against those read from it."""
    mine = collections.Counter()
    for (plant, unit), rows in hours.items():
        for h, (run, _) in rows.items():
            day = day_of(h)
            mine[plant, unit, day.year, (day.month + 2) // 3] += run > 0
    with TOTALS.open(encoding="utf-8", newline="") as f:
        stated = list(csv.DictReader(f))
    differ = []
    for r in stated:
        found = mine[r["facility"], r["unit"], int(r["year"]), int(r["quarter"])]
        if found != int(r["hours"]):
            differ.append([r["facility"], r["unit"], f"{r['year']}Q{r['quarter']}", r["hours"], str(found)])
    return {"compared": str(len(stated)), "differ": differ}


def check_ravena(hours, stacks):
    ran = collections.Counter()
    for h, (run, _) in hours[TWINS[:2]].items():
        ran[day_of(h).year] += run > 0
    # Two stacks in one year are the old kilns' and the new one's.
    reports = collections.defaultdict(list)
    for r in stacks:
        if r["facility_id"] == TWINS[2]:
            reports[int(r["year"])].append(int(r["hours"]))
    return [[str(y), str(ran[y]), str(reports[y][0])] for y in sorted(ran) if len(reports[y]) == 1]


def plants_by_report():
    """{number in the greenhouse gas reports: MSHA's number} of the plants on the map and of those that closed."""
    table = json.loads((ROOT / "archive/twin/plants.json").read_text(encoding="utf-8"))
    shut = {p["ghgrp_id"]: p["msha_id"] for p in table["kilns_closed"]}
    return shut | {p["epa"]["E-GGRT"]["id"]: p["msha_id"] for p in table["plants"] if (p["epa"] or {}).get("E-GGRT")}


def on_record(plant, hours):
    """The hours of a kiln in the months of its record."""
    _, unit, _, months = KILNS[plant]
    return {h: v for h, v in hours[plant, unit].items() if day_of(h).month in months}


def build():
    hours, stacks = read_hours(), read_stacks()
    years, shared = check_country(hours, stacks)
    kilns, stops, runs, back, records = [], [], [], [], []
    for plant, facts in KILNS.items():
        name, mine = facts[0], on_record(plant, hours)
        parts = stretches(mine)
        last = max(h + n for on, h, n, *_ in parts if on)
        mine = {h: v for h, v in mine.items() if h < last}
        parts = stretches(mine)
        whole = [s for s in parts if not s[0] and s[3] and s[4]]
        stops += [(s[2], day_of(s[1]).year) for s in whole]
        runs += [(s[2], s[4]) for s in parts if s[0] and s[3]]
        kilns.append({"name": name, "facility": plant, "from": str(day_of(parts[0][1])), "to": str(day_of(last - 1)),
                      "hours": str(sum(s[2] for s in parts)), "ran": str(sum(s[2] for s in parts if s[0])),
                      "stops": str(len(whole)), "longest": str(max(s[2] for s in whole))})
        found = starts(mine, full_flow((plant, facts), hours))
        for stood in STOOD:
            some = [s for s in found if in_class(STOOD, s["stood"]) == stood]
            seen = [s for s in some if s["back"] is not None]
            back.append({"kiln": name, "stood": [str(stood[0]), stood[1] and str(stood[1])], "starts": str(len(some)),
                         "again": str(sum(s["again"] for s in some)), "seen": str(len(seen)),
                         "gaps": str(sum(s["gap"] for s in seen)), "half": quartiles(s["half"] for s in seen),
                         "nine_tenths": quartiles(s["back"] for s in seen),
                         "lost": f"{statistics.median(s['lost'] for s in seen):.1f}"})
        records += records_of(name, mine)
    by_class = collections.defaultdict(list)
    for n, year in stops:
        by_class[in_class(CLASSES, n)].append((n, year in SLUMP))
    known = plants_by_report()
    by_stack = collections.defaultdict(dict)
    for r in stacks:
        by_stack[r["facility_id"], r["stack"]][r["year"]] = r
    return {
        "schema": "twin-stops/1", "last_evidence_us": pt.micros(max(CAPTURED.values())), "credit": CREDIT,
        "sources": {"EPA-CAMPD": {"url": FILINGS, "captured_at": CAPTURED["EPA-CAMPD"], "files": digest(FILES)},
                    "EPA-09": {"url": REPORTS, "captured_at": CAPTURED["EPA-09"], "files": digest(FILES)}},
        "kilns": kilns,
        "lengths": [{"hours": [str(a), b and str(b)], "stops": str(len(by_class[a, b])),
                     "slump": str(sum(slump for _, slump in by_class[a, b])),
                     "stood": str(sum(n for n, _ in by_class[a, b]))} for a, b in CLASSES],
        "lasted": [[str(n), str(year)] for n, year in sorted(stops)],
        "again": [{"within": str(w), "percent": st.percent(chance_again(runs, w), 0)} for w in WITHIN],
        "back": back,
        "checks": {"totals": check_totals(hours), "ravena": check_ravena(hours, stacks),
                   "country": years, "shared": shared},
        "records": records,
        "stacks": [{"plant": known.get(facility), "report": facility, "name": rows[max(rows)]["facility"],
                    "stack": stack, "units": rows[max(rows)]["units"], "one_kiln": one_kiln(rows[max(rows)]),
                    "hours": [[y, r["hours"], st.percent(part_of_year(r), 1) if whole_year(r) else None]
                              for y, r in sorted(rows.items())]}
                   for (facility, stack), rows in sorted(by_stack.items())],
    }


def digest(path):
    return {str(path.relative_to(ROOT)): hashlib.sha256(path.read_bytes()).hexdigest()}


def year_of(table, year):
    """What the two kilns did in one year, as far as it is on record."""
    found = [r for r in table["records"] if r["year"] == year]
    if not found:
        raise Refusal(f"no kiln is on record in {year}")
    return found


def stop_of(table, hours):
    """How rare a stop of so many hours or more was, and how long the kilns took to come back from one like it."""
    longest = table["lasted"][-1][0]
    if not 1 <= hours <= int(longest):
        raise Refusal(f"the longest stop in the record lasted {longest} hours")
    began = [int(year) for n, year in table["lasted"] if int(n) >= hours]
    many = len(began)
    tenths = st.half_up(many * 87_600, sum(int(k["hours"]) for k in table["kilns"]))
    low, high = in_class(STOOD, hours)
    like = [b for b in table["back"] if b["stood"] == [str(low), high and str(high)]]
    return {"hours": str(hours), "as_long": str(many), "of": str(len(table["lasted"])),
            "slump": str(sum(year in SLUMP for year in began)), "a_year": f"{tenths // 10}.{tenths % 10}", "back": like}


def answer(table, plant=None, hours=None, year=None):
    """What `fconc twin stops` works out for a question."""
    said = {}
    if plant is not None:
        said["plant"] = [s for s in table["stacks"] if s["plant"] == plant]
        if not said["plant"]:
            raise Refusal(f"no kiln stack with a CO2 monitor belongs to a plant {plant}")
    if hours is not None:
        said["stop"] = stop_of(table, int(hours))
    if year is not None:
        said["year"] = year_of(table, str(year))
    return said


def answers(table):
    """What the program says to `ASKED`, which `fconc twin stops` must say too."""
    found = [{"args": [w for name, value in asked.items() for w in (f"--{name}", value)],
              "data": answer(table, **asked)} for asked in ASKED]
    return ("[" + ",\n".join(json.dumps(x, ensure_ascii=False, separators=(",", ":")) for x in found) + "]\n").encode()


def encode(table):
    """One line for each row of the long lists."""
    def line(value):
        return json.dumps(value, ensure_ascii=False, separators=(",", ":"))

    long = ("kilns", "lengths", "back", "records", "stacks")
    return ("{" + ",\n".join(f"{line(k)}:" + ("[\n" + ",\n".join(map(line, v)) + "\n]" if k in long else line(v))
                             for k, v in table.items()) + "}\n").encode()


def main():
    parser = argparse.ArgumentParser(description=__doc__.partition("\n")[0])
    for name in ("check", "write", "extract", "fetch"):
        parser.add_argument(f"--{name}", action="store_true")
    parser.add_argument("--plant", metavar="ID")
    parser.add_argument("--hours", type=int, metavar="N")
    parser.add_argument("--year", metavar="YYYY")
    args = parser.parse_args()
    if args.fetch or args.extract:
        (fetch if args.fetch else extract)()
        return 0
    if not (args.check or args.write):
        table = json.loads(TABLE.read_text(encoding="utf-8"))
        shown = answer(table, args.plant, args.hours, args.year)
        shown = shown or {k: table[k] for k in ("kilns", "lengths", "again", "back", "checks")}
        print(json.dumps(shown, ensure_ascii=False, indent=1))
        return 0
    table = build()
    data = encode(table)
    if args.write:
        TABLE.write_bytes(data)
        ANSWERS.write_bytes(answers(table))
    elif not TABLE.exists() or TABLE.read_bytes() != data or ANSWERS.read_bytes() != answers(table):
        print(f"{TABLE} or {ANSWERS.name} is not what the archived files give; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['lasted'])} stops, {len(table['stacks'])} stacks, "
          f"sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as error:
        print(error, file=sys.stderr)
        sys.exit(3)
