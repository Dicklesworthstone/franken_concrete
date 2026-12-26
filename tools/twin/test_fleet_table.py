"""python3 -I tools/twin/test_fleet_table.py: the rule on made-up worlds, the seasons, the costs and the whole table."""

import functools
import importlib.util
import json
from pathlib import Path
import statistics
import sys
import unittest

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("fleet_table", HERE / "fleet_table.py")
t = importlib.util.module_from_spec(spec)
spec.loader.exec_module(t)
fd = t.fd
TABLE = json.loads(t.TABLE.read_text(encoding="utf-8"))
SAME = [100] * 12  # one working day in every month, in hundredths


def world(each=100_000, a_truck=5, levels=(20, 100, 200), step=1):
    """A world in which every truck pours `a_truck` yards at `each` cents until the day's work is done. The work is just
    what 8 trucks and 0.27 more for each percent of demand can do, which is the line that fleets are carried along."""
    out = {}
    for busy in levels:
        enough = (800 + 27 * busy) // 100
        fleets = range(max(1, enough // 2), 2 * enough + 1, step)
        out[busy] = [(n, each * a_truck * min(n, enough), t.SHIFT * n, t.SHIFT * min(n, enough),
                      100 * a_truck * min(n, enough), 100 * min(n, enough), 0, 0) for n in fleets]
    return out


def levels(**kind):
    """`world` as `t.Rule` takes it, with demand in hundredths of a percent."""
    return [(100 * busy, rows) for busy, rows in world(**kind).items()]


grid = functools.lru_cache(t.grid)


def played(dispatcher="punctual", crew=600, joint=2500):
    """The rule for the days that were played; what a crew's hour and a joint cost is in dollars here."""
    days = [t.scaled(d, 2) for d in TABLE["working_days"]]
    return t.Rule(grid(tuple(fd.SEEDS))[0][dispatcher], days, 100 * crew, 100 * joint)


def usual_demands(area):
    """What the table says of a business of the usual size, by its own numbers."""
    yards, factors = float(TABLE["usual_yards_a_day"]), dict(TABLE["seasons"])[area]
    return [t.half_up(t.scaled(f, 2) * 100 * round(yards), round(100 * yards)) for f in factors]


class TheRule(unittest.TestCase):
    def test_trucks_are_added_while_they_pay(self):
        rule = t.Rule(levels(), SAME)
        # A truck brings $5,000 a day and costs $622 for its driver and $3,125 for itself in each of these twelve days.
        n, years = rule.best([10_000] * 12)
        self.assertEqual(n, 35)
        money, crews = years[n]
        self.assertEqual(crews, [35] * 12)
        self.assertEqual(money, 12 * (35 * 500_000 - 35 * 8 * t.HOUR) - 35 * t.OWN)
        # At twice the cost of a truck none pays, so the fewest that were played are best.
        self.assertEqual(rule.best([10_000] * 12, own=2 * 12 * 500_000)[0], 17)

    def test_a_truck_must_earn_its_year_in_the_months_that_need_it(self):
        """35 trucks do the work of six months and 62 that of the other six, so 27 trucks work half of the year."""
        rule, demands = t.Rule(levels(), SAME), [10_000] * 6 + [20_000] * 6
        of_a_month = 500_000 - 8 * t.HOUR
        for own, trucks, crews in ((6 * of_a_month - 100, 62, [35] * 6 + [62] * 6),
                                   (6 * of_a_month + 100, 35, [35] * 12)):
            n, years = rule.best(demands, own=own)
            self.assertEqual((n, years[n][1]), (trucks, crews))

    def test_an_idle_truck_keeps_its_driver_at_home(self):
        rule = t.Rule(levels(), SAME)
        n, years = rule.best([10_000] * 12)
        self.assertEqual(years[n + 9][1], [n] * 12)
        self.assertEqual(years[n][0] - years[n + 9][0], 9 * t.OWN)

    def test_of_equal_fleets_the_smallest_is_taken(self):
        """With drivers and trucks for nothing, more of them than there is work for change nothing."""
        rule = t.Rule(levels(), SAME)
        self.assertEqual(rule.drivers(10_000, 0)[69], (t.FINE * 35 * 500_000, 35))
        n, years = rule.best([10_000] * 12, hour=0, own=0)
        self.assertEqual((n, years[n + 5]), (35, years[n]))

    def test_a_day_that_was_played_is_given_as_it_was(self):
        days = world(step=3)[100]
        rule = t.Rule(levels(step=3), SAME)
        for trucks, *means in (days[0], days[4], days[-1]):
            self.assertEqual(rule.day(trucks, 10_000), tuple(t.FINE * v for v in means[:5]))
        self.assertIsNone(rule.day(days[0][0] - 1, 10_000))
        # Beyond the most trucks that were played, only the drivers' pay goes on growing.
        most, *means = days[-1]
        more = rule.day(most + 2, 10_000)
        self.assertEqual(more[1], t.FINE * (means[1] + 2 * t.SHIFT))
        self.assertEqual((more[0], *more[2:]), tuple(t.FINE * v for v in (means[0], *means[2:5])))

    def test_between_two_levels_and_two_fleets_it_goes_straight(self):
        rule = t.Rule(levels(step=3), SAME)
        # The world is a straight line in both directions as long as there is work for all.
        cents, paid, road, yards, loads = rule.day(20, 6_000)
        self.assertAlmostEqual(cents, t.FINE * 20 * 500_000, delta=t.FINE * 20 * 500_000 // 100)
        self.assertAlmostEqual(paid, t.FINE * 20 * t.SHIFT, delta=t.FINE * 20 * t.SHIFT // 100)
        self.assertAlmostEqual(yards * t.SHIFT, 500 * road, delta=100 * t.SHIFT)
        self.assertAlmostEqual(loads * t.SHIFT, 100 * road, delta=100 * t.SHIFT)

    def test_the_ends_of_what_was_played_are_told(self):
        rule = t.Rule(levels(), SAME)
        self.assertEqual([rule.at_an_end(n, 10_000) for n in (17, 35, 70)], [-1, 0, 1])
        self.assertTrue(rule.covers([2_000, 20_000]))
        self.assertFalse(rule.covers([1_999, 10_000]))
        self.assertFalse(rule.covers([10_000, 20_001]))

    def test_other_costs_of_crews_and_joints(self):
        costly = [(demand, [(*row[:6], 6_000, 5_000) for row in rows]) for demand, rows in levels()]
        usual, free, dear, half, none = (t.Rule(costly, SAME, *args).day(20, 10_000)[0] // t.FINE for args in
                                         ((), (0,), (120_000,), (60_000, 125_000), (0, 0)))
        self.assertEqual((free - usual, dear - usual, half - usual, none - usual), (6_000, -6_000, 2_500, 11_000))


class WhatGoesIn(unittest.TestCase):
    def test_the_survey_gives_the_two_costs(self):
        self.assertEqual(t.OWN, round(float(t.SURVEY["delivery_fixed_a_yard"]) * 100)
                         * int(t.SURVEY["yards_a_truck_year"]["2023"]))
        self.assertEqual(10 * t.HOUR, round(float(t.SURVEY["delivery_variable_a_yard"]) * 100)
                         * round(10 * float(t.SURVEY["yards_a_driver_hour"])))
        self.assertEqual(TABLE["costs"], {"own_year": "37498.60", "paid_hour": "77.81", "crew_hour": "600.00",
                                          "joint_cost": "2500.00"})

    def test_the_seasons_are_whole_years(self):
        """Weighed by its working days, every area's year is its average."""
        factors, days = t.seasons()
        self.assertEqual(len(factors), 55)
        self.assertEqual(TABLE["seasons"], [[area, [t.decimal(f, 2) for f in fs]] for area, fs in factors.items()])
        for area, demands in factors.items():
            mean = sum(d * f for d, f in zip(days, demands)) / sum(days)
            self.assertLess(abs(mean - 10_000), 30, area)
        cold, warm = factors["Minnesota"], factors["Florida"]
        self.assertLess(max(cold[:3]), 5_000)
        self.assertGreater(min(cold[5:10]), 14_000)
        self.assertGreater(min(warm), 9_000)
        self.assertEqual(sum(len(t.weather.days(f"2023-{m}")[0]) for m in t.MONTHS), 260 - 7)

    def test_every_fleet_played_all_days(self):
        rows = fd.read(fd.DAYS.read_text(encoding="utf-8"))
        self.assertEqual([row[:4] for row in rows], fd.keys())
        self.assertEqual((len(TABLE["grid"]), len(fd.SEEDS), TABLE["days"]), (234, 200, "200"))
        self.assertLess(fd.SEEDS[-1], 10_000)  # these seeds are for tuning; reported comparisons use the others
        with self.assertRaises(SystemExit):
            t.grid(range(200, 210))

    def test_a_level_is_what_its_days_pour(self):
        """The orders of a quiet day are cut to a whole number, so its label is a little too high."""
        (levels, usual), rows = t.grid(fd.SEEDS), fd.read(fd.DAYS.read_text(encoding="utf-8"))
        poured = {}
        for name, busy, trucks, _, *means in rows:
            poured.setdefault(busy, {}).setdefault((name, trucks), []).append(means[5] / 2)
        most = {busy: max(sum(days) / len(days) for days in fleets.values()) for busy, fleets in poured.items()}
        self.assertAlmostEqual(usual / 100, most[100], delta=0.01)
        self.assertEqual([len(levels[name]) for name in fd.DISPATCHERS], [len(fd.BUSY), len(fd.BUSY), 2])
        for name in ("punctual", "nearest"):
            for busy, (demand, _) in zip(fd.BUSY, levels[name]):
                self.assertAlmostEqual(demand / 100, 100 * most[busy] / most[100], delta=0.02)
                self.assertLess(abs(demand / 100 - busy), 0.1 * busy)

    def test_the_grid_holds_the_means_of_its_days(self):
        """Every column stands under its name."""
        raw = {}
        for row in fd.read(fd.DAYS.read_text(encoding="utf-8")):
            raw.setdefault(tuple(row[:3]), []).append(dict(zip(fd.COLUMNS, row)))
        labels = [(name, busy, trucks)
                  for name in ("punctual", "nearest") for busy in fd.BUSY for trucks in fd.fleets(busy)]
        self.assertEqual(len(labels), len(TABLE["grid"]))
        for label, row in list(zip(labels, TABLE["grid"]))[::29]:
            said, days = dict(zip(TABLE["columns"], row)), raw[label]
            self.assertEqual((said["dispatcher"], int(said["trucks"])), (label[0], label[2]))
            for name, of, times in (("cents", "cents", 1), ("crew_cents", "crew_cents", 1), ("paid_s", "paid_s", 1),
                                    ("joint_cents", "joint_cents", 1), ("road_s", "road_s", 1),
                                    ("yards", "half_yards", 50), ("loads", "loads", 100)):
                self.assertAlmostEqual(int(said[name]), times * statistics.mean(day[of] for day in days), delta=0.51)
            self.assertGreater(int(said["paid_s"]), int(said["road_s"]))

    def test_days_are_played_again(self):
        """Three quiet days, by the second engine. `fleet_days.py COUNT` plays as many as anybody wants."""
        rows = {row[:4]: row for row in fd.read(fd.DAYS.read_text(encoding="utf-8"))}
        for key in (("punctual", 12, 7, 201), ("punctual", 20, 13, 333), ("nearest", 35, 14, 400)):
            self.assertEqual(fd.row(key), rows[key])


class TheTable(unittest.TestCase):
    def test_it_is_what_the_files_give(self):
        self.assertEqual(t.encode(t.build()), t.TABLE.read_bytes())
        self.assertEqual(t.answers(TABLE), t.ANSWERS.read_bytes())

    def test_the_nation_is_near_what_was_measured(self):
        """The rule was written down before: within a quarter of the 5,380 yards of 2023, or no answer for a year. All
        yards over all trucks and the mean of the areas must both keep it."""
        for name in ("yards_a_truck_year", "mean_of_areas"):
            self.assertLess(abs(int(TABLE["checks"]["nation"][name]) - 5_380) * 4, 5_380, name)

    def test_the_best_fleet_is_not_luck(self):
        """The rule was written down before: a standard error below 3 trucks, judged by four quarters of the days."""
        quarters = TABLE["checks"]["quarters_of_the_days"]
        trucks, nation = ([int(n) for n in quarters[key]] for key in ("trucks_without_seasons", "nation"))
        self.assertLess(statistics.stdev(trucks) / 2, 3)
        self.assertTrue(0 < statistics.stdev(nation) / 2 < 0.05 * statistics.mean(nation), nation)
        self.assertLess(abs(statistics.mean(nation) / int(TABLE["checks"]["nation"]["yards_a_truck_year"]) - 1), 0.05)
        usual = grid(tuple(fd.SEEDS))[1]
        third = t.Rule(grid(tuple(fd.SEEDS[100:150]), usual)[0]["punctual"], played().days)
        self.assertEqual(trucks[2], third.best([10_000] * 12)[0])
        for area in ("Minnesota", "Texas, southern"):
            demands, said = usual_demands(area), quarters[area]
            n, years = int(said["trucks"]), third.best(demands)[1]
            self.assertEqual(n, played().best(demands)[0])
            for name, other in (("four_fewer_lose", n - 4), ("four_more_lose", n + 4)):
                self.assertAlmostEqual(int(said[name][2]), (years[n][0] - years[other][0]) / 100, delta=501)

    def test_planning_saves_trucks(self):
        """The rules were written down before: at the best fleet of `punctual`, waiting crews and cold joints are at
        least four fifths of what `nearest` earns less; with its own best fleet each pours the same; and `rolling`,
        which plans too, needs about as many trucks as `punctual` and not as `nearest`."""
        why, checks = TABLE["checks"]["planning"], TABLE["checks"]
        less, crews = int(why["nearest_earns_less_a_day"]), int(why["by_crews_and_joints"])
        self.assertGreater(less, 0)
        self.assertGreaterEqual(crews, 0.8 * less)
        a, b, _ = (float(why["yards_a_day"][name]) for name in fd.DISPATCHERS)
        self.assertLess(abs(a - b), 0.01 * a)
        planner, plain, other = (int(why["trucks"][name]) for name in fd.DISPATCHERS)
        self.assertLess(abs(other - planner), abs(other - plain))
        # Worked out again, with the costs written out.
        usual = [10_000] * 12
        for name, trucks in why["trucks"].items():
            self.assertEqual(int(trucks), played(name).best(usual, 7_781, 3_749_860)[0], name)
            pours = played(name).day(int(trucks), 10_000)[3] / t.FINE / 100
            self.assertAlmostEqual(float(why["yards_a_day"][name]), pours, delta=0.051)
        a, b = (played("punctual", *costs).earns(planner, 10_000, 7_781)
                - played("nearest", *costs).earns(planner, 10_000, 7_781) for costs in ((600, 2500), (0, 0)))
        self.assertAlmostEqual(less, a / 100_000, delta=1)
        self.assertAlmostEqual(less - crews, b / 100_000, delta=1)
        for name, key in (("punctual", "without_seasons"), ("nearest", "without_seasons_nearest")):
            trucks, found = t.of_a_year(played(name), usual)
            self.assertEqual(checks[key], {"trucks": str(trucks), **found})
        # The same from the days themselves: what a day brings after the drivers are paid.
        n, days = planner, {}
        for name, busy, trucks, _, cents, crew, joint, paid, *_ in fd.read(fd.DAYS.read_text(encoding="utf-8")):
            if busy == 100 and trucks == min(fd.fleets(100), key=lambda size: abs(size - n)):
                days.setdefault(name, []).append((cents - paid * 7781 / 3600, crew + joint))
        (a, crews_a), (b, crews_b) = ([statistics.mean(c) / 100 for c in zip(*days[who])]
                                      for who in ("punctual", "nearest"))
        self.assertGreater(crews_b - crews_a, 0.7 * (a - b))
        self.assertLess(abs(a - b - less), 0.35 * less)

    def test_each_cost_stands_under_its_name(self):
        """The nation again, with the costs written out here in cents."""
        run = json.loads(t.RUN.read_text(encoding="utf-8"))
        self.assertEqual(run["months"][0], "2004-01")  # so the 121st month is January 2014
        tons = {area: sum(map(int, wanted[120:264])) for area, wanted in zip(run["areas"], run["wanted"])}
        factors = {area: usual_demands(area) for area in tons}
        for name, rule, costs in (
            ("yards_a_truck_year", {}, (7_781, 3_749_860)),
            ("with_nearest", {"dispatcher": "nearest"}, (7_781, 3_749_860)),
            ("with_trucks_half_as_dear", {}, (7_781, 1_874_930)),
            ("with_trucks_twice_as_dear", {}, (7_781, 7_499_720)),
            ("with_half_the_paid_hour", {}, (3_890, 3_749_860)),
            ("with_waiting_crews_free", {"crew": 0}, (7_781, 3_749_860)),
            ("with_waiting_crews_twice_as_dear", {"crew": 1200}, (7_781, 3_749_860)),
            ("with_cold_joints_free", {"joint": 0}, (7_781, 3_749_860)),
            ("with_cold_joints_twice_as_dear", {"joint": 5000}, (7_781, 3_749_860)),
        ):
            found = t.nation(played(**rule), factors, tons, *costs)
            self.assertEqual(TABLE["checks"]["nation"][name], str(found), name)
        self.assertEqual(len(TABLE["checks"]["nation"]), 10)
        mean = sum(tons[row[0]] * int(row[2]) for row in TABLE["areas"]) / sum(tons.values())
        self.assertAlmostEqual(int(TABLE["checks"]["nation"]["mean_of_areas"]), mean, delta=0.51)

    def test_other_years_of_seasons(self):
        """The seasons of 2004 to 2013, and a fleet that meets every month of 2014 to 2025 by itself."""
        rule, moved, earlier = played(), [], t.seasons(range(2004, 2014))[0]
        yards = float(TABLE["usual_yards_a_day"])
        for area, _, now, *_ in TABLE["areas"]:
            demands = [round(f * round(yards) / yards) for f in earlier[area]]
            if rule.covers(demands):
                then = int(t.of_a_year(rule, demands)[1]["yards_a_truck_year"])
                moved.append(100 * abs(int(now) - then) / then)
        said = TABLE["checks"]["seasons_of_2004_to_2013"]
        self.assertEqual(int(said["areas"]), len(moved))
        self.assertAlmostEqual(int(said["largest_change_percent"]), max(moved), delta=0.6)
        single = TABLE["checks"]["single_months"]
        self.assertGreater(int(single["areas"]), 40)
        # A mean of twelve years is flatter than any of them, so it asks for fewer trucks.
        self.assertLess(int(single["every_month"]), int(single["mean_season"]))
        # Again for its areas, with the working days of each month counted here.
        run = json.loads(t.RUN.read_text(encoding="utf-8"))
        days = [100 * len(t.weather.days(f"{year}-{month:02}")[0])
                for year in range(2014, 2026) for month in range(1, 13)]
        every, wanted = t.Rule(grid(tuple(fd.SEEDS))[0]["punctual"], days), dict(zip(run["areas"], run["wanted"]))
        demands, tons = {}, {}
        for area, cement in wanted.items():
            some = list(map(int, cement[120:264]))
            daily = [100 * c / d for c, d in zip(some, days)]
            means = [sum(some[y:y + 12]) / sum(days[y:y + 12]) * 100 for y in range(0, 144, 12)]
            found = [100 * round(100 * d / means[n // 12]) for n, d in enumerate(daily)]
            if every.covers(found):
                demands[area], tons[area] = found, sum(some)
        self.assertEqual(int(single["areas"]), len(demands))
        self.assertLess(abs(int(single["every_month"]) - t.nation(every, demands, tons, years=12)), 3)
        self.assertLess(int(single["mean_season"]) / int(single["every_month"]), 1.1)

    def test_what_was_measured(self):
        measured = TABLE["checks"]["measured"]
        self.assertEqual((measured["loads_a_driver_day"], measured["yards_a_paid_hour"]), ("3.1", "3.1"))
        # 630 round trips of 114 minutes against 5,380 yards at 3.1 an hour.
        self.assertEqual(int(measured["out_percent_of_paid_time"]), round(100 * 630 * 1.9 / (5380 / 3.1)))

    def test_no_best_day_lies_at_an_end(self):
        """In no month of any area the best number of drivers is the least or the most that was played."""
        for rule in (played(name) for name in ("punctual", "nearest")):
            for area, _ in TABLE["seasons"]:
                demands = usual_demands(area)
                n, years = rule.best(demands)
                self.assertEqual({rule.at_an_end(c, d) for c, d in zip(years[n][1], demands)}, {0}, area)

    def test_the_areas_are_listed_as_they_are_answered(self):
        for area, *listed in (TABLE["areas"][n] for n in (0, 13, 27, 41, 54)):
            found = [t.answer(TABLE, {"area": area, "dispatcher": name}) for name in ("punctual", "nearest")]
            self.assertEqual(listed, [said[key] for said in found for key in ("trucks", "yards_a_truck_year")], area)

    def test_the_answer_adds_up(self):
        """The year worked out again from its months, and the worth of a truck by trying every number of drivers."""
        said = t.answer(TABLE, {"area": "Ohio", "yards-a-day": "700"})
        n, days = int(said["trucks"]), [float(d) for d in TABLE["working_days"]]
        yards, shifts = (sum(d * int(row[k]) for d, row in zip(days, said["months"])) for k in (2, 3))
        self.assertAlmostEqual(yards / n, int(said["yards_a_truck_year"]), delta=6)
        self.assertAlmostEqual(yards / n / float(said["yards_a_paid_hour"]) / int(said["paid_hours_a_truck_year"]), 1,
                               delta=0.02)
        self.assertGreater(float(said["loads_a_driver_day"]) * shifts * 10, yards)  # a truck holds ten yards
        self.assertLess(float(said["loads_a_driver_day"]) * shifts * 7, yards)
        for _, percent, poured, drivers in said["months"]:
            self.assertAlmostEqual(int(poured) / (7 * int(percent)), 1, delta=0.03)
            self.assertLessEqual(int(drivers), n)
        by_demand = sorted((int(row[1]), int(row[3])) for row in said["months"])
        self.assertEqual((by_demand[-1][1], by_demand[0][1]), (n, min(d for _, d in by_demand)))

        rule = played()
        usual = float(TABLE["usual_yards_a_day"])
        demands = [round(float(f) * 100 * 700 / usual) for f in dict(TABLE["seasons"])["Ohio"]]

        def dollars(trucks):
            best = [max(e for k in range(1, trucks + 1) if (e := rule.earns(k, d, t.HOUR)) is not None)
                    for d in demands]
            return sum(d * e for d, e in zip(days, best)) / 100_000 - trucks * t.OWN / 100
        top = dollars(n)
        steps = [int(trucks) - n for trucks, _ in said["other_fleets"]]
        self.assertEqual(steps, list(range(steps[0], 13, 4)))
        self.assertIn(steps[0], (-12, -8))  # fewer than these were not played for a business of this size
        for trucks, loses in said["other_fleets"]:
            self.assertAlmostEqual(top - dollars(int(trucks)), int(loses), delta=5002)
            self.assertEqual(int(loses) % 10_000, 0)
        near = [k for k in range(n - 8, n + 9) if top - dollars(k) <= t.OWN / 100 + 0.5]
        self.assertEqual([str(near[0]), str(near[-1])], said["nearly_as_good"])

    def test_the_weight_of_an_area_is_its_cement(self):
        """Two areas, one of them with nine tenths of the cement: the nation lies near it."""
        rule, two = played(), {area: usual_demands(area) for area in ("Minnesota", "Florida")}
        cold, warm = (int({row[0]: row[2] for row in TABLE["areas"]}[area]) for area in two)
        # Trucks add up, not yards for each truck: a harmonic mean.
        found = t.nation(rule, two, {"Minnesota": 9 * 10**6, "Florida": 10**6})
        self.assertAlmostEqual(found, 10 / (9 / cold + 1 / warm), delta=2)

    def test_questions_outside_are_refused(self):
        for args, why in (({"area": "North Dakota", "yards-a-day": "150"}, "demand"),
                          ({"area": "Florida", "yards-a-day": "5000"}, "demand"),
                          ({"area": "Minnesota", "paid-hour": "1", "own-year": "1000"}, "more"),
                          # Without the two assumed prices hardly any truck is worth having.
                          ({"area": "Florida", "crew-hour": "0", "joint-cost": "0"}, "fewer"),
                          ({"area": "Minnesota", "crew-hour": "0", "joint-cost": "0"}, "fewer")):
            with self.assertRaises(t.Refusal) as caught:
                t.answer(TABLE, args)
            self.assertEqual(str(caught.exception), why, args)

    def test_dearer_trucks_make_smaller_fleets(self):
        def trucks(**args):
            return int(t.answer(TABLE, {"area": "Minnesota", **args})["trucks"])
        self.assertLess(trucks(**{"own-year": "90000"}), trucks())
        self.assertLess(trucks(**{"yards-a-day": "600"}), trucks())
        self.assertLess(trucks(**{"crew-hour": "0"}), trucks())
        self.assertLess(trucks(**{"joint-cost": "0"}), trucks())
        self.assertGreater(trucks(dispatcher="nearest"), trucks())


if __name__ == "__main__":
    unittest.main()
