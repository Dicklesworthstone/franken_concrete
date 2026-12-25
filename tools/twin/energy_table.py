"""Build archive/twin/energy.json: what US cement kilns burned, the heat and CO2 of it, and the power (plan §44.36).

    python3 -I tools/twin/energy_table.py --check | --write
    python3 -I tools/twin/energy_table.py [--year YYYY] [--replace FUEL --with FUEL --percent N]
    python3 -I tools/twin/energy_table.py --extract  # from the stored workbooks of USGS and EPA

USGS asks every cement plant once a year what its kilns burned and how much power the plant used. Tables 7 and 8 of its
yearbooks print that by kind of kiln for two years; 20 yearbooks, for 2004 to 2023, are read here (BD-123). The last
yearbook that prints a year counts.

- `kilns`: plants, clinker, seven fuels, their heat, and the heat and CO2 per ton of clinker, for wet kilns, dry kilns,
  `both` and `all`. `both` are plants that can run either kind or that went from wet to dry in that year. USGS counts
  them as dry from 2011 on, and withholds nothing else. Until 2012 `plants` has some in it that made nothing all year.
  2003 has Puerto Rico in it, and no other year has.
- Heat is the higher heating value, with the water in the flue gas condensed. European numbers are mostly on the lower
  one. By the IPCC's glossary it is 9 to 10% less for gas and 5% less for coal and oil.
- `fuels`: heat per unit and CO2 per heat are the defaults of EPA's reporting rule (40 CFR 98, table C-1). Three of the
  fuels are no single substance, so everything that hangs on them has a low and a high end. `oil` lies between No. 2 and
  No. 6 fuel oil. `solid` waste lies between municipal waste and plastics, and `liquid` waste between ethanol and used
  oil. These tables do not say what the wastes were, and wet waste could give less heat than the low end. Dry wood
  gives 89 kg of CO2 a GJ in the same table and by-products 100 to 112, more than coal (88) and than either end here.
  `gas` includes some landfill gas and propane, and `petcoke` a little coke.
- `power`: kilowatt hours, partly estimated by USGS, over the cement made, masonry cement included. `all` are the plants
  with kilns, and in 2008 to 2016 one or two grinding plants that report with them. `grinding` leaves out those that
  only make masonry cement or grind much slag. The CO2 of making that power is nowhere in this table.
- `carbon`: the CO2 of the fuel and of the stone. The stone gives 0.510 t per ton of clinker, for 65% of lime, and
  2% more for dust that is lost, as in EPA's national inventory. EPA says that the lime can be 60 to 67%, which is not
  in the range here. The CO2 of biomass among the wastes is counted. `epa` is what the plants outside Puerto Rico
  reported to EPA, CO2 of biomass included; `plants` are those that gave 25,000 t or more. Most of it is measured in the
  stack, where fuel and stone cannot be told apart. `fuel_apart` is the part that plants reported as fuel outside the
  kiln's total, in percent. It may be worked out with the very factors used here. It was a fifth in 2010 and at most 4%
  in later years. EPA's sum has the fuel of dryers and boilers in it, which USGS's table of kilns may lack.

`at_odds` lists where the last yearbook contradicts itself by more than 2%, with the number that is `used`: a fuel of
all kilns that is not the sum of the kinds, or kilowatt hours per ton that are not the power over the cement. For the
oil of 2011 nothing says which number is wrong. The difference is 0.4% of that year's heat.

`checks.epa` sets the two against each other: USGS asks for tons of clinker and fuel, and EPA for CO2. `inside` counts
the years in which EPA's lies between the ends. That is a weak test, since the ends are 3 to 6% apart. `middle_off` is
how far the middle of the ends is from EPA's in percent, in the mean without signs, and `middle_above` with them: the
middle is above EPA's in most years. `most_off` is the worst year. `lime` says where the middle of the last year would
be, in percent, if the clinker had 60 or 67% of lime and not 65; that alone could explain what is left.
`checks.part_load` asks what a ton costs more in energy if the country's kilns get less full from one year to the next:
in percent for ten points less of use, with its standard error, for the heat of dry kilns at both ends and for the power
of plants with kilns. A kiln that runs slowly would need more heat per ton, since its shell stays as hot. No sure effect
is seen: none is twice its error.
`checks.fall` shares out why the CO2 of the fuel per ton of clinker fell from 2004 to 2023, in kg: to the `kinds` of
kilns (wet ones closed), to the `heat` that a ton took in each kind, and to the `fuels` that gave the heat. Each part is
the mean over the six orders in which the three can change. The two numbers are the least and the most of all cases in
which oil, solid and liquid waste were each at either end in either year, so the parts do not add up in a column. The
sign of `heat` hangs on that: whether a ton came to need less heat cannot be told. `both` counts as dry here.

`swapped` answers what the CO2 of a year would have been if one fuel had given way to another with the same heat, by
the higher heating value. More of gas's heat leaves with the water in the flue gas than of coal's. If the lower heating
value counts, a kiln would need 4 to 6% more gas for coal than this says, and would save 6 to 7% less CO2. A swap to
`solid` waste could raise the CO2 where the answer has it fall, if the waste were wood or by-products. Whether a plant
has a gas pipe is not asked.
"""

import argparse
import csv
from decimal import Decimal
from fractions import Fraction
import hashlib
import html
import importlib.util
import io
import itertools
import json
from pathlib import Path
import re
import sys
import zipfile

HERE = Path(__file__).resolve().parent


def _load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


pr = _load("price_table", HERE / "price_table.py")
sk, pt, ROOT, Refusal, rounded = pr.sk, pr.pt, pr.ROOT, pr.Refusal, pr.rounded
TABLE = ROOT / "archive/twin/energy.json"
ANSWERS = ROOT / "fixtures/twin/energy_answers.json"
SWAP = {"replace": "coal", "with": "gas", "percent": "100"}
ASKED = ({}, {"year": "2003"}, {"year": "2009", **SWAP}, SWAP, {"replace": "liquid", "with": "solid", "percent": "7"},
         {"year": "2016", "replace": "solid", "with": "oil", "percent": "33"})
EXTRACT = ROOT / "archive/twin/extract-energy"
BURNED, POWER, REPORTED, FILES = (EXTRACT / n for n in ("burned.csv", "power.csv", "reported.csv", "files.csv"))
RULE = EXTRACT / "CFR-2023-title40-vol23-part98-subpartC.xml"
CREDIT = ("U.S. Geological Survey, Minerals Yearbook, Cement; U.S. Environmental Protection Agency, Greenhouse Gas "
          "Reporting Program and 40 CFR 98. Computed from their data by this project")
KIND_ORDER = ("wet", "dry", "both", "all", "grinding")
PROCESSES = {"Wet": "wet", "Dry": "dry", "Both": "both", "Total": "all", "Total or average": "all",
             "Grinding plants": "grinding"}
FUELS = ("coal", "petcoke", "oil", "gas", "tires", "solid", "liquid")
HEADS = {"plants": ("plants",), "clinker": ("quantity",), "coal": ("coal ",), "coke": ("coke (",),
         "petcoke": ("petroleum coke", "petcoke"), "oil": ("oil ",), "gas": ("natural gas",), "tires": ("tires",),
         "solid": ("solid",), "liquid": ("liquid ",)}
SHORT_TON, GALLON, CUBIC_FOOT = Fraction("0.90718474"), Fraction("3.785411784"), Fraction("0.028316846592")
MMBTU = Fraction("1.05505585262")  # GJ
# Of each fuel: the unit that is counted here, how many of the rule's units it has, and the rule's names of its ends.
KINDS = {"coal": ("t", 1 / SHORT_TON, "Bituminous"), "petcoke": ("t", 1 / SHORT_TON, "Petroleum Coke"),
         "oil": ("thousand L", 1000 / GALLON, "Distillate Fuel Oil No. 2", "Residual Fuel Oil No. 6"),
         "gas": ("thousand m3", 1000 / CUBIC_FOOT, "(Weighted U.S. Average)"),
         "tires": ("t", 1 / SHORT_TON, "Tires"), "solid": ("t", 1 / SHORT_TON, "Municipal Solid Waste", "Plastics"),
         "liquid": ("thousand L", 1000 / GALLON, "Ethanol", "Used Oil")}
STONE = Fraction("0.510") * Fraction("1.02")  # t of CO2 per t of clinker: EPA's inventory of 2023, pages 4-11 and 4-12
FIRST, LAST = 2003, 2023


# --- from the workbooks to the extracts

def process_table(year, book, number, words):
    """The rows of table 7 or 8 and the words above each column."""
    found = [rows for rows in book.values()
             if re.search(rf"TABLE {number}\b.*{words}", " ".join(" ".join(r) for r in rows[:3]))]
    if len(found) != 1:
        raise Refusal(f"{len(found)} sheets of {year} are table {number}")
    [rows] = found
    first = next(i for i, row in enumerate(rows) if row and re.fullmatch(r"20\d\d:?", row[0].strip()))
    heads = [" ".join(row[j] for row in rows[:first] if 0 < j < len(row)).lower() for j in range(max(map(len, rows)))]
    return rows[first:], [" ".join(h.split()) for h in heads]


def by_process(rows):
    """(year, kind of kiln, cells) of each row with numbers."""
    year = None
    for row in rows:
        label = sk.plain(row[0]) if row and row[0] else ""
        if re.fullmatch(r"20\d\d:?", (row[0] if row else "").strip()):
            year = int(row[0].strip()[:4])
        elif label in PROCESSES:
            yield year, PROCESSES[label], row


def burned_rows(year, book):
    """(yearbook, year, kind, plants, clinker t, then coal, coke, petcoke t, oil kL, gas thousand m3, tires, solid t,
    liquid kL); empty where USGS withheld the number."""
    rows, heads = process_table(year, book, 7, "FUEL CONSUMED")
    at = {}
    for name, words in HEADS.items():
        found = [j for j, h in enumerate(heads) if any(w in h for w in words)
                 and not (name == "coke" and re.search("petroleum coke|petcoke", h))]
        if len(found) != (name != "coke") and not (name == "coke" and year == 2004 and len(found) == 1):
            raise Refusal(f"table 7 of {year}: {len(found)} columns for {name}")
        at[name] = found[0] if found else None
    for of, kind, row in by_process(rows):
        cells = [row[j] if j is not None and j < len(row) else "" for j in at.values()]
        # Plants are plants, tons are printed by the thousand, and so are litres and cubic metres, which stay so.
        yield (year, of, kind, *(pr.whole(c, 1 if name in ("plants", "oil", "gas", "liquid") else 1000)
                                 for name, c in zip(at, cells)))


def power_rows(year, book):
    """(yearbook, year, kind, million kWh, cement t, kWh per ton as printed)."""
    rows, heads = process_table(year, book, 8, "ELECTRIC")
    total = max(j for j, h in enumerate(heads) if "quantity" in h)
    [made] = [j for j, h in enumerate(heads) if "produced (thousand" in h]
    [mean] = [j for j, h in enumerate(heads) if "consumption" in h]
    for of, kind, row in by_process(rows):
        yield (year, of, kind, pr.whole(row[total], 1), pr.whole(row[made]), pr.whole(row[mean], 1))


def named_files():
    with FILES.open(encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def captured():
    """The manifest's row for EPA's archive of yearly workbooks."""
    rows = map(json.loads, (ROOT / "archive/first-print/MANIFEST.jsonl").read_text(encoding="utf-8").splitlines())
    [row] = [r for r in rows if r["source_id"] == "EPA-GHGRP-SUM"]
    return row


def workbooks():
    row = captured()
    path = pt.OBJECTS / row["sha256"] / row["path"].rsplit("/", 1)[-1]
    if not path.exists() or pt.sha256(path) != row["sha256"]:
        raise Refusal(f"{path} is not the captured file")
    return path


def reported_rows(year, book, plants):
    """(year, plant, state, CO2 not of biomass, CO2 of biomass, greenhouse gases of fuel outside the kiln's total)."""
    [rows] = [r for name, r in book.items() if name in ("Direct Emitters", "Direct Point Emitters")]
    first = next(i for i, r in enumerate(rows) if r and r[0].strip() == "Facility Id")
    heads = [" ".join(h.split()) for h in rows[first]]
    [state], [fossil], [biomass], [apart] = ([j for j, h in enumerate(heads) if re.match(word, h)] for word in (
        "State$", r"CO2 emissions \(non-biogenic", "Biogenic CO2", "Stationary Combustion$"))
    for row in rows[first + 1:]:
        if row and row[0].strip().split(".")[0] in plants:
            yield (year, row[0].strip().split(".")[0], row[state], *(
                rounded(Fraction(Decimal(row[j].strip() or 0)), 1) if j < len(row) else "0.0"
                for j in (fossil, biomass, apart)))


def cement_plants():
    """Every facility that ever reported cement kilns to EPA."""
    return {str(r["facility_id"]) for r in json.loads(pt.HISTORY_JSON.read_text(encoding="utf-8"))}


def epa_years(years=None):
    ma = _load("mis_archive", ROOT / "tools/data_rho/mis_archive.py")
    with zipfile.ZipFile(workbooks()) as archive:
        for name in sorted(archive.namelist()):
            found = re.fullmatch(r"ghgp_data_(20\d\d)\.xlsx", name)
            if found and (years is None or int(found[1]) in years):
                yield from reported_rows(int(found[1]), ma.mis.sheets(archive.read(name)), cement_plants())


def usgs_years():
    """The rows of tables 7 and 8 of all yearbooks."""
    ma = _load("mis_archive", ROOT / "tools/data_rho/mis_archive.py")
    burned, power = [], []
    for file in sk.listed():
        path, year = sk.stored(file), int(file["year"])
        if not path.exists() or pt.sha256(path) != file["sha256"]:
            raise Refusal(f"{path} is not the stored file; get it with tools/twin/stock_table.py --fetch")
        raw = path.read_bytes()
        book = (ma.xls if raw.startswith(b"\xd0\xcf\x11\xe0") else ma.mis).sheets(raw)
        burned += burned_rows(year, book)
        power += power_rows(year, book)
    return burned, power


BURNED_HEAD = ("yearbook", "year", "kilns", "plants", "clinker", "coal", "coke", "petcoke", "oil", "gas", "tires",
               "solid", "liquid")
POWER_HEAD = ("yearbook", "year", "kilns", "million_kwh", "cement", "kwh_per_t")
REPORTED_HEAD = ("year", "plant", "state", "fossil", "biomass", "fuel_apart")


def written(head, rows):
    f = io.StringIO()
    csv.writer(f, lineterminator="\n").writerows([head, *rows])
    return f.getvalue().encode()


# --- from the extracts to the table

def read(path):
    with path.open(encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def rule(path=RULE):
    """{name: (mmBtu per unit, kg of CO2 per mmBtu)} of table C-1."""
    text = path.read_text(encoding="utf-8")
    table = text[text.index("Default CO"):]
    table = table[table.index("<GPOTABLE"):table.index("</GPOTABLE>")]
    found = {}
    for row in re.findall(r"<ROW.*?</ROW>", table, re.S):
        cells = [re.sub(r"<SU>.*?</SU>", "", e, flags=re.S) if "10" not in e else e
                 for e in re.findall(r"<ENT.*?</ENT>", row, re.S)]
        cells = [" ".join(html.unescape(re.sub(r"<[^>]+>", " ", c)).split()) for c in cells]
        if len(cells) == 3 and re.match(r"[\d.]+", cells[1]):
            heat = re.fullmatch(r"([\d.]+)(?: × 10 [−-] ?3)?", cells[1])
            if not heat:
                raise Refusal(f"table C-1: {cells}")
            pair = Fraction(heat[1]) / (1000 if "×" in cells[1] else 1), Fraction(cells[2].rstrip("."))
            if found.setdefault(cells[0], pair) != pair:  # ethanol is in it twice, with the same numbers
                raise Refusal(f"table C-1 has two values for {cells[0]}")
    return found


def fuels(factors):
    """What one unit of each fuel gives, at its low and its high end."""
    found = []
    for name, (unit, many, *ends) in KINDS.items():
        heat, co2 = [], []
        for end in (ends[0], ends[-1]):
            per_unit, per_heat = factors[end]
            heat.append(rounded(per_unit * many * MMBTU, 3))
            co2.append(rounded(per_heat / MMBTU, 2))
        found.append({"name": name, "unit": unit, "gj": heat, "kg_co2_per_gj": co2, "between": list(ends)})
    return found


def heats(row, made, end):
    """The heat in GJ that each fuel of a row gave. The little coke of 2003 counts as petroleum coke."""
    many = {**row, "petcoke": int(row["petcoke"]) + int(row["coke"])}
    return {f["name"]: int(many[f["name"]]) * Fraction(f["gj"][end]) for f in made}


def burning(row, made):
    """The heat in GJ and the CO2 in tons of a row's fuels, each at the low and at the high end."""
    heat, co2 = [], []
    for end in (0, 1):
        each = heats(row, made, end)
        heat.append(sum(each.values()))
        co2.append(sum(each[f["name"]] * Fraction(f["kg_co2_per_gj"][end]) for f in made) / 1000)
    return heat, co2


def last_printed(rows):
    """{(year, kind): row} as the last yearbook has it."""
    found = {}
    for r in rows:
        found[int(r["year"]), r["kilns"]] = r
    return found


def kiln_rows(burned, made):
    found = []
    for (year, kind), r in sorted(last_printed(burned).items(), key=lambda x: (x[0][0], KIND_ORDER.index(x[0][1]))):
        numbers = [r[k] for k in ("plants", "clinker", *FUELS)]
        if "" in numbers:
            if kind != "both" or year < 2011:
                raise Refusal(f"table 7: USGS withheld a number of {kind} in {year}")
            continue
        if not int(r["clinker"]):
            continue
        (heat, co2), clinker = burning(r, made), int(r["clinker"])
        found.append({"year": str(year), "kilns": kind, "plants": r["plants"], "clinker": r["clinker"],
                      **{k: str(int(r[k]) + int(r["coke"]) * (k == "petcoke")) for k in FUELS},
                      "heat_tj": [rounded(x / 1000) for x in heat],
                      "gj_per_t": [rounded(x / clinker, 2) for x in heat],
                      "fuel_co2_per_t": [rounded(x / clinker, 3) for x in co2],
                      **{f"from_{k}": [shares(r, made, end)[k] for end in (0, 1)] for k in ("gas", "waste")}})
    return found


def shares(row, made, end):
    """The parts of the heat that came from gas and from tires and other wastes, in percent."""
    each = heats(row, made, end)
    parts = {"gas": each["gas"], "waste": each["tires"] + each["solid"] + each["liquid"]}
    return {k: rounded(100 * part / sum(each.values()), 1) for k, part in parts.items()}


def power_table(power):
    found = []
    for (year, kind), r in sorted(last_printed(power).items(), key=lambda x: (x[0][0], KIND_ORDER.index(x[0][1]))):
        if "" in (r["million_kwh"], r["cement"]):
            if kind != "both" or year < 2011:
                raise Refusal(f"table 8: USGS withheld a number of {kind} in {year}")
            continue
        if int(r["cement"]):
            found.append({"year": str(year), "kilns": kind, "million_kwh": r["million_kwh"], "cement": r["cement"],
                          "kwh_per_t": rounded(Fraction(int(r["million_kwh"]) * 10**6, int(r["cement"])), 1)})
    return found


def carbon_table(burned, reported, made):
    """The CO2 of fuel and stone in each year, beside what the plants reported to EPA."""
    epa = {}
    for r in reported:
        if r["state"] != "PR":
            of = epa.setdefault(int(r["year"]), [0, 0, 0, 0])
            of[0] += Fraction(r["fossil"]) + Fraction(r["biomass"]) >= 25_000
            for i, key in enumerate(("fossil", "biomass", "fuel_apart"), 1):
                of[i] += Fraction(r[key])
    found = []
    for year in range(FIRST, LAST + 1):
        r = last_printed(burned)[year, "all"]
        _, fuel = burning(r, made)
        clinker = int(r["clinker"])
        stone = clinker * STONE
        both = [f + stone for f in fuel]
        row = {"year": str(year), "clinker": r["clinker"], "fuel": [rounded(f) for f in fuel], "stone": rounded(stone),
               "together": [rounded(b) for b in both], "per_t": [rounded(b / clinker, 3) for b in both], "epa": None}
        if year in epa:
            plants, fossil, biomass, apart = epa[year]
            whole = fossil + biomass
            row["epa"] = {"plants": str(plants), "not_biomass": rounded(fossil), "biomass": rounded(biomass),
                          "fuel_apart": rounded(100 * apart / whole, 1), "per_t": rounded(whole / clinker, 3),
                          "middle_off": rounded(100 * (sum(both) / 2 / whole - 1), 1)}
        found.append(row)
    return found


def at_odds(burned, power):
    """Where USGS's last word on a year contradicts itself by more than 2%."""
    found, printed = [], last_printed(burned)
    for (year, kind), r in sorted(printed.items()):
        for fuel in FUELS if kind == "all" else ():
            parts = sum(int(printed[year, k][fuel] or 0) for k in ("wet", "dry", "both") if (year, k) in printed)
            if abs(parts - int(r[fuel])) * 50 > int(r[fuel]):
                found.append({"year": str(year), "kilns": kind, "what": fuel, "printed": r[fuel],
                              "by_the_rest": str(parts), "used": r[fuel]})
    for (year, kind), r in sorted(last_printed(power).items()):
        if r["kwh_per_t"] and int(r["cement"] or 0):
            mine = Fraction(int(r["million_kwh"]) * 10**6, int(r["cement"]))
            if abs(mine - int(r["kwh_per_t"])) * 50 > int(r["kwh_per_t"]):
                found.append({"year": str(year), "kilns": kind, "what": "kwh_per_t", "printed": r["kwh_per_t"],
                              "by_the_rest": rounded(mine, 1), "used": rounded(mine, 1)})
    return found


def check_epa(carbon):
    rows = [r for r in carbon if r["epa"]]
    off = {r["year"]: Fraction(r["epa"]["middle_off"]) for r in rows}
    whole = {r["year"]: int(r["epa"]["not_biomass"]) + int(r["epa"]["biomass"]) for r in rows}
    inside = [r["year"] for r in rows if int(r["together"][0]) <= whole[r["year"]] <= int(r["together"][1])]
    most = max(off, key=lambda y: abs(off[y]))
    return {"years": str(len(rows)), "inside": str(len(inside)), "outside": [y for y in off if y not in inside],
            "middle_off": rounded(sum(map(abs, off.values())) / len(off), 1),
            "middle_above": rounded(sum(off.values()) / len(off), 1), "most_off": [rounded(off[most], 1), most],
            "lime": [rounded(100 * int(rows[-1]["stone"]) * (Fraction(x, 65) - 1) * 2
                             / sum(map(int, rows[-1]["together"])), 1) for x in (60, 67)]}


def check_fall(burned, made, first=2004, last=LAST):
    """The change of the fuel's CO2 per ton of clinker, shared out to three causes, in kg: the least and the most."""
    found = {k: [] for k in ("kinds", "heat", "fuels", "whole")}
    printed, loose = last_printed(burned), [f["name"] for f in made if len(f["between"]) == 2]

    def state(year, ends):
        """Shares of the clinker, GJ per ton and kg of CO2 per GJ of wet and dry kilns, each loose fuel at its end."""
        at = [{**f, **{k: [f[k][ends.get(f["name"], 0)]] * 2 for k in ("gj", "kg_co2_per_gj")}} for f in made]
        kinds = {"wet": [0, 0, 0], "dry": [0, 0, 0]}
        for kind in ("wet", "dry", "both"):
            (heat, _), (co2, _) = burning(printed[year, kind], at)
            for i, x in enumerate((int(printed[year, kind]["clinker"]), heat, co2)):
                kinds["wet" if kind == "wet" else "dry"][i] += x
        whole = sum(clinker for clinker, _, _ in kinds.values())
        return ({k: pr.ninth(Fraction(v[0], whole)) for k, v in kinds.items()},
                {k: pr.ninth(v[1] / v[0]) for k, v in kinds.items()},
                {k: pr.ninth(1000 * v[2] / v[1]) for k, v in kinds.items()})

    cases = [dict(zip(loose, ends)) for ends in itertools.product((0, 1), repeat=len(loose))]
    for states in itertools.product(*([state(year, ends) for ends in cases] for year in (first, last))):
        def per_ton(*of):
            return sum(states[of[0]][0][k] * states[of[1]][1][k] * states[of[2]][2][k] for k in ("wet", "dry"))

        parts = [Fraction(0)] * 3
        for order in itertools.permutations(range(3)):
            at = [0, 0, 0]
            for i in order:
                before = per_ton(*at)
                at[i] = 1
                parts[i] += (per_ton(*at) - before) / 6
        for k, x in zip(found, [*parts, per_ton(1, 1, 1) - per_ton(0, 0, 0)]):
            found[k].append(x)
    return {"from": str(first), "to": str(last), **{k: [rounded(min(v)), rounded(max(v))] for k, v in found.items()}}


def check_part_load(kilns, power, use):
    """Changes of heat and power per ton against changes of how full the country's kilns were."""
    series = {f"heat_{name}": {int(r["year"]): Fraction(r["gj_per_t"][end]) for r in kilns if r["kilns"] == "dry"}
              for end, name in enumerate(("low", "high"))}
    series["power"] = {int(r["year"]): Fraction(r["kwh_per_t"]) for r in power if r["kilns"] == "all"}
    found = {}
    for name, values in series.items():
        rows = [(use[y - 1] - use[y], pr.ninth(values[y] / values[y - 1] - 1)) for y in sorted(use) if y - 1 in use]
        found[name] = list(pr.described(rows, Fraction(1, 10))[:2])
    return {**found, "changes": str(len(rows))}


def build(burned=BURNED, power=POWER, reported=REPORTED):
    burned, power, reported = read(burned), read(power), read(reported)
    made = fuels(rule())
    odd = at_odds(burned, power)
    kilns, carbon, power = kiln_rows(burned, made), carbon_table(burned, reported, made), power_table(power)
    prices = json.loads(pr.TABLE.read_text(encoding="utf-8"))
    use = {int(r["year"]): Fraction(r["use"]) / 100 for r in prices["nation"] if r["use"]}
    return {"schema": "twin-energy/1", "last_evidence_us": pt.micros(max(r["captured_at"] for r in sources().values())),
            "credit": CREDIT, "sources": sources(), "fuels": made, "stone_t_co2_per_t": rounded(STONE, 4),
            "kilns": kilns, "power": power, "carbon": carbon, "at_odds": odd,
            "checks": {"epa": check_epa(carbon), "part_load": check_part_load(kilns, power, use),
                       "fall": check_fall(burned, made)}}


def sources():
    book = captured()
    return {
        "USGS-05": {"url": "https://www.usgs.gov/centers/national-minerals-information-center/"
                           "cement-statistics-and-information",
                    "captured_at": max(r["captured_at"] for r in sk.listed()),
                    "files": sk.digest(sk.FILES, BURNED, POWER)},
        "EPA-GHGRP-SUM": {"url": book["url"], "captured_at": book["captured_at"][:19] + "Z",
                          "files": sk.digest(REPORTED)},
        **{r["source_id"]: {k: r[k] for k in ("url", "captured_at", "sha256")} for r in named_files()}}


# --- the answers

def swapped(table, replace, by, percent, year):
    """A year in which `percent` of the heat of one fuel had come from another.

    How much of the old fuel is known, and its heat only between two ends. So every number but `less` has two."""
    known = {f["name"]: f for f in table["fuels"]}
    old, new = known[replace], known[by]
    [row] = [r for r in table["kilns"] if (r["year"], r["kilns"]) == (year, "all")]
    [whole] = [r["together"] for r in table["carbon"] if r["year"] == year]
    less = Fraction(int(row[replace]) * int(percent), 100)
    heat, more, change = [], [], []
    for a in (0, 1):
        moved = less * Fraction(old["gj"][a])
        heat.append(moved / 1000)
        for b in (0, 1):
            more.append(moved / Fraction(new["gj"][b]))
            change.append(moved * (Fraction(new["kg_co2_per_gj"][b]) - Fraction(old["kg_co2_per_gj"][a])) / 1000)
    middle = Fraction(sum(map(int, whole)), 2)
    ends = [min(change), max(change)]
    return {"year": year, "replace": replace, "with": by, "percent": str(int(percent)), "less": rounded(less),
            "heat_tj": [rounded(h) for h in heat], "more": [rounded(min(more)), rounded(max(more))],
            "co2_change": [rounded(c) for c in ends], "of_all_percent": [rounded(100 * c / middle, 1) for c in ends]}


def answer(table, year=None, replace=None, percent=None, **by):
    """What `fconc twin energy` shows: all years or one, and the swap that was asked for."""
    by = by.get("with")
    if year is not None and year not in {r["year"] for r in table["carbon"]}:
        raise Refusal(f"{year} is not from {FIRST} to {LAST}")
    asked = [x is not None for x in (replace, by, percent)]
    if any(asked) and not all(asked):
        raise Refusal("--replace, --with and --percent go together")
    if all(asked):
        if replace not in FUELS or by not in FUELS or replace == by:
            raise Refusal(f"two different fuels of {', '.join(FUELS)}")
        if not re.fullmatch(r"[1-9][0-9]?|100", percent):
            raise Refusal("--percent is from 1 to 100")
        year = year or str(LAST)
    return {**{k: [r for r in table[k] if year in (None, r["year"])] for k in ("kilns", "power", "carbon")},
            "swapped": swapped(table, replace, by, percent, year) if all(asked) else None}


def answers(table):
    found = [{"args": [w for name, value in asked.items() for w in (f"--{name}", value)],
              "data": answer(table, **asked)} for asked in ASKED]
    return ("[\n" + ",\n".join(json.dumps(a, ensure_ascii=False) for a in found) + "\n]\n").encode()


def encode(table):
    """One line for each row, so that a change is easy to see."""
    parts = []
    for key, value in table.items():
        if key in ("fuels", "kilns", "power", "carbon"):
            lines = ",\n".join(json.dumps(r, ensure_ascii=False) for r in value)
            parts.append(f"{json.dumps(key)}: [\n{lines}\n]")
        else:
            parts.append(f"{json.dumps(key)}: {json.dumps(value, ensure_ascii=False)}")
    return ("{\n" + ",\n".join(parts) + "\n}\n").encode()


def main():
    parser = argparse.ArgumentParser(allow_abbrev=False)
    for name in ("check", "write", "extract"):
        parser.add_argument(f"--{name}", action="store_true")
    parser.add_argument("--year", metavar="YYYY")
    parser.add_argument("--replace", metavar="FUEL")
    parser.add_argument("--with", metavar="FUEL", dest="by")
    parser.add_argument("--percent", metavar="N")
    args = parser.parse_args()
    if args.extract:
        burned, power = usgs_years()
        BURNED.write_bytes(written(BURNED_HEAD, burned))
        POWER.write_bytes(written(POWER_HEAD, power))
        REPORTED.write_bytes(written(REPORTED_HEAD, epa_years()))
        return 0
    if not (args.check or args.write):
        table = json.loads(TABLE.read_text(encoding="utf-8"))
        shown = answer(table, args.year, args.replace, args.percent, **{"with": args.by})
        print(json.dumps({**shown, "checks": table["checks"]}, ensure_ascii=False, indent=1))
        return 0
    table = build()
    data = encode(table)
    if args.write:
        TABLE.write_bytes(data)
        ANSWERS.write_bytes(answers(table))
    elif not TABLE.exists() or TABLE.read_bytes() != data or ANSWERS.read_bytes() != answers(table):
        print(f"{TABLE} or {ANSWERS.name} is not what the archived files give; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['kilns'])} rows, sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as why:
        print(f"refused: {why}", file=sys.stderr)
        sys.exit(3)
