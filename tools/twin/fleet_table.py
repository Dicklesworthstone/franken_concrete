#!/usr/bin/env python3
"""Build archive/twin/fleet.json: how many mixer trucks a ready-mix business is best off with (plan §44.43, BD-130).

    python3 -I tools/twin/fleet_table.py --check | --write

A truck costs money all year and its driver every day that they come, and the work comes with the seasons. Three things
go into the answer:

- **Days.** `archive/twin/fleet/days.csv` holds the same simulated days of a business with three plants, played with
  fewer and with more trucks, on quiet and on busy days, and with two dispatchers: `punctual` plans all loads of the
  next hours so that crews neither wait nor stop, `nearest` serves each order from the plant nearest to it, first come
  first served, by the clock. A third, `rolling`, which plans less well, plays a few of them. `grid` holds the means.
  A level of demand is what its days poured with trucks enough, in percent of the usual days.
- **Seasons.** Cement for each working day of a month over the average of its year, by area, from USGS's monthly reports
  (`run.json`), in the mean of `YEARS`. A month's factor is its percentage of the usual demand.
- **Costs.** What delivery cost the average US producer in 2023, by NRMCA's survey: $6.97 a yard fixed and $25.10
  variable, with 5,380 yards for each truck and 3.1 yards for each driver hour. Multiplied here, that makes $37,498.60
  a year for a truck and $77.81 for a paid hour. The hour holds fuel and repairs too, so it is dear for a truck that
  stands. The two costs that keep a fleet from being small are assumed and not surveyed: what an hour of a waiting crew
  costs, and what a cold joint costs.

The rule: so many trucks are owned all year. In each month the number of drivers comes that earns most on a day with
that month's demand, up to one for each truck. The best fleet is the one with which the year earns most. Between two
levels of demand and two fleets that were played the numbers go in a straight line; a fleet is carried from one level to
another along `middle`, about the best fleet at each level.

`checks` holds the answer against what was measured: loads a driver and day, yards a paid hour, the share of paid time
that trucks are out, and yards a truck and year. The second and the last also turn the survey's costs by the yard into
costs by the hour and the truck, so `nation` shows what other costs would give. `planning` compares the dispatchers, and
`quarters_of_the_days` tells how much of an answer is luck. All sums are in whole numbers, so that every
machine and the command find the same dollar.
"""

import argparse
import hashlib
import importlib.util
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent


def _load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


fd, weather = _load("fleet_days"), _load("state_weather")
ROOT, DAYS, SHIFT = fd.ROOT, fd.DAYS, fd.SHIFT
RUN = ROOT / "archive/twin/run.json"
TABLE, ANSWERS = ROOT / "archive/twin/fleet.json", ROOT / "fixtures/twin/fleet_answers.json"
YEARS, BEFORE = range(2014, 2026), range(2004, 2014)
MONTHS = [f"{n:02}" for n in range(1, 13)]
SURVEY = {
    "title": "Performance Benchmarking Survey and State of the Industry (174 US producers, results for 2023)",
    "publisher": "National Ready Mixed Concrete Association",
    "url": "https://www.nrmca.org/wp-content/uploads/Performance_Benchmarking_Survey_and_State_of_the_Industry.pdf",
    "sha256": "7968ea2ae1cc71b34c35cf3261aeacc5c4e2a51d0bc2a9104076a29601293c5e",
    "slides": ["33", "34", "36", "37"],
    "delivery_fixed_a_yard": "6.97",
    "delivery_variable_a_yard": "25.10",
    "yards_a_driver_hour": "3.1",
    "yards_a_truck_year": {"2019": "5648", "2020": "5489", "2021": "5808", "2022": "5740", "2023": "5380"},
    "round_trips_a_truck_year": "630",
    "minutes_a_round_trip": "114",
}
LOADS_A_DAY = "3.1"  # MIT CSHub, 36,000 US deliveries, 2023 (R8, S1)
OWN = 697 * 5380  # cents a year for a truck, whether it runs or not
HOUR = 2510 * 31 // 10  # cents for a paid hour of a driver with the truck
CREW = 60_000  # cents that an hour of a waiting crew costs in the days that were played; assumed
JOINT = 250_000  # cents that a cold joint costs there; assumed
FINE = 1000  # the straight lines are worked out in thousandths
MOST_TRUCKS = 150  # more than were played on the busiest days
COLUMNS = "cents", "paid_s", "road_s", "yards", "loads"  # yards and loads in hundredths
ASKED = (
    {"area": "Minnesota"},
    {"area": "Texas, southern"},
    {"area": "Florida", "yards-a-day": "600"},
    {"area": "North Dakota", "yards-a-day": "800", "paid-hour": "60", "own-year": "50000"},
    {"area": "Illinois, metropolitan Chicago", "yards-a-day": "1100", "crew-hour": "300"},
    {"area": "Pennsylvania, eastern", "yards-a-day": "450", "paid-hour": "95.50", "joint-cost": "4000"},
    {"area": "Minnesota", "dispatcher": "nearest"},
)


class Refusal(Exception):
    """A question that the table cannot answer."""


def half_up(n, d):
    return (2 * n + d) // (2 * d)


def decimal(n, places):
    """A whole number of 10**-places as text."""
    sign, n = "-" * (n < 0), abs(n)
    return f"{sign}{n // 10**places}.{n % 10**places:0{places}}"


def scaled(text, places):
    before, _, after = text.partition(".")
    return int(before + after.ljust(places, "0"))


# --- what goes in

def grid(seeds, usual=None):
    """({dispatcher: [(demand, its fleets)]}, the usual yards). Demand is in hundredths of a percent of the usual
    yards, these in hundredths of a yard a day; a fleet is (trucks, the means of these days: COLUMNS, then what crews
    and joints cost). `usual` is what the days with the usual orders poured, unless it is given."""
    cells = {}
    for row in fd.read(DAYS.read_text(encoding="utf-8")):
        name, busy, trucks, seed, cents, crew, joints, paid, road, half_yards, loads = row
        if seed in seeds:
            cells.setdefault(busy, {}).setdefault(name, {}).setdefault(trucks, []).append(
                (cents, paid, road, 50 * half_yards, 100 * loads, crew, joints))
    if any(len(rows) != len(seeds) for both in cells.values() for fleets in both.values() for rows in fleets.values()):
        raise SystemExit("a fleet has not played all days")
    levels = {busy: {name: [(trucks, *(half_up(sum(column), len(rows)) for column in zip(*rows)))
                            for trucks, rows in fleets.items()] for name, fleets in both.items()}
              for busy, both in cells.items()}
    # What trucks enough pour, whoever sends them: some customers cancel, and a few loads grow too old.
    poured = {busy: max(row[4] for rows in both.values() for row in rows) for busy, both in levels.items()}
    usual = usual or poured[100]
    return {name: [(half_up(10_000 * poured[busy], usual), both[name]) for busy, both in levels.items() if name in both]
            for name in fd.DISPATCHERS}, usual


def single_months(years):
    """{area: for each year its twelve factors, in 10**-9}, and the working days of each year's months."""
    run = json.loads(RUN.read_text(encoding="utf-8"))
    first = int(run["months"][0][:4])
    work = [[len(weather.days(f"{year}-{month}")[0]) for month in MONTHS] for year in years]
    out = {}
    for area, wanted in zip(run["areas"], run["wanted"]):
        out[area] = []
        for year, days in zip(years, work):
            tons = [int(t) for t in wanted[12 * (year - first):12 * (year - first) + 12]]
            # Tons a working day over the year's tons a working day.
            out[area].append([half_up(10**9 * t * sum(days), d * sum(tons)) for t, d in zip(tons, days)])
    return out, work


def seasons(years=YEARS):
    """{area: twelve factors in hundredths of a percent}, and the working days of each month in hundredths."""
    single, work = single_months(years)
    return ({area: [half_up(sum(month), 10**5 * len(years)) for month in zip(*rows)] for area, rows in single.items()},
            [half_up(100 * sum(month), len(years)) for month in zip(*work)])


# --- the rule

class Rule:
    """The table's numbers for one dispatcher and what they say. Demand is in hundredths of a percent of the usual."""

    def __init__(self, levels, days, crew=CREW, joint=JOINT):
        """`levels` as `grid` gives them for a dispatcher; `crew` is what a waiting hour costs and `joint` a cold joint,
        both in cents."""
        self.days = days
        self.levels = [(demand, [(row[0], (row[1] + row[6] * (CREW - crew) // CREW + row[7] * (JOINT - joint) // JOINT,
                                           *row[2:6])) for row in rows]) for demand, rows in levels]
        self.seen, self.known = {}, {}

    def covers(self, demands):
        return self.levels[0][0] <= min(demands) and max(demands) <= self.levels[-1][0]

    def beside(self, demand):
        """The two levels around a demand."""
        above = next(i for i, (busy, _) in enumerate(self.levels[1:], 1) if demand <= busy)
        return self.levels[above - 1], self.levels[above]

    @staticmethod
    def middle(demand):
        """`fleet_days.middle`, in ten-thousandths of a truck."""
        return 80_000 + 27 * demand

    def at(self, level, trucks, demand):
        """The means of a day at one level that was played, with the fleet that stands to it as `trucks` to `demand`."""
        busy, rows = level
        n, d = trucks * self.middle(busy), self.middle(demand)  # n / d trucks
        if n < rows[0][0] * d:
            return None
        last, values = rows[-1]
        if n >= last * d:  # one more than were played: the driver is paid for a shift and changes nothing
            return tuple(FINE * v + (FINE * SHIFT * (n - last * d) // d if c == 1 else 0) for c, v in enumerate(values))
        above = next(i for i, (size, _) in enumerate(rows) if n < size * d)
        (a, low), (b, high) = rows[above - 1], rows[above]
        return tuple(FINE * v + FINE * (w - v) * (n - a * d) // ((b - a) * d) for v, w in zip(low, high))

    def day(self, trucks, demand):
        """The means of a day, in thousandths, or None where fewer trucks are asked for than were ever played."""
        key = trucks, demand
        if key not in self.seen:
            under, over = self.beside(demand)
            low, high = self.at(under, trucks, demand), self.at(over, trucks, demand)
            a, b = under[0], over[0]
            self.seen[key] = low and high and tuple(v + (w - v) * (demand - a) // (b - a) for v, w in zip(low, high))
        return self.seen[key]

    def at_an_end(self, trucks, demand):
        """-1 if one truck fewer than so many was not played for such a day, 1 if one more was not, else 0."""
        for busy, rows in self.beside(demand):
            one, d = self.middle(busy), self.middle(demand)
            if (trucks - 1) * one < rows[0][0] * d:
                return -1
            if (trucks + 1) * one > rows[-1][0] * d:
                return 1
        return 0

    def earns(self, trucks, demand, hour):
        """What a day brings after the drivers are paid, in thousandths of a cent, or None."""
        found = self.day(trucks, demand)
        return None if found is None else found[0] - hour * found[1] // 3600

    def drivers(self, demand, hour):
        """For 1, 2, … trucks: (what such a day earns with the best number of drivers up to there, that number), the
        fewest if several earn the same, or None."""
        if (demand, hour) not in self.known:
            out, best = [], None
            for n in range(1, MOST_TRUCKS + 1):
                money = self.earns(n, demand, hour)
                if money is not None and (best is None or money > best[0]):
                    best = money, n
                out.append(best)
            self.known[demand, hour] = out
        return self.known[demand, hour]

    def best(self, demands, hour=HOUR, own=OWN):
        """(trucks, {trucks: (cents of the year, drivers by month)}) for a year with these demands."""
        years = {}
        for trucks, months in enumerate(zip(*(self.drivers(demand, hour) for demand in demands)), 1):
            if None not in months:
                money = sum(days * earned for days, (earned, _) in zip(self.days, months))
                years[trucks] = money // (100 * FINE) - own * trucks, [n for _, n in months]
        return min(years, key=lambda n: (-years[n][0], n)), years

    def used(self, crews, demands):
        """Paid seconds, seconds out, hundredths of yards and of loads of a year, and its driver days in hundredths."""
        sums = [sum(days * self.day(n, demand)[column] for days, n, demand in zip(self.days, crews, demands))
                // (100 * FINE) for column in (1, 2, 3, 4)]
        return *sums, sum(days * n for days, n in zip(self.days, crews))


# --- the table

def nation(rule, factors, tons, hour=HOUR, own=OWN, years=1):
    """Yards a truck and year if every area's trucks served its share of the cement, in whole yards. `factors` may hold
    the months of several `years`; the fleet stays the same in all of them."""
    trucks = 0
    for area, demands in factors.items():
        n, found = rule.best(demands, hour, own * years)
        yards = rule.used(found[n][1], demands)[2]
        trucks += 10**6 * tons[area] * n * 100 * years // yards
    return half_up(10**6 * sum(tons[area] for area in factors), trucks)


def facts(rule, trucks, crews, demands):
    paid, road, yards, loads, shifts = rule.used(crews, demands)
    return {"yards_a_truck_year": str(half_up(yards, 100 * trucks)),
            "paid_hours_a_truck_year": str(half_up(paid, 3600 * trucks)),
            "yards_a_paid_hour": decimal(half_up(yards * 3600, 10 * paid), 1),
            "loads_a_driver_day": decimal(half_up(10 * loads, shifts), 1),
            "out_percent_of_paid_time": str(half_up(100 * road, paid))}


def of_a_year(rule, demands):
    """(trucks, `facts`) of the best fleet at the survey's costs."""
    trucks, years = rule.best(demands)
    return trucks, facts(rule, trucks, years[trucks][1], demands)


def with_yards(factors, yards, usual):
    """The demands of a business that pours so many yards on an average working day."""
    return [half_up(100 * f * yards, usual) for f in factors]


def planning(levels, days):
    """On the usual days: the best fleet of each dispatcher and what it pours with it; then how many dollars a day
    `nearest` earns less than `punctual` with the best fleet of the latter, and how much of that waiting crews and cold
    joints take."""
    paid, free = ({name: Rule(some, days, *costs) for name, some in levels.items()} for costs in ((), (0, 0)))
    best = {name: of_a_year(rule, [10_000] * 12)[0] for name, rule in paid.items()}
    planned, plain = ([rules[name].earns(best["punctual"], 10_000, HOUR) for rules in (paid, free)]
                      for name in ("punctual", "nearest"))
    less, but = (half_up(a - b, 100 * FINE) for a, b in zip(planned, plain))
    return {"trucks": {name: str(n) for name, n in best.items()},
            "yards_a_day": {name: decimal(half_up(paid[name].day(n, 10_000)[3], 10 * FINE), 1)
                            for name, n in best.items()},
            "nearest_earns_less_a_day": str(less), "by_crews_and_joints": str(less - but)}


def of_a_quarter(whole, quarters, demands):
    """What four trucks fewer and four more than the best fleet of all days lose by each quarter of the days."""
    n = whole.best(demands)[0]
    found = [one.best(demands)[1] for one in quarters]
    return {"trucks": str(n), **{name: [dollars(years[n][0] - years[k][0], 1000) for years in found]
                                 for name, k in (("four_fewer_lose", n - 4), ("four_more_lose", n + 4))}}


def single_or_mean(levels, tons, usual):
    """The nation from the mean season and from every month of the years by itself, for the areas whose every month was
    played. A month is held against its own year, so a slump that lasts for years is not in it. Its demand is taken in
    whole percent, which saves working out thousands of days."""
    single, work = single_months(YEARS)
    mean, days = seasons()
    every = Rule(levels, [100 * d for year in work for d in year])
    demands = {area: [100 * half_up(f, 10**7) for row in rows for f in row] for area, rows in single.items()}
    kept = [area for area, some in demands.items() if every.covers(some)]
    told = {area: with_yards(mean[area], half_up(usual, 100), usual) for area in kept}
    return {"areas": str(len(kept)), "mean_season": str(nation(Rule(levels, days), told, tons)),
            "every_month": str(nation(every, {area: demands[area] for area in kept}, tons, years=len(YEARS)))}


def dollars(cents, step):
    """Whole dollars, rounded to a multiple of `step`."""
    return str(step * half_up(cents, 100 * step))


def build():
    (levels, usual), size = grid(fd.SEEDS), len(fd.SEEDS) // 4
    quarters = [grid(fd.SEEDS[n * size:(n + 1) * size], usual)[0]["punctual"] for n in range(4)]
    of_usual, days = seasons()
    factors = {area: with_yards(some, half_up(usual, 100), usual) for area, some in of_usual.items()}
    planned, near = levels["punctual"], Rule(levels["nearest"], days)
    rule = Rule(planned, days)
    run = json.loads(RUN.read_text(encoding="utf-8"))
    first = 12 * (YEARS[0] - int(run["months"][0][:4]))
    tons = {area: sum(int(t) for t in wanted[first:first + 12 * len(YEARS)])
            for area, wanted in zip(run["areas"], run["wanted"])}
    areas = []
    for area, demands in factors.items():
        both = [of_a_year(one, demands) for one in (rule, near)]
        areas.append([area, *(cell for trucks, found in both for cell in (str(trucks), found["yards_a_truck_year"]))])
    areas.sort(key=lambda row: (int(row[2]), row[0]))
    earlier, moved = seasons(BEFORE)[0], []
    for area, _, yards, *_ in areas:
        demands = with_yards(earlier[area], half_up(usual, 100), usual)
        if rule.covers(demands):
            then = int(of_a_year(rule, demands)[1]["yards_a_truck_year"])
            moved.append(half_up(100 * abs(int(yards) - then), then))
    flat, found = of_a_year(rule, [10_000] * 12)
    near_flat, near_found = of_a_year(near, [10_000] * 12)
    alone = [Rule(part, days) for part in quarters]
    checks = {
        "measured": {"loads_a_driver_day": LOADS_A_DAY, "yards_a_paid_hour": SURVEY["yards_a_driver_hour"],
                     "out_percent_of_paid_time": str(half_up(100 * 630 * 114 * 31, 60 * 5380 * 10)),
                     "yards_a_truck_year": SURVEY["yards_a_truck_year"]},
        "without_seasons": {"trucks": str(flat), **found},
        "without_seasons_nearest": {"trucks": str(near_flat), **near_found},
        "planning": planning(levels, days),
        "nation": {"yards_a_truck_year": str(nation(rule, factors, tons)),
                   "mean_of_areas": str(half_up(sum(tons[row[0]] * int(row[2]) for row in areas), sum(tons.values()))),
                   "with_nearest": str(nation(near, factors, tons)),
                   "with_trucks_half_as_dear": str(nation(rule, factors, tons, own=OWN // 2)),
                   "with_trucks_twice_as_dear": str(nation(rule, factors, tons, own=2 * OWN)),
                   "with_half_the_paid_hour": str(nation(rule, factors, tons, HOUR // 2)),
                   "with_waiting_crews_free": str(nation(Rule(planned, days, 0), factors, tons)),
                   "with_waiting_crews_twice_as_dear": str(nation(Rule(planned, days, 2 * CREW), factors, tons)),
                   "with_cold_joints_free": str(nation(Rule(planned, days, joint=0), factors, tons)),
                   "with_cold_joints_twice_as_dear": str(nation(Rule(planned, days, joint=2 * JOINT), factors, tons))},
        "quarters_of_the_days": {
            "trucks_without_seasons": [str(one.best([10_000] * 12)[0]) for one in alone],
            "nation": [str(nation(one, factors, tons)) for one in alone],
            **{area: of_a_quarter(rule, alone, factors[area]) for area in ("Minnesota", "Texas, southern")}},
        "single_months": single_or_mean(planned, tons, usual),
        "seasons_of_2004_to_2013": {"areas": str(len(moved)), "largest_change_percent": str(max(moved))},
    }
    return {
        "schema": "fleet-1",
        "last_evidence_us": run["last_evidence_us"],
        "credit": "U.S. Geological Survey, Mineral Industry Surveys, Cement; costs from the National Ready Mixed "
                  "Concrete Association's survey. The days are simulated. Computed by this project",
        "sources": {"run.json": hashlib.sha256(RUN.read_bytes()).hexdigest(),
                    "fleet/days.csv": hashlib.sha256(DAYS.read_bytes()).hexdigest()},
        "survey": SURVEY,
        "costs": {"own_year": decimal(OWN, 2), "paid_hour": decimal(HOUR, 2), "crew_hour": decimal(CREW, 2),
                  "joint_cost": decimal(JOINT, 2)},
        "days": str(len(fd.SEEDS)),
        "usual_yards_a_day": decimal(usual, 2),
        "years": [str(YEARS[0]), str(YEARS[-1])],
        "working_days": [decimal(d, 2) for d in days],
        "columns": ["dispatcher", "demand_percent", "trucks", *COLUMNS, "crew_cents", "joint_cents"],
        "grid": [[name, decimal(demand, 2), *map(str, row)]
                 for name, some in levels.items() if name != "rolling" for demand, rows in some for row in rows],
        "seasons": [[area, [decimal(f, 2) for f in some]] for area, some in of_usual.items()],
        "areas": areas,
        "checks": checks,
    }


# --- what the command says

def answer(table, args):
    """The part `told` of the command's answer."""
    crew, joint, hour, own = (
        scaled(args[name], 2) if name in args else usual
        for name, usual in (("crew-hour", CREW), ("joint-cost", JOINT), ("paid-hour", HOUR), ("own-year", OWN)))
    dispatcher, levels = args.get("dispatcher", "punctual"), {}
    for name, demand, *row in table["grid"]:
        if name == dispatcher:
            levels.setdefault(scaled(demand, 2), []).append(tuple(int(v) for v in row))
    rule = Rule(list(levels.items()), [scaled(d, 2) for d in table["working_days"]], crew, joint)
    usual_yards = scaled(table["usual_yards_a_day"], 2)
    yards = int(args["yards-a-day"]) if "yards-a-day" in args else half_up(usual_yards, 100)
    factors = [scaled(f, 2) for f in dict(table["seasons"])[args["area"]]]
    demands = with_yards(factors, yards, usual_yards)
    if not rule.covers(demands):
        raise Refusal("demand")
    n, years = rule.best(demands, hour, own)
    top, crews = years[n]
    ends = [end for c, d in zip(crews, demands) if (end := rule.at_an_end(c, d))]
    if ends:
        raise Refusal("more" if ends[0] > 0 else "fewer")
    near = [m for m, (money, _) in years.items() if top - money <= own]
    flat = with_yards([10_000] * 12, yards, usual_yards)
    m, flat_years = rule.best(flat, hour, own)
    return {
        "area": args["area"], "yards_a_day": str(yards), "dispatcher": dispatcher,
        "costs": {"own_year": decimal(own, 2), "paid_hour": decimal(hour, 2), "crew_hour": decimal(crew, 2),
                  "joint_cost": decimal(joint, 2)},
        "trucks": str(n), **facts(rule, n, crews, demands),
        "nearly_as_good": [str(min(near)), str(max(near))],
        "other_fleets": [[str(k), dollars(top - years[k][0], 10_000)] for k in range(n - 12, n + 13, 4) if k in years],
        "months": [[month, str(half_up(f, 100)), str(half_up(rule.day(c, d)[3], 100 * FINE)), str(c)]
                   for month, f, c, d in zip(MONTHS, factors, crews, demands)],
        "without_seasons": {"trucks": str(m), "yards_a_truck_year":
                            facts(rule, m, flat_years[m][1], flat)["yards_a_truck_year"]},
    }


def answers(table):
    found = [{"args": [w for name, value in args.items() for w in (f"--{name}", value)], "data": answer(table, args)}
             for args in ASKED]
    return ("[\n" + ",\n".join(json.dumps(a, ensure_ascii=False) for a in found) + "\n]\n").encode()


def encode(table):
    """One line for each fleet and area, so that a change is easy to see."""
    parts = []
    for key, value in table.items():
        if key in ("grid", "seasons", "areas"):
            lines = ",\n".join(json.dumps(row, ensure_ascii=False) for row in value)
            parts.append(f"{json.dumps(key)}: [\n{lines}\n]")
        else:
            parts.append(f"{json.dumps(key)}: {json.dumps(value, ensure_ascii=False)}")
    return ("{\n" + ",\n".join(parts) + "\n}\n").encode()


def main():
    parser = argparse.ArgumentParser(allow_abbrev=False)
    for name in ("check", "write"):
        parser.add_argument(f"--{name}", action="store_true")
    args = parser.parse_args()
    if args.check == args.write:
        parser.error("either --check or --write")
    table = build()
    data, asked = encode(table), answers(table)
    if args.write:
        TABLE.write_bytes(data)
        ANSWERS.write_bytes(asked)
    elif not TABLE.exists() or TABLE.read_bytes() != data or ANSWERS.read_bytes() != asked:
        print(f"{TABLE} or {ANSWERS.name} is not what the archived files give; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['grid'])} fleets, sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
