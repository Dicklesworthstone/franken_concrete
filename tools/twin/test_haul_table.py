#!/usr/bin/env python3
"""Tests of the least cement haul (GATE-TWIN-HAUL-01, FX-TWIN-HAUL-01; plan §44.26).

The table's totals are added up again from USGS's rows and compared with the census's own published totals. The proof
that no plan travels less is worked out here a second time, and the solver meets every plan of small problems.
`crates/fconc-cli/tests/twin_haul.rs` asks the Rust solver for the losses in `LOSSES`.
"""

import csv
from fractions import Fraction
import importlib.util
import json
import math
from pathlib import Path
import random
import unittest
from unittest import mock

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("haul_table", HERE / "haul_table.py")
ht = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ht)

TABLE = json.loads(ht.TABLE.read_text(encoding="utf-8"))
MARKET = json.loads((ht.ROOT / "archive/twin/market.json").read_text(encoding="utf-8"))
PLANTS = {p["msha_id"]: p for p in json.loads((ht.ROOT / "archive/twin/plants.json").read_text())["plants"]}
ORIGINS, PLACES = TABLE["origins"], TABLE["places"]
SUPPLY = [int(o["tons"]) for o in ORIGINS]
DEMAND = [int(p[2]) for p in PLACES]
VALUES = [int(o["value_m"]) for o in ORIGINS]
COST = ht.costs(ORIGINS, [p[3:] for p in PLACES])
# Cities in no county that share their name with a county of their state.
CITIES = {("MD", "Baltimore city"), ("MO", "St. Louis city"), ("VA", "Fairfax city"), ("VA", "Franklin city"),
          ("VA", "Richmond city"), ("VA", "Roanoke city")}
NAMES = {code: name for name, code in ht.mt.STATES.items()}
MONTHS = [i for i, month in enumerate(MARKET["months"]) if month.startswith("2026")]
# The areas into which USGS divides five states, and how many counties its yearbook names in each.
NAMED = {"California, northern": 8, "California, southern": 4, "Illinois, excluding Chicago": 0,
         "Illinois, metropolitan Chicago": 7, "New York, eastern": 5, "New York, metropolitan": 9,
         "New York, western": 6, "Pennsylvania, eastern": 8, "Pennsylvania, western": 5, "Texas, northern": 23,
         "Texas, southern": 19}
# The 2020 census: 331,449,281 people in the 50 states and D.C., less Alaska's 733,391 and Hawaii's 1,455,271.
PEOPLE = 331_449_281 - 733_391 - 1_455_271
# The least haul in ton-metres after an origin's tons come in through the other ports, each landing the same share more.
LOSSES = {"California": 14_616_551_964_077, "port of Houston-Galveston, TX": 10_144_336_358_992}


def taken():
    """{USGS's area or undivided state: the cement it took}, added up from the months."""
    return {d["destination"]: sum(int(d[kind][i]) for kind in ("portland", "blended") for i in MONTHS)
            for d in MARKET["destinations"] if d["state"] in {p[0] for p in PLACES}}


def after_losing(name):
    """(origins left, their tons) when `name` ships nothing and the ports make up for it."""
    left = [i for i, o in enumerate(ORIGINS) if o["name"] != name]
    lost = next(s for s, o in zip(SUPPLY, ORIGINS) if o["name"] == name)
    ports = [i for i in left if ORIGINS[i]["kind"] == "port"]
    more = dict(zip(ports, ht.shares(lost, [SUPPLY[i] for i in ports])))
    return left, [SUPPLY[i] + more.get(i, 0) for i in left]


def by_hand(cost, supply, demand):
    """The fewest ton-metres of all plans, by trying every way to serve one ton after another."""
    tons = [j for j, d in enumerate(demand) for _ in range(d)]
    states = {tuple(supply): 0}
    for j in tons:
        after = {}
        for left, total in states.items():
            for i, spare in enumerate(left):
                if spare:
                    key = left[:i] + (spare - 1,) + left[i + 1:]
                    after[key] = min(after.get(key, math.inf), total + cost[i][j])
        states = after
    return min(states.values())


class Totals(unittest.TestCase):
    def test_what_is_shipped_is_what_usgs_counted(self):
        first, last = (MARKET["months"].index(m) for m in TABLE["months"])
        self.assertEqual((TABLE["months"], last - first), (["2026-01", "2026-08"], 7))
        shipped = {d["district"]: sum(map(int, d["months"][first:last + 1])) for d in MARKET["shipped_from"]}
        mine = {o["name"]: int(o["tons"]) for o in ORIGINS if o["kind"] == "plants"}
        self.assertEqual({**mine, "Puerto Rico": shipped["Puerto Rico"]}, shipped)
        states = {s["state"]: int(s["ytd"]) for s in MARKET["states"] if s["state"] not in ht.APART}
        self.assertEqual({s: sum(int(p[2]) for p in PLACES if p[0] == s) for s in states}, states)
        self.assertEqual((len(states), sum(SUPPLY), sum(DEMAND)), (49, int(TABLE["tons"]), int(TABLE["tons"])))

    def test_the_ports_share_what_the_plants_did_not_ship(self):
        ports = [o for o in ORIGINS if o["kind"] == "port"]
        landed, cleared = sum(int(o["tons"]) for o in ports), sum(o["cleared"] for o in ports)
        self.assertEqual(landed, 11_654_274)
        for o in ports:
            self.assertLess(abs(int(o["tons"]) - Fraction(landed * o["cleared"], cleared)), 1, o["name"])
        clinker = {r["customs_district"]: int(r["ytd"]) for r in MARKET["clinker_imports"]["by_customs_district"]}
        all_kinds = {r["customs_district"]: int(r["ytd"]) for r in MARKET["imports"]["by_customs_district"]}
        for o in ports:
            name = o["name"].removeprefix(ht.PORT)
            self.assertEqual(o["cleared"], all_kinds[name] - clinker.get(name, 0))

    def test_every_county_counts_once_and_the_people_are_the_census_total(self):
        self.assertEqual(len({(p[0], p[1]) for p in PLACES}), len(PLACES))
        tons_of = {(p[0], p[1]): int(p[2]) for p in PLACES}
        self.assertEqual({k for k in tons_of if (k[0], k[1].removesuffix(" city")) in tons_of.keys() - {k}}, CITIES)
        # Baltimore County has 854,535 people and the city 585,708, so the county takes more.
        self.assertGreater(tons_of["MD", "Baltimore"], tons_of["MD", "Baltimore city"])
        people, areas = ht.counties(), ht.areas(ht.counties())
        rows = {s: people[NAMES[s]] for s in {p[0] for p in PLACES}}
        self.assertEqual((sum(map(len, rows.values())), sum(r[1] for r in sum(rows.values(), []))), (3108, PEOPLE))
        area_tons, seen = taken(), set()
        self.assertEqual((len(area_tons), set(NAMED) - set(area_tons)), (55, set()))
        for state, counties in rows.items():
            of = areas.get(NAMES[state], {})
            for area in {of.get(r[0], NAMES[state]) for r in counties}:
                own = [r for r in counties if of.get(r[0], NAMES[state]) == area]
                whole = sum(r[1] for r in own)
                self.assertEqual(sum(taken_ := [tons_of[state, r[0]] for r in own]), area_tons[area])
                for r, tons in zip(own, taken_):
                    self.assertLess(abs(tons - Fraction(area_tons[area] * r[1], whole)), 1, (area, r[0]))
                seen.add(area)
        self.assertEqual(seen, set(area_tons))

    def test_the_counties_that_the_yearbook_does_not_name_lie_beyond_its_lines(self):
        areas = ht.areas(ht.counties())
        self.assertEqual({a for counties in areas.values() for a in counties.values()}, set(NAMED))
        words = {a: "" for a in NAMED}
        for n, cells in ht.pt.sheet(ht.pt.YEARBOOK_XLSX, 3):
            if n > 4 and cells:
                area = cells.get("A", area if n > 5 else None)
                words[area] += cells["C"]
        with open(ht.PEOPLE, encoding="utf-8-sig") as f:
            at = {(r["STNAME"], r["COUNAME"]): (float(r["LATITUDE"]), float(r["LONGITUDE"])) for r in csv.DictReader(f)}

        def named(area, county):
            return county in [w.strip(" .)") for w in words[area].replace("(", ",").replace(" and ", " ").split(",")]

        for state, axis, far, near in (("California", 0, "northern", "southern"), ("Texas", 0, "northern", "southern"),
                                       ("Pennsylvania", 1, "eastern", "western"), ("New York", 1, "eastern", "western")):
            free = {side: [at[state, c][axis] for c, a in areas[state].items()
                           if a == f"{state}, {side}" and not named(a, c)] for side in (far, near)}
            # Each unnamed county of one side is farther that way than every unnamed county of the other side.
            self.assertGreater(min(free[far]), max(free[near]), state)
        # Which side the Texan kilns are on was read from the same list by hand.
        self.assertLessEqual(ht.pt.TEXAS.items() - {("Mclennan", "Texas, northern")}, areas["Texas"].items())
        self.assertEqual((areas["Texas"]["McLennan"], areas["Texas"]["Harris"]), ("Texas, northern", "Texas, southern"))
        self.assertEqual((areas["Illinois"]["Cook"], areas["Illinois"]["Sangamon"]),
                         ("Illinois, metropolitan Chicago", "Illinois, excluding Chicago"))
        for area, count in NAMED.items():
            state = area.partition(",")[0]
            self.assertEqual(sum(named(area, c) for c in areas[state]), count, area)

    def test_only_a_little_of_the_plants_cement_can_have_left(self):
        away = sum(int(d[kind][i]) for d in MARKET["destinations"] for kind in ("portland", "blended") for i in MONTHS
                   if d["state"] in (None, *ht.APART))
        puerto_rico = next(d for d in MARKET["shipped_from"] if d["district"] == "Puerto Rico")
        most = away - sum(int(puerto_rico["months"][i]) for i in MONTHS)
        self.assertEqual((most, f"{most:,}" in ht.__doc__), (869_676, True))
        self.assertEqual(f"{100 * most / sum(int(o['tons']) for o in ORIGINS if o['kind'] == 'plants'):.1f}", "1.5")

    def test_cement_per_head_differs_nearly_eightfold_between_states(self):
        people = ht.counties()
        heads = {s: sum(int(p[2]) for p in PLACES if p[0] == s) / sum(r[1] for r in people[NAMES[s]])
                 for s in {p[0] for p in PLACES}}
        self.assertEqual((min(heads, key=heads.get), max(heads, key=heads.get)), ("DC", "NE"))
        self.assertTrue(7.5 < max(heads.values()) / min(heads.values()) < 8)


class Ground(unittest.TestCase):
    def test_a_straight_line_is_a_little_shorter_than_the_way_along_the_ground(self):
        ground = {(p[0], p[1]): p[3:] for p in PLACES}
        # The table keeps the file's order within a state, so the rows pair up without their names.
        with open(ht.PEOPLE, encoding="utf-8-sig") as f:
            rows = list(csv.DictReader(f))
        degrees = {}
        for state in {p[0] for p in PLACES}:
            own = [r for r in rows if ht.mt.STATES.get(r["STNAME"]) == state]
            mine = [p for p in PLACES if p[0] == state]
            self.assertEqual([r["COUNAME"] for r in own], [p[1].removesuffix(" city") if (p[0], p[1]) in CITIES
                                                           else p[1] for p in mine])
            for r, p in zip(own, mine):
                degrees[p[0], p[1]] = (float(r["LATITUDE"]), float(r["LONGITUDE"]))
        rng = random.Random(1)
        for _ in range(500):
            a, b = rng.sample(sorted(ground), 2)
            along = ht.pt.geodesic_m(degrees[a], degrees[b])
            straight = 2 * 6371000 * math.sin(along / 2 / 6371000)
            # The earth is no ball: its curve differs by up to a third of a percent from the mean one.
            self.assertAlmostEqual(ht.metres(ground[a], ground[b]), straight, delta=2 + 1e-4 * along, msg=(a, b))
            self.assertLessEqual(ht.metres(ground[a], ground[b]), along + 2)

    def test_every_cement_plant_is_a_site_of_its_own_district(self):
        sites = [(s["id"], o["name"]) for o in ORIGINS if o["kind"] == "plants" for s in o["sites"]]
        wanted = {i for i, p in PLANTS.items() if p["shown_as"] == "cement plant" and p["state"] not in ht.APART}
        self.assertEqual((sorted(i for i, _ in sites), len(sites)), (sorted(wanted), 94))
        in_texas = {PLANTS[i]["county"]: name for i, name in sites if PLANTS[i]["state"] == "TX"}
        self.assertEqual(in_texas, {c: d for c, d in ht.pt.TEXAS.items() if c in in_texas})
        for o in ORIGINS:
            for site in o["sites"]:
                if o["kind"] == "plants":
                    at = PLANTS[site["id"]]["stands"]
                    self.assertEqual(site["at"], ht.on_earth(at["latitude"], at["longitude"]))
                    states = next(d["states"] for d in MARKET["shipped_from"] if d["district"] == o["name"])
                    self.assertIn(PLANTS[site["id"]]["state"], states)

    def test_every_port_lies_near_people_of_its_own_state(self):
        for o in ORIGINS:
            if o["kind"] == "port":
                for site in o["sites"]:
                    near = min(PLACES, key=lambda p: ht.metres(site["at"], p[3:]))
                    self.assertLess(ht.metres(site["at"], near[3:]), 50_000, site["name"])
                    own = min(ht.metres(site["at"], p[3:]) for p in PLACES if p[0] == site["name"][-2:])
                    self.assertLess(own, 50_000, site["name"])


class Least(unittest.TestCase):
    def test_no_plan_can_travel_less(self):
        # Each ton at a place costs at least the cheapest distance plus value; the values paid at the origins come off.
        cheapest = [min(COST[i][j] + VALUES[i] for i in range(len(ORIGINS))) for j in range(len(PLACES))]
        floor = sum(c * d for c, d in zip(cheapest, DEMAND)) - sum(v * s for v, s in zip(VALUES, SUPPLY))
        self.assertEqual(floor, int(TABLE["haul_tm"]))
        self.assertEqual((min(VALUES), ORIGINS[VALUES.index(0)]["name"]), (0, "Missouri"))

    def test_a_plan_reaches_that_floor(self):
        sent, _ = ht.least_haul(COST, SUPPLY, DEMAND)
        self.assertEqual([sum(places.values()) for places in sent], SUPPLY)
        met = [0] * len(PLACES)
        for places in sent:
            for j, tons in places.items():
                self.assertGreater(tons, 0)
                met[j] += tons
        self.assertEqual(met, DEMAND)
        self.assertEqual(sum(t * COST[i][j] for i, p in enumerate(sent) for j, t in p.items()), int(TABLE["haul_tm"]))

    def test_small_problems_against_every_plan(self):
        rng = random.Random(5)
        for case in range(300):
            n, m, tons = rng.randint(1, 4), rng.randint(1, 4), rng.randint(1, 8)
            cost = [[rng.randint(0, 6) for _ in range(m)] for _ in range(n)]
            supply, demand = [0] * n, [0] * m
            for _ in range(tons):
                supply[rng.randrange(n)] += 1
                demand[rng.randrange(m)] += 1
            sent, values = ht.least_haul(cost, supply, demand)
            self.assertEqual(ht.haul(cost, sent), by_hand(cost, supply, demand), case)
            self.assertEqual(ht.proven(cost, supply, demand, values), ht.haul(cost, sent), case)

    def test_the_losses_that_the_rust_solver_is_asked_for(self):
        for name, total in LOSSES.items():
            left, supply = after_losing(name)
            self.assertEqual(ht.solved([COST[i] for i in left], supply, DEMAND)[1], total, name)


class Checks(unittest.TestCase):
    def test_free_ports_travel_less_and_land_as_the_table_says(self):
        checks = TABLE["checks"]["ports"]
        real = {o["name"]: int(o["tons"]) for o in ORIGINS if o["kind"] == "port"}
        chosen = {name: int(tons) for name, tons in checks["chosen"].items()}
        self.assertEqual((chosen.keys(), sum(chosen.values())), (real.keys(), sum(real.values())))
        self.assertEqual(sum(min(real[n], chosen[n]) for n in real), int(checks["tons_where_customs_saw_them"]))
        self.assertLess(int(checks["haul_tm"]), int(TABLE["haul_tm"]))
        # The least haul does better than sending imports to the port nearest to where cement is used.
        self.assertGreater(int(checks["tons_where_customs_saw_them"]), int(checks["same_if_ports_shared_by_nearest_demand"]))

    def test_prices_do_not_follow_the_values(self):
        checks = TABLE["checks"]["prices"]
        value = {o["name"]: int(o["value_m"]) for o in ORIGINS if o["kind"] == "plants"}
        pairs = [(value[name], float(price)) for name, price in checks["dollars_per_t"].items()]
        n = len(pairs)
        ranks = [[sum(other[k] < mine[k] for other in pairs) for mine in pairs] for k in (0, 1)]
        middle = (n - 1) / 2
        like = (sum((a - middle) * (b - middle) for a, b in zip(*ranks))
                / sum((a - middle) ** 2 for a in ranks[0]))
        self.assertEqual((n, f"{like:.3f}"), (18, checks["rank_correlation"]))
        self.assertLess(like, float(checks["needed"]))
        # What chance reaches in one of 20 tries, by trying.
        rng, order, reached = random.Random(2), list(range(n)), 0
        for _ in range(20_000):
            rng.shuffle(order)
            reached += 1 - 6 * sum((i - o) ** 2 for i, o in enumerate(order)) / (n**3 - n) >= float(checks["needed"])
        self.assertAlmostEqual(reached / 20_000, 0.05, delta=0.006)

    def test_two_prices_as_printed_in_the_yearbook(self):
        dollars = TABLE["checks"]["prices"]["dollars_per_t"]
        self.assertEqual((dollars["Colorado and Wyoming"], dollars["Kansas"]), ("187.47", "110.86"))
        # Table 11 prints Maine and New York apart from Pennsylvania: 2,450 at 148.39 and 3,480 at 139 dollars.
        self.assertEqual(dollars["Maine, New York, Pennsylvania"], f"{(2450 * 148.39 + 3480 * 139) / 5930:.2f}")

    def test_people_alone_put_few_tons_in_another_area(self):
        people, areas, tons, checks = ht.counties(), ht.areas(ht.counties()), taken(), TABLE["checks"]["areas"]
        self.assertEqual(int(checks["tons"]), sum(tons[a] for a in NAMED))
        heads = {state: [r[1] for r in people[state]] for state in areas}
        for key, weights in (("tons_in_another_area", heads), ("same_by_ready_mix_jobs", ht.ready_mix_jobs(people))):
            missed = 0
            for state, of in areas.items():
                whole = Fraction(sum(tons[a] for a in set(of.values())), sum(weights[state]))
                for area in set(of.values()):
                    guess = whole * sum(w for r, w in zip(people[state], weights[state]) if of[r[0]] == area)
                    missed += abs(guess - tons[area]) / 2
            self.assertAlmostEqual(int(checks[key]), missed, delta=len(NAMED))
            self.assertLess(missed / int(checks["tons"]), 0.07, key)

    def test_tons_that_follow_ready_mix_jobs_move_far_more_than_the_haul(self):
        people, weights = ht.counties(), ht.ready_mix_jobs(ht.counties())
        with open(ht.COUNTY_JOBS, encoding="utf-8") as f:
            jobs = {r["fipstate"] + r["fipscty"]: int(r["emp"]) for r in csv.DictReader(f) if r["naics"] == "327320"}
        with open(ht.STATE_JOBS, encoding="utf-8") as f:
            whole = {r["fipstate"]: int(r["emp"]) for r in csv.DictReader(f) if r["naics"] == "327320"}
        for state in {NAMES[p[0]] for p in PLACES}:
            all_ = sum(weights[state])
            for row, weight in zip(people[state], weights[state]):
                if row[3] in jobs:
                    self.assertEqual(Fraction(weight, all_), Fraction(jobs[row[3]], whole[row[3][:2]]), row[0])
        checks = TABLE["checks"]["ready_mix_jobs"]
        change = abs(int(checks["haul_tm"]) / int(TABLE["haul_tm"]) - 1)
        self.assertGreater(int(checks["tons_in_another_county"]) / int(TABLE["tons"]), 0.19)
        self.assertLess(change, 0.003)

    def test_cement_used_anywhere_in_its_area_travels_least(self):
        floor = int(TABLE["checks"]["any_spread"]["haul_tm"])
        self.assertLess(floor, int(TABLE["haul_tm"]))
        self.assertLess(floor, int(TABLE["checks"]["ready_mix_jobs"]["haul_tm"]))


class Planted(unittest.TestCase):
    """FX-TWIN-HAUL-01: each mistake is caught."""

    def test_a_value_that_is_wrong_proves_less(self):
        wrong = [VALUES[0] + 40_000, *VALUES[1:]]
        self.assertLess(ht.proven(COST, SUPPLY, DEMAND, wrong), int(TABLE["haul_tm"]))

    def test_a_plan_that_is_not_the_least_is_refused(self):
        crossed = ([{1: 1}, {0: 1}], [0, 0])
        with mock.patch.object(ht, "least_haul", lambda *_: crossed), self.assertRaisesRegex(ht.Refusal, "not proven"):
            ht.solved([[1, 9], [9, 1]], [1, 1], [1, 1])

    def test_tons_that_do_not_add_up_are_refused(self):
        with self.assertRaisesRegex(ht.Refusal, "3 t are shipped and 2 t are taken"):
            ht.least_haul([[1, 2]], [3], [1, 1])

    def test_a_file_with_other_bytes_is_refused(self):
        with mock.patch.object(ht, "PEOPLE", ht.PLACES), self.assertRaisesRegex(ht.Refusal, "not the archived file"):
            ht.counties()

    def test_a_list_of_counties_under_other_headings_is_refused(self):
        with mock.patch.object(ht, "LINES_SHEET", 4), self.assertRaisesRegex(ht.Refusal, "table 2 has other columns"):
            ht.areas(ht.counties())

    def test_more_jobs_in_the_counties_than_in_the_state_are_refused(self):
        people = ht.counties()
        twice = {"Texas": people["Texas"] * 2}
        with self.assertRaisesRegex(ht.Refusal, "Texas have more ready-mix jobs than the state"):
            ht.ready_mix_jobs(twice)

    def test_a_price_table_with_other_columns_is_refused(self):
        with mock.patch.object(ht, "PRICE_COLUMNS", ("C", "G")), self.assertRaisesRegex(ht.Refusal, "other columns"):
            ht.prices(["Kansas"])


if __name__ == "__main__":
    unittest.main()
