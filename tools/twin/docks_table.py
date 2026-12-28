#!/usr/bin/env python3
"""Build archive/twin/docks.json: where cement comes ashore, and which ships lay there in 2023 (plan §44.58, BD-145).

    python3 -I tools/twin/docks_table.py --check            rebuild from the files in this repository and compare
    python3 -I tools/twin/docks_table.py --write            rebuild and write the table
    python3 -I tools/twin/docks_table.py --extract FOLDER   read the sources again; FOLDER is that of ship_stays.py

Four public records say something of a dock for cement, and none says it all:

- The Corps of Engineers' list of docks (TRN-DOCKS) says what a dock is for, which goods it ever handled, how deep the
  water is and, in words, what the cement silos behind it hold and how fast a ship is unloaded. The words were read by
  hand into archive/twin/docks/silos.csv, each with its quote. The surveys are mostly undated; many are decades old.
- The ship tracks of 2023 (TRN-AIS) say when a cargo ship lay there. They never say what it carried. So its call counts
  as one for cement only where the dock takes nothing else, or where the ship lay at such a dock on the same voyage.
- Customs' tons of 2023 by district and month, as the U.S. Geological Survey prints them (USGS-14), say how much cement
  and clinker came in from abroad, by sea, road and rail. They name no dock.
- The Census Bureau's Schedule D (April 2025) says which port belongs to which customs district.

A ship sends the place of its antenna, which stands near the stern of a cargo ship: AHEAD, the way from there to its
middle in shares of its length, was measured from pairs of ships that lay at one berth facing opposite ways. A dock is
a point in the Corps' list, and a ship lies at the dock whose point is nearest to its outline.

Ships' names and numbers are in no file of this repository: the Coast Guard asks that its reports are not passed on,
and NOAA allows what is derived from them. A call here is a dock, an hour of arrival, a length rounded to 10 m, the
draughts the ship gave and how long it stayed.

What is not here: barges, which send nothing (a towboat drops them and leaves); docks that the Corps does not call
docks for cement, among them all of Hawaii, Alaska and Puerto Rico; what a ship carried and whether it was unloaded.
"""

import argparse
import collections
import csv
import datetime
import json
import math
from pathlib import Path
import re
import statistics
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import market_table as market  # noqa: E402  (python3 -I leaves this folder out of the path)
import ship_stays as stays  # noqa: E402

pt = market.pt
ROOT, Refusal = pt.ROOT, pt.Refusal
TABLE = ROOT / "archive/twin/docks.json"
EXTRACT = ROOT / "archive/twin/extract-docks"
SILOS = ROOT / "archive/twin/docks/silos.csv"
ROUTE = ROOT / "archive/twin/extract-route/docks.csv"
OBJECTS = Path.home() / ".local/share/franken_concrete/objects"
DOCKS = "db0dabd5981b841e94e10df8cb42fdbc7660bb05d7446ec9f5a9d95c8243a60e"
LISTING = ROOT / "archive/forecasts/data_rho/mis_files.json"
YEAR = 2023
SCHEDULE_D = {"url": "https://www.census.gov/foreign-trade/schedules/d/dist3.txt",
              "sha256": "d7ed6659dda4b0296d13feefbfc129fe6376805330c493c606ebf6a4b64ae0f2"}
AIS = "https://coast.noaa.gov/htdata/CMSP/AISDataHandler/2023/"
READ_ON = "2026-12-28T07:51:36Z"  # when the last of the 365 files had been read
CREDIT = ("NOAA Office for Coastal Management (2023), Nationwide Automatic Identification System 2023, "
          "marinecadastre.gov; U.S. Army Corps of Engineers, navigation facilities; U.S. Geological Survey, Mineral "
          "Industry Surveys, Cement in January to December 2023")

AHEAD = 0.40        # of a ship's length from its antenna to its middle
AT_THE_DOCK_M = 120  # how far a dock's point may lie from the outline of a ship at it, if no other is nearer
SAME_M = 150        # how far apart a ship's places of two days may lie in one call
SILENT = 1440       # minutes without a report that do not end a call
LEAST = 180         # minutes a call lasts at least
SHORTEST, LONGEST = 80, 235  # metres: a smaller ship brings no cement, and a longer one carries boxes
VOYAGE = 30 * 1440  # minutes between two calls of one voyage
OFF_M = 1000        # a ship that lies still so far from every dock is at anchor, whatever it says of itself

# Docks of cement firms of which the Corps' words never say cement, so that the route's table leaves them out.
MORE = ("0A4W", "0APJ", "0M24", "0QBS", "0QDV", "0QHE", "0QY5", "121V", "125E")
OTHER_GOODS = re.compile(
    r"(?i)general cargo|fertilizer|petroleum|asphalt|steel|scrap|salt|coal|coke|lumber|limestone|aggregate|sand|stone|"
    r"gypsum|alumina|bauxite|grain|urea|paper|fuel oil|dry[- ]bulk|project|sugar|lime\b|gravel|iron|clay|wood|cruise|"
    r"oil|clinker|slag|fly ash")
# The Corps' words say only cement, and yet a ship there may well have brought something else.
NOT_ONLY = {
    "0XEH": "its name in the Corps' list is that of a firm that ships wood pellets",
    "0VXH": "a pier of the port at which ships also wait",
    "0UGQ": "a cement plant's own dock, to which its raw materials come",
    "0X46": "container ships lie at the next pier",
    "0SHC": "it is a terminal for pig iron too, by its name",
    "0M24": "the plant behind it grinds blast-furnace slag, which customs does not count as cement",
}
# A ship built to carry cement and nothing else, by its name.
CARRIER = re.compile(r"\bNACC\b|\bCEMENT\b")
# And any ship with so many calls in the year, of which this share were at docks for cement, and so many of them at
# docks that take nothing else: ships with fruit juice or paper come back to the same few docks as well.
CARRIER_CALLS, CARRIER_SHARE, CARRIER_ONLY = 4, 0.6, 2
# States on the Great Lakes. Ships with stone, ore and salt lie in the winter at docks for cement there, so a call
# counts only if the ship is one that carries cement.
LAKES = {"IL", "IN", "MI", "MN", "OH", "WI"}
LAKE_DOCKS = {"0V9Z", "0VB8", "0VLY", "0VPQ"}  # in New York
# The customs district of the seaports in each state (Schedule D). DISTRICT_OF has the docks for which that is wrong:
# a port in another state's district, and None for a dock on a river or a lake that no ship from the sea reaches.
DISTRICTS = {
    "AL": "Mobile, AL", "CT": "Boston, MA", "FL": "Tampa, FL", "GA": "Savannah, GA", "LA": "New Orleans, LA",
    "MA": "Boston, MA", "MD": "Baltimore, MD", "ME": "Portland, ME", "MS": "Mobile, AL", "NC": "Wilmington, NC",
    "NH": "Portland, ME", "NJ": "New York City, NY", "NY": "New York City, NY", "OR": "Columbia-Snake, OR",
    "PR": "San Juan, PR", "RI": "Providence, RI", "SC": "Charleston, SC", "TX": "Houston-Galveston, TX",
    "VA": "Norfolk, VA", "WA": "Seattle, WA",
}
DISTRICT_OF = {
    "0M24": "Philadelphia, PA",  # Gloucester City, NJ
    "0QY5": "Port Arthur, TX", "0UV7": "Columbia-Snake, OR",  # Vancouver, WA
    "0V7G": "Los Angeles, CA", "0VC0": "Los Angeles, CA", "0V91": "San Diego, CA", "0V9V": "San Francisco, CA",
    "0V9W": "San Francisco, CA", "0VDL": "San Francisco, CA", "125E": "San Francisco, CA",
    "0XPW": "Miami, FL", "0YXV": "Miami, FL", "0YZ0": "Miami, FL",  # Port Everglades and Palm Beach
    "0ARN": None, "0W6F": None, "0XKZ": None, "0WVL": None, "0WWG": None, "0X9P": None,  # AL and MS, on rivers
    "0V9Z": None, "0VB8": None, "0VLY": None, "0VPQ": None,  # NY, on the Great Lakes
}
DOCK_FIELDS = ["id", "name", "state", "town", "latitude", "longitude", "depth_ft", "known_by",
               "purpose", "goods"]
# Points of the Corps' list that stand for the same berth as a dock for cement.
SAME_BERTH = {}
CALL_FIELDS = ["dock", "sure", "from", "hours", "anchored", "length", "came", "went", "cut"]
MONTHS = [f"{YEAR}-{m:02}" for m in range(1, 13)]
NO_COUNTRY = ("Country or locality", "Quantity", "Value")
# What a ship brought is known where one load from overseas, of so many tons, is all that customs counted in a month of
# a district, and one ship of such a length surely came for cement in it, to a dock that takes nothing else.
LOAD_T, LOAD_M = (15_000, 40_000), 150
BY_LAND = ("Canada", "Mexico")
A_LOAD_T = 1000     # a country with less in a month sent bags in a box


def days_of_the_year():
    return [datetime.date(YEAR, 1, 1) + datetime.timedelta(n) for n in range(365)]


def cargo(purpose, goods, dock):
    """What a dock takes, by the Corps' words: `cement`, or `cement and other goods`."""
    if dock in NOT_ONLY or OTHER_GOODS.search(purpose):
        return "cement and other goods"
    if "cement" in purpose.lower():
        return "cement"
    # The words do not say cement: then the goods decide, and where none is listed the name of the firm.
    others = [g for g in goods if not g.startswith("Building Cement")]
    return "cement and other goods" if others else "cement"


# From the sources: only `--extract` needs what follows.

def flat(point, middle):
    """Metres east and north of `middle`."""
    return ((point[1] - middle[1]) * math.cos(math.radians(middle[0])) * stays.DEGREE_M,
            (point[0] - middle[0]) * stays.DEGREE_M)


def corps():
    """Every dock of the Corps' list as {id: row}."""
    path = OBJECTS / DOCKS / "docks.csv"
    if not path.exists():
        raise Refusal(f"FCONC-REF-272: {path} is not in the object store (tools/week1/objects.py)")
    if pt.sha256(path) != DOCKS:
        raise Refusal(f"{path} is not the archived file")
    with open(path, encoding="utf-8-sig", newline="") as f:
        return {r["NAV_UNIT_ID"]: r for r in csv.DictReader(f)
                if r["FAC_TYPE"] == "Dock" and r["LATITUDE"] and r["LONGITUDE"]}


def silo_rows():
    with open(SILOS, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def quotes_stand(docks):
    """Every quote of the silos' table stands in what the Corps says of its dock."""
    for row in silo_rows():
        dock = docks.get(row["dock"])
        said = " ".join(f"{dock['MECHANICAL_HANDLING']} {dock['REMARKS']}".split()) if dock else ""
        for quote in row["words"].split(" // "):
            if quote not in said:
                raise Refusal(f"silos.csv, {row['dock']}: the Corps does not say {quote!r}")


def middle(row):
    """Where the middle of a ship lies, from its antenna, its heading and its length."""
    at, long = (float(row["lat"]), float(row["lon"])), float(row["length"] or 0)
    if not row["heading"] or long < 60:
        return at
    way, turn = AHEAD * long / stays.DEGREE_M, math.radians(float(row["heading"]))
    north = at[0] + way * math.cos(turn)
    return north, at[1] + way * math.sin(turn) / math.cos(math.radians(north))


def stays_of(folder):
    """{ship: [(first minute, last minute, line of ship_stays.py)]} in the order of time."""
    ships = collections.defaultdict(list)
    for path in sorted(folder.glob("20*.csv")):
        midnight = datetime.date.fromisoformat(path.stem).toordinal() * 1440
        with open(path, encoding="utf-8", newline="") as f:
            for r in csv.DictReader(f):
                ships[r["ship"]].append((midnight + int(r["first"]), midnight + int(r["last"]), r))
    for rows in ships.values():
        rows.sort(key=lambda r: r[:2])
    return ships


def calls(ships):
    """The stays of each ship joined over midnight: [{ship, from, to, at, length, width, heading, came, went, type}]."""
    found = []
    for ship, rows in ships.items():
        run = []
        for row in [*rows, None]:
            if run and (row is None or row[0] - run[-1][1] > SILENT or stays.metres(
                    *(float(r[2][k]) for r in (run[-1], row) for k in ("lat", "lon"))) > SAME_M):
                if run[-1][1] - run[0][0] >= LEAST:
                    longest = sorted(run, key=lambda r: r[0] - r[1])
                    # The place comes from the longest of its days, with a heading if any day has one.
                    best = next((r for r in longest if r[2]["heading"]), longest[0])[2]
                    drafts = [d for r in run for d in (r[2]["came"], r[2]["went"]) if d]
                    found.append({"ship": ship, "from": run[0][0], "to": run[-1][1], "at": middle(best),
                                  "length": float(best["length"] or 0), "width": float(best["width"] or 0),
                                  "heading": best["heading"], "came": drafts[0] if drafts else "",
                                  "went": drafts[-1] if drafts else "", "type": best["type"],
                                  "name": best["name"].upper()})
                run = []
            if row is not None:
                run.append(row)
    return found


def off_every_dock(at, near):
    """Whether no dock of `near` lies within OFF_M of a place."""
    cell = math.floor(at[0] * 100), math.floor(at[1] * 100)
    return all(stays.metres(*at, *p[:2]) > OFF_M for p in near.get(cell, ()))


def anchored(rows, start, near):
    """Hours from the first still place at anchor to the berth, for a ship that came straight from there; else 0."""
    first = start
    for begin, end, r in reversed(rows):
        if end > start:
            continue
        if first - end > SILENT or not (
                r["state"] == "1" or off_every_dock((float(r["lat"]), float(r["lon"])), near)):
            break
        first = begin
    return round((start - first) / 60)


def beside(call, point):
    """Metres from a point to the outline of a ship."""
    x, y = flat(point, call["at"])
    if not call["heading"]:
        return max(0.0, math.hypot(x, y) - call["length"] / 2)
    s, c = (f(math.radians(float(call["heading"]))) for f in (math.sin, math.cos))
    return math.hypot(max(0.0, abs(x * s + y * c) - call["length"] / 2),
                      max(0.0, abs(x * c - y * s) - max(call["width"], 20.0) / 2))


def by_place(docks):
    return stays.cells((float(r["LATITUDE"]), float(r["LONGITUDE"]), i) for i, r in docks.items())


def docked(found, docks):
    """(call, the dock whose point is nearest to the ship) for the cargo ships that lay at one."""
    near = by_place(docks)
    for call in found:
        if call["type"][:1] == "7" and SHORTEST <= call["length"] <= LONGEST:
            cell = math.floor(call["at"][0] * 100), math.floor(call["at"][1] * 100)
            best = min(((beside(call, p[:2]), p[2]) for p in near.get(cell, ())), default=(math.inf, ""))
            if best[0] <= AT_THE_DOCK_M:
                yield call, SAME_BERTH.get(best[1], best[1])


def stamp(minute):
    day, minute = divmod(minute, 1440)
    return f"{datetime.date.fromordinal(day)}T{minute // 60:02}"


def within(found, call):
    """The docks of a ship's calls on the voyage of one of them."""
    return [dock for c, dock in found if abs(call["from"] - c["from"]) <= VOYAGE]


def seen(folder, ours, docks):
    """(the rows of calls.csv, the docks that only the ships tell of) from {id: cargo} of the docks known by words.

    A dock at which two ships that carry nothing but cement lay, or one of them twice, is a dock for cement too.
    """
    ships, near = stays_of(folder), by_place(docks)
    found = collections.defaultdict(list)
    for call, dock in docked(calls(ships), docks):
        found[call["ship"]].append((call, dock))
    carriers = {ship for ship, own in found.items() if CARRIER.search(own[0][0]["name"]) or (
        len(own) >= CARRIER_CALLS and sum(dock in ours for _, dock in own) >= CARRIER_SHARE * len(own)
        and sum(ours.get(dock) == "cement" for _, dock in own) >= CARRIER_ONLY)}
    told = collections.Counter(dock for ship in carriers for _, dock in found[ship] if dock not in ours)
    more = {dock for dock, n in told.items() if n >= 2}
    start = datetime.date(YEAR, 1, 1).toordinal() * 1440
    end = datetime.date(YEAR + 1, 1, 1).toordinal() * 1440
    rows = []
    for ship, own in found.items():
        sure = [c for c, dock in own if ours.get(dock) == "cement" and not on_the_lakes(docks[dock])]
        for call, dock in own:
            if dock not in ours and dock not in more:
                continue
            voyage = within(own, call)
            if ship in carriers:
                how = "ship"
            elif on_the_lakes(docks[dock]):
                how = "no"
            elif ours.get(dock) == "cement":
                how = "dock"
            else:
                how = ("voyage" if any(abs(call["from"] - c["from"]) <= VOYAGE for c in sure)
                       and 2 * sum(d in ours for d in voyage) >= len(voyage) else "no")
            cut = ("began earlier" if call["from"] < start + stays.LEAST else
                   "ended later" if call["to"] >= end - stays.LEAST else "")
            rows.append([dock, how, stamp(call["from"]), round((call["to"] - call["from"]) / 60),
                         anchored(ships[ship], call["from"], near), round(call["length"] / 10) * 10, call["came"],
                         call["went"], cut])
    return sorted(rows), more


def on_the_lakes(row):
    return row["NAV_UNIT_ID"] in LAKE_DOCKS or row["STATE"] in LAKES


def customs():
    """{(district, month, country): metric tons}, by each month's own workbook; the country "" has the total."""
    listed = {}
    for row in json.loads(LISTING.read_text(encoding="utf-8"))["files"]:
        if hit := re.search(rf"/mis-{YEAR}(\d\d)-cemen\.xlsx$", row["url"]):
            listed[f"{YEAR}-{hit[1]}"] = row
    if sorted(listed) != MONTHS:
        raise Refusal(f"workbooks of {sorted(listed)}")
    out = {}
    for month in MONTHS:
        row = listed[month]
        name = row["url"].rsplit("/", 1)[1]
        book = market.Book(OBJECTS / row["sha256"] / name, row["sha256"])
        for sheet in sorted(n for n in book.parts if re.fullmatch(r"T5P\d+", n)):
            rows = book.rows(sheet)
            head = next((n for n in sorted(rows) if rows[n].get("A", ("",))[0].startswith("Customs district")), None)
            if head is None:
                raise Refusal(f"{name}, {sheet}: no customs districts")
            for column, (country, _) in rows[head].items():
                # The last page also has the year so far, and beside it a second table, by country and in dollars.
                if column == "A" or country.startswith("January") or country in NO_COUNTRY:
                    continue
                if country == "Total":
                    country = ""
                else:  # A long name stands on two lines: `Korea,` above `Republic of`.
                    country = " ".join([rows.get(head - 1, {}).get(column, ("",))[0], country]).strip()
                for n in sorted(n for n in rows if n > head):
                    label, cell = (rows[n].get(k, ("",))[0] for k in ("A", column))
                    if label and label != "Value" and re.fullmatch(r"\d+(\.\d+)?(E[+-]?\d+)?", cell):
                        key = label, month, country
                        if key in out:
                            raise Refusal(f"{name}, {sheet}: {key} stands twice")
                        out[key] = round(float(cell))
    return out


def write(name, head, rows):
    EXTRACT.mkdir(parents=True, exist_ok=True)
    with open(EXTRACT / name, "w", encoding="utf-8", newline="") as f:
        sheet = csv.writer(f, lineterminator="\n")
        sheet.writerow(head)
        sheet.writerows(rows)
    print(f"{name}: {len(rows)} rows")


def extract(folder):
    """Read the sources and write what this table needs of them."""
    corps_docks = corps()
    quotes_stand(corps_docks)
    with open(ROUTE, encoding="utf-8", newline="") as f:
        chosen = {r["id"] for r in csv.DictReader(f) if not r["left_out"]} | set(MORE)
    describe = lambda r: (" ".join(r["PURPOSE"].split()),
                          sorted({" ".join(g.split()) for g in r["COMMODITIES"].split("|") if g.strip()}))
    ours = {i: cargo(*describe(corps_docks[i]), i) for i in chosen}
    with open(folder / "files.csv", encoding="utf-8", newline="") as f:
        days = {r["day"]: r for r in csv.DictReader(f)}
    year = days_of_the_year()
    missing = [str(d) for d in year if str(d) not in days or not (folder / f"{d}.csv").exists()]
    if missing:
        raise Refusal(f"{folder} lacks {len(missing)} days, the first is {missing[0]}")
    calls_there, more = seen(folder, ours, corps_docks)
    rows = []
    for i in sorted(chosen | more):
        r = corps_docks[i]
        purpose, goods = describe(r)
        rows.append([i, " ".join(r["NAV_UNIT_NAME"].split()), r["STATE"], " ".join(r["CITY_OR_TOWN"].split()),
                     r["LATITUDE"], r["LONGITUDE"], r["DEPTH_MAX"],
                     "ships" if i in more else "name" if i in MORE else "words", purpose, "|".join(goods)])
    write("docks.csv", DOCK_FIELDS, rows)
    write("calls.csv", CALL_FIELDS, calls_there)
    write("days.csv", ["day", "bytes", "sha256", "rows"],
          [[str(d), *(days[str(d)][k] for k in ("bytes", "sha256", "rows"))] for d in year])
    write("customs.csv", ["district", "month", "country", "t"], [[*k, t] for k, t in sorted(customs().items())])


# From the files in this repository.

def rows_of(name):
    with open(EXTRACT / name, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def hours(call):
    """The first and the last hour of a call since the year 1."""
    day, hour = call["from"].split("T")
    first = datetime.date.fromisoformat(day).toordinal() * 24 + int(hour)
    return first, first + int(call["hours"])


def ships(calls):
    """What a dock saw of ships that brought cement: how many in each month, how long they lay, how long none came.

    A call that the turn of the year cuts off counts, and its hours do not.
    """
    whole = [int(c["hours"]) for c in calls if not c["cut"]]
    spans = sorted(hours(c) for c in calls)
    gaps = [b[0] - max(s[1] for s in spans[:n]) for n, b in enumerate(spans) if n]
    return {
        "cement_ships": str(len(calls)),
        "hours_at_the_dock": str(math.floor(statistics.median(whole) + 0.5)) if whole else None,
        "most_hours": str(max(whole)) if whole else None,
        "by_month": [str(sum(c["from"].startswith(m) for c in calls)) for m in MONTHS],
        "most_days_without": str(max(0, max(gaps) // 24)) if gaps else None,
    }


def docks():
    """The docks of the table, each with its silos and its ships."""
    told = {(r["dock"], r["what"]): r for r in silo_rows()}
    calls = collections.defaultdict(list)
    for row in rows_of("calls.csv"):
        calls[row["dock"]].append(row)
    found = []
    for r in rows_of("docks.csv"):
        goods = r["goods"].split("|") if r["goods"] else []
        silos, speed = (told.get((r["id"], k), {}) for k in ("holds", "unloads"))
        sure = [c for c in calls[r["id"]] if c["sure"] != "no"]
        found.append({
            "id": r["id"], "name": r["name"], "state": r["state"], "town": r["town"],
            "latitude": r["latitude"], "longitude": r["longitude"], "depth_ft": r["depth_ft"] or None,
            "district": DISTRICT_OF.get(r["id"], DISTRICTS.get(r["state"])),
            "known_by": r["known_by"],
            "takes": "cement and other goods" if r["known_by"] == "ships" else cargo(r["purpose"], goods, r["id"]),
            "silos_hold": silos.get("short_tons"), "unloads_an_hour": speed.get("short_tons"),
            "cargo_ships": str(len(calls[r["id"]])), **ships(sure),
            "purpose": r["purpose"] or None, "goods": goods,
            "silos_words": silos.get("words"), "silos_note": silos.get("note") or None,
            "unloads_words": speed.get("words"), "unloads_note": speed.get("note") or None,
            "calls": [{"from": c["from"], "hours": c["hours"], "at_anchor_before": c["anchored"],
                       "length_m": c["length"], "came_m": c["came"] or None, "went_m": c["went"] or None,
                       "sure_by": c["sure"], "cut": c["cut"] or None} for c in sure],
        })
    unknown = {dock for dock, _ in told} - {d["id"] for d in found}
    if unknown:
        raise Refusal(f"silos of docks that are not in the table: {sorted(unknown)}")
    return found


def districts(found):
    """Each customs district with a dock of the table: what came in from abroad, and its docks' ships and silos."""
    tons, countries = {}, collections.defaultdict(collections.Counter)
    for r in rows_of("customs.csv"):
        if r["country"]:
            countries[r["district"]][r["country"]] += int(r["t"])
        else:
            tons[r["district"], r["month"]] = int(r["t"])
    for m in MONTHS:
        parts = sum(t for (k, month), t in tons.items() if month == m and k != "Quantity")
        if parts != tons["Quantity", m]:
            raise Refusal(f"{m}: the districts add up to {parts} t and not to {tons['Quantity', m]}")
    for name, found_there in countries.items():
        if sum(found_there.values()) != sum(tons.get((name, m), 0) for m in MONTHS):
            raise Refusal(f"{name}: the countries do not add up")
    out = []
    for name in sorted({d["district"] for d in found if d["district"]}):
        own = [d for d in found if d["district"] == name]
        by_month = [tons.get((name, m), 0) for m in MONTHS]
        silos = [int(d["silos_hold"]) for d in own if d["silos_hold"]]
        out.append({
            "name": name, "imported_t": str(sum(by_month)), "imported_by_month_t": [str(t) for t in by_month],
            "imported_from": [{"country": c, "t": str(t)} for c, t in countries[name].most_common() if t >= 1000],
            "cement_ships": str(sum(int(d["cement_ships"]) for d in own)),
            "cement_ships_by_month": [str(sum(int(d["by_month"][n]) for d in own)) for n in range(12)],
            "docks": [d["id"] for d in own], "docks_with_silos_told": str(len(silos)),
            "silos_hold": str(sum(silos)) if silos else None,
        })
    return out


def loads(found, customs):
    """Writes the tons into each call of which customs tells them, None into the others; the pace of the known ones."""
    overseas, came, pace = collections.defaultdict(list), collections.defaultdict(list), []
    for r in customs:
        if r["country"] and r["country"] not in BY_LAND and int(r["t"]) >= A_LOAD_T:
            overseas[r["district"], r["month"]].append(int(r["t"]))
    for d in found:
        for call in d["calls"]:
            call["load_t"] = None
            if d["district"] and int(call["length_m"]) >= LOAD_M:
                came[d["district"], call["from"][:7]].append(call)
    for month, own in came.items():
        tons, call = overseas[month], own[0]
        if len(own) == len(tons) == 1 and call["sure_by"] == "dock" and not call["cut"] and (
                LOAD_T[0] <= tons[0] <= LOAD_T[1]):
            call["load_t"] = str(tons[0])
            pace.append(math.floor(tons[0] / int(call["hours"]) + 0.5))
    pace.sort()
    return {"loads_known": str(len(pace)), "tons_an_hour": {
        "least": str(pace[0]), "half": str(pace[math.ceil(len(pace) / 2) - 1]), "most": str(pace[-1])}}


def nation(found):
    """How long all the sure ships lay at the docks of the sea and rivers, and at anchor before."""
    own = [c for d in found if d["district"] for c in d["calls"]]
    whole = sorted(int(c["hours"]) for c in own if not c["cut"])
    waits = sorted(int(c["at_anchor_before"]) for c in own if not c["cut"])
    return {
        "cement_ships": str(len(own)), "whole_stays": str(len(whole)),
        "hours_at_the_dock": {name: str(whole[math.ceil(len(whole) * n / 10) - 1])
                              for name, n in (("one_in_ten", 1), ("half", 5), ("nine_in_ten", 9))},
        "from_anchor": str(sum(w > 0 for w in waits)),
        "hours_at_anchor_mean": str(math.floor(sum(waits) / len(waits) + 0.5)),
        "hours_at_anchor_most": str(waits[-1]),
    }


def sources():
    listed = {r["url"]: r for r in json.loads(LISTING.read_text(encoding="utf-8"))["files"]}
    books = {u: r["sha256"] for u, r in sorted(listed.items()) if re.search(rf"/mis-{YEAR}\d\d-cemen\.xlsx$", u)}
    days = rows_of("days.csv")
    return {
        "TRN-AIS": {"url": AIS, "files": f"AIS_{YEAR}_MM_DD.zip, one a day, in extract-docks/days.csv",
                    "bytes_read": str(sum(int(d["bytes"]) for d in days)),
                    "reports_read": str(sum(int(d["rows"]) for d in days)), "read_on": READ_ON},
        "TRN-DOCKS": {"url": "https://geodata.bts.gov/", "file": "docks.csv", "sha256": DOCKS},
        "USGS-14": {"url": next(iter(books)).rsplit("/", 1)[0] + "/", "table": "5",
                    "files": {u.rsplit("/", 1)[1]: digest for u, digest in books.items()}},
        "Census Bureau, Schedule D, April 2025": SCHEDULE_D,
    }


def build():
    if [d["day"] for d in rows_of("days.csv")] != [str(d) for d in days_of_the_year()]:
        raise Refusal("days.csv does not hold each day of the year once")
    found = docks()
    pace = loads(found, rows_of("customs.csv"))
    return {
        "schema": "fconc.twin.docks.v1", "last_evidence_us": pt.micros(READ_ON), "credit": CREDIT,
        "sources": sources(), "year": str(YEAR),
        "extracts": {p.name: pt.sha256(p) for p in sorted(EXTRACT.glob("*.csv"))} | {SILOS.name: pt.sha256(SILOS)},
        "ships": nation(found) | pace, "docks": found, "districts": districts(found),
    }


def encode(table):
    """One line for each dock and each district."""
    line = lambda value: json.dumps(value, ensure_ascii=False, separators=(",", ":"))
    parts = [f"{line(k)}:" + ("[\n" + ",\n".join(map(line, v)) + "\n]" if k in ("docks", "districts") else line(v))
             for k, v in table.items()]
    return ("{" + ",\n".join(parts) + "}\n").encode()


def main():
    parser = argparse.ArgumentParser(allow_abbrev=False)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--check", action="store_true")
    action.add_argument("--write", action="store_true")
    action.add_argument("--extract", metavar="FOLDER", type=Path)
    args = parser.parse_args()
    if args.extract:
        extract(args.extract)
        return 0
    table = build()
    data = encode(table)
    if args.write:
        TABLE.write_bytes(data)
    elif not TABLE.exists() or TABLE.read_bytes() != data:
        print(f"{TABLE} is not what the extracts give; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['docks'])} docks, {len(data)} bytes")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as why:
        print(f"refused: {why}", file=sys.stderr)
        sys.exit(3)
