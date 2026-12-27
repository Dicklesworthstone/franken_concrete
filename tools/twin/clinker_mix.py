#!/usr/bin/env python3
"""The cheapest raw mix for a wanted clinker, as known answers for `fconc rawmix clinker` (plan §44.46).

    python3 -I tools/twin/clinker_mix.py --check | --write

A kiln wants its clinker's lime saturation and ratios inside windows, not its feed's: the fuels' ash joins the feed on
the way. By the rule of `clinker_table.py` a tonne of clinker is ash, as much as the fuels leave, and `room`, which the
feed's five oxides fill. So a dry tonne of a lot with `five` percent of these oxides becomes five/room tonnes of
clinker and brings its own part of the ash with it. Counted that way each lot has a fixed analysis "as clinker":

    oxide of a lot as clinker = its own oxide + the ash's oxide x five / room

and every window and limit is a straight line in the tonnes drawn. The cheapest draw is then a linear program, worked
out here on fractions by the simplex of `tools/recomp/wide_lp.py`, which proves each answer by its multipliers.

One recipe must do for every assay in `members`. It makes at least a tonne of clinker by each of them.

What a limit costs is found by asking again with that limit loosened by a step; so is what it would take, where there
is no mix, for each limit alone to give way until there is one.

The program rounds the analyses as clinker to thousandths of a percent before it searches, so that its exact numbers
stay short; `mix` does the same. `exact=True` leaves them as they are, to see what the rounding costs.
"""

import argparse
from fractions import Fraction
import importlib.util
import json
from pathlib import Path
import random
import sys

ROOT = Path(__file__).resolve().parents[2]
EXAMPLE, ANSWERS = ROOT / "fixtures/rawmix/clinker.json", ROOT / "fixtures/rawmix/clinker_answers.json"


def module(path):
    spec = importlib.util.spec_from_file_location(path.stem, path)
    found = importlib.util.module_from_spec(spec)
    sys.modules[path.stem] = found
    spec.loader.exec_module(found)
    return found


ct = module(ROOT / "tools/twin/clinker_table.py")
lp = module(ROOT / "tools/recomp/wide_lp.py")
MODULI = ("lsf", "sm", "am")
# One step of a limit. A stock's is a hundredth of the clinker's tonnes.
STEP = {"lsf": "1", "sm": "0.1", "am": "0.1", "clinker_mgo_pct": "0.1", "clinker_na2oeq_pct": "0.01",
        "feed_so3_pct": "0.01", "feed_cl_pct": "0.001"}
MOST_STEPS = 64
# Every ratio needs something to divide by, so a clinker has at least this much iron oxide.
IRON_PCT = Fraction(1, 10)
IRON = "clinker.fe2o3.least_0.1_pct"


def burnt(asked, table, fire):
    """What the fuels leave in the clinker in percent, by oxide, and the room for the feed."""
    fuels = [ct.fuel(table, row) for row in fire["fuels"]]
    heat = ct.units(asked["heat_gj_per_t"])
    ash = dict(zip(ct.OXIDES, (Fraction(v, ct.NANO) for v in ct.left_behind(heat, fuels))))
    if "clinker_na2oeq_pct" in asked.get("limits", {}):
        ash.update(zip(ct.ALKALIS, (Fraction(v, ct.NANO) for v in ct.left_behind(heat, fuels, "salts"))))
    return ash, Fraction(asked.get("major_pct", table["major_pct"])) - sum(ash[name] for name in ct.OXIDES)


def program(asked, ash, room, exact=False):
    """Prices, rows (coefficients, limit) and the name of each row's limit."""
    lots, limits = asked["lots"], asked.get("limits", {})
    made = Fraction(asked["clinker_t"])
    round_off = (lambda v: v) if exact else (lambda v: Fraction(ct.half_up(v * 1000), 1000))
    rows, names = [], []

    def add(name, a, limit=Fraction(0)):
        rows.append((a, limit))
        names.append(name)

    for i, lot in enumerate(lots):
        add(f"lots.{lot['id']}.available_dry_t", [Fraction(int(i == j)) for j in range(len(lots))],
            Fraction(lot["available_dry_t"]) / made)
    for member in asked["members"]:
        of = {a["lot"]: a for a in member["assays"]}
        found = [{k: Fraction(v) for k, v in of[lot["id"]].items() if k != "lot"} for lot in lots]
        five = [sum(a[name] for name in ct.OXIDES) for a in found]
        as_clinker = lambda name, less=0: [round_off(a[name] + (ash[name] - less) * s / room)  # noqa: E731
                                           for a, s in zip(found, five)]
        c, s, a, f = (as_clinker(name) for name in ct.OXIDES[:4])
        bound = [Fraction(28, 10) * x + Fraction(118, 100) * y + Fraction(65, 100) * z for x, y, z in zip(s, a, f)]
        add("clinker_t", [-round_off(v) for v in five], -round_off(room))
        add(IRON, [-v for v in as_clinker("fe2o3", IRON_PCT)])
        for name, above, below in (("lsf", [100 * v for v in c], bound), ("sm", s, [x + y for x, y in zip(a, f)]), ("am", a, f)):
            low, high = (Fraction(asked["windows"][name][end]) for end in ("low", "high"))
            add(f"windows.{name}.low", [low * d - n for n, d in zip(above, below)])
            add(f"windows.{name}.high", [n - high * d for n, d in zip(above, below)])
        if "clinker_mgo_pct" in limits:
            add("limits.clinker_mgo_pct", as_clinker("mgo", Fraction(limits["clinker_mgo_pct"])))
        if "clinker_na2oeq_pct" in limits:
            gone = ct.equivalent([ash[name] for name in ct.ALKALIS]) - Fraction(limits["clinker_na2oeq_pct"])
            add("limits.clinker_na2oeq_pct", [round_off(ct.equivalent([v[name] for name in ct.ALKALIS]) + gone * s / room)
                                              for v, s in zip(found, five)])
        for name in ("so3", "cl"):
            if f"feed_{name}_pct" in limits:
                add(f"limits.feed_{name}_pct", [v[name] - Fraction(limits[f"feed_{name}_pct"]) for v in found])
    return [Fraction(lot["usd_per_dry_t"]) for lot in lots], rows, names


def loosened(asked, name, steps):
    """The question with that limit loosened by so many steps, and the limit's new value."""
    asked = json.loads(json.dumps(asked))
    first, _, rest = name.partition(".")
    if first == "lots":
        lot = next(lot for lot in asked["lots"] if name == f"lots.{lot['id']}.available_dry_t")
        new = Fraction(lot["available_dry_t"]) + steps * Fraction(asked["clinker_t"]) / 100
        lot["available_dry_t"] = f"{new.numerator}/{new.denominator}"
        return asked, ct.rounded(new, 1)
    if first == "windows":
        ratio, end = rest.split(".")
        of, key, sign, places = asked["windows"][ratio], end, 1 if end == "high" else -1, 1 if ratio == "lsf" else 2
        step = STEP[ratio]
    else:
        of, key, sign, places, step = asked["limits"], rest, 1, 3, STEP[rest]
    new = max(Fraction(0), Fraction(of[key]) + sign * steps * Fraction(step))
    of[key] = f"{new.numerator}/{new.denominator}"
    return asked, ct.rounded(new, places)


def cheapest(asked, table, fire, exact=False):
    """Kind, tonnes of each lot for a tonne of clinker, what they cost, and the limits in the proof."""
    cost, rows, names = program(asked, *burnt(asked, table, fire), exact)
    kind, point, weights = lp.solve(cost, rows)
    assert lp.proved(cost, rows, kind, point, weights), fire["id"]
    held = [name for name in dict.fromkeys(n for n, w in zip(names, weights) if w > 0) if name != "clinker_t"]
    if kind == "Infeasible":
        return None, None, held
    return point, sum(c * x for c, x in zip(cost, point)), held


def enough(asked, table, fire, name):
    """The new value of that limit at which it alone, by the fewest steps, lets a mix through; None if none does."""
    if name == IRON:
        return None
    works = lambda steps: cheapest(loosened(asked, name, steps)[0], table, fire)[0] is not None  # noqa: E731
    found = next((steps for steps in range(1, MOST_STEPS + 1) if works(steps)), None)
    return found and loosened(asked, name, found)[1]


def mix(asked, table, fire, exact=False):
    """What a tonne of clinker costs with these fuels, the tonnes of each lot for it, and the answer."""
    point, usd, held = cheapest(asked, table, fire, exact)
    alone = [cheapest({**asked, "members": [member]}, table, fire, exact)[1] for member in asked["members"]]
    alone = [cost and ct.rounded(cost, 3) for cost in alone]
    if point is None:
        return None, None, {"id": fire["id"], "feasible": False,
                            "conflict": [{"limit": name, "enough_alone": enough(asked, table, fire, name)} for name in held],
                            "members": [{"id": m["id"], "alone_usd_per_t": cost} for m, cost in zip(asked["members"], alone)]}
    total = sum(point)
    recipe = [{"lot": lot["id"], "dry_kg_per_t": ct.rounded(1000 * x, 1), "feed_share_pct": ct.rounded(100 * x / total, 2),
               "dry_t": ct.rounded(x * Fraction(asked["clinker_t"]), 1)} for lot, x in zip(asked["lots"], point)]
    seen = []
    fuels = [ct.fuel(table, row) for row in fire["fuels"]]
    heat, major = ct.units(asked["heat_gj_per_t"]), ct.units(asked.get("major_pct", table["major_pct"]))
    # Draws in billionths of a tonne and analyses in ten-thousandths, as whole numbers.
    whole = [ct.half_up(x * ct.NANO) for x in point]
    for member, own in zip(asked["members"], alone):
        found = {a["lot"]: a for a in member["assays"]}
        found = [found[lot["id"]] for lot in asked["lots"]]
        blend = lambda name: sum(x * ct.units(a[name]) for x, a in zip(whole, found))  # noqa: E731
        meal = [blend(name) for name in ct.OXIDES]
        told = all(name in a for a in found for name in ct.ALKALIS) and all(f["salts"] is not None for f in fuels)
        said = ct.fire(meal, heat, major, fuels, None, [blend(name) for name in ct.ALKALIS] if told else None)[1]
        feed = {f"{name}_pct": ct.rounded(Fraction(blend(name), sum(whole) * ct.UNIT), 3) if all(name in a for a in found) else None
                for name in ("so3", "cl")}
        seen.append({"id": member["id"], "alone_usd_per_t": own, "feed": {**ct.moduli(meal), **feed},
                     **{name: said[name] for name in ("clinker", *MODULI, "phases", "alkalis")}})
    worth = []
    for name in held:
        if name == IRON:
            continue
        more, new = loosened(asked, name, 1)
        worth.append({"limit": name, "loosened_to": new,
                      "saves_usd_per_t": ct.rounded(usd - cheapest(more, table, fire, exact)[1], 3)})
    return usd, point, {
        "id": fire["id"], "feasible": True, "ash_kg_per_t": ct.fire([1] * 5, heat, major, fuels)[1]["ash_kg_per_t"],
        "usd_per_t": ct.rounded(usd, 3), "usd": ct.rounded(usd * Fraction(asked["clinker_t"]), 0),
        "feed_kg_per_t": ct.rounded(1000 * total, 1), "recipe": recipe, "members": seen, "worth": worth,
        "assays_rounded_to_pct": "0.001"}


def answer(asked, table, exact=False):
    return [mix(asked, table, fire, exact)[2] for fire in asked["fires"]]


def questions():
    """The example, others that reach what it does not, and random ones."""
    example = json.loads(EXAMPLE.read_text(encoding="utf-8"))
    changed = lambda **more: {**json.loads(json.dumps(example)), **more}  # noqa: E731
    one = changed(members=example["members"][:1], fires=example["fires"][:2], clinker_t="250.5", major_pct="97.05")
    for lot, stock in zip(one["lots"], ("90", "300", "150.25", "20", "30")):
        lot["available_dry_t"] = stock
    tight = changed(members=example["members"][:1],
                    limits={"clinker_mgo_pct": "3.3", "clinker_na2oeq_pct": "0.37", "feed_so3_pct": "0.205"})
    # A limit on MgO that gas can keep and coal cannot.
    some = changed(limits={"clinker_mgo_pct": "3.4"})
    # Chloride, no limit on alkalis, and a fuel whose ash nobody asked about its alkalis.
    salty = changed(members=changed()["members"][1:2], limits={"feed_cl_pct": "0.013"}, fires=example["fires"][:1])
    for assay, cl in zip(salty["members"][0]["assays"], ("0.02", "0.01", "0.015", "0.04", "0.005")):
        assay["cl"] = cl
    salty["fires"].append({"id": "plastic", "fuels": [
        {"id": "plastic", "heat_share_pct": "30", "gj_per_t": "28.5", "ash_pct": "12",
         "ash": {"cao": "28", "sio2": "31", "al2o3": "19", "fe2o3": "3", "mgo": "2.5"}},
        {"id": "coal", "coal": "PA-BIT", "heat_share_pct": "70"}]})
    # No lot has iron, and gas brings none.
    pale = changed(members=changed()["members"][:1], fires=example["fires"][-1:])
    for assay in pale["members"][0]["assays"]:
        assay["fe2o3"] = "0"
    return [example, one, tight, some, salty, pale, *drawn(example, 12)]


def drawn(example, count, seed=46):
    """Random questions: 3 to 8 lots of stone, clay, sand and iron ore, 1 to 3 samples of each, and one of the example's fires."""
    rng = random.Random(seed)
    kinds = (((44, 54), (1, 12), (0.3, 3), (0.1, 1.5), (0.3, 3.5)), ((1, 9), (48, 66), (14, 24), (4, 9), (0.8, 3)),
             ((0.2, 2), (88, 96), (0.5, 4), (0.3, 2), (0.1, 0.4)), ((0.5, 5), (4, 15), (1, 5), (60, 78), (0.3, 2)))
    found = []
    while len(found) < count:
        lots = [(f"lot {n + 1}", kinds[min(n, 3) if n < 4 else rng.randrange(4)]) for n in range(rng.randint(3, 8))]
        middle = {name: [rng.uniform(*span) for span in kind] for name, kind in lots}
        members = [{"id": f"sample {m + 1}", "support": "made up", "assays": [
            {"lot": name, **{oxide: f"{v * rng.uniform(0.97, 1.03):.2f}" for oxide, v in zip(ct.OXIDES, middle[name])}}
            for name, _ in lots]} for m in range(rng.randint(1, 3))]
        asked = {**example, "members": members, "limits": {"clinker_mgo_pct": f"{rng.uniform(2, 6):.1f}"},
                 "fires": [rng.choice(example["fires"])], "heat_gj_per_t": f"{rng.uniform(3, 6):.2f}",
                 "windows": {"lsf": {"low": f"{rng.uniform(84, 92):.1f}", "high": "99"},
                             "sm": {"low": f"{rng.uniform(1.7, 2.3):.2f}", "high": "3.3"},
                             "am": {"low": f"{rng.uniform(0.8, 1.4):.2f}", "high": "2.8"}},
                 "lots": [{"id": name, "available_dry_t": str(rng.randint(9, 60) * 1000), "loi_ref": "made up",
                           "usd_per_dry_t": f"{rng.uniform(3, 30):.2f}", "custody": "made up"} for name, _ in lots]}
        found.append(asked)
    return found


def build():
    table = json.loads(ct.TABLE.read_text(encoding="utf-8"))
    found = [{"question": q, "fires": answer(q, table)} for q in questions()]
    return ("[\n" + ",\n".join(json.dumps(a, ensure_ascii=False) for a in found) + "\n]\n").encode()


def main():
    parser = argparse.ArgumentParser(allow_abbrev=False)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    if args.check + args.write != 1:
        parser.error("either --check or --write")
    data = build()
    if args.write:
        ANSWERS.write_bytes(data)
    elif not ANSWERS.exists() or ANSWERS.read_bytes() != data:
        print(f"{ANSWERS} does not follow from this program; see --write", file=sys.stderr)
        return 3
    print(f"{ANSWERS.relative_to(ROOT)}: good")
    return 0


if __name__ == "__main__":
    sys.exit(main())
