"""A year's CO2 of a cement plant's kilns as EPA's rule works it out (40 CFR 98 subparts H and C; plan §24, BD-035).

Written from the rule's words, apart from crates/fconc-world/src/kiln_carbon.rs, which must find the same. Everything
is an exact fraction until the last step, which rounds half up.

    H-3, H-4  factor = (CaO - uncalcined CaO) 0.785 + (MgO - uncalcined MgO) 1.092       t of CO2 a t
    H-2       clinker's CO2 = the sum over months of tons x factor x 2000/2205, and the same for dust by quarters
    H-5       raw materials' CO2 = the sum of dry tons x organic carbon x 44/12 x 2000/2205
    H-1       the stone's CO2 = clinker + dust + raw materials
    C-1, C-2  a fuel's CO2 = amount x heat x kg of CO2 a million Btu / 1000, with the rule's heat or the plant's own
    C-3       a solid fuel's CO2 = short tons x carbon x 44/12 x 0.91
    C-8, C-9  methane and nitrous oxide = amount x heat x kg a million Btu / 1000
"""

import json
import sys
from fractions import Fraction as F
from pathlib import Path

TABLE = Path(__file__).resolve().parents[3] / "archive/twin/carbon.json"

OXIDES = ("cao", "uncalcined_cao", "mgo", "uncalcined_mgo")
LIES = ("in the lowest quarter", "between the lowest quarter and the middle", "between the middle and the highest "
        "quarter", "in the highest quarter")


def places(number, digits=0):
    """Half up, away from zero, with so many decimals."""
    sign, scaled = "-" if number < 0 else "", abs(number) * 10 ** digits
    whole = (2 * scaled.numerator + scaled.denominator) // (2 * scaled.denominator)
    sign = sign if whole else ""
    return f"{sign}{whole // 10 ** digits}.{whole % 10 ** digits:0{digits}d}" if digits else f"{sign}{whole}"


def maybe(number, digits=0):
    return None if number is None else places(number, digits)


class Rule:
    def __init__(self, table):
        rule = table["rule"]
        self.lime, self.magnesia = F(rule["lime_ratio"]), F(rule["magnesia_ratio"])
        self.metric, self.gas = F(rule["short_to_metric"]), F(rule["carbon_to_co2"])
        self.organic, self.solid = F(rule["organic_carbon_pct"]), F(rule["solid_fuel_to_metric"])
        self.large, self.small = F(rule["large_mmbtu_per_hour"]), F(rule["small_fuel_pct"])
        self.tires = F(rule["tires_pct"])
        self.fuels = {row["name"]: row for row in table["fuels"]}


def share(row, key):
    """A percentage of the file as a part of one; None where the file has none."""
    return None if row.get(key) is None else F(row[key]) / 100


def factor(row, rule):
    """Equations H-3 and H-4."""
    cao, left_cao, mgo, left_mgo = (share(row, f"{name}_pct") or F(0) for name in OXIDES)
    return (cao - left_cao) * rule.lime + (mgo - left_mgo) * rule.magnesia


def stone(rows, rule):
    """(short tons, t of CO2) of months of clinker or quarters of dust."""
    tons = sum((F(row["short_tons"]) for row in rows), F(0))
    return tons, sum((F(row["short_tons"]) * factor(row, rule) for row in rows if F(row["short_tons"])),
                     F(0)) * rule.metric


def burned(given, rule, size, stack):
    """The fuels of a kiln: exact numbers, and what the rule wants to know of each."""
    rows = []
    for row in given:
        of = rule.fuels[row["fuel"]]
        amount, own, carbon = F(row["amount"]), row.get("mmbtu_per_unit"), share(row, "carbon_pct")
        heat = amount * (1 if row["unit"] == "mmbtu" else F(own or of["mmbtu_per_unit"]))
        co2 = heat * F(of["kg_co2_per_mmbtu"]) / 1000 if carbon is None else amount * carbon * rule.gas * rule.solid
        part = F(of["biogenic_pct"]) / 100 if row.get("biogenic_pct") is None else share(row, "biogenic_pct")
        rows.append({"fuel": row["fuel"], "of": of, "heat": heat, "co2": co2, "biogenic": co2 * part,
                     "ch4": heat * F(of["kg_ch4_per_mmbtu"]) / 1000, "n2o": heat * F(of["kg_n2o_per_mmbtu"]) / 1000,
                     "way": ("measured carbon" if carbon is not None else "heat of a bill" if row["unit"] == "mmbtu"
                             else "measured heat" if own else "the rule's heat")})
    heat = sum((row["heat"] for row in rows), F(0))
    wastes = sum((row["heat"] for row in rows if row["of"]["under"] == "Other fuels—solid"
                  and row["fuel"] != "Plastics"), F(0))
    for row in rows:
        row["part"] = row["heat"] / heat if heat else F(0)
        row["wanted"] = "nothing" if stack else wanted(row, rule, size, wastes / heat if heat else F(0))
    return rows


def wanted(row, rule, size, wastes):
    """What 98.33(b) still asks for: a fuel's carbon, its heat, or nothing. None where the kiln's size is not told."""
    name, under, way = row["fuel"], row["of"]["under"], row["way"]
    if way == "measured carbon":
        return "nothing"
    if size is None:
        return None
    if (size <= rule.large or under.startswith("Biomass") or name == "Municipal Solid Waste"
            or 100 * row["part"] < rule.small or name == "Tires" and 100 * wastes <= rule.tires):
        return "nothing"
    if name == "Natural gas" or name.startswith("Distillate"):
        return "its measured heat" if way == "the rule's heat" else "nothing"
    return "its measured carbon"


def kiln(given, rule):
    tons, clinker = stone(given["clinker"], rule)
    left, dust = stone(given["dust_not_returned"], rule)
    raw = [(F(row["dry_short_tons"]), share(row, "organic_carbon_pct"), row["name"]) for row in given["raw_materials"]]
    organic = sum((many * (rule.organic / 100 if carbon is None else carbon) for many, carbon, _ in raw),
                  F(0)) * rule.gas * rule.metric
    size, measured = given.get("rated_mmbtu_per_hour"), given.get("measured_co2_t")
    fuels = None if given.get("fuels") is None else burned(
        given["fuels"], rule, None if size is None else F(size), measured is not None)
    total = {key: None if fuels is None else sum((row[key] for row in fuels), F(0))
             for key in ("heat", "co2", "biogenic", "ch4", "n2o")}
    process = clinker + dust + organic
    found = {"given": given, "tons": tons, "left": left, "t": tons * rule.metric, "clinker": clinker, "dust": dust,
             "organic": organic, "raw": raw, "process": process, "fuels": fuels, **total,
             "measured": None if measured is None else F(measured)}
    found["whole"] = None if fuels is None else process + total["co2"]
    counted = found["whole"] if measured is None else found["measured"]
    found["counts"] = None if counted is None else counted - (total["biogenic"] or 0)
    return found


def told(of, rule):
    given, whole, measured = of["given"], of["whole"], of["measured"]
    apart = None if whole is None or measured is None else measured - whole
    fuels = None if of["fuels"] is None else [
        {"fuel": row["fuel"], "way": row["way"], "heat_mmbtu": places(row["heat"]),
         "heat_pct": places(100 * row["part"], 1), "co2_t": places(row["co2"], 1),
         "biogenic_co2_t": places(row["biogenic"], 1), "ch4_t": places(row["ch4"], 2), "n2o_t": places(row["n2o"], 3),
         "still_wanted": row["wanted"]} for row in of["fuels"]]
    return {
        "name": given["name"], "clinker_t": places(of["t"]),
        "clinker_factor": maybe(of["clinker"] / of["t"] if of["t"] else None, 4),
        "clinker_co2_t": places(of["clinker"], 1), "dust_co2_t": places(of["dust"], 1),
        "dust_factors": [places(factor(row, rule), 4) if F(row["short_tons"]) else None
                         for row in given["dust_not_returned"]],
        "organic_co2_t": places(of["organic"], 1), "stone_co2_t": places(of["process"], 1), "fuels": fuels,
        "fuel_co2_t": maybe(None if of["co2"] is None else of["co2"] - of["biogenic"], 1),
        "biogenic_co2_t": maybe(of["biogenic"], 1), "worked_out_co2_t": maybe(whole, 1),
        "measured_co2_t": maybe(measured, 1), "measured_less_worked_out_t": maybe(apart, 1),
        "measured_less_worked_out_pct": maybe(100 * apart / whole if apart is not None and whole else None, 1),
        "heat_mmbtu_per_short_ton": maybe(of["heat"] / of["tons"] if of["heat"] is not None and of["tons"] else None,
                                          2),
    }


def total(kilns, key):
    """The sum over kilns, or None as soon as one of them does not know."""
    found = [of[key] for of in kilns]
    return None if None in found else sum(found, F(0))


def assumed(kilns, rule):
    """What the plant did not measure, what the rule lets it take, and what one point of it changes."""
    rows = []
    for of in kilns:
        for where, key in (("clinker", "clinker"), ("dust", "dust_not_returned")):
            for oxide, name, ratio in (("cao", "CaO", rule.lime), ("mgo", "MgO", rule.magnesia)):
                tons = sum((F(row["short_tons"]) for row in of["given"][key]
                            if row.get(f"uncalcined_{oxide}_pct") is None), F(0))
                if tons:
                    rows.append((of, f"uncalcined {name} in the {where}", F(0), -tons * ratio * rule.metric / 100))
        for many, carbon, name in of["raw"]:
            if carbon is None and many:
                rows.append((of, f"organic carbon in {name}", rule.organic, many * rule.gas * rule.metric / 100))
    return [{"kiln": of["given"]["name"], "what": what, "taken_as_pct": places(taken, 1),
             "one_point_co2_t": places(change, 1)} for of, what, taken, change in rows]


def mean(kilns, key, name):
    """The arithmetic mean over the months or quarters in which there was any."""
    found = [share(row, f"{name}_pct") or F(0) for of in kilns for row in of["given"][key] if F(row["short_tons"])]
    return sum(found, F(0)) / len(found) if found else None


def report(kilns, given, plant, rule):
    """The numbers that 98.86 asks for and that the file can give: (paragraph, what, value)."""
    apart = any(of["measured"] is None for of in kilns)
    of = "98.86(b)" if apart else "98.86(a)"
    clinker, dust = total(kilns, "clinker"), total(kilns, "dust")
    left, cement = total(kilns, "left"), given.get("cement_short_tons")
    # The paragraphs of (b) for kilns whose CO2 is worked out, and of (a) for plants that measure all of it.
    places_of = ((3, 4, 4, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28) if apart else
                 (2, 3, 3, None, None, None, 4, 5, 6, 7, None, None, None, None, 8, None))
    rows = [("cement production, short tons", maybe(None if cement is None else F(cement), 2)),
            ("number of kilns", str(len(kilns))),
            ("number of operating kilns", str(sum(of["tons"] > 0 for of in kilns))),
            ("clinker production, metric tons", places(plant["t"], 2)),
            ("clinker's factor, by tons, t of CO2 a t", maybe(clinker / plant["t"] if plant["t"] else None, 5)),
            ("dust's factor, by tons, t of CO2 a t", maybe(dust / (left * rule.metric) if left else None, 5))]
    for where, key in (("clinker", "clinker"), ("dust not returned", "dust_not_returned")):
        for name, what in zip(OXIDES, ("total CaO", "non-calcined CaO", "total MgO", "non-calcined MgO")):
            rows.append((f"mean {what} in the {where}, weight fraction", maybe(mean(kilns, key, name), 5)))
    rows += [("dust not returned, short tons", places(left, 2)),
             ("raw materials, dry short tons", places(sum((many for one in kilns for many, _, _ in one["raw"]), F(0)),
                                                      2))]
    return [{"paragraph": f"{of}({number})", "what": what, "value": value}
            for number, (what, value) in zip(places_of, rows, strict=True) if number is not None]


def quarter(number, bounds):
    """Where a number lies among EPA's quarters of plants."""
    return LIES[sum(number > F(bound) for bound in bounds)]


def among(plants, per):
    def of(key, number):
        low, middle, high = plants[key]
        return {"lowest_quarter_under": low, "middle": middle, "highest_quarter_over": high,
                "yours": places(number, 3), "yours_is": quarter(number, plants[key])}
    return {"year": plants["year"], "per_t_clinker": of("clinker", per[0]) if per[0] is not None else None,
            "per_t_cement": of("cement", per[1]) if per[1] is not None else None}


def answer(given, table):
    """What `fconc kiln carbon` says about a file, without the fields that name the file and the sources."""
    rule = Rule(table)
    kilns = [kiln(one, rule) for one in given["kilns"]]
    plant = {key: total(kilns, key) for key in ("t", "process", "co2", "biogenic", "ch4", "n2o", "counts")}
    cement = None if given.get("cement_short_tons") is None else F(given["cement_short_tons"]) * rule.metric
    per = [None if plant["counts"] is None or not tons else plant["counts"] / tons for tons in (plant["t"], cement)]
    fossil = None if plant["co2"] is None else plant["co2"] - plant["biogenic"]
    return {
        "year": given["year"],
        "plant": {
            "clinker_t": places(plant["t"]), "cement_t": maybe(cement), "co2_t": maybe(plant["counts"], 1),
            "measured_kilns": str(sum(of["measured"] is not None for of in kilns)),
            "stone_co2_t": places(plant["process"], 1), "fuel_co2_t": maybe(fossil, 1),
            "biogenic_co2_t": maybe(plant["biogenic"], 1), "ch4_t": maybe(plant["ch4"], 2),
            "n2o_t": maybe(plant["n2o"], 3),
            "stone_pct": maybe(100 * plant["process"] / plant["counts"] if plant["counts"] else None, 1),
            "co2_per_t_clinker": maybe(per[0], 3), "co2_per_t_cement": maybe(per[1], 3),
            "clinker_pct_of_cement": maybe(100 * plant["t"] / cement if cement else None, 1),
            "one_point_less_clinker_t": maybe(cement / 100 * per[0] if cement and per[0] is not None else None, 1),
        },
        "among_plants": among(table["plants"], per),
        "kilns": [told(of, rule) for of in kilns],
        "assumed": assumed(kilns, rule),
        "report": report(kilns, given, plant, rule),
    }


def by_factor(clinker_t, kg_per_t):
    """Process CO2 in t of so much clinker by a given factor."""
    return F(clinker_t) * F(kg_per_t) / 1000


if __name__ == "__main__":  # kiln_carbon.py FILE
    print(json.dumps(answer(json.loads(Path(sys.argv[1]).read_text()), json.loads(TABLE.read_text())),
                     ensure_ascii=False))
