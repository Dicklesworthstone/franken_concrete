#!/usr/bin/env python3
"""Build archive/twin/kiln_line.json: the heat that a whole kiln line takes, part by part (plan §44.47).

    python3 -I tools/twin/kiln_line.py --check | --write

A kiln line with a calciner is worked out from the clinker back to the raw meal. Every part takes what the next one
gives, until nothing changes any more:

- The burners' fuel and the oxygen left in the gas give the air. Fuel is carbon, hydrogen, sulfur, oxygen, nitrogen,
  water and ash; it burns completely, and its ash goes into the clinker.
- The meal's lime and magnesia come as carbonates. What the loss on ignition has beyond their gas is water bound in
  the clay. The clinker's phases are Bogue's, with exact molar masses.
- In a preheater stage gas and meal mix and leave at one temperature. The cyclone catches the given part of the meal,
  and the rest flies up to the stage above.
- The calciner's fuel brings its gas and meal to the given temperature with the given part of the stone calcined. The
  kiln's fuel makes clinker of the rest.
- In the cooler the clinker moves along as a bed, 10 layers high and 120 columns long, and the air blows up through it.
  In each layer the air comes the same part of the way to the clinker's temperature. That part is the cooler's only
  number, and it is set so that the clinker leaves as cold as it was measured. The first air goes to the burners and
  the rest leaves.

Fuel is the answer, never an input. Heat contents come from `archive/twin/kiln_line/enthalpy.json`. Between two of its
temperatures they are read off a straight line, and beyond the last one with the last heat capacity. The clinker's
liquid holds `MELT` more, which grows from 1200 to 1450 C. By the tables the solid phases of the four lines' clinkers
hold 1,434 to 1,447 kJ/kg at 1450 C. By the formula with which the audit of ELIZABETH counts clinker, 0.186 + 0.000054 T
kcal/kg C (its table 5), it holds 1,585. The 1.08 kJ/kg K of the audit of MUGHER at 1350 C comes to the same within 40.
The coolers of the two CEMCAP balances would need a clinker of some 1,850, for which nothing speaks; 330 kJ/kg in place
of 145 would raise the fuel by 1 to 2 percent.

`archive/twin/kiln_line/lines.json` has four lines that others measured or worked out, with every setting and where it
came from. `checks` sets the program's fuel and temperatures beside theirs, and the effect of a stage more or less
beside the European reference document. No number was fitted to them, but for the cooler's and those that `set` names.

All sums are in whole numbers, so that the program and this file give the same answers: billionths of a kilogram,
millionths of a kelvin and millijoules, for one kilogram of clinker. Heat is counted from the elements at 298.15 K.
"""

import argparse
from fractions import Fraction
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
HOME = ROOT / "archive/twin/kiln_line"
TABLE = ROOT / "archive/twin/kiln_line.json"
EXAMPLE = ROOT / "fixtures/kiln/line.json"
ANSWERS = ROOT / "fixtures/twin/kiln_line_answers.json"

KG, K = 10**9, 10**6
T0 = 298_150_000
ZERO_C = 273_150_000
NAMES = ("N2", "O2", "CO2", "H2O", "SO2", "CaCO3", "MgCO3", "CaO", "MgO", "SiO2", "Al2O3", "Fe2O3", "C2S", "C3S", "C3A",
         "C4AF")
N2, O2, CO2, H2O, SO2, CACO3, MGCO3, CAO, MGO, SIO2, AL2O3, FE2O3, C2S, C3S, C3A, C4AF = range(16)
FIVE = (CAO, SIO2, AL2O3, FE2O3, MGO)
OXIDES = ("cao", "sio2", "al2o3", "fe2o3", "mgo")
LAYERS, SLICES, ROUNDS = 10, 120, 400
MELT = 145_000_000
MELTS = (1200 * K + ZERO_C, 1450 * K + ZERO_C)
FIRST_GAIN = 200_000_000
SETTINGS = ("cyclones_pct", "false_air_kg", "meal", "meal_water_pct", "meal_c", "air_c", "kiln_fuel", "calciner_fuel",
            "calcined_pct", "calciner_c", "kiln_gas_c", "burning_c", "clinker_out_c", "kiln_o2_pct", "calciner_o2_pct",
            "kiln_primary_air_kg", "calciner_primary_air_kg", "cooling_air_kg", "losses_mj", "free_lime_pct",
            "kiln_dust_kg")
LOSSES = ("tower", "calciner", "kiln", "duct", "cooler")
ELEMENTS = ("c", "h", "s", "n", "o", "water", "ash")


class NoLine(Exception):
    """The settings describe no line that could run."""


def div(n, d):
    """n/d to the nearest whole number, halves away from zero."""
    q = (2 * abs(n) + d) // (2 * d)
    return q if n >= 0 else -q


def decimal(n, d, places):
    """n/d with so many decimals."""
    value = div(n * 10**places, d)
    whole, part = divmod(abs(value), 10**places)
    return ("-" if value < 0 else "") + str(whole) + (f".{part:0{places}d}" if places else "")


def part(text):
    """A given number in ten-thousandths."""
    v = Fraction(text) * 10_000
    return div(v.numerator, v.denominator)


# --- what each substance holds -----------------------------------------------------------------------------------------


def enthalpies():
    """The table that the program has: molar masses, and mJ/kg at each temperature, counted from the elements."""
    given = json.loads((HOME / "enthalpy.json").read_text(encoding="utf-8"))
    grid = [Fraction("298.15"), *map(Fraction, given["temperatures_k"])]
    found = {}
    for row in given["substances"]:
        mass, start = Fraction(row["g_per_mol"]), Fraction(row["formation_kj_per_mol"]) * 1000
        held = [start]
        for before, at, printed in zip(grid, grid[1:], row["printed_j_per_mol_k"]):
            # Beyond the last printed temperature the last heat capacity goes on.
            held.append(held[-1] + Fraction(row["last_heat_capacity"]) * (at - before) if printed is None
                        else start + Fraction(printed) * at)
        found[row["id"]] = (mass, held)
    for row in given["fitted"]["substances"]:
        c0, c1, c2 = Fraction(row["c0"]), Fraction(row["c1"]) / 1000, Fraction(row["c2"]) * 10**5
        rise = lambda t: c0 * (t - grid[0]) + c1 / 2 * (t**2 - grid[0]**2) + c2 * (1 / t - 1 / grid[0])  # noqa: B023,E731
        found[row["id"]] = (Fraction(row["g_per_mol"]), [Fraction(row["formation_j_per_mol"]) + rise(t) for t in grid])
    whole = lambda v: div(v.numerator, v.denominator)  # noqa: E731
    water = Fraction(given["bulletin"]["water_formation_kj_per_mol"]) * 1000
    # Clay's water is what kaolinite has beyond its oxides. The meal is counted in oxides.
    clay = (Fraction(given["bulletin"]["kaolinite_formation_kj_per_mol"]) * 1000 - found["Al2O3"][1][0]
            - 2 * found["SiO2"][1][0]) / 2
    return {
        "grid": [int(t * K) for t in grid],
        "mg_per_mol": [int(found[n][0] * 1000) for n in NAMES],
        "mj_per_kg": [[whole(v / found[n][0] * 10**6) for v in found[n][1]] for n in NAMES],
        "water_mj_per_kg": whole(water / found["H2O"][0] * 10**6),
        "clay_water_mj_per_kg": whole(clay / found["H2O"][0] * 10**6),
    }


def stretch(t, x):
    """In which stretch of the table's temperatures t lies."""
    i = 0
    while i < len(t.grid) - 2 and x >= t.grid[i + 1]:
        i += 1
    return i


class Heats:
    def __init__(self, table):
        self.grid, self.mol, self.rows = table["grid"], table["mg_per_mol"], table["mj_per_kg"]
        self.water, self.clay = table["water_mj_per_kg"], table["clay_water_mj_per_kg"]

    def of(self, flow, at):
        """What a flow holds."""
        i = stretch(self, at)
        wide, x = self.grid[i + 1] - self.grid[i], at - self.grid[i]
        return div(sum(kg * (row[i] * wide + (row[i + 1] - row[i]) * x) for kg, row in zip(flow, self.rows)), wide * KG)

    def temperature(self, flow, mj):
        """The temperature at which a flow holds so much."""
        want = mj * KG
        held = lambda i: sum(kg * row[i] for kg, row in zip(flow, self.rows))  # noqa: E731
        i, low, high = 0, held(0), held(1)
        while i < len(self.grid) - 2 and high <= want:
            i += 1
            low, high = high, held(i + 1)
        return self.grid[i] + div((want - low) * (self.grid[i + 1] - self.grid[i]), high - low)

    def curve(self, flow, melt):
        """(temperature, heat) of a flow at the table's temperatures, and where its liquid begins and ends."""
        ends = MELTS if melt else ()
        rise = lambda t: div(melt * (min(max(t, MELTS[0]), MELTS[1]) - MELTS[0]), MELTS[1] - MELTS[0])  # noqa: E731
        return [(t, self.of(flow, t) + rise(t)) for t in sorted({*self.grid, *ends})]


def between(rows, x, key):
    """Reads one column of a curve at a value of the other."""
    i = 0
    while i < len(rows) - 2 and x >= rows[i + 1][key]:
        i += 1
    a, b = rows[i], rows[i + 1]
    return a[1 - key] + div((x - a[key]) * (b[1 - key] - a[1 - key]), b[key] - a[key])


# --- flows ------------------------------------------------------------------------------------------------------------


def add(*flows):
    return [sum(v) for v in zip(*flows)]


def times(flow, n, d):
    return [div(v * n, d) for v in flow]


def only(kind, kg):
    out = [0] * 16
    out[kind] = kg
    return out


def air(kg):
    """Air with 1% of moisture. Its argon counts as nitrogen."""
    dry = div(kg * 99, 100)
    oxygen = div(dry * 2314, 10_000)
    return add(only(N2, dry - oxygen), only(O2, oxygen), only(H2O, kg - dry))


def spent(kg, oxygen):
    out = air(kg)
    out[O2] -= oxygen
    return out


def burn(h, fuel, kg):
    """A fuel's gas, its ash, the oxygen that it takes and its net heat."""
    of = lambda name, n, d: div(kg * fuel[name] * n, 10**6 * d)  # noqa: E731
    gas = [0] * 16
    gas[CO2] = of("c", h.mol[CO2], 12_011)
    gas[H2O] = of("h", h.mol[H2O], 2_016) + of("water", 1, 1)
    gas[SO2] = of("s", h.mol[SO2], 32_060)
    gas[N2] = of("n", 1, 1)
    oxygen = of("c", h.mol[O2], 12_011) + of("h", h.mol[O2], 4_032) + of("s", h.mol[O2], 32_060) - of("o", 1, 1)
    ash = [0] * 16
    for kind, share in zip(FIVE, fuel["ash_oxides"]):
        ash[kind] = div(kg * fuel["ash"] * share, 10**12)
    return gas, ash, oxygen, div(fuel["heat"] * kg, KG)


def dry(h, flow):
    """The dry gas without its oxygen, and the oxygen, in billionths of a mole."""
    return sum(div(flow[k] * 10**6, h.mol[k]) for k in (N2, CO2, SO2)), div(flow[O2] * 10**6, h.mol[O2])


def air_for(h, gas, oxygen, percent):
    """The air with which the gas keeps so much oxygen, dry and in millionths, once `oxygen` is burnt."""
    rest, has = dry(h, gas)
    left = 10**6 - percent
    lacks = percent * rest - left * has + div(left * oxygen * 10**6, h.mol[O2])
    gives = div(left * 99 * 2314 * 10**6, h.mol[O2]) - div(percent * 99 * 7686 * 10**6, h.mol[N2])
    if gives <= 0:
        raise NoLine("a gas can't keep that much oxygen")
    return div(lacks * 10**6, gives)


def calcine(h, meal, share):
    """The meal with so much of its limestone, in millionths, and all of its magnesite turned into oxides, and the gas."""
    out = meal[:]
    lime, magnesite = div(meal[CACO3] * share, 10**6), meal[MGCO3]
    out[CACO3] -= lime
    out[MGCO3] = 0
    out[CAO] += div(lime * h.mol[CAO], h.mol[CACO3])
    out[MGO] += div(magnesite * h.mol[MGO], h.mol[MGCO3])
    return out, div(lime * h.mol[CO2], h.mol[CACO3]) + div(magnesite * h.mol[CO2], h.mol[MGCO3])


def five(flow):
    return sum(flow[k] for k in FIVE)


def phases(h, oxides, free):
    """Bogue's phases."""
    moles = lambda k, kg: div(kg * 10**6, h.mol[k])  # noqa: E731
    lime = moles(CAO, oxides[CAO] - free)
    ferrite = moles(FE2O3, oxides[FE2O3])
    aluminate = moles(AL2O3, oxides[AL2O3]) - ferrite
    silica = moles(SIO2, oxides[SIO2])
    alite = lime - 4 * ferrite - 3 * aluminate - 2 * silica
    belite = silica - alite
    if min(aluminate, alite, belite) < 0:
        raise NoLine("Bogue's rule finds no alite, belite or aluminate in this clinker; look at the meal's oxides")
    out = [0] * 16
    for k, n in ((C4AF, ferrite), (C3A, aluminate), (C3S, alite), (C2S, belite)):
        out[k] = div(n * h.mol[k], 10**6)
    out[CAO], out[MGO] = free, oxides[MGO]
    return out


# --- the line ---------------------------------------------------------------------------------------------------------


def tower(caught):
    """What goes down from each stage and up out of it, and the feed, for one part that enters the kiln; in 1e-12.

    Each is a pair: meal that the calciner has not seen, and meal that it has."""
    n, unit = len(caught), 10**12
    down, up = [[0, 0] for _ in range(n)], [[0, 0] for _ in range(n)]
    for _ in range(ROUNDS):
        for i in range(n - 1):
            for k in (0, 1):
                comes = (down[i - 1][k] if i else unit * (1 - k)) + up[i + 1][k]
                down[i][k] = div(comes * caught[i], 10**6)
                up[i][k] = comes - down[i][k]
        comes = down[n - 2][0] + down[n - 2][1]
        down[n - 1][1] = div(comes * caught[n - 1], 10**6)
        up[n - 1][1] = comes - down[n - 1][1]
    kiln = down[n - 1][1]
    scale = lambda flows: [[div(v * unit, kiln) for v in pair] for pair in flows]  # noqa: E731
    return scale(down), scale(up), div(unit * unit, kiln)


def cooler(h, p, clinker, taken, gain):
    """The bed on the grate. The first `taken` of the air goes to the burners."""
    bed, wind = h.curve(clinker, MELT), h.curve(air(KG), 0)
    amb, blown = p["air_c"], p["cooling_air_kg"]
    held = [between(bed, p["burning_c"], 0) - p["cooler_loss"]] * LAYERS
    hot = [between(bed, held[0], 1)] * LAYERS
    cold = between(wind, amb, 0)
    to_burners = away = 0
    for column in range(SLICES):
        warm, has = amb, cold
        for z in range(LAYERS):
            warm += div((hot[z] - warm) * gain, KG)
            then = between(wind, warm, 0)
            held[z] -= div(blown * LAYERS * (then - has), SLICES * KG)
            hot[z] = between(bed, held[z], 1)
            has = then
        mine = min(max(taken * SLICES - column * blown, 0), blown)
        to_burners += mine * has
        away += (blown - mine) * has
    left = blown - taken
    to_burners, away = div(to_burners, SLICES * KG), div(away, SLICES * KG)
    out = div(sum(held), LAYERS)
    return {"air_c": between(wind, div(to_burners * KG, taken), 1), "vent": away, "vent_kg": left,
            "vent_c": between(wind, div(away * KG, left), 1), "clinker": out, "clinker_c": between(bed, out, 1)}


def solve(h, p, gain):
    """The steady line. With `gain` None the cooler's number is found from the clinker's temperature behind it."""
    n, unit = len(p["cyclones"]), 10**12
    down, up, fed = tower(p["cyclones"])
    made = unit + up[0][1]                              # what the calciner turns out, with what is lost at the top
    low = max(n - 3, 0)                                 # the stage in which clay gives off its water
    find, gain = gain is None, FIRST_GAIN if gain is None else gain
    amb, tc, tg = p["air_c"], p["calciner_c"], p["kiln_gas_c"]
    kiln_kg, calciner_kg = 45_000_000, 72_000_000
    t = [600 * K + div((tc - 600 * K) * (i + 1), n) for i in range(n)]
    cold = lambda kg: h.of(air(kg), amb)  # noqa: E731
    share = lambda flow, part: times(flow, part, unit)  # noqa: E731
    for _ in range(ROUNDS):
        gas_k, ash_k, oxygen_k, heat_k = burn(h, p["kiln_fuel"], kiln_kg)
        gas_c, ash_c, oxygen_c, heat_c = burn(h, p["calciner_fuel"], calciner_kg)
        kept = times(ash_c, unit, made)
        ash = add(ash_k, kept)
        whole = five(calcine(h, p["meal"], 10**6)[0])
        room = KG - five(ash)
        if room < KG // 2:
            raise NoLine("the fuels' ash leaves no room for the meal in the clinker")
        meal = div(KG * room, whole)                    # dry, for a kilogram of clinker, with the water in its clay
        raw = times(p["meal"], room, whole)
        burnt = calcine(h, raw, 10**6)[0]
        half, stone = calcine(h, raw, p["calcined"])
        half, stone = add(half, kept), div(stone * made, unit)
        late = div(half[CACO3] * h.mol[CO2], h.mol[CACO3])
        clinker = phases(h, add(burnt, ash), p["free_lime"])
        dust = times(clinker, p["kiln_dust"], KG)
        kiln_air = air_for(h, gas_k, oxygen_k, p["kiln_o2"])
        kiln_gas = add(gas_k, only(CO2, late), spent(kiln_air, oxygen_k))
        mixed = add(kiln_gas, gas_c, only(CO2, stone), air(p["false_air"][-1]))
        calciner_air = air_for(h, mixed, oxygen_c, p["calciner_o2"])
        calciner_gas = add(mixed, spent(calciner_air, oxygen_c))
        second, third = kiln_air - p["kiln_primary"], calciner_air - p["calciner_primary"]
        if second <= 0 or third <= 0:
            raise NoLine("the burners take no hot air: there is less oxygen or more primary and false air than they need")
        if second + third >= p["cooling_air_kg"]:
            raise NoLine("the burners take more air than the cooler blows")
        c = cooler(h, p, clinker, second + third, gain)
        third_heat = h.of(air(third), c["air_c"])
        need_k = (between(h.curve(clinker, MELT), p["burning_c"], 0) + h.of(kiln_gas, tg) + h.of(dust, tg) - h.of(dust, tc)
                  + p["kiln_loss"] - h.of(half, tc) - h.of(air(second), c["air_c"]) - cold(p["kiln_primary"])
                  - h.of(gas_k, T0) - h.of(ash_k, T0))
        wet = div(div(meal * p["meal_water"], 10**6) * fed, unit)
        clay = div(div(meal * p["clay_water"], 10**6) * fed, unit)
        gases = [calciner_gas] * n
        for i in range(n - 2, -1, -1):
            gases[i] = add(gases[i + 1], air(p["false_air"][i]))
            gases[i][H2O] += (clay if i == low else 0) + (wet if i == 0 else 0)
        # 75.3 J/(mol K) is the heat capacity of water.
        wet_in = div(wet * (h.water + div((p["meal_c"] - T0) * 75_300, h.mol[H2O])), KG)
        clay_in = div(clay * h.clay, KG)
        before = t[:]
        for _ in range(5):
            for i in range(n - 1):
                comes = (h.of(gases[i + 1], t[i + 1]) + h.of(share(raw, up[i + 1][0]), t[i + 1])
                         + h.of(share(half, up[i + 1][1]), t[i + 1]) + cold(p["false_air"][i]) - div(p["tower_loss"], n - 1))
                if i:
                    comes += h.of(share(raw, down[i - 1][0]), t[i - 1]) + h.of(share(half, down[i - 1][1]), t[i - 1])
                else:
                    comes += h.of(share(raw, fed), p["meal_c"]) + wet_in
                if i == low:
                    comes += clay_in
                t[i] = h.temperature(add(gases[i], share(raw, down[i][0] + up[i][0]), share(half, down[i][1] + up[i][1])), comes)
        t[-1] = tc
        need_c = (h.of(calciner_gas, tc) + h.of(share(half, down[-1][1] + up[-1][1]), tc) + p["calciner_loss"] + h.of(dust, tc)
                  - h.of(share(raw, down[n - 2][0]), t[n - 2]) - h.of(share(half, down[n - 2][1]), t[n - 2]) - h.of(kiln_gas, tg)
                  - h.of(dust, tg) - third_heat + p["duct_loss"] - cold(p["calciner_primary"] + p["false_air"][-1])
                  - h.of(gas_c, T0) - h.of(ash_c, T0))
        next_k = min(max(div(kiln_kg * need_k, heat_k), kiln_kg // 4), 4 * kiln_kg)
        next_c = min(max(div(calciner_kg * need_c, heat_c), calciner_kg // 4), 4 * calciner_kg)
        moved = abs(next_k - kiln_kg) + abs(next_c - calciner_kg)
        drift = max(abs(a - b) for a, b in zip(before, t))
        off = c["clinker_c"] - p["clinker_out_c"] if find else 0
        if moved <= 10 and drift <= 1000 and abs(off) <= 1000:
            break
        if max(kiln_kg, calciner_kg) > KG or min(kiln_kg, calciner_kg) < KG // 10_000:
            raise NoLine("no fuel keeps this line running")
        kiln_kg += div(next_k - kiln_kg, 2)
        calciner_kg += div(next_c - calciner_kg, 2)
        if find:
            gain = min(max(gain + div(gain * min(max(off, -100 * K), 100 * K), 400 * K), KG // 1000), 9 * KG // 10)
    else:
        raise NoLine("no cooler with this air leaves the clinker as cold or as hot as clinker_out_c" if abs(off) > 1000
                     else "the line does not settle")
    if c["air_c"] < amb:
        raise NoLine("the cooler loses more heat than the clinker brings into it")
    if t[0] < 100 * K + ZERO_C:
        raise NoLine("the top stage would be colder than 100 C")
    top = add(share(raw, up[0][0]), share(half, up[0][1]))
    fresh = share(raw, fed)
    air_in = p["cooling_air_kg"] + p["kiln_primary"] + p["calciner_primary"] + sum(p["false_air"])
    above = lambda flow, at: h.of(flow, at) - h.of(flow, T0)  # noqa: E731
    losses = p["tower_loss"] + p["calciner_loss"] + p["kiln_loss"] + p["duct_loss"] + p["cooler_loss"]
    clinker_making = (h.of(clinker, T0) + h.of(top, T0) + h.of(only(CO2, stone + late), T0) + h.of(only(H2O, clay), T0)
                      - clay_in - h.of(fresh, T0) - h.of(add(ash_k, ash_c), T0))
    drying = h.of(only(H2O, wet), T0) - div(wet * h.water, KG)
    goes = [("clinker_making", clinker_making), ("exhaust", above(gases[0], t[0])), ("dust", above(top, t[0])),
            ("meal_water", drying), ("vent", c["vent"] - h.of(air(c["vent_kg"]), T0)),
            ("clinker", c["clinker"] - h.of(clinker, T0)), ("shells", losses)]
    comes = [("fuel", heat_k + heat_c), ("meal_and_air", above(fresh, p["meal_c"]) + wet_in - div(wet * h.water, KG)
                                         + above(air(air_in), amb))]
    return {"gain": gain, "kiln_kg": kiln_kg, "calciner_kg": calciner_kg, "kiln_heat": heat_k, "heat": heat_k + heat_c,
            "t": t, "exhaust": gases[0], "above_100": h.of(gases[0], t[0]) - h.of(gases[0], 100 * K + ZERO_C),
            "stone": stone + late, "fuel_co2": gas_k[CO2] + gas_c[CO2], "second": second, "third": third, "cooler": c,
            "meal": meal, "fed": div(meal * fed, unit), "dust": sum(top), "comes": comes, "goes": goes}


# --- questions and answers --------------------------------------------------------------------------------------------


def fuel(given):
    parts = {name: part(given.get(name, "0")) for name in ELEMENTS}
    return {**parts, "heat": part(given["gj_per_t"]) * 100_000,
            "ash_oxides": [part(given.get("ash_oxides", {}).get(name, "0")) for name in OXIDES]}


def settings(h, s):
    """A line's settings in the units of the sums."""
    kelvin = lambda name: part(s[name]) * 100 + ZERO_C  # noqa: E731
    small = lambda text: part(text) * 100               # kg or MJ for a tonne  # noqa: E731
    given = {name: part(s["meal"][name]) for name in (*OXIDES, "loi")}
    meal = [0] * 16
    meal[CACO3] = div(given["cao"] * 1000 * h.mol[CACO3], h.mol[CAO])
    meal[MGCO3] = div(given["mgo"] * 1000 * h.mol[MGCO3], h.mol[MGO])
    for kind, name in ((SIO2, "sio2"), (AL2O3, "al2o3"), (FE2O3, "fe2o3")):
        meal[kind] = given[name] * 1000
    gas = meal[CACO3] + meal[MGCO3] - (given["cao"] + given["mgo"]) * 1000
    bound = given["loi"] * 1000 - gas
    if bound < -5 * KG // 1000:
        raise NoLine("the meal loses less on ignition than its lime and magnesia would as carbonates")
    p = {"meal": meal, "clay_water": div(max(bound, 0), 1000), "meal_water": part(s["meal_water_pct"]),
         "cyclones": [part(v) for v in s["cyclones_pct"]], "false_air": [small(v) for v in s["false_air_kg"]],
         "kiln_fuel": fuel(s["kiln_fuel"]), "calciner_fuel": fuel(s["calciner_fuel"]), "calcined": part(s["calcined_pct"]),
         "kiln_o2": part(s["kiln_o2_pct"]), "calciner_o2": part(s["calciner_o2_pct"]),
         "kiln_primary": small(s["kiln_primary_air_kg"]), "calciner_primary": small(s["calciner_primary_air_kg"]),
         "cooling_air_kg": small(s["cooling_air_kg"]), "free_lime": part(s["free_lime_pct"]) * 1000,
         "kiln_dust": small(s["kiln_dust_kg"])}
    if len(p["cyclones"]) != len(p["false_air"]):
        raise NoLine("cyclones_pct and false_air_kg need a number for each stage")
    p.update({name: kelvin(name) for name in ("meal_c", "air_c", "calciner_c", "kiln_gas_c", "burning_c", "clinker_out_c")})
    p.update({f"{name}_loss": small(s["losses_mj"][name]) for name in LOSSES})
    return p


def by_elements(f):
    """The net heat that the elements promise, by Mendeleev's rule: 0.339 C + 1.03 H - 0.109 (O - S) - 0.0251 water, in
    GJ per tonne."""
    n = 3390 * f["c"] + 10_300 * f["h"] - 1090 * (f["o"] - f["s"]) - 251 * f["water"]
    return decimal(n, 10**8, 1)


def told(h, s, r, first):
    """An answer's case."""
    celsius = lambda v: decimal(v - ZERO_C, K, 0)  # noqa: E731
    tonne = lambda v, places=0: decimal(v, 10**6, places)  # noqa: E731
    rest, oxygen = dry(h, r["exhaust"])
    moles = rest + oxygen + div(r["exhaust"][H2O] * 10**6, h.mol[H2O])
    c = r["cooler"]
    return {
        "stages": str(len(s["cyclones_pct"])),
        "fuel_gj_per_t": decimal(r["heat"], KG, 3),
        "more_than_the_line_mj": None if first is None else tonne(r["heat"] - first["heat"]),
        "kiln_share_pct": decimal(100 * r["kiln_heat"], r["heat"], 1),
        "kiln_fuel_kg": tonne(r["kiln_kg"], 1),
        "calciner_fuel_kg": tonne(r["calciner_kg"], 1),
        "meal_kg": tonne(r["meal"]),
        "meal_fed_kg": tonne(r["fed"]),
        "stages_c": [celsius(v) for v in r["t"]],
        "exhaust": {"c": celsius(r["t"][0]), "kg": tonne(sum(r["exhaust"])), "nm3": decimal(moles * 22_414, 10**12, 0),
                    "co2_pct_dry": decimal(100 * div(r["exhaust"][CO2] * 10**6, h.mol[CO2]), rest + oxygen, 1),
                    "o2_pct_dry": decimal(100 * oxygen, rest + oxygen, 1), "above_100c_mj": tonne(r["above_100"]),
                    "dust_kg": tonne(r["dust"])},
        "co2_kg": {"stone": tonne(r["stone"]), "fuel": tonne(r["fuel_co2"])},
        "cooler": {"clinker_c": celsius(c["clinker_c"]), "air_c": celsius(c["air_c"]), "kiln_air_kg": tonne(r["second"]),
                   "calciner_air_kg": tonne(r["third"]), "vent_kg": tonne(c["vent_kg"]), "vent_c": celsius(c["vent_c"]),
                   "exchange_pct": decimal(100 * r["gain"], KG, 2)},
        "heat_in_mj": {name: tonne(v, 1) for name, v in r["comes"]},
        "heat_out_mj": {name: tonne(v, 1) for name, v in r["goes"]},
    }


def answer(table, asked):
    """What the program says."""
    h = Heats(table["heats"])
    known = {row["id"]: row["line"] for row in table["lines"]}
    line = {**known.get(asked.get("like"), {}), **asked.get("line", {})}
    first = solve(h, settings(h, line), None)
    cases = [{"id": "the line", **told(h, line, first, None)}]
    for change in asked.get("changes", []):
        changed = {**line, **change["line"]}
        p = settings(h, changed)
        # A change keeps the line's cooler, unless it says how cold the clinker is behind another one.
        again = solve(h, p, None if "clinker_out_c" in change["line"] else first["gain"])
        cases.append({"id": change["id"], **told(h, changed, again, first)})
    both = lambda name: by_elements(fuel(line[name]))  # noqa: E731
    return {"line": line, "heat_by_elements_gj_per_t": {"kiln_fuel": both("kiln_fuel"), "calciner_fuel": both("calciner_fuel")},
            "cases": cases}


# --- the checks -------------------------------------------------------------------------------------------------------


def stage_changes(lines):
    """The Greek line with a stage more or less. A new stage is like the fourth."""
    line = next(row["line"] for row in lines if row["id"] == "CEMCAP-GS")
    caught = line["cyclones_pct"]
    more = {3: [caught[0], caught[3], caught[4]], 4: [caught[0], caught[2], caught[3], caught[4]],
            6: [*caught[:4], caught[3], caught[4]]}
    return [{"id": f"{n} stages", "line": {"cyclones_pct": v, "false_air_kg": ["0"] * n}} for n, v in more.items()]


def off(h, flow, told, measured):
    """How much more a flow holds by the program than at the temperature that was measured, in MJ for a tonne."""
    return decimal(h.of(flow, told) - h.of(flow, int(measured) * K + ZERO_C), 10**6, 0)


def build():
    given = json.loads((HOME / "lines.json").read_text(encoding="utf-8"))
    table = {"credit": given["credit"], "heats": enthalpies(), "lines": given["lines"]}
    h, judged = Heats(table["heats"]), []
    for row in given["lines"]:
        r = solve(h, settings(h, row["line"]), None)
        said = told(h, row["line"], r, None)
        there = row["found"]
        judged.append({
            "id": row["id"], "fuel_gj_per_t": there["fuel_gj_per_t"], "told_gj_per_t": said["fuel_gj_per_t"],
            "error_pct": decimal(100 * (part(said["fuel_gj_per_t"]) - part(there["fuel_gj_per_t"])), part(there["fuel_gj_per_t"]), 1),
            "stages_c": there["stages_c"], "told_stages_c": said["stages_c"], "exhaust_kg": there["exhaust_kg"],
            "told_exhaust_kg": said["exhaust"]["kg"], "kiln_share_pct": there["kiln_share_pct"],
            "told_kiln_share_pct": said["kiln_share_pct"], "vent_c": there["vent_c"], "told_vent_c": said["cooler"]["vent_c"],
            "exhaust_off_mj": off(h, r["exhaust"], r["t"][0], there["stages_c"][0]),
            "vent_off_mj": off(h, air(r["cooler"]["vent_kg"]), r["cooler"]["vent_c"], there["vent_c"]),
            "air_c": there["air_c"], "told_air_c": said["cooler"]["air_c"],
            "note": there["note"]})
    asked = {"like": "CEMCAP-GS", "changes": stage_changes(given["lines"])}
    table["checks"] = {"lines": judged, "stages": [
        {"stages": case["stages"], "told_mj_per_t": case["more_than_the_line_mj"], "bref_mj_per_t": given["bref"]["mj_per_t"][case["stages"]]}
        for case in answer(table, asked)["cases"][1:]], "bref": given["bref"]["source"]}
    return table


def more_questions():
    """Questions that reach what the lines and the example do not."""
    gas = {"c": "74", "h": "24.5", "n": "1.5", "gj_per_t": "49"}
    return [
        {"schema": "fconc.kiln.line.v1", "heat_basis": "Net", "like": "CEMCAP-GS", "changes": [
            {"id": "gas", "line": {"kiln_fuel": gas, "calciner_fuel": gas}},
            {"id": "wet meal", "line": {"meal_water_pct": "6", "meal_c": "10"}},
            {"id": "leaky", "line": {"false_air_kg": ["40", "30", "30", "30", "100"]}},
            {"id": "a hot clinker", "line": {"clinker_out_c": "250"}},
            {"id": "two stages", "line": {"cyclones_pct": ["95", "75"], "false_air_kg": ["0", "0"]}}]},
        {"schema": "fconc.kiln.line.v1", "heat_basis": "Net", "like": "MUGHER", "line": {"calcined_pct": "85", "kiln_o2_pct": "2"}},
    ]


def answers(table):
    asked = [{"schema": "fconc.kiln.line.v1", "heat_basis": "Net", "like": row["id"]} for row in table["lines"]]
    asked += [json.loads(EXAMPLE.read_text(encoding="utf-8")), *more_questions()]
    return "[\n" + ",\n".join(json.dumps({"question": q, "data": answer(table, q)}) for q in asked) + "\n]\n"


def encode(table):
    """One line for each entry of a list, so that a change is easy to see."""
    parts = []
    for key, value in table.items():
        if isinstance(value, list):
            rows = ",\n".join("  " + json.dumps(v, ensure_ascii=False) for v in value)
            parts.append(f' "{key}": [\n{rows}\n ]')
        else:
            parts.append(f' "{key}": ' + json.dumps(value, ensure_ascii=False))
    return "{\n" + ",\n".join(parts) + "\n}\n"


def main():
    parser = argparse.ArgumentParser(allow_abbrev=False)
    for name in ("check", "write"):
        parser.add_argument(f"--{name}", action="store_true")
    args = parser.parse_args()
    if args.check == args.write:
        parser.error("give one of --check and --write")
    table = build()
    stale = 0
    for path, text in ((TABLE, encode(table)), (ANSWERS, answers(table))):
        if args.write:
            path.write_text(text, encoding="utf-8")
        elif not path.is_file() or path.read_text(encoding="utf-8") != text:
            print(f"{path.relative_to(ROOT)} is stale: run tools/twin/kiln_line.py --write", file=sys.stderr)
            stale = 1
    for row in table["checks"]["lines"]:
        print(f"{row['id']}: {row['told_gj_per_t']} GJ/t against {row['fuel_gj_per_t']} ({row['error_pct']}%)")
    return stale


if __name__ == "__main__":
    sys.exit(main())
