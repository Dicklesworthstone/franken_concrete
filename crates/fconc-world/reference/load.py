#!/usr/bin/env python3
"""What happens to the concrete of each load of a day, from the loading bay to discharge: the reference for
`fconc-world`'s `load` module (plan §44.24, BD-110).

    python3 -I load.py show SEED [nearest|rolling] [SETTING...]      one day: a table, one row per load
    python3 -I load.py lines SEED [nearest|rolling] [SETTING...]     every ticket and reading, for tests/loads.rs
    python3 -I load.py digests FIRST COUNT [SETTING...]              one line per day and policy, for tests/loads.rs
    python3 -I load.py test ...                                      any of these, on days whose sites test the slump

Settings: rpm=4 retarder=no air=NONE concrete=NONE (the temperatures in whole °F). `air` also takes the 24 full hours of
the day, from midnight, in thousandths of a °F with commas between, and `-` for an hour without a reading.

Measured and published numbers are below, each with its page. What a source did not test is `Unknown`, with the reason,
and never the nearest thing it did test. `day.py` says when things happen; nothing here changes that.

Whole numbers only: seconds, thousandths of a pound, of a °F, of a drum turn and of a pascal, and slump in micrometres.
"""

import multiprocessing
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import day as world  # noqa: E402
import slump as at_site  # noqa: E402
from slump import MINUTES, SLUMP_MM, TARGET_UM, TOLERANCE_UM, along  # noqa: E402

# The slump on the road and its tolerance are in `slump.py`. ASTM C94/C94M-20 also has: 9.1 cement ± 1%; 9.3 batch water
# ± 1%; 9.2.1 aggregate weighed alone ± 2%.
# NRMCA Member National and Regional LCA Benchmark, V3.0 (Athena, 2019), table B5, p. 74: the Pacific Northwest's
# average 4000 psi concrete, lb per cubic yard. The slump study's concrete was made there; its own mix is not printed.
MIX = (("cement", 500, 10_000), ("fly_ash", 129, 10_000), ("slag_cement", 16, 10_000), ("water", 302, 10_000),
       ("crushed_coarse", 129, 20_000), ("natural_coarse", 1614, 20_000), ("crushed_fine", 75, 20_000),
       ("natural_fine", 1277, 20_000))  # and the tolerance in millionths
WATER = 3
# ACI 306R-88, eq. 3-6, p. 306R-7: in a revolving drum, the drop in an hour is 0.25 (tr - ta), with tr the temperature
# at the job. Cold weather is a daily mean below 40 °F (1.2).
COLD_AIR_F = 40
# FHWA/TX-89+1117-2, fig. 5.21, p. 177: the mean rise of 19 truck loads until 30, 60 and 90 minutes after batching. They
# arrived after 10 to 15 minutes (p. 48), and that first reading was 85.5 ± 4.5 °F (p. 178). The air was above 90 °F.
HOT_AIR_F, HOT_CONCRETE_F = 90, (81, 90)
HOT_RISE = ((15, 0), (30, 1_250), (60, 3_250), (90, 6_000))  # minutes after batching, thousandths of a °F
# NISTIR 6094 (Ferraris and de Larrard, 1998), eq. 19, p. 44: yield stress in Pa = density / 347 * (300 - slump) + 212,
# with slump in mm and density in kg/m3; for slumps above 100 mm (p. 50).
YIELD_FROM_UM = 100_000

EVERY = 300  # a reading at least this often while the drum turns
REASONS = {"early": "before its source's first measurement", "late": "after its source's last measurement",
           "speed": "its source did not test this drum speed", "not_given": "no temperature was given",
           "air": "no source covers this air temperature",
           "concrete": "its source did not test concrete at this temperature",
           "slump": "the slump is unknown", "stiff": "its source stops at a slump of 100 mm"}


class Unknown:
    def __init__(self, why):
        assert why in REASONS
        self.why = why

    def __str__(self):
        return "?" + self.why

    def __eq__(self, other):
        return isinstance(other, Unknown) and self.why == other.why


class Setting:
    """What the day does not say: how fast the drum turns, the mix's retarder, the weather, the warmth at the plant."""

    def __init__(self, rpm=4, retarder=False, air=None, concrete=None):
        self.rpm, self.retarder, self.air, self.concrete = rpm, retarder, air, concrete  # air: 24 thousandths of a °F

    @classmethod
    def of(cls, words):
        found = dict(w.split("=", 1) for w in words)
        out = cls()
        for name, text in found.items():
            if name == "retarder":
                out.retarder = {"yes": True, "no": False}[text]
            elif name == "air":
                hours = text.split(",") if "," in text else [str(1000 * int(text))] * 24
                assert len(hours) == 24, text
                out.air = [None if h == "-" else int(h) for h in hours]
            elif name in ("rpm", "concrete"):
                setattr(out, name, int(text))
            else:
                raise SystemExit(f"unknown setting {name}")
        return out


def slump(setting, first_um, turning):
    """Micrometres of slump after `turning` seconds in the drum, when it was `first_um` after five minutes."""
    row = SLUMP_MM.get((setting.rpm, setting.retarder))
    if row is None:
        return Unknown("speed")
    points = [(60 * m, first_um * mm // row[0]) for m, mm in zip(MINUTES, row)]
    if turning < points[0][0]:
        return Unknown("early")
    if turning > points[-1][0]:
        return Unknown("late")
    return along(points, turning)


def temperature(air, concrete, age, turning):
    """Thousandths of a °F, as is `air`; `concrete` is in °F. `age` runs from the start of batching, `turning` from the end of loading."""
    if air is None or concrete is None:
        return Unknown("not_given")
    warm = 1000 * concrete
    if air <= 1000 * COLD_AIR_F:
        if warm < air:
            return Unknown("concrete")
        return (14_400 * warm + turning * air) // (14_400 + turning)  # tr + 0.25 h (tr - ta) = the plant's temperature
    if air > 1000 * HOT_AIR_F:
        if not HOT_CONCRETE_F[0] <= concrete <= HOT_CONCRETE_F[1]:
            return Unknown("concrete")
        points = [(60 * m, warm + rise) for m, rise in HOT_RISE]
        if age < points[0][0]:
            return Unknown("early")
        if age > points[-1][0]:
            return Unknown("late")
        return along(points, age)
    return Unknown("air")


def yield_stress(slump_um, density):
    """Thousandths of a pascal, from the slump and the density in g/m3."""
    if isinstance(slump_um, Unknown):
        return Unknown("slump")
    if slump_um <= YIELD_FROM_UM:
        return Unknown("stiff")
    return density * (300_000 - slump_um) // 347_000 + 212_000


class Load:
    """One load: its ticket, and what is known of its concrete at each reading."""

    def __init__(self, seed, setting, order, number, volume, held):
        """`held` is the water that the plant keeps back for the site, in thousandths of a pound per cubic yard."""
        self.order, self.number, self.volume = order, number, volume  # half cubic yards
        self.wanted = [1000 * lb * volume // 2 for _, lb, _ in MIX]
        design = self.wanted[WATER]
        self.wanted[WATER] -= held * volume // 2
        self.weighed = [world.around(world.draw(seed, "weight", order, 8 * number + k), mlb, ppm)
                        for k, (mlb, (_, _, ppm)) in enumerate(zip(self.wanted, MIX))]
        # 1 lb = 453.59237 g; half a cubic yard = 0.382277428992 m3
        self.density = sum(self.weighed) * 453_592_370_000 // (volume * 382_277_428_992)
        self.water_left = max(0, design - self.weighed[WATER])  # what C94's 12.7 still lets a site add
        self.water_added = 0  # by the site
        self.first = TARGET_UM + world.slump_off(seed, order, number)
        self.water_draw = world.draw(seed, "water", order, number)
        self.setting, self.times, self.readings = setting, {}, []

    def read(self):
        """A reading at each event from the end of loading to discharge or refusal, and every five minutes between."""
        start, end = self.times["loaded"], max(self.times.values())
        # The air of the full hour nearest to the end of loading; half past counts as the hour after it.
        self.air = self.setting.air and self.setting.air[min(23, (start + 1800) // 3600)]
        moments, first = {at: "-" for at in range(start, end, EVERY)}, self.first
        moments.update((at, what) for what, at in self.times.items() if at >= start)
        for at in sorted(moments):
            age, turning = at - self.times["loading"], at - start
            um = slump(self.setting, first, turning)
            if moments[at] == "watered":  # this reading is of the load before its water
                self.water_added = at_site.dose(first, turning) * self.volume // 2
                first = at_site.after_water(first, turning, self.water_draw)
            self.readings.append((at, moments[at], age, self.setting.rpm * turning * 1000 // 60, um,
                                  temperature(self.air, self.setting.concrete, age, turning), yield_stress(um, self.density)))

    def in_tolerance(self):
        """Whether the slump is within C94's tolerance when the pour begins; None when it is unknown or was refused."""
        um = self.readings[-1][4]
        if "pouring" not in self.times or isinstance(um, Unknown):
            return None
        return abs(um - TARGET_UM) <= TOLERANCE_UM

    def lines(self):
        """The ticket, then the readings."""
        yield " ".join(str(x) for x in ("load", self.order, self.number, self.volume, *self.weighed, self.density,
                                        self.water_left, self.water_added, self.first,
                                        "-" if self.air is None else self.air))
        for reading in self.readings:
            yield " ".join(str(x) for x in reading)


def loads(day, log, setting):
    """The day's loads, in the order in which loading ended."""
    if day.tests and (setting.rpm, setting.retarder) != (4, False):
        raise SystemExit("the sites' test knows the slump at 4 turns a minute and without a retarder")
    seed, found, out = day.seed, {}, []
    for at, what, _, order, number, plant, volume in log:
        if what == "loading":
            found[order, number] = Load(seed, setting, order, number, volume, at_site.HELD_MLB if day.tests else 0)
        if what in ("loading", "loaded", "left", "arrived", "watered", "pouring", "refused"):
            found[order, number].times[what] = at
        if what == "loaded":
            out.append(found[order, number])
            if day.tests:
                way = world.YARD + world.out_mean(day.plants[plant], day.orders[order].site)
                found[order, number].first = at_site.first(way, world.slump_off(seed, order, number))
    for load in out:
        load.read()
    return out


def number(value, unit, places):
    return "?" if isinstance(value, Unknown) else f"{value / unit:.{places}f}"


def played(seed, name, words, tests):
    day = world.Day(seed, tests=tests)
    return loads(day, world.play(day, world.POLICIES[name]).log, Setting.of(words))


def one_day(task):
    seed, name, words, tests = task
    day = played(seed, name, words, tests)
    return f"{seed} {name} {len(day)} {digest(day)}"


def main(args):
    tests = args[0] == "test"
    args = args[tests:]
    if args[0] == "digests":
        seeds = range(int(args[1]), int(args[1]) + int(args[2]))
        with multiprocessing.Pool(4) as pool:
            for text in pool.map(one_day, [(s, name, args[3:], tests) for s in seeds for name in world.POLICIES]):
                print(text)
        return
    seed, name = int(args[1]), args[2] if len(args) > 2 and "=" not in args[2] else "rolling"
    day = played(seed, name, [a for a in args[2:] if "=" in a], tests)
    if args[0] == "lines":
        for load in day:
            print("\n".join(load.lines()))
        return
    print("order load  yd3  minutes  turns  slump, mm: 5 min  at the end      °F      Pa")
    for x in day:
        at, what, age, turns, um, temp, pascals = x.readings[-1]
        print(f"{x.order:5} {x.number:4} {x.volume / 2:4} {age / 60:8.1f} {turns / 1000:6.0f} {x.first / 1000:17.1f}"
              f" {number(um, 1000, 1):>11} {number(temp, 1000, 1):>7} {number(pascals, 1000, 0):>7}  {what}")
    ends = [x.in_tolerance() for x in day]
    print(f"{len(day)} loads; when the pour began, {ends.count(True)} were within 1 in of a 4 in slump, "
          f"{ends.count(False)} were not, and {ends.count(None)} are unknown or were refused")


def digest(day):
    h = 0xCBF29CE484222325
    for byte in "".join(line + "\n" for load in day for line in load.lines()).encode():
        h = (h ^ byte) * 0x100000001B3 & 0xFFFFFFFFFFFFFFFF
    return f"{h:016x}"


if __name__ == "__main__":
    main(sys.argv[1:])
