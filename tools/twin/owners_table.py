#!/usr/bin/env python3
"""Build archive/twin/owners.json: which company controlled each US cement plant, and since when (plan §44.49).

    python3 -I tools/twin/owners_table.py --check | --write
    python3 -I tools/twin/owners_table.py --extract ZIP    copy MSHA's lines again out of its file

MSHA keeps two histories of a mine or mill in one file: which company ran it (the operator) and which company stood
behind that one (the controller). A line pairs one operator with one controller, each with its own first and last day.
So a company controlled a plant on the days that both spells of a line cover. A line whose spells never meet tells of a
firm that was sold after it had left the plant; `spells` drops it.

`archive/twin/owners/` holds the inputs, and NOTICE.md there says where they come from:

- `history.psv`: MSHA's lines about the sites below, unchanged but for two things. Each stands behind its line number in
  the original, and where a controller is a person, the name is left out.
- `deals.csv`: every change of owner since 1994 that the U.S. Geological Survey tells of in its yearbooks and summaries,
  each with some of its words, its page, the days between which it was completed, and the plants. Where the Survey tells
  only of an agreement, the last day comes from the first passage that has the sale as done (`done_words`), and is empty
  if there is none. `part` is `share` where a partner's share in a plant changed hands (half of it, where the Survey
  tells its size), and `whole` where control of a plant or of a company with plants passed to the buyer.
- `documents.csv`: the address and the SHA-256 of each yearbook chapter and summary that is cited.

Which sites: those with MSHA's industry code for cement, in archive/twin/plants.json or in `OTHER_CODE`, that stood at
the end of 1994 or later, less those in `NO_PLANT`. That is the first year whose yearbook could be had, so nothing older
is checked.

What to know about the result:

- MSHA writes 01/01/1950 or nothing for a spell that began before its records do. `from` is null then.
- MSHA overwrites a name when a company takes a new one. LaSalle stands under Eagle from the beginning, though Eagle was
  split off from Centex in 2004 only, and Ste. Genevieve's operator is Amrize Cement Inc. since 2001, when that was
  Holcim (US).
- The controller is not always the company at the top. MSHA has Cimenteries CBR for three plants until 1999 and 2000,
  which belonged to Heidelberg already.
- MSHA writes some companies in two ways, and at some plants two owners into one name. `COMPANIES` says which companies
  such a name stands for. The spells keep MSHA's name; plants are counted by company.
- `checks.deals` puts each sale beside the first day that MSHA has for the buyer at the plant. `days` is 0 if that day
  lies between the days that the Survey gives, and otherwise how many days it comes too early (negative) or too late.
  For a sale that was only announced it is the days since. It is null if the buyer never appears, or only more than two
  years from then. `there_before` says that MSHA had the buyer there already: Eagle stands at Laramie since 1986, the
  year in which Centex came, and Ash Grove at Midlothian alone while half of the plant was Hanson's.
- `checks.sums` counts them: the plants of whole sales, those of them whose sale the Survey dates to 31 days or less,
  the whole sales by their worst plant, and the plants of which a partner's share was sold (`shares`). Sales without a
  last day are only counted (`announced_only`).
- `checks.untold` lists the changes in MSHA's file since the end of 1994 that no sale in `deals.csv` explains. Some are
  later steps of a sale that MSHA wrote down in pieces, some the Survey did not tell of. Nobody has checked which.
- `checks.counts` compares how many plants and companies there were with what the Survey counted. It leaves out plants
  of aluminous cement, and so do these counts (`ALUMINOUS`). MSHA may call a plant abandoned years after it closed.
"""

import argparse
import csv
import datetime as dt
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import sys
import zipfile

HERE = Path(__file__).resolve().parent


def _load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


pt = _load("plant_table", HERE / "plant_table.py")
ROOT = pt.ROOT
DATA = ROOT / "archive/twin/owners"
HISTORY, DEALS, DOCUMENTS = DATA / "history.psv", DATA / "deals.csv", DATA / "documents.csv"
TABLE, PLANTS = ROOT / "archive/twin/owners.json", ROOT / "archive/twin/plants.json"
ANSWERS = ROOT / "fixtures/twin/owners_answers.json"

SOURCE = "7791703076b864a9b472a5bbb8def4bfb43e6babbb4ce210bbcce51da759166e"
MEMBER = "ControllerOperatorHistory.txt"
CAPTURED, CAPTURED_US = "2026-12-26T23:03:55Z", 1_798_326_235_000_000
SINCE, THROUGH = dt.date(1994, 12, 31), dt.date(2026, 12, 17)  # the last is the latest day in MSHA's file
BEGINNING = dt.date(1950, 1, 1)  # MSHA's day for "before our records begin"
OPEN = dt.date(9999, 12, 31)
KEPT = ("MINE_ID", "MINE_NAME", "CONTROLLER_ID", "CONTROLLER_NAME", "CONTROLLER_TYPE", "CONTROLLER_START_DT",
        "CONTROLLER_END_DT", "OPERATOR_NAME", "OPERATOR_START_DT", "OPERATOR_END_DT")
# Controllers that MSHA calls companies and that bear the names of persons, by its number for them.
PERSONS = {"M00103", "M00838", "M02177"}
PERSON = "(a person)"
# Which companies stand behind a name of MSHA's, where that is not the name itself.
COMPANIES = {
    "Box Cement Company et al": ["Box Cement Company"],
    "CRH PLC et al": ["CRH PLC"],
    "Cementir Holding et al": ["Cementir Holding"],
    "Cemex SA et al": ["Cemex S A"],
    "Crow Holdings et al": ["Crow Holdings"],
    "Dyckerhoff & Heidelberger Zement Ag": ["Dyckerhoff AG", "Heidelberg Materials AG"],
    "Eagle Materials Inc & Heidelberger Zement Ag": ["Eagle Materials Inc", "Heidelberg Materials AG"],
    "Holcim Ltd et al": ["Holcim Ltd"],
    "Lone Star Indus Inc & Lafarge Fondu International": ["Lafarge Fondu International", "Lone Star Industries Inc"],
    "Lone Star Industries Inc & Tarmac Plc": ["Lone Star Industries Inc", "Tarmac Plc"],
    "Natural Resources of Central Florida Inc et al": ["Natural Resources of Central Florida Inc"],
    "Scancem Ans & Material Service Corp": ["Material Service Corp", "Scancem Ans"],
    "Titan Cement Co S A - Tarmac Plc Et Al": ["Tarmac Plc", "Titan Cement International S A"],
    "Uniland Et Al": ["Uniland"],
    "VOTORANTIM CIMENTOS": ["Votorantim Cimentos"],
}

NO_PLANT = {
    "0203411": "a pozzolan quarry", "0405976": "a quarry", "4000039": "a quarry", "4105717": "a quarry",
    "0400158": "the quarry of 0404075", "0801355": "a mine", "1519862": "no operator is on record",
    "2302340": "a maker of fuel from waste", "2501336": "an asphalt plant", "2901634": "a quarry of sand and gravel",
    "3003320": "a plant that was never built", "3102333": "no operator is on record",
    "3401663": "a maker of refractories",
    "3600158": "a terminal by then", "3800726": "no operator is on record", "3800756": "a mine",
    "4104132": "a plant that stabilizes sand",
}
# Cement plants that MSHA files under limestone.
OTHER_CODE = {
    "2200313": "Yearbook 2012, page 5, names Holcim's plant at Artesia",
    "3600165": "Yearbook 2010, page 5, names Cemex's plant at Wampum",
    "5100056": "Yearbook 1996, page 5, tells of the plant of Hawaiian Cement",
}
ALUMINOUS = {"1200424", "4405046"}
# Days from which or to which an id stands for a cement plant, where that is not its whole record. The quarters are
# those in which the id's mill first reported hours, or last did (MSHA-02).
SPANS = {
    "0203243": ("2011-01-01", None, "the mill's first hours"),
    "0405701": ("2007-01-01", None, "the mill's first hours; until then its kiln stood under 0400281"),
    "0504822": ("2007-07-01", None, "the mill's first hours"),
    "0801034": (None, "2000-06-30", "a power plant and a lime plant, under whose id the cement plant 0801287 stood "
                                    "until then"),
    "0801318": ("2003-01-01", None, "the mill's first hours"),
    "0801370": ("2008-10-01", None, "the mill's first hours"),
    "2300284": ("2009-07-01", None, "the mill's first hours; a quarry before"),
    "2302171": ("2013-10-01", None, "took over the mill of 2300158"),
    "2302434": ("2013-10-01", None, "took over the mill of 2300217"),
    "2601977": ("1995-01-01", "2003-08-31",
                "made cement from 1995 to August 2003, and none from April 1998 to July 1999 (USGS, Yearbooks 1995, "
                "page 3; 1999, page 5; 2003, page 2)"),
    "4104543": ("2005-07-25", None,
                "ground clinker again from the middle of 2005 (USGS, Yearbook 2006, page 4); nothing tells until when"),
}
# What the Survey counted: day, whose plants (None: everybody's), plants, companies, chapter, page, its words.
STATED = (
    ("1994-12-31", None, 120, 48, 1994, 1,
     "One State agency and 45 companies operated 118 plants in 37 States. In addition, two companies operated two "
     "plants in Puerto Rico"),
    ("1996-12-31", None, 118, None, 1996, 5, "portland cement was manufactured at 118 plants"),
    ("1997-12-31", None, 118, 42, 1997, 4, "at 118 plants, in 37 States and in Puerto Rico, by 42 companies"),
    ("1998-12-31", None, 118, 39, 1998, 5, "at 118 plants in 37 States and in Puerto Rico, by 39 companies"),
    ("1999-12-31", None, 119, None, 1999, 4, "the yearend plant count stood at 119"),
    ("2002-12-31", None, 116, None, 2002, 3, "at a total of 114 plants plus 2 in Puerto Rico"),
    ("2004-12-31", None, 115, None, 2004, 1, "in 37 States and Puerto Rico at a total of 115 plants"),
    ("2005-12-31", None, 115, None, 2005, 3, "in 37 States and Puerto Rico by 115 plants"),
    ("2019-12-31", None, 98, None, 2020, 1, "at 96 plants in 34 States, and at 2 plants in Puerto Rico"),
    ("2020-12-31", None, 98, None, 2021, 1, "at 96 plants in 34 States, and at 2 plants in Puerto Rico"),
    ("2021-12-31", None, 98, None, 2022, 1, "at 96 plants in 34 States, and at 2 plants in Puerto Rico"),
    ("2022-12-31", None, 98, None, 2023, 1, "at 96 plants in 34 States, and at 2 plants in Puerto Rico"),
    ("2023-12-31", None, 99, None, 2024, 1, "at 99 plants in 34 States and in Puerto Rico"),
    ("2024-12-31", None, 99, None, 2025, 1, "at 99 plants in 34 States and in Puerto Rico"),
    ("2025-12-31", None, 97, None, 2026, 1, "at 97 plants in 34 States and in Puerto Rico"),
    ("1999-09-01", "Lone Star Industries", 5, None, 1999, 2, "a major U.S. producer with five cement plants"),
    ("2000-09-20", "Southdown", 12, None, 2000, 2, "CEMEX gained control of a dozen more plants"),
    ("2001-12-31", "Lafarge", 15, None, 2001, 1,
     "having 13 integrated cement plants in the United States as well as 2 (clinker) grinding plants"),
    ("2003-12-31", "Rinker", 2, None, 2003, 2, "which operated two integrated cement plants in Florida"),
)
FAR = 731  # days; a buyer who came longer before or after is no trace of the sale
# Questions whose answers the program must give in the same words.
ASKED = ({}, {"as-of": "1998-12-31"}, {"as-of": "2015-07-09"}, {"as-of": "2015-07-10"}, {"id": "1300125"},
         {"id": "0801318"}, {"id": "3000585"}, {"id": "2300284"}, {"id": "4102781"}, {"company": "lafarge"},
         {"company": "Heidelberg Materials"})
USGS = "https://www.usgs.gov/centers/national-minerals-information-center/cement-statistics-and-information"


class Refusal(ValueError):
    """An input that this program does not understand."""


def day(text):
    """MSHA's MM/DD/YYYY; None if there is none or it stands for the beginning of the records."""
    found = dt.datetime.strptime(text, "%m/%d/%Y").date() if text else None
    return None if found == BEGINNING else found


def words(name):
    return " ".join(name.split())


def mines():
    """Every row of MSHA's list of mines."""
    if pt.sha256(pt.MINES_ZIP) != pt.MINES:
        raise Refusal(f"{pt.MINES_ZIP} is not the archived MSHA-01 file")
    with zipfile.ZipFile(pt.MINES_ZIP) as z, z.open("Mines.txt") as raw:
        yield from csv.DictReader(io.TextIOWrapper(raw, encoding="latin-1", newline=""), delimiter="|")


def wanted():
    """MSHA's rows of the sites, by id."""
    listed = {plant["msha_id"] for plant in json.loads(PLANTS.read_text(encoding="utf-8"))["plants"]}
    found = {}
    for row in mines():
        if not (pt.coded(row) or row["MINE_ID"] in listed or row["MINE_ID"] in OTHER_CODE):
            continue
        if pt.live(row) or day(row["CURRENT_STATUS_DT"]) > SINCE:
            found[row["MINE_ID"]] = row
    if missing := (listed | set(NO_PLANT) | set(SPANS) | set(OTHER_CODE)) - set(found):
        raise Refusal(f"not in MSHA's list of mines: {sorted(missing)}")
    return {msha_id: row for msha_id, row in sorted(found.items()) if msha_id not in NO_PLANT}


def extract(path):
    """MSHA's lines about the sites, with their line numbers and without the names of persons."""
    if pt.sha256(path) != SOURCE:
        raise Refusal(f"{path} is not the file that was captured on {CAPTURED}")
    sites, out = wanted(), io.StringIO()
    with zipfile.ZipFile(path) as z, z.open(MEMBER) as raw:
        rows = csv.DictReader(io.TextIOWrapper(raw, encoding="latin-1", newline=""), delimiter="|")
        write = csv.writer(out, delimiter="|", lineterminator="\n")
        write.writerow(KEPT)
        for row in rows:
            if row["MINE_ID"] in sites:
                if row["CONTROLLER_TYPE"] == "PERSON" or row["CONTROLLER_ID"] in PERSONS:
                    row["CONTROLLER_NAME"] = PERSON
                out.write(f"{rows.line_num}\t")
                write.writerow([row[name] for name in KEPT])
    return out.getvalue().encode()


def history():
    """MSHA's lines by id."""
    found = {}
    for line, row in pt.read_rows(HISTORY, "|"):
        found.setdefault(row["MINE_ID"], []).append((line, row))
    return found


def spells(rows):
    """Who controlled a plant and who ran it: (first day or None, last day or None, controller, operator).

    One line a spell, in the order of their days. Lines that only say again what the last one said are joined.
    """
    met = []
    for _, row in rows:
        firsts = [day(row[f"{whose}_START_DT"]) for whose in ("CONTROLLER", "OPERATOR")]
        lasts = [day(row[f"{whose}_END_DT"]) for whose in ("CONTROLLER", "OPERATOR")]
        first = max((d for d in firsts if d), default=None)
        last = min((d for d in lasts if d), default=None)
        if not (first and last and first > last):
            met.append((first, last, words(row["CONTROLLER_NAME"]), words(row["OPERATOR_NAME"])))
    out = []
    for spell in sorted(met, key=lambda s: (s[0] or BEGINNING, s[1] or OPEN, s[2:])):
        before = out[-1] if out else None
        if before and before[2:] == spell[2:] and before[1] and spell[0] == before[1] + dt.timedelta(1):
            out[-1] = (before[0], spell[1], *spell[2:])
        else:
            out.append(spell)
    return out


def on(plant_spells, when):
    """The controllers on a day, each once."""
    return sorted({controller for first, last, controller, _ in plant_spells
                   if (first or BEGINNING) <= when <= (last or OPEN)})


def owners(controllers, msha_id):
    """The companies behind MSHA's names at a plant, each once. Persons are told apart by their plant."""
    return sorted({(company, msha_id if company == PERSON else "")
                   for name in controllers for company in COMPANIES.get(name, [name])})


def stood(span, when):
    return (span[0] or BEGINNING) <= when <= (span[1] or OPEN)


def span_of(row, known):
    """The first and the last day on which an id stands for a cement plant, None where the record has no end."""
    msha_id = row["MINE_ID"]
    first, last, _ = SPANS.get(msha_id, (None, None, None))
    if not first and known:
        # A site that MSHA lists before anybody ran it is not yet a plant.
        starts = [spell[0] for spell in known]
        first = None if None in starts else min(starts).isoformat()
    elif not first:
        first = day(row["CURRENT_STATUS_DT"]).isoformat()
    if not last and not pt.live(row):
        last = day(row["CURRENT_STATUS_DT"]).isoformat()
    return tuple(dt.date.fromisoformat(d) if d else None for d in (first, last))


def arrivals(plant_spells, buyer):
    """The first days of a buyer's spells at a plant, where it did not hold the plant on the day before."""
    return [first for first, _, controller, _ in plant_spells
            if first and buyer in controller and not any(buyer in c for c in on(plant_spells, first - dt.timedelta(1)))]


def days_off(found, first, last):
    """0 inside of the window, negative before it, positive after it. Without a last day: the days since the first."""
    if found < first:
        return (found - first).days
    return (found - (last or first)).days if last is None or found > last else 0


def deals(known):
    """The sales that the Survey tells of beside MSHA's days, and which of MSHA's days they explain."""
    out, told = [], set()
    with open(DEALS, encoding="utf-8", newline="") as f:
        for row in csv.DictReader(f, delimiter=";"):
            first = dt.date.fromisoformat(row["from"])
            last = dt.date.fromisoformat(row["to"]) if row["to"] else None
            plants = []
            for msha_id in row["plants"].split():
                found = [d for d in arrivals(known[msha_id], row["buyer"]) if abs(days_off(d, first, last)) <= FAR]
                nearest = min(found, key=lambda d: abs(days_off(d, first, last))) if found else None
                if nearest:
                    told.add((msha_id, nearest))
                plants.append({"msha_id": msha_id, "msha_has": nearest and nearest.isoformat(),
                               "days": None if nearest is None else str(days_off(nearest, first, last)),
                               "there_before": nearest is None and any(
                                   row["buyer"] in name for name in on(known[msha_id], first - dt.timedelta(1)))})
            done = {key: row[f"done_{key}"] for key in ("of", "page", "words")} if row["done_of"] else None
            out.append({"what": row["what"], "part": row["part"], "buyer": row["buyer"], "from": row["from"],
                        "to": row["to"] or None, "plants": plants, "done": done,
                        "usgs": {"of": row["of"], "page": row["page"], "words": row["words"]}})
    return out, told


def sums(rows):
    """How many plants and sales MSHA has within so many days of the Survey's time, and how many never."""
    def width(row):
        return (dt.date.fromisoformat(row["to"]) - dt.date.fromisoformat(row["from"])).days + 1

    def counted(found):
        """`found` holds (days off or None, whether the buyer stood there before) for each."""
        seen = [days for days, _ in found if days is not None]
        return {"all": str(len(found)), "in_time": str(seen.count(0)),
                "within_31_days": str(sum(d <= 31 for d in seen)), "within_a_year": str(sum(d <= 365 for d in seen)),
                "farther": str(sum(d > 365 for d in seen)), "never": str(len(found) - len(seen)),
                "there_before": str(sum(before for days, before in found if days is None))}

    def of(row):
        return [(None if p["days"] is None else abs(int(p["days"])), p["there_before"]) for p in row["plants"]]

    def worst(row):
        return max(of(row), key=lambda p: (p[0] is None, p[0] or 0))
    done = [row for row in rows if row["to"]]
    whole = [row for row in done if row["part"] == "whole"]
    return {"plants": counted([p for row in whole for p in of(row)]),
            "plants_dated_to_31_days": counted([p for row in whole if width(row) <= 31 for p in of(row)]),
            "sales": counted([worst(row) for row in whole]),
            "shares": counted([p for row in done if row["part"] == "share" for p in of(row)]),
            "announced_only": str(len(rows) - len(done))}


def untold(known, spans, told):
    """MSHA's changes of a controller since the end of 1994 that no sale in the list explains."""
    out = []
    for msha_id, plant_spells in known.items():
        for first in sorted({spell[0] for spell in plant_spells if spell[0] and spell[0] > SINCE}):
            before, after = on(plant_spells, first - dt.timedelta(1)), on(plant_spells, first)
            if before and before != after and (msha_id, first) not in told:
                out.append({"msha_id": msha_id, "day": first.isoformat(), "from": before, "to": after,
                            "as_a_plant": stood(spans[msha_id], first)})
    return sorted(out, key=lambda row: (row["day"], row["msha_id"]))


def counts(known, spans):
    out = []
    for when, whose, plants, companies, of, page, said in STATED:
        date = dt.date.fromisoformat(when)
        holders = {i: on(known[i], date) for i in known if stood(spans[i], date) and i not in ALUMINOUS}
        if whose:
            holders = {i: held for i, held in holders.items() if any(whose in name for name in held)}
        everybody = {owner for msha_id, held in holders.items() for owner in owners(held, msha_id)}
        out.append({"on": when, "whose": whose, "usgs_plants": str(plants), "plants": str(len(holders)),
                    "usgs_companies": companies and str(companies),
                    "companies": None if whose else str(len(everybody)),
                    "usgs": {"of": f"Yearbook {of}" if of < 2020 else f"Summaries {of}", "page": str(page),
                             "words": said}})
    return out


def documents(cited):
    """Address and SHA-256 of the Survey's documents, by name; each that is cited must be there, and no other."""
    with open(DOCUMENTS, encoding="utf-8", newline="") as f:
        found = {row["of"]: {"url": row["url"], "sha256": row["sha256"]} for row in csv.DictReader(f, delimiter=";")}
    if cited != set(found):
        raise Refusal(f"documents.csv and the documents cited differ: {sorted(cited ^ set(found))}")
    return found


def build():
    lines, sites = history(), wanted()
    if extra := set(lines) - set(sites):
        raise Refusal(f"history.psv has lines of sites that are not wanted: {sorted(extra)}")
    listed = {plant["msha_id"]: plant for plant in json.loads(PLANTS.read_text(encoding="utf-8"))["plants"]}
    known = {msha_id: spells(lines.get(msha_id, [])) for msha_id in sites}
    spans = {msha_id: span_of(row, known[msha_id]) for msha_id, row in sites.items()}
    told_by_usgs, told = deals(known)
    counted = counts(known, spans)
    usgs = documents({row["usgs"]["of"] for row in told_by_usgs + counted} |
                     {row["done"]["of"] for row in told_by_usgs if row["done"]})
    plants = []
    for msha_id, row in sites.items():
        span = [d and d.isoformat() for d in spans[msha_id]]
        plants.append({
            "msha_id": msha_id, "name": words(row["CURRENT_MINE_NAME"]), "state": row["STATE"],
            "listed": msha_id in listed, "status": row["CURRENT_MINE_STATUS"], "plant_from": span[0],
            "plant_to": span[1], "span_note": SPANS[msha_id][2] if msha_id in SPANS else None,
            "spells": [[first and first.isoformat(), last and last.isoformat(), controller, operator]
                       for first, last, controller, operator in known[msha_id]]})
    return {
        "schema": "fconc.twin.owners.v1", "last_evidence_us": str(CAPTURED_US),
        "credit": "Mine Safety and Health Administration, Controller/Operator History and Mines; U.S. Geological "
                  "Survey, Minerals Yearbook and Mineral Commodity Summaries, chapters on cement",
        "sources": {
            "MSHA-08": {"sha256": SOURCE, "file": "ControllerOperatorHistory.zip", "member": MEMBER,
                        "captured_at": CAPTURED,
                        "url": "https://arlweb.msha.gov/OpenGovernmentData/DataSets/ControllerOperatorHistory.zip"},
            "MSHA-01": {"sha256": pt.MINES, "file": "Mines.zip", "member": "Mines.txt"},
            "USGS": {"title": "Cement, Minerals Yearbook 1994 to 2019, and Mineral Commodity Summaries 2020 to 2026",
                     "url": USGS, "documents": usgs}},
        "inputs": {path.name: pt.sha256(path) for path in (HISTORY, DEALS, DOCUMENTS)},
        "since": SINCE.isoformat(), "through": THROUGH.isoformat(),
        "checks": {"sums": sums(told_by_usgs), "counts": counted, "deals": told_by_usgs,
                   "untold": untold(known, spans, told)},
        "no_plant": NO_PLANT,
        "companies": COMPANIES,
        "plants": plants,
    }


# ---- the answers, by comparing the days as they are written, as the program does -------------------------------------


def covers(first, last, when):
    return (first is None or first <= when) and (last is None or when <= last)


def answer(table, args):
    """What `fconc twin owners` says of a question that it does not refuse."""
    out = {"on": None, "plant": None, "sales": None, "held": None}

    def named(plant):
        return {key: plant[key] for key in ("msha_id", "name", "state")}

    def spelled(spell):
        behind = table["companies"].get(spell[2], [spell[2]])
        return {**dict(zip(("from", "to", "controller", "operator"), spell)), "companies": behind}
    if "id" in args:
        plant = next(p for p in table["plants"] if p["msha_id"] == args["id"])
        sales = [{**{key: deal[key] for key in ("what", "part", "from", "to", "usgs", "done")},
                  **{key: at[key] for key in ("msha_has", "days", "there_before")}}
                 for deal in table["checks"]["deals"] for at in deal["plants"] if at["msha_id"] == args["id"]]
        return {**out, "plant": {**plant, "spells": [spelled(spell) for spell in plant["spells"]]}, "sales": sales}
    if "company" in args:
        sought = args["company"].lower()
        return {**out, "held": [
            {**named(plant), **spelled(spell)} for plant in table["plants"] for spell in plant["spells"]
            if any(sought in name.lower() for name in (*spell[2:], *spelled(spell)["companies"]))]}
    when = args.get("as-of", table["through"])
    holders, shared = {}, []
    standing = [p for p in table["plants"] if covers(p["plant_from"], p["plant_to"], when)]
    for plant in standing:
        held = sorted({company for spell in plant["spells"] if covers(spell[0], spell[1], when)
                       for company in spelled(spell)["companies"]})
        for company in held:
            # Two persons are two owners, though neither is named.
            holders.setdefault((company, plant["msha_id"] if company == PERSON else ""), []).append(
                list(named(plant).values()))
        if len(held) > 1:
            shared.append({**named(plant), "companies": held})
    companies = [{"company": name, "plants": str(len(at)), "at": at}
                 for (name, _), at in sorted(holders.items(), key=lambda held: (-len(held[1]), held[0]))]
    return {**out, "on": {"day": when, "plants": str(len(standing)), "companies": companies, "shared": shared}}


def answers(table):
    found = [{"args": [word for name, value in args.items() for word in (f"--{name}", value)],
              "data": answer(table, args)} for args in ASKED]
    return ("[\n" + ",\n".join(json.dumps(a, ensure_ascii=False) for a in found) + "\n]\n").encode()


def encode(table):
    """One line for each entry of a list, also within `checks`, so that a change is easy to see."""
    def lines(rows):
        return "[\n" + ",\n".join(json.dumps(row, ensure_ascii=False) for row in rows) + "\n]"

    def value(key, found):
        if key == "checks":
            return "{\n" + ",\n".join(f"{json.dumps(k)}: {value(k, v)}" for k, v in found.items()) + "\n}"
        return lines(found) if isinstance(found, list) else json.dumps(found, ensure_ascii=False)
    return ("{\n" + ",\n".join(f"{json.dumps(k)}: {value(k, v)}" for k, v in table.items()) + "\n}\n").encode()


def main():
    parser = argparse.ArgumentParser(allow_abbrev=False)
    for name in ("check", "write"):
        parser.add_argument(f"--{name}", action="store_true")
    parser.add_argument("--extract", type=Path, metavar="ZIP")
    args = parser.parse_args()
    if args.check + args.write + (args.extract is not None) != 1:
        parser.error("one of --check, --write or --extract")
    if args.extract:
        HISTORY.write_bytes(extract(args.extract))
        return 0
    table = build()
    data, asked_for = encode(table), answers(table)
    if args.write:
        TABLE.write_bytes(data)
        ANSWERS.write_bytes(asked_for)
    elif not TABLE.exists() or TABLE.read_bytes() != data or ANSWERS.read_bytes() != asked_for:
        print(f"{TABLE} or {ANSWERS.name} is not what the files in {DATA.name}/ give; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['plants'])} plants, sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
