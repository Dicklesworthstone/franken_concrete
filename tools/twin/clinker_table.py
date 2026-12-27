#!/usr/bin/env python3
"""Build archive/twin/clinker.json: what the ash of a kiln's fuels does to its clinker (plan §44.45).

    python3 -I tools/twin/clinker_table.py --check | --write | --extract

Coal, coke and tires leave their ash in the clinker. That ash is mostly silica, alumina and iron, and has little lime,
so clinker has a lower lime saturation than the kiln's feed. `fconc kiln ash` adds the two up:

    ash of a fuel per tonne of clinker = heat per tonne x the fuel's share of it / its heating value x its ash
    clinker's oxides = the feed's five oxides, scaled so that they and the ash's fill the clinker, plus the ash's

Lime saturation is 100 CaO / (2.8 SiO2 + 1.18 Al2O3 + 0.65 Fe2O3), and the phases are Bogue's. Nothing is fitted. The
potassium and sodium of feed and ash are added up in the same way, as if none left with the kiln's gas or dust; the
alkalis of a specification are Na2O + 0.658 K2O.

Files in `archive/twin/clinker`:

- `burns.csv`: thirteen burns of about three days each at one kiln in Alabama, 2006 to 2009, typed from two theses: the
  kiln's feed and clinker as the plant measured them, and heat share, heating value, ash and ash's oxides of each fuel.
  For the last five burns a second laboratory's feed and clinker stand beside the plant's. `pdf_pages` are pages of the
  PDF. `note` tells of two misprints that are mended and of numbers that are in doubt.
- `coals.csv`: USGS's 7,430 coal samples (COALQUAL, 1997): laboratory's letter and number, state, county, rank, ash and
  the ash's oxides. `AVE 3` in place of a number is the mean of three benches of one bed. 0 means that nobody measured
  it.
- `deliveries.csv`: every delivery of coal and petroleum coke that U.S. power plants reported to EIA for 2025, with its
  mine's state and county, heat and ash.

`--extract` writes the last two again from the originals: USGS's archive (210 MB) in the folder of papers, and EIA's in
the object store. Census's list gives the counties' names.

How the numbers come about:

- `coals`: one entry for each state and rank that at least three power plants bought in 2025. Heat and ash are those of
  the middle plant, so that one plant which burns waste coal does not speak for a state. The ash's oxides come from
  USGS's samples of beds in the counties that sold this coal, and only of beds with half to one and a half times the
  ash that was sold, for dirtier beds hold more clay and less lime. In a county the samples count by their ash, and the
  counties by the tons that they sold. The mean must be worth at least five samples (`samples_by_weight`).
  `tons_from_sampled_counties_pct` tells how much of the coal came from counties with samples. Kilns do not report
  where their coal is from, so these are coals that a kiln could burn, not coals that one burned. `PETCOKE` has the
  power plants' heat and ash and the oxides of the four cokes that were measured in the burns.
- `checks`: the burns. The theses do not print the heat per tonne. `plant_heat` is what the burn on coal alone comes to
  at the middle of its printed rates (18 to 20 tons of coal and 160 to 200 tons of clinker an hour); `us_heat` is the
  middle of what U.S. dry kilns took in 2007 by `archive/twin/energy.json`. An error is told less measured, in points of
  lime saturation. `mean` is its mean, `rms` the root of its mean square and `apart` how much is left without the mean.
  `ash_left_out` takes the feed's saturation for the clinker's. `always_the_mean` is how far off it would be to name the
  thirteen clinkers' mean every time: the kiln kept its clinker nearly alike, whatever it burned. `alkalis` holds the
  potassium and the alkalis that went in against what the clinker had, in percent of the clinker.
- `national`: ash that U.S. kilns' coal and petroleum coke left in a tonne of clinker, from USGS's fuel tonnages, if
  their coal had the ash of the bituminous coal that power plants bought in 2025, and their coke that of the power
  plants' coke, or that of the cokes in the burns. Tires and other wastes are left out.
"""

import argparse
import csv
from decimal import Decimal
from fractions import Fraction
import hashlib
import importlib.util
import json
from pathlib import Path
from statistics import median
import struct
import sys
import zipfile

ROOT = Path(__file__).resolve().parents[2]
FOLDER = ROOT / "archive/twin/clinker"
TABLE, ANSWERS = ROOT / "archive/twin/clinker.json", ROOT / "fixtures/twin/clinker_answers.json"
EXAMPLE = ROOT / "fixtures/kiln/ash.json"
COUNTIES = ROOT / ("archive/first-print/2026-12-23/CEN-CENPOP/"
                   "4f754a3bda9714e5820d73bfac44ef1dab2b8c371f6c136305474cda7a752014/CenPop2020_Mean_CO.txt")
COALQUAL = Path.home() / ".local/share/franken_concrete/papers/ofr97134.zip"
OXIDES, ALKALIS = ("cao", "sio2", "al2o3", "fe2o3", "mgo"), ("k2o", "na2o")
RANKS = {"BIT": "BITUMINOUS", "SUB": "SUBBITUMINOUS", "LIG": "LIGNITE"}
STATES = {
    "ALABAMA": "AL", "ARIZONA": "AZ", "COLORADO": "CO", "ILLINOIS": "IL", "INDIANA": "IN", "KANSAS": "KS",
    "KENTUCKY": "KY", "LOUISIANA": "LA", "MARYLAND": "MD", "MISSISSIPPI": "MS", "MISSOURI": "MO", "MONTANA": "MT",
    "NEW MEXICO": "NM", "NORTH DAKOTA": "ND", "OHIO": "OH", "OKLAHOMA": "OK", "PENNSYLVANIA": "PA", "TENNESSEE": "TN",
    "TEXAS": "TX", "UTAH": "UT", "VIRGINIA": "VA", "WEST VIRGINIA": "WV", "WYOMING": "WY",
}
FEWEST_PLANTS, FEWEST_SAMPLES = 3, 5
COKE = "petroleum coke"
# A million BTU per short ton in GJ per tonne, and a BTU per pound.
GJ_PER_MMBTU_TON, GJ_PER_BTU_LB = Fraction(1163, 1000), Fraction(2326, 1_000_000)
PLANT_HEAT = "2.9"
CAPTURED_US = 1_798_253_640_000_000
CREDIT = ("U.S. Geological Survey, Coal Quality (COALQUAL) Database, version 2.0; U.S. Energy Information "
          "Administration, Form EIA-923, 2025 final data; S. Akkapeddi (2008) and A. Folta (2010), theses, Auburn "
          "University. Computed from their data by this project")
SOURCES = {
    "coals.csv": {
        "title": "Coal Quality (COALQUAL) Database: Version 2.0, Open-File Report 97-134, data/USGS/coalqual.dbf",
        "url": "https://pubs.usgs.gov/of/1997/of97-134/ofr97134.zip", "terms": "USGS-PD",
        "sha256": "f8302532c150c354d0450fcede7a0889fdd513f31b5742f0d84c0062cd854d79"},
    "deliveries.csv": {
        "title": "Form EIA-923, 2025 final, Page 5 Fuel Receipts and Costs", "registered_as": "EIA-02",
        "url": "https://www.eia.gov/electricity/data/eia923/xls/f923_2025.zip",
        "sha256": "1bff7092a86f6678c069c986829da5a23104048fc1aafb65b0776e3c904284de"},
    "deliveries.csv, names of counties": {
        "title": "Centers of population by county, 2020", "registered_as": "CEN-CENPOP",
        "url": "https://www2.census.gov/geo/docs/reference/cenpop2020/county/CenPop2020_Mean_CO.txt",
        "sha256": "4f754a3bda9714e5820d73bfac44ef1dab2b8c371f6c136305474cda7a752014"},
    "akkapeddi-2008": {
        "title": "Alternative Solid Fuels for the Production of Portland Cement, thesis, Auburn University",
        "url": "https://etd.auburn.edu/handle/10415/1432",
        "sha256": "3f1c86061221c9112a16d3e63632a63e07e77f47c6147d428d48e06aefc014a1"},
    "folta-2010": {
        "title": "Alternative Fuels and Their Effects on Portland Cement, thesis, Auburn University",
        "url": "https://etd.auburn.edu/handle/10415/2229",
        "sha256": "36bc5eea6f8eb4b2c21d6b69a8dfa822bb31213db080bcef6a72113ca1256a57"},
}


# ---- from the originals ----------------------------------------------------------------------------------------------


def plain(text):
    return format(Decimal(text).normalize(), "f") if text else ""


def dbase(raw):
    """The rows of a dBASE III file."""
    count, head, size = struct.unpack("<IHH", raw[4:12])
    fields, at = [], 32
    while raw[at] != 0x0D:
        fields.append((raw[at:at + 11].split(b"\0")[0].decode(), raw[at + 16]))
        at += 32
    for n in range(count):
        row, at = {}, head + n * size + 1
        for name, width in fields:
            row[name] = raw[at:at + width].decode("latin-1").strip()
            at += width
        yield row


def samples():
    """USGS's samples. The file also names who took them; that column is left out."""
    with zipfile.ZipFile(COALQUAL) as archive:
        raw = archive.read("data/USGS/coalqual.dbf")
    yield ["sample", "state", "county", "estrank", "gsash", "cao", "sio2", "al2o3", "fe2o3", "mgo", "so3",
           *ALKALIS]
    for r in dbase(raw):
        yield [f"{r['LABID']}{r['SAMPLENO']}", r["STATE"], r["COUNTY"], r["ESTRANK"],
               *(plain(r[name]) for name in ("GSASH", "CAO", "SIO2", "AL2O3", "FE2O3", "MGO", "SO3", "K2O", "NA2O"))]


def deliveries():
    """Page 5 of EIA's workbook."""
    spec = importlib.util.spec_from_file_location("ash_table", Path(__file__).with_name("ash_table.py"))
    ash = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(ash)
    heads = {"A": "YEAR", "C": "Plant Id", "H": "ENERGY_SOURCE", "K": "Coalmine State", "L": "Coalmine County",
             "P": "QUANTITY", "Q": "Average Heat Content", "S": "Average Ash Content"}
    with COUNTIES.open(encoding="utf-8-sig", newline="") as source:
        names = {(STATES.get(r["STNAME"].upper()), str(int(r["COUNTYFP"]))): r["COUNAME"].upper()
                 for r in csv.DictReader(source)}
    yield ["row", "plant", "fuel", "mine_state", "mine_county", "short_tons", "mmbtu_per_ton", "ash_pct"]
    for n, cells in ash.sheet(ash.FORM_ZIP, ash.PLANT_BOOK, 8):
        if n == 5 and any(" ".join(cells[k].split()) != v for k, v in heads.items()):
            raise ValueError(f"other columns than expected: {cells}")
        if n > 5 and cells.get("H") in ("BIT", "SUB", "LIG", "PC", "ANT", "WC", "RC"):
            mine = cells.get("K", ""), cells.get("L", "")
            yield [n, cells["C"], cells["H"], mine[0], names.get(mine, ""), *(plain(repr(float(cells[k]))) for k in "PQS")]


def extract():
    for name, found in (("coals.csv", samples()), ("deliveries.csv", deliveries())):
        with (FOLDER / name).open("w", encoding="utf-8", newline="") as out:
            csv.writer(out, lineterminator="\n").writerows(found)


# ---- from the files --------------------------------------------------------------------------------------------------


def rows(name):
    with (FOLDER / name).open(encoding="utf-8", newline="") as source:
        return list(csv.DictReader(source))


def rounded(value, places):
    """The nearest number with so many decimals, halves away from zero."""
    n = half_up(Fraction(value) * 10**places)
    digits = f"{abs(n):0{places + 1}d}"
    return ("-" if n < 0 else "") + digits[:len(digits) - places] + ("." + digits[len(digits) - places:] if places else "")


def half_up(value, by=1):
    value = Fraction(value) / by
    n = (2 * abs(value.numerator) + value.denominator) // (2 * value.denominator)
    return -n if value < 0 else n


# ---- the rule, in whole numbers as in the program --------------------------------------------------------------------

UNIT, NANO = 10**4, 10**9


def units(text):
    """An input in ten-thousandths."""
    return half_up(Fraction(text) * UNIT)


def oxides(ox):
    return [units(ox[name]) for name in OXIDES]


def alkalis(ox):
    """Potassium and sodium oxide in ten-thousandths, if they are given."""
    return [units(ox[name]) for name in ALKALIS] if all(ox.get(name) for name in ALKALIS) else None


def equivalent(both):
    """Na2O + 0.658 K2O, as specifications count alkalis."""
    return both[1] + Fraction(658, 1000) * both[0]


def bases(ox):
    """2.8 SiO2 + 1.18 Al2O3 + 0.65 Fe2O3, times 100."""
    return 280 * ox[1] + 118 * ox[2] + 65 * ox[3]


def moduli(ox):
    return {"lsf": rounded(Fraction(100 * 100 * ox[0], bases(ox)), 1), "sm": rounded(Fraction(ox[1], ox[2] + ox[3]), 2),
            "am": rounded(Fraction(ox[2], ox[3]), 2)}


def phases(ox):
    """Bogue's four phases in percent, from oxides in billionths of a percent; none where one would be below nothing."""
    cao, sio2, al2o3, fe2o3, _ = ox
    if 100 * al2o3 < 64 * fe2o3:
        return None
    c3s = 40_710 * cao - 76_000 * sio2 - 67_180 * al2o3 - 14_300 * fe2o3
    c2s = 28_670 * sio2 * UNIT - 7_544 * c3s
    if c3s < 0 or c2s < 0:
        return None
    return {"c3s": rounded(Fraction(c3s, UNIT * NANO), 1), "c2s": rounded(Fraction(c2s, UNIT * UNIT * NANO), 1),
            "c3a": rounded(Fraction(26_500 * al2o3 - 16_920 * fe2o3, UNIT * NANO), 1),
            "c4af": rounded(Fraction(30_430 * fe2o3, UNIT * NANO), 1)}


def left_behind(heat, fuels, name="oxides"):
    """What the fuels' ashes bring of each of these oxides, in billionths of a percent of the clinker."""
    parts = sum(f["share"] for f in fuels)
    return [sum(own) for own in zip(*([half_up(heat * f["share"] * f["ash"] * ox, 10 * parts * f["gj"]) for ox in f[name]]
                                      for f in fuels))]


def salted(meal, heat, major, fuels, salts):
    """Potassium and sodium oxide in the clinker, in billionths of a percent, if all that goes in stays in."""
    room = major * 10**5 - sum(left_behind(heat, fuels))
    return [half_up(salt * room, sum(meal)) + own for salt, own in zip(salts, left_behind(heat, fuels, "salts"))]


def fire(meal, heat, major, fuels, target=None, salts=None):
    """What a kiln makes of `meal` with these fuels: (the clinker's oxides in billionths of a percent, the answer).

    `salts` are the feed's potassium and sodium. All of theirs and of the ashes' is taken to stay in the clinker.
    """
    parts = sum(f["share"] for f in fuels)
    ash, ashes, said = left_behind(heat, fuels), 0, []
    for f in fuels:
        n = heat * f["share"]
        d = parts * f["gj"]
        whole = half_up(n * f["ash"] * 10**5, d)
        ashes += whole
        said.append({"id": f["id"], "coal": f["coal"], "heat_share_pct": rounded(Fraction(100 * f["share"], parts), 1),
                     "gj_per_t": rounded(Fraction(f["gj"], UNIT), 2), "ash_pct": rounded(Fraction(f["ash"], UNIT), 1),
                     "fuel_kg_per_t": rounded(Fraction(1000 * n, d), 1), "ash_kg_per_t": rounded(Fraction(whole, NANO // 10), 1)})
    room = major * 10**5 - sum(ash)
    if room < NANO or ashes > 99 * NANO:
        raise ValueError("no room for the feed")
    five = sum(meal)
    clinker = [half_up(ox * room, five) + own for ox, own in zip(meal, ash)]
    answer = {"fuels": said, "ash_kg_per_t": rounded(Fraction(ashes, NANO // 10), 1),
              "clinker": {name: rounded(Fraction(ox, NANO), 2) for name, ox in zip(OXIDES, clinker)},
              **moduli(clinker), "phases": phases(clinker),
              "from_ash": {"cao_pct": rounded(Fraction(ash[0], NANO), 3),
                           "mgo_pct": rounded(Fraction(ash[4], NANO), 3)}}
    answer["feed_lsf_for_target"] = None if target is None else needed(meal, target, room, ash)
    answer["alkalis"] = None
    if salts is not None:
        both = salted(meal, heat, major, fuels, salts)
        answer["alkalis"] = {"k2o_pct": rounded(Fraction(both[0], NANO), 2), "na2o_pct": rounded(Fraction(both[1], NANO), 2),
                             "na2oeq_pct": rounded(equivalent(both) / NANO, 2)}
    return clinker, answer


def needed(meal, target, room, ash):
    """The feed's lime saturation at which the clinker gets `target`, its other oxides staying in proportion."""
    rest, own = sum(meal[1:]), bases(meal)
    lime = half_up(target * (own * room + bases(ash) * rest) - 10**4 * UNIT * ash[0] * rest, 10**4 * UNIT * rest + target * own)
    if not 0 < lime < room:
        return None
    return rounded(Fraction(10**4 * lime * rest, own * (room - lime)), 1)


def fuel(table, row):
    """A fuel as it stands in a question."""
    ash_of = row.get("coal")
    known = {c["id"]: c for c in table["coals"]}.get(ash_of, {})
    ash = units(row.get("ash_pct", known.get("ash_pct")))
    ox = row.get("ash", known if known else {name: "0" for name in OXIDES})
    return {"id": row["id"], "coal": ash_of, "share": units(row["heat_share_pct"]), "ash": ash, "oxides": oxides(ox),
            "salts": alkalis(ox) if ash else [0, 0],
            "gj": units(row.get("gj_per_t", known.get("gj_per_t")))}


def answer(table, question):
    meal, salts = oxides(question["feed"]), alkalis(question["feed"])
    target = units(question["target_lsf"]) if "target_lsf" in question else None
    major = units(question.get("major_pct", table["major_pct"]))
    found = []
    for row in question["fires"]:
        fuels = [fuel(table, f) for f in row["fuels"]]
        found.append({"id": row["id"], **fire(meal, units(question["heat_gj_per_t"]), major, fuels, target, salts)[1]})
    return {"feed": moduli(meal), "fires": found}


# ---- the table -------------------------------------------------------------------------------------------------------


def coals():
    """Coals by mine state and rank: what was sold in 2025, and what USGS found in the ash of such beds."""
    sold, counties, samples = {}, {}, {}
    for r in rows("deliveries.csv"):
        key, t = (r["fuel"], "" if r["fuel"] == "PC" else r["mine_state"]), Fraction(r["short_tons"])
        got = sold.setdefault(key, {}).setdefault(r["plant"], [0, 0, 0])
        for n, value in enumerate((1, Fraction(r["mmbtu_per_ton"]), Fraction(r["ash_pct"]))):
            got[n] += t * value
        mines = counties.setdefault(key, {})
        mines[r["mine_county"]] = mines.get(r["mine_county"], 0) + t
    for r in rows("coals.csv"):
        if all(r[name] and Fraction(r[name]) > 0 for name in OXIDES):
            samples.setdefault((r["estrank"], STATES.get(r["state"]), r["county"]), []).append(r)
    found = []

    def by_ash(of, name):
        return sum(Fraction(r["gsash"]) * Fraction(r[name]) for r in of) / sum(Fraction(r["gsash"]) for r in of)

    def entry(name, key, ash, count, ox, more):
        plants = sold[key].values()
        return {"id": name, "plants": str(len(plants)), "short_tons_2025": rounded(sum(tons for tons, _, _ in plants), 0),
                "gj_per_t": rounded(median(heat / tons for tons, heat, _ in plants) * GJ_PER_MMBTU_TON, 2),
                "ash_pct": rounded(ash, 1), "samples": str(count), **more,
                **{name: rounded(value, 1) for name, value in zip(OXIDES + ALKALIS, ox)}}

    def middle(key):
        return median(ash / tons for tons, _, ash in sold[key].values())
    for code, rank in RANKS.items():
        for state in sorted(STATES.values()):
            key = code, state
            if len(sold.get(key, {})) < FEWEST_PLANTS:
                continue
            ash = middle(key)
            near = {county: [r for r in samples.get((rank, state, county), []) if ash / 2 <= Fraction(r["gsash"]) <= ash * 3 / 2]
                    for county in sorted(counties[key])}
            near = {county: of for county, of in near.items() if of}
            tons = sum(counties[key][county] for county in near)
            shares = {county: counties[key][county] / tons for county in near}
            worth = 1 / sum(shares[county] ** 2 / len(of) for county, of in near.items()) if near else 0
            if worth < FEWEST_SAMPLES:
                continue
            ox = [sum(shares[county] * by_ash(of, name) for county, of in near.items()) for name in OXIDES + ALKALIS]
            found.append(entry(f"{state}-{code}", key, ash, sum(map(len, near.values())), ox, {
                "samples_by_weight": rounded(worth, 0),
                "tons_from_sampled_counties_pct": rounded(100 * tons / sum(counties[key].values()), 0)}))
    own = measured_cokes()
    ox = [sum(Fraction(r[name]) for r in own) / len(own) for name in OXIDES + ALKALIS]
    return found + [entry("PETCOKE", ("PC", ""), middle(("PC", "")), len(own), ox, {})]


def measured_cokes():
    """The cokes of the burns, without the one whose analysis is a copy of a coal's."""
    return [r for r in rows("burns.csv") if r["what"] == COKE and "is a copy" not in r["note"]]


def burns():
    """The thirteen burns: feed, fuels and clinker."""
    found = {}
    for r in rows("burns.csv"):
        b = found.setdefault(r["burn"], {"burn": r["burn"], "month": r["month"], "fuels": []})
        if r["what"] in ("kiln feed", "clinker"):
            b[r["what"], r["by"]] = r
        else:
            b["fuels"].append(r)
    return list(found.values())


def question(b, heat, by="plant"):
    """A burn as a question to the command. The printed shares miss 100 by up to 1.5, so they are scaled to it."""
    total = sum(Fraction(f["heat_share_pct"]) for f in b["fuels"])
    fuels = [{"id": f["what"], "heat_share_pct": rounded(100 * Fraction(f["heat_share_pct"]) / total, 2),
              "gj_per_t": rounded(Fraction(f["btu_per_lb"]) * GJ_PER_BTU_LB, 3), "ash_pct": f["ash_pct"],
              "ash": {name: f[name] for name in OXIDES + ALKALIS}} for f in b["fuels"]]
    return {"schema": "fconc.kiln.ash.v1", "heat_basis": "Gross", "heat_gj_per_t": heat,
            "feed": {name: b["kiln feed", by][name] for name in OXIDES + ALKALIS},
            "fires": [{"id": b["burn"], "fuels": fuels}]}


def misses(errors, places=1):
    n = len(errors)
    mean = sum(errors) / n
    square = sum(e * e for e in errors) / n
    root = lambda v: Fraction(round(float(v) ** 0.5 * 10**6), 10**6)
    return {"mean": rounded(mean, places), "rms": rounded(root(square), places),
            "apart": rounded(root(square - mean * mean), places)}


def saturation(ox):
    return Fraction(10**4 * ox[0], bases(ox))


def judged(found, major, heat, by="plant"):
    """How far the clinker's saturation is told from what was measured, with the ash and without."""
    with_ash, without = [], []
    for b in found:
        q = question(b, heat, by)
        meal = oxides(q["feed"])
        measured = saturation(oxides(b["clinker", by]))
        told = fire(meal, units(heat), units(major), [fuel({"coals": []}, f) for f in q["fires"][0]["fuels"]])[0]
        with_ash.append(saturation(told) - measured)
        without.append(saturation(meal) - measured)
    return misses(with_ash), misses(without)


def stayed(found, major, heat, by="plant"):
    """How much of the potassium and of the alkalis that went into the kiln was found in its clinker."""
    told, got = {"k2o": [], "na2oeq": []}, {"k2o": [], "na2oeq": []}
    for b in found:
        q = question(b, heat, by)
        fuels = [fuel({"coals": []}, f) for f in q["fires"][0]["fuels"]]
        both = [Fraction(salt, NANO) for salt in salted(oxides(q["feed"]), units(heat), units(major), fuels, alkalis(q["feed"]))]
        measured = [Fraction(b["clinker", by][name]) for name in ALKALIS]
        for name, ours, theirs in (("k2o", both[0], measured[0]), ("na2oeq", equivalent(both), equivalent(measured))):
            told[name].append(ours)
            got[name].append(theirs)
    return {name: {"found_of_told_pct": rounded(100 * sum(got[name]) / sum(told[name]), 0),
                   **misses([a - b for a, b in zip(told[name], got[name])], 3),
                   "always_the_mean": misses(got[name], 3)["apart"]} for name in told}


def us_heat():
    energy = json.loads((ROOT / "archive/twin/energy.json").read_text(encoding="utf-8"))
    row = next(r for r in energy["kilns"] if (r["year"], r["kilns"]) == ("2007", "dry"))
    return energy, rounded(sum(Fraction(v) for v in row["gj_per_t"]) / 2, 1)


def national(energy, table):
    """Kilograms of ash per tonne of clinker from the coal and petroleum coke of all U.S. kilns, year by year."""
    bought = [r for r in rows("deliveries.csv") if r["fuel"] == "BIT"]
    tons = sum(Fraction(r["short_tons"]) for r in bought)
    coal = sum(Fraction(r["short_tons"]) * Fraction(r["ash_pct"]) for r in bought) / tons
    own = measured_cokes()
    cokes = (Fraction(next(c["ash_pct"] for c in table["coals"] if c["id"] == "PETCOKE")),
             sum(Fraction(r["ash_pct"]) for r in own) / len(own))
    found = []
    for r in energy["kilns"]:
        if r["kilns"] == "all":
            clinker = int(r["clinker"])
            parts = [Fraction(int(r["coal"]), clinker) * 1000, Fraction(int(r["petcoke"]), clinker) * 1000]
            left = [rounded((parts[0] * coal + parts[1] * coke) / 100, 1) for coke in cokes]
            found.append({"year": r["year"], "coal_kg_per_t": rounded(parts[0], 0), "petcoke_kg_per_t": rounded(parts[1], 0),
                          "ash_kg_per_t": left[0], "ash_kg_per_t_with_the_burns_coke": left[1]})
    return {"coal_ash_pct": rounded(coal, 1), "coke_ash_pct": [rounded(coke, 1) for coke in cokes], "years": found}


def build():
    found = burns()
    major = rounded(sum(sum(Fraction(b["clinker", "plant"][name]) for name in OXIDES) for b in found) / len(found), 1)
    energy, us = us_heat()
    table = {"schema": "kiln-ash/1", "last_evidence_us": str(CAPTURED_US), "credit": CREDIT, "sources": SOURCES,
             "files": {name: hashlib.sha256((FOLDER / name).read_bytes()).hexdigest()
                       for name in ("burns.csv", "coals.csv", "deliveries.csv")},
             "major_pct": major, "coals": coals()}
    two = [b for b in found if ("clinker", "laboratory") in b]
    plant, bare = judged(found, major, PLANT_HEAT)
    clinkers = [saturation(oxides(b["clinker", "plant"])) for b in found]
    table["checks"] = {
        "burns": str(len(found)), "plant_heat": PLANT_HEAT, "us_heat": us, "ash_left_out": bare, "at_plant_heat": plant,
        "at_us_heat": judged(found, major, us)[0], "always_the_mean": misses(clinkers)["apart"],
        "second_laboratory": {
            "burns": str(len(two)), "ash_left_out": judged(two, major, PLANT_HEAT, "laboratory")[1],
            "at_plant_heat": judged(two, major, PLANT_HEAT, "laboratory")[0],
            "at_us_heat": judged(two, major, us, "laboratory")[0],
            "laboratories_apart": {what: misses([saturation(oxides(b[what, "laboratory"])) - saturation(oxides(b[what, "plant"]))
                                                 for b in two]) for what in ("kiln feed", "clinker")}},
    }
    table["checks"]["alkalis"] = {
        "at_plant_heat": stayed(found, major, PLANT_HEAT), "at_us_heat": stayed(found, major, us),
        "second_laboratory_at_plant_heat": stayed(two, major, PLANT_HEAT, "laboratory")}
    table["national"] = national(energy, table)
    listed = []
    for b in found:
        q = question(b, PLANT_HEAT)
        said = answer(table, q)
        listed.append({"burn": b["burn"], "month": b["month"], "fuels": [f["what"] for f in b["fuels"]],
                       "ash_kg_per_t": said["fires"][0]["ash_kg_per_t"], "feed_lsf": said["feed"]["lsf"],
                       "told_lsf": said["fires"][0]["lsf"], "clinker_lsf": moduli(oxides(b["clinker", "plant"]))["lsf"]})
    table["burns"] = listed
    return table


def more_questions():
    """Questions that reach what the burns and the example do not."""
    limy = dict(zip(OXIDES, ("90", "1", "1", "1", "1")))
    ask = lambda feed, heat, fuels, **more: {  # noqa: E731
        "schema": "fconc.kiln.ash.v1", "heat_basis": "Gross", "heat_gj_per_t": heat, "feed": dict(zip(OXIDES, feed)),
        **more, "fires": [{"id": "one", "fuels": fuels}]}
    return [
        # Little alumina, so no phases; another sum of oxides; shares that miss 100; ash of one's own beside a coal.
        ask(("43.1", "13.9", "0.9", "2.4", "1.75"), "3.75",
            [{"id": "a", "coal": "IN-BIT", "heat_share_pct": "61.5", "ash_pct": "11.35"},
             {"id": "b", "coal": "PETCOKE", "heat_share_pct": "39.25", "gj_per_t": "33.3"}], major_pct="98.55"),
        # Ash with so much lime that no feed makes the wish come true.
        ask(("43", "13", "3", "2", "2"), "12",
            [{"id": "limy", "heat_share_pct": "100", "gj_per_t": "5", "ash_pct": "30", "ash": limy}], target_lsf="60"),
        # A feed without its alkalis, and ash of which nobody told them.
        ask(("42.8", "13.7", "3.1", "2.1", "2.2"), "3.5",
            [{"id": "own", "heat_share_pct": "100", "gj_per_t": "27", "ash_pct": "12.5",
              "ash": dict(zip(OXIDES, ("5", "50", "24", "11", "1.3")))}]),
        # So little lime that Bogue's alite would be below nothing.
        ask(("38", "20", "4", "3", "0"), "5.125", [{"id": "coal", "coal": "ND-LIG", "heat_share_pct": "100"}], target_lsf="92.5"),
    ]


def answers(table):
    asked = [question(b, PLANT_HEAT) for b in burns()] + [json.loads(EXAMPLE.read_text(encoding="utf-8"))]
    asked += more_questions()
    found = [{"question": q, "data": answer(table, q)} for q in asked]
    return ("[\n" + ",\n".join(json.dumps(a, ensure_ascii=False) for a in found) + "\n]\n").encode()


def encode(table):
    """One line for each entry of a list, so that a change is easy to see."""
    parts = []
    for key, value in table.items():
        if isinstance(value, list):
            lines = ",\n".join(json.dumps(row, ensure_ascii=False) for row in value)
            parts.append(f"{json.dumps(key)}: [\n{lines}\n]")
        else:
            parts.append(f"{json.dumps(key)}: {json.dumps(value, ensure_ascii=False)}")
    return ("{\n" + ",\n".join(parts) + "\n}\n").encode()


def main():
    parser = argparse.ArgumentParser(allow_abbrev=False)
    for name in ("check", "write", "extract"):
        parser.add_argument(f"--{name}", action="store_true")
    args = parser.parse_args()
    if args.check + args.write + args.extract != 1:
        parser.error("either --check, --write or --extract")
    if args.extract:
        extract()
        return 0
    table = build()
    data, asked = encode(table), answers(table)
    if args.write:
        TABLE.write_bytes(data)
        ANSWERS.write_bytes(asked)
    elif not TABLE.exists() or TABLE.read_bytes() != data or ANSWERS.read_bytes() != asked:
        print(f"{TABLE} or {ANSWERS.name} is not what {FOLDER.name} gives; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['coals'])} coals, sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
