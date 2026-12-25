#!/usr/bin/env python3
"""Tests of tools/twin/run_table.py: US cement run month by month from what each area wants."""

import importlib.util
import json
import math
from pathlib import Path
import random
import statistics
import sys
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("run_table", HERE / "run_table.py")
r = importlib.util.module_from_spec(spec)
sys.modules["run_table"] = r
spec.loader.exec_module(r)
sw = r.sw

TABLE = json.loads(r.TABLE.read_text(encoding="utf-8"))
FITS = TABLE["checks"]["fits"]
RECORD = r.Record()
CENTS = ((0, 1000), (500, 500), (1000, 0))  # two districts and a port, two areas


def world(cents=CENTS, kilns=2, freight=5):
    return sw.World([list(row) for row in cents], kilns, freight)


def flat(tons, months=r.SPAN):
    return [[t] * months for t in tons]


class Record(unittest.TestCase):
    def test_the_months_are_usgss_own(self):
        cells = r.sh.read_archive()
        at = r.MONTHS.index("2009-05")
        for name in ("Kansas", "Florida", "Missouri"):
            d = RECORD.districts.index(name)
            self.assertEqual(RECORD.sold[d][at], cells["1A", name]["2009-05"])
            self.assertEqual(RECORD.made[d][at], cells["4", name]["2009-05"])
            j = RECORD.areas.index(name)
            both = cells["2A", name]["2009-05"] + (cells["2B", name]["2009-05"] or 0)
            self.assertEqual(RECORD.wanted[j][at], both)
        self.assertEqual((len(RECORD.areas), len(RECORD.districts), len(RECORD.ports)), (55, 18, 31))
        self.assertEqual({len(row) for row in [*RECORD.wanted, *RECORD.sold, *RECORD.made]}, {len(r.MONTHS)})

    def test_the_areas_take_what_the_sources_ship_but_for_the_part_that_goes_abroad(self):
        for t in range(len(r.MONTHS)):
            took = sum(row[t] for row in RECORD.wanted)
            sent = sum(row[t] for row in RECORD.sold) + RECORD.imports[t]
            self.assertTrue(0.955 < took / sent < 1.0, (r.MONTHS[t], took / sent))

    def test_a_year_before_the_start_and_its_yearbook(self):
        at = r.january(2010)
        supply, demand = RECORD.base(at)
        self.assertEqual(supply[0], sum(RECORD.sold[0][at - 12:at]))
        self.assertAlmostEqual(sum(supply[18:]), sum(RECORD.imports[at - 12:at]), delta=31)
        self.assertEqual(demand[3], sum(RECORD.wanted[3][at - 12:at]))
        # Houston's part of the imports is that of the yearbook of 2009.
        ports = sw.last_printed(sw.read(sw.IMPORTS), "port")
        all_of = sum(int(ports[p, 2009]["tons"]) for p in RECORD.ports if (p, 2009) in ports)
        i = RECORD.ports.index("Houston-Galveston, TX")
        part = int(ports["Houston-Galveston, TX", 2009]["tons"]) / all_of
        self.assertAlmostEqual(supply[18 + i] / sum(supply[18:]), part, delta=1e-6)
        self.assertEqual([RECORD.yearbook(r.january(y)) for y in (2006, 2023, 2024, 2026)], [2005, 2022, 2023, 2023])
        self.assertEqual(RECORD.yearbook(len(r.MONTHS)), 2023)

    def test_a_month_that_is_not_on_record_repeats_the_one_a_year_before(self):
        at = r.january(2025)
        rows = RECORD.demand(at)
        self.assertEqual(rows[0][:20], RECORD.wanted[0][at:])
        self.assertEqual(rows[0][20:], RECORD.wanted[0][at + 8:at + 12])
        ahead = RECORD.demand(len(r.MONTHS))
        self.assertEqual(ahead[7], RECORD.wanted[7][-12:] * 2)
        more = RECORD.demand(len(r.MONTHS), 10, RECORD.areas[7])
        self.assertEqual(more[7], [t * 110 // 100 for t in ahead[7]])
        self.assertEqual(more[:7] + more[8:], ahead[:7] + ahead[8:])


class Rule(unittest.TestCase):
    pull = [sw.STRONG, sw.STRONG // 2, sw.STRONG // 3]

    def go(self, demand, use, memory, months=r.SPAN):
        """A run in a small world whose twelve months before the start were all alike."""
        w, usual = world(), [300_000_000, 100_000_000]
        sent = w.sent(self.pull, usual)
        before = flat(sent[:2], 12)
        whole = 12 * sum(sent), 12 * sum(usual)
        return sent, r.shipped(w, self.pull, before, whole, flat(demand, months), use, memory)

    def test_if_the_areas_want_the_same_everybody_ships_the_same(self):
        sent, (sold, imports) = self.go([300_000_000, 100_000_000], 40, 6)
        for run, usual in zip([*sold, imports], sent):
            for tons in run:
                self.assertAlmostEqual(tons, usual, delta=2)

    def test_without_the_second_number_all_who_sell_in_an_area_lose_the_same_share(self):
        sent, (sold, imports) = self.go([240_000_000, 80_000_000], 0, 3)
        for run, usual in zip([*sold, imports], sent):
            for tons in run:
                self.assertAlmostEqual(tons / usual, 0.8, delta=1e-4)

    def test_a_run_worked_out_in_another_way(self):
        wanted, use, memory = [150_000_000, 90_000_000], 30, 6
        sent, (sold, imports) = self.go(wanted, use, memory)
        near = [[math.exp(-c / 500) for c in row] for row in CENTS]
        kept = [1.0, 1.0]
        for k in range(r.SPAN):
            pull = [p * math.exp(-use * (n - 1) / 5) for p, n in zip(self.pull, kept)] + [self.pull[2]]
            tons = [sum(d * pull[i] * near[i][j] / sum(p * n[j] for p, n in zip(pull, near))
                        for j, d in enumerate(wanted)) for i in range(3)]
            for run, true in zip([*sold, imports], tons):
                self.assertAlmostEqual(run[k] / true, 1, delta=1e-4)
            kept = [n + (t / s - n) / memory for n, t, s in zip(kept, tons, sent)]

    def test_the_ports_give_way_by_and_by_and_the_longer_the_memory_the_later(self):
        parts = {}
        for memory in (3, 24):
            _, (_, imports) = self.go([240_000_000, 80_000_000], 30, memory)
            parts[memory] = imports
        self.assertEqual(parts[24], sorted(parts[24], reverse=True))
        # A short memory goes a little too far at first, and then back.
        self.assertEqual(parts[3][:5], sorted(parts[3][:5], reverse=True))
        self.assertLess(max(parts[3][5:]) / min(parts[3][5:]), 1.03)
        self.assertEqual(parts[3][0], parts[24][0])
        self.assertTrue(all(a < b for a, b in zip(parts[3][1:], parts[24][1:])))

    def test_after_a_long_time_it_is_the_split_of_the_program_for_years(self):
        sent, (sold, imports) = self.go([240_000_000, 80_000_000], 30, 3)
        made = sent[:2], sum(sent[:2]), sum(sent[:2])
        years, _ = world().after(self.pull, [240_000_000, 80_000_000], made, sent[:2], sent[:2], 30)
        for run, tons in zip([*sold, imports], years):
            self.assertAlmostEqual(run[-1] / tons, 1, delta=3e-3)

    def test_the_season_of_the_year_before_does_not_count_as_a_change(self):
        w, usual = world(), [300_000_000, 100_000_000]
        season = [1 + 0.5 * math.sin(k / 6 * math.pi) for k in range(12)]
        demand = [[round(t * f) for f in season * 2] for t in usual]
        months = [w.sent(self.pull, [row[k] for row in demand]) for k in range(12)]
        before = [[m[i] for m in months] for i in range(2)]
        whole = sum(map(sum, months)), sum(sum(row[:12]) for row in demand)
        sold, imports = r.shipped(w, self.pull, before, whole, demand, 40, 3)
        for k in range(r.SPAN):
            for tons, usual in zip((sold[0][k], sold[1][k], imports[k]), months[k % 12]):
                self.assertAlmostEqual(tons / usual, 1, delta=1e-4)

    def test_clinker_by_hand(self):
        at = 72
        made, sold = [1000 + t % 12 for t in range(at)], [100] * at
        # Sales as ever: every month as ever. A fifth less from the start on: after three months all of it.
        self.assertEqual(r.clinker(made, sold, at, [100] * 24), [1000 + k % 12 for k in range(24)])
        less = r.clinker(made, sold, at, [80] * 24)
        for k, true in enumerate((1 - 0.2 / 3, 1 - 0.4 / 3, 0.8, 0.8)):
            self.assertEqual(less[k], int((1000 + k) * true))
        # Only five years before the start count for the shape, and only the last one for the level.
        old = [9_000_000 if t < 12 else 3 * tons if t < 60 else tons for t, tons in enumerate(made)]
        self.assertEqual(r.clinker(old, sold, at, [100] * 24), [1000 + k % 12 for k in range(24)])
        # One January of five was twice as good, but the year as a whole was like the others.
        once = [*made]
        once[60] = 2000
        found = r.clinker(once, sold, at, [100] * 24)
        self.assertEqual(found[:12], found[12:])
        self.assertAlmostEqual(sum(found[:12]), sum(once[60:]), delta=12)
        self.assertAlmostEqual(found[0] / found[1], 1200 / 1001, delta=1e-3)

    def test_clinker_that_was_withheld_is_left_out(self):
        at, sold = 72, [100] * 72
        made = [1000 + t % 12 for t in range(at)]
        made[60] = made[36] = None
        self.assertEqual(r.clinker(made, sold, at, [100] * 24), [1000 + k % 12 for k in range(24)])
        with self.assertRaisesRegex(r.Refusal, "no year is known"):
            r.clinker([None] * at, sold, at, [100] * 24)


STARTS = (2006, 2009, 2012), (2016, 2019, 2022)


class Planted(r.Record):
    """Made-up months that follow the rule with numbers that are known, in two years after each of STARTS.

    In the other years every source pulls as ever, so each start has a plain year before it."""

    def __init__(self, freight, use, memory, seed=1, noise=0.0):
        rng, months = random.Random(seed), len(r.MONTHS)
        self.districts, self.ports = [f"d{i}" for i in range(5)], [f"p{i}" for i in range(4)]
        self.areas = [f"a{j}" for j in range(12)]
        at = [(rng.random() * 30, rng.random() * 30) for _ in range(9 + 12)]
        self.cents = [[round(100 * math.dist(a, b)) for b in at[9:]] for a in at[:9]]
        w = sw.World(self.cents, 5, freight)
        pull = [round(sw.STRONG * math.exp(-1.5 * rng.random())) for _ in range(9)]
        size = [rng.uniform(1e6, 4e6) for _ in self.areas]
        kept, level, rows = [1.0] * 5, [1.0] * 12, []
        self.wanted = [[] for _ in self.areas]
        begun = {r.january(y) for years in STARTS for y in years}
        for t in range(months):
            since = min((t - b for b in begun if b <= t), default=r.SPAN)
            if since == 0 or since >= r.SPAN:
                kept = [1.0] * 5
            swing = (1 + 0.3 * math.sin((t % 12 - 3) / 6 * math.pi)) * (1 + 0.35 * math.sin(t / 19))
            level = [max(0.5, min(1.6, v + rng.gauss(0, 0.02))) for v in level]
            demand = [round(x * v * swing) for x, v in zip(size, level)]
            now = [round(p * math.exp(-use * (n - 1) / freight)) for p, n in zip(pull, kept)] + pull[5:]
            sent = w.sent(now, demand)
            if since < r.SPAN:
                kept = [n + (x / rows[t - since - 12 + since % 12][i] - n) / memory
                        for i, (n, x) in enumerate(zip(kept, sent))]
            rows.append([round(x * math.exp(rng.gauss(0, noise))) for x in sent])
            for row, d in zip(self.wanted, demand):
                row.append(d)
        self.sold = [[row[i] for row in rows] for i in range(5)]
        self.made = [[t * 9 // 10 for t in row] for row in self.sold]
        self.imports = [sum(row[5:]) for row in rows]
        self.by_port = {y: [sum(row[i] for row in rows[12 * (max(y, 2004) - 2004):][:12]) for i in range(5, 9)]
                        for y in range(2003, sw.LAST + 1)}


def fitted(record):
    known, halves = {}, r.HALVES
    r.HALVES = STARTS
    try:
        for freight in r.FREIGHT:
            known |= r.solve(record, freight, [*STARTS[0], *STARTS[1]])
        return r.check_fits(record, known)
    finally:
        r.HALVES = halves


class Fits(unittest.TestCase):
    def test_numbers_that_were_planted_are_found_in_both_halves(self):
        for freight, use, memory in ((5, 30, 12), (8, 20, 6)):
            for fit in fitted(Planted(freight, use, memory)):
                self.assertEqual((fit["freight"], fit["use"], fit["memory"]), (str(freight), str(use), str(memory)))
                self.assertLess(max(map(float, fit["misplaced"]["this"])), 0.3)
                self.assertGreater(float(fit["misplaced"]["freight_alone"][1]), 2)
                # The kilns' clinker is nine tenths of the sales, but the rule knows them only over three months.
                self.assertLess(max(map(float, fit["clinker"]["this"])), 8)

    def test_where_slack_does_not_matter_no_price_is_found_for_it(self):
        for fit in fitted(Planted(8, 0, 6, seed=3, noise=0.05)):
            self.assertIn(fit["use"], ("0", "10"))
            for h in (0, 1):
                self.assertAlmostEqual(float(fit["misplaced"]["this"][h]),
                                       float(fit["misplaced"]["freight_alone"][h]), delta=0.4)

    def test_no_half_is_judged_with_its_own_numbers(self):
        early, late = ["2006", "2014"], ["2016", "2024"]
        self.assertEqual([(f["fitted_on"], f["judged_on"]) for f in FITS], [(early, late), (late, early)])
        # The last run of the early half ends before the first of the late half begins.
        self.assertEqual(r.january(2014) + r.SPAN, r.january(2016))
        self.assertLessEqual(r.january(2024) + r.SPAN, len(r.MONTHS))

    def test_the_simple_rules_by_hand(self):
        sold = [*RECORD.sold, RECORD.imports]
        nation = [sum(row[t] for row in RECORD.wanted) for t in range(len(r.MONTHS))]
        for fit in FITS:
            for h in (0, 1):
                same = step = tons = usual = made = like = 0
                for year in range(int(fit["judged_on"][0]), int(fit["judged_on"][1]) + 1):
                    for k in range(12 * h, 12 * h + 12):
                        t, b = 12 * (year - 2004) + k, 12 * (year - 2005) + k % 12
                        tons += sum(row[t] for row in sold)
                        same += sum(abs(row[t] - row[b]) for row in sold)
                        step += sum(abs(row[t] - row[b] * nation[t] / nation[b]) for row in sold)
                        for row in RECORD.made:
                            before = [row[b - 12 * i] for i in range(5) if b - 12 * i >= 0]
                            before = [x for x in before if x is not None]
                            if row[t] is not None:
                                made += row[t]
                                usual += abs(row[t] - sum(before) / len(before))
                                like += abs(row[t] - (row[b] if row[b] is not None else row[b - 12]))
                for part, name, wrong, of in (("misplaced", "same", same, tons), ("misplaced", "in_step", step, tons),
                                              ("clinker", "usual", usual, made), ("clinker", "same", like, made)):
                    self.assertAlmostEqual(float(fit[part][name][h]), 100 * wrong / of, delta=0.052, msg=(name, h))

    def test_the_errors_of_the_yearly_sums_by_hand(self):
        checks = TABLE["checks"]
        self.assertEqual([row["start"] for row in checks["runs"]], [str(y) for y in (*r.HALVES[0], *r.HALVES[1])])
        nation = [sum(row[t] for row in RECORD.wanted) for t in range(len(r.MONTHS))]
        real = {"kilns": [sum(row[t] for row in RECORD.sold) for t in range(len(r.MONTHS))], "imports": RECORD.imports}
        errors = {key: {name: ([], []) for name in ("this", "same", "in_step")}
                  for key in ("kilns", "imports", "clinker")}
        demand = []
        for row in checks["runs"]:
            at = r.january(int(row["start"]))
            answer = r.answer(TABLE, RECORD, row["start"])["run"]
            for h in (0, 1):
                of = range(at + 12 * h, at + 12 * h + 12)
                demand.append(100 * (sum(nation[t] for t in of) / sum(nation[at - 12:at]) - 1))
                year = answer["years"][h]
                for key in ("kilns", "imports", "clinker"):
                    # The command's answer for these years is the judged run.
                    if year[key]["really"] is not None:
                        off = 100 * (int(year[key]["tons"]) / int(year[key]["really"]) - 1)
                        self.assertAlmostEqual(float(row[key][h]), off, delta=0.051, msg=(row["start"], key, h))
                    errors[key]["this"][h].append(abs(float(row[key][h])))
                for key, tons in real.items():
                    true = sum(tons[t] for t in of)
                    errors[key]["same"][h].append(100 * abs(sum(tons[at - 12:at]) / true - 1))
                    step = sum(tons[at - 12 + k] * nation[t] / nation[at - 12 + k] for k, t in enumerate(of))
                    errors[key]["in_step"][h].append(100 * abs(step / true - 1))
                # Clinker of the districts that show it in every month of the year.
                shown = [made for made in RECORD.made if None not in [made[t] for t in of]]
                true = sum(made[t] for made in shown for t in of)
                same = step = 0
                for made in shown:
                    for b, t in enumerate(of, at - 12):
                        tons = made[b] if made[b] is not None else made[b - 12]
                        same += tons
                        step += tons * nation[t] / nation[b]
                errors["clinker"]["same"][h].append(100 * abs(same / true - 1))
                errors["clinker"]["in_step"][h].append(100 * abs(step / true - 1))
        for key, names in errors.items():
            for name, both in names.items():
                for h, found in enumerate(both):
                    mean, worst = map(float, checks["off"][key][name][h])
                    self.assertEqual(len(found), 18)
                    self.assertAlmostEqual(mean, sum(found) / 18, delta=0.12, msg=(key, name, h))
                    self.assertAlmostEqual(worst, max(found), delta=0.12, msg=(key, name, h))
        self.assertEqual(checks["demand"], [str(round(min(demand))), str(round(max(demand)))])

    def judged(self):
        """(place of January, answer, {district: its months}) of each judged run."""
        for row in TABLE["checks"]["runs"]:
            run = r.answer(TABLE, RECORD, row["start"])["run"]
            yield r.january(int(row["start"])), {d["name"]: {k: list(map(int, d[k])) for k in ("sold", "clinker")}
                                                 for d in run["districts"]}

    def test_the_miss_of_each_district_by_hand(self):
        errors = {d["name"]: [[0, 0], [0, 0]] for d in TABLE["districts"]}
        for at, run in self.judged():
            for name, sold, made in zip(RECORD.districts, RECORD.sold, RECORD.made):
                for i, (mine, true) in enumerate(((run[name]["sold"], sold), (run[name]["clinker"], made))):
                    for a in (0, 12):
                        year = true[at + a:at + a + 12]
                        if None not in year:
                            errors[name][i][0] += abs(sum(mine[a:a + 12]) - sum(year))
                            errors[name][i][1] += sum(year)
        for d in TABLE["districts"]:
            for shown, (off, tons) in zip(d["miss"], errors[d["name"]]):
                self.assertAlmostEqual(float(shown), 100 * off / tons, delta=0.051, msg=d["name"])

    def test_what_a_run_says_of_stocks_by_hand(self):
        stock = json.loads(r.st.TABLE.read_text(encoding="utf-8"))
        counted = {(row["district"], int(row["year"])): row for row in stock["years"]}
        mine, none = [], []
        for at, run in self.judged():
            year = 2004 + at // 12
            for name, sold, made in zip(RECORD.districts, RECORD.sold, RECORD.made):
                if all((name, y) in counted for y in range(year - 1, year + 2)) and None not in made[at - 12:at]:
                    ratio, sales = float(counted[name, year - 1]["cement_per_clinker"]), sum(sold[at - 12:at])
                    # What goes in and out beside clinker made and cement sold is as in the year before.
                    rest = sales - ratio * sum(made[at - 12:at])
                    up = ratio * sum(run[name]["clinker"]) - sum(run[name]["sold"]) + 2 * rest
                    # From the count at the start of the first year, by its own yearbook, to the end of the second.
                    true = int(counted[name, year + 1]["stock"][-1]) - int(counted[name, year]["stock"][0])
                    mine.append(abs(up - true) / sales * 365)
                    none.append(abs(true) / sales * 365)
        shown = TABLE["checks"]["stocks"]
        self.assertEqual(shown["counted"], str(len(mine)))
        self.assertAlmostEqual(float(shown["run"]), statistics.median(mine), delta=0.06)
        self.assertAlmostEqual(float(shown["no_change"]), statistics.median(none), delta=0.06)

    def test_the_words_follow_from_the_numbers(self):
        checks = TABLE["checks"]
        for fit in FITS:
            simple = [fit["misplaced"][name] for name in ("same", "in_step", "follow")]
            # "nearer than the rules that know no places, in both years of the runs"
            for h in (0, 1):
                self.assertLess(float(fit["misplaced"]["this"][h]), 0.8 * min(float(x[h]) for x in simple))
            # "In the first year freight alone does nearly as well, and the other two earn their place in the second."
            first, second = (float(fit["misplaced"]["freight_alone"][h]) - float(fit["misplaced"]["this"][h])
                             for h in (0, 1))
            self.assertTrue(-0.2 < first < 1.2 and 0.6 < second > first)
        # "It helps when sales fall by much. Since 2016 it was no better than to repeat the usual months."
        late, early = (fit["clinker"] for fit in FITS)
        for h in (0, 1):
            self.assertLess(float(early["this"][h]), 0.95 * min(float(x[h]) for n, x in early.items() if n != "this"))
            self.assertLess(abs(float(late["this"][h]) - float(late["usual"][h])), 0.3)
        for key, rules in checks["off"].items():
            for name, rule in rules.items():
                for h in (0, 1):
                    self.assertGreaterEqual(float(rule[h][0]), float(rules["this"][h][0]), (key, name, h))
        # "too much from abroad in 2008 and 2009 and in the runs of 2011 to 2013, and since 2021 too little"
        runs = {int(row["start"]): row for row in checks["runs"]}
        self.assertTrue(all(float(x) > 30 for x in runs[2008]["imports"]))
        self.assertTrue(all(float(x) > 3 for y in (2011, 2012, 2013) for x in runs[y]["imports"]))
        for y in range(2021, 2025):
            self.assertTrue(all(float(x) < -4 for x in runs[y]["imports"]))
            self.assertTrue(all(float(x) > 0 for x in runs[y]["kilns"]))
        # "it nearly always has a little too much clinker made"
        late = [float(x) for y in r.HALVES[1] for x in runs[y]["clinker"]]
        self.assertGreater(sum(x > 0 for x in late), 0.9 * len(late))
        self.assertLess(max(map(abs, late)), 7)
        # Following by half is as near or nearer since 2016, and before that much farther off in the years.
        late, early = ([[float(x) for x in row] for row in half["parts"]] for half in checks["part"])
        self.assertEqual([half["judged_on"][0] for half in checks["part"]], ["2016", "2006"])
        for rows in (late, early):
            self.assertEqual([row[0] for row in rows], [0, 0.5, 1])
        self.assertTrue(late[1][1] < late[2][1] and late[1][2] < late[2][2])
        self.assertTrue(early[2][2] < 0.5 * early[1][2] < 0.5 * early[0][2])
        # The half and the full are those of the fits and of the runs.
        for fit, rows in zip(FITS, (late, early)):
            self.assertAlmostEqual(rows[2][1], sum(map(float, fit["clinker"]["this"])) / 2, delta=0.2)
            years = [abs(float(x)) for y in r.HALVES[rows is late] for x in runs[y]["clinker"]]
            self.assertAlmostEqual(rows[2][2], sum(years) / len(years), delta=0.06)
        self.assertGreater(float(checks["stocks"]["run"]), float(checks["stocks"]["no_change"]))
        near = {tuple(row[:3]): float(row[3]) for row in checks["near"]}
        ahead = TABLE["starts"][-1]
        self.assertEqual(min(near.values()), near[ahead["freight"], ahead["use"], ahead["memory"]])
        self.assertGreater(len(near), 2)
        self.assertLess(max(near.values()) - min(near.values()), 0.115)
        for f in (*FITS, ahead):
            self.assertIn(int(f["freight"]), r.FREIGHT[1:-1])
            self.assertIn(int(f["use"]), r.USE[1:-1])
            self.assertIn(int(f["memory"]), r.MEMORY[1:-1])

    def test_a_run_of_a_judged_year_has_the_numbers_of_the_other_half(self):
        by_year = {fit["judged_on"][0]: fit for fit in FITS}
        for start in TABLE["starts"]:
            year, mine = int(start["month"][:4]), [start[k] for k in ("freight", "use", "memory", "fitted_on")]
            judged = start["month"].endswith("-01") and year != 2015 and year < 2025
            if judged:
                other = by_year["2006" if year < 2015 else "2016"]
                self.assertEqual(mine, [other[k] for k in ("freight", "use", "memory", "fitted_on")])
                first, last = map(int, mine[3])
                self.assertTrue(year + 1 < first or year > last + 1, start["month"])
            else:
                self.assertEqual(mine, [TABLE["starts"][-1][k] for k in ("freight", "use", "memory", "fitted_on")])
                self.assertEqual(mine[3], ["2006", "2024"])


class Questions(unittest.TestCase):
    def test_every_ton_that_is_wanted_is_shipped_by_somebody(self):
        for start, percent, area in ((None, None, None), (None, "-50", None), (None, "50", None), ("2008", None, None),
                                     ("2025", "50", "Florida"), (None, "-50", "Texas, southern"), ("2006", "-1", None)):
            run = r.answer(TABLE, RECORD, start, percent, area)["run"]
            at = len(r.MONTHS) if start is None else r.january(int(start))
            supply, wanted = RECORD.base(at)
            for k in range(r.SPAN):
                sent = int(run["kilns"][k]) + int(run["imports"][k])
                self.assertAlmostEqual(sent, int(run["demand"][k]) * sum(supply) / sum(wanted), delta=100)
                self.assertAlmostEqual(int(run["kilns"][k]), sum(int(d["sold"][k]) for d in run["districts"]), delta=0)
                self.assertEqual(int(run["clinker"][k]), sum(int(d["clinker"][k]) for d in run["districts"]))

    def test_a_run_with_the_demand_of_the_year_before_repeats_that_year(self):
        run = r.answer(TABLE, RECORD)["run"]
        self.assertEqual((run["start"], run["known"], run["beside"]), ("2026-09", "0", "the_year_before"))
        for year in run["years"]:
            self.assertEqual(year["demand"]["change_percent"], "0.0")
            for key in ("kilns", "imports", "clinker"):
                self.assertLess(abs(float(year[key]["change_percent"])), 0.5)
        self.assertEqual(set(run["really"]["kilns"]), {None})

    def test_what_really_happened_is_usgss_count(self):
        run = r.answer(TABLE, RECORD, "2025")["run"]
        at = r.january(2025)
        self.assertEqual(run["known"], "20")
        for k in range(r.SPAN):
            true = [str(sum(row[at + k] for row in RECORD.sold)), str(RECORD.imports[at + k])] if k < 20 else [None] * 2
            self.assertEqual([run["really"]["kilns"][k], run["really"]["imports"][k]], true)
        first, second = run["years"]
        self.assertEqual(first["kilns"]["really"], str(sum(int(x) for x in run["really"]["kilns"][:12])))
        self.assertIsNone(second["kilns"]["really"])
        self.assertEqual(first["kilns"]["beside"], str(sum(sum(row[at - 12:at]) for row in RECORD.sold)))

    def test_months_that_were_withheld_are_not_counted_as_nothing(self):
        # Two months of a district's clinker in 2022: no sum of that year, and none to compare a run of 2023 with.
        year = r.answer(TABLE, RECORD, "2022")["run"]["years"][0]
        self.assertIsNone(year["clinker"]["really"])
        self.assertIsNotNone(year["kilns"]["really"])
        year = r.answer(TABLE, RECORD, "2023")["run"]["years"][0]["clinker"]
        self.assertEqual((year["beside"], year["change_percent"]), (None, None))
        self.assertIsNotNone(year["really"])

    def test_all_and_only_the_same_way(self):
        plain = r.answer(TABLE, RECORD)["run"]
        for change in (-20, 20):
            run = r.answer(TABLE, RECORD, None, str(change))["run"]
            self.assertEqual(run["beside"], "the_run_without_the_change")
            for mine, other in zip(run["years"], plain["years"]):
                for key in ("demand", "kilns", "imports", "clinker"):
                    self.assertEqual(mine[key]["beside"], other[key]["tons"])
                    self.assertEqual(float(mine[key]["change_percent"]) > 0, change > 0)
            # Ports move more than kilns, and more in the second year than in the first.
            first, second = run["years"]
            moved = [abs(float(y["imports"]["change_percent"])) for y in (first, second)]
            self.assertLess(moved[0], moved[1])
            self.assertLess(abs(float(second["kilns"]["change_percent"])), moved[0])

    def test_districts_that_would_need_more_kilns_are_named(self):
        run = r.answer(TABLE, RECORD, None, "50")["run"]
        begin = TABLE["starts"][-1]
        full = [d["name"] for d, most in zip(run["districts"], begin["capacity"])
                if any(sum(map(int, d["clinker"][a:a + 12])) > int(most) for a in (0, 12))]
        self.assertEqual(run["too_full"], full)
        self.assertGreater(len(full), 0)
        self.assertEqual(r.answer(TABLE, RECORD, None, "-20")["run"]["too_full"], [])

    def test_what_cannot_be_asked(self):
        for asked, words in (({"start": "2005"}, "from 2006"), ({"start": "2027"}, "from 2006"),
                             ({"area": "Florida"}, "goes with"),
                             ({"percent": "0"}, "not 0"), ({"percent": "51"}, "not 0"), ({"percent": "+5"}, "not 0"),
                             ({"percent": "5", "area": "Hawaii"}, "no area")):
            with self.assertRaisesRegex(r.Refusal, words):
                r.answer(TABLE, RECORD, **asked)

    def test_it_follows_the_crash_with_numbers_from_other_years(self):
        run, at = r.answer(TABLE, RECORD, "2008")["run"], r.january(2008)
        self.assertEqual(run["fitted_on"], ["2016", "2024"])
        second = run["years"][1]
        for key, rows in (("kilns", RECORD.sold), ("imports", [RECORD.imports]), ("clinker", RECORD.made)):
            tons, true = int(second[key]["tons"]), sum(row[t] for row in rows for t in range(at + 12, at + 24))
            self.assertEqual(second[key]["really"], str(true))
            before = sum(row[t] for row in rows for t in range(at - 12, at))
            # Of the way from 2007 to 2009 it goes at least four fifths and not much too far.
            self.assertTrue(0.8 < (before - tons) / (before - true) < 1.1, (key, before, tons, true))


class Table(unittest.TestCase):
    def test_it_is_rebuilt_byte_for_byte(self):
        table = r.build()
        self.assertEqual(r.encode(table), r.TABLE.read_bytes())
        self.assertEqual(r.answers(table, RECORD), r.ANSWERS.read_bytes())

    def test_the_record_in_the_table_is_the_archives(self):
        self.assertEqual([[int(t) for t in row] for row in TABLE["wanted"]], RECORD.wanted)
        self.assertEqual([int(t) for t in TABLE["imports"]], RECORD.imports)
        for d, sold, made in zip(TABLE["districts"], RECORD.sold, RECORD.made):
            self.assertEqual([int(t) for t in d["sold"]], sold)
            self.assertEqual([t and int(t) for t in d["clinker"]], made)

    def test_the_pulls_of_a_start_send_what_was_sent(self):
        self.assertEqual([s["month"] for s in TABLE["starts"]], [*(f"{y}-01" for y in range(2006, 2027)), "2026-09"])
        for begin in TABLE["starts"][::7]:
            at = r.MONTHS.index(begin["month"]) if begin["month"] in r.MONTHS else len(r.MONTHS)
            supply, demand = RECORD.base(at)
            sent = sw.World(RECORD.cents, 18, int(begin["freight"])).sent([int(p) for p in begin["pull"]], demand)
            for tons, true in zip(sent, supply):
                self.assertAlmostEqual(tons * sum(supply) / sum(demand), true, delta=0.002 * true + 5)


if __name__ == "__main__":
    unittest.main()
