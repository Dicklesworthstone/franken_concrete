"""Tests of the reference kiln model: python3 test_kiln1d.py (numpy; about 15 s)."""
import json
import math
import pathlib
import unittest

import numpy as np

import kiln1d
from kiln1d import Kiln, at, errors, shell_points

CASES = pathlib.Path(__file__).resolve().parents[1] / "cases"
ELIZABETH, MUGHER = (json.loads((CASES / f"kiln-{n}.json").read_text()) for n in ("elizabeth", "mugher"))
_kept = {}


def plant(name):
    """Mugher with its own wall and every input as printed; Elizabeth with the heat it cannot place left out."""
    if name not in _kept:
        case, close = (MUGHER, False) if name == "mugher" else (ELIZABETH, True)
        _kept[name] = Kiln(case, 60).fit(close=close)
    return _kept[name]


class TwoStreams(Kiln):
    """Two streams of constant heat capacity that touch through a constant conductance: the textbook exchanger."""

    GAS_W_K, BED_W_K = 3.0e4, 4.5e4  # W/K
    TO_TOP, FROM_TOP = 1.2e3, 4.0e3  # W/mK, gas to the bed's surface and surface to its inside
    GAS_IN, BED_IN = 1500.0, 1100.0  # K

    def __init__(self, cells, along):
        super().__init__(MUGHER, cells, along=along, calcined_at_inlet=1.0, dust_kg_per_kg_clinker=0.0,
                         meal_c=self.BED_IN - 273.15)
        self.burnt = 0 * self.burnt
        self.air_heat = self.GAS_W_K * (self.GAS_IN - 298.15)

    def gas_heat(self, flow, t):
        return self.GAS_W_K * (t - 298.15)

    def bed_heat(self, t, ext, dust=0.0):
        return self.BED_W_K * (t - 298.15) + 0 * dust

    def exchange(self, tg, tb, tw, co2, top):
        none = {name: 0 * tg for name in ("gas_wall", "rad_bed", "rad_wall", "wall_bed")}
        return {"gas_bed": self.TO_TOP * (tg - top), "sink": self.FROM_TOP * (top - tb), **none}

    def cooled(self):
        """Share of the greatest possible drop that the gas makes."""
        return (self.GAS_IN - self.solve().u[0][-1] * 1e3) / (self.GAS_IN - self.BED_IN)

    @classmethod
    def exact(cls, length, along):
        n = length / (1 / cls.TO_TOP + 1 / cls.FROM_TOP) / cls.GAS_W_K
        r = cls.GAS_W_K / cls.BED_W_K
        if along:
            return (1 - math.exp(-n * (1 + r))) / (1 + r)
        e = math.exp(-n * (1 - r))
        return (1 - e) / (1 - r * e)


class Exact(unittest.TestCase):
    def test_two_streams_match_the_textbook_in_both_directions(self):
        for along in (False, True):
            answer = TwoStreams.exact(66.0, along)
            miss = [TwoStreams(n, along).cooled() - answer for n in (60, 120, 240)]
            self.assertLess(abs(miss[2]), 0.004)
            for coarse, fine in zip(miss, miss[1:]):
                self.assertAlmostEqual(coarse / fine, 2.0, delta=0.05)  # first order in the cell's length
            self.assertLess(abs(2 * miss[2] - miss[1]), 2e-5)  # and what is left goes to zero

    def test_a_kiln_that_runs_the_wrong_way_misses_the_counterflow_answer(self):
        # The published shells cannot catch this kiln (see below), so the exact answer has to.
        wrong = TwoStreams(240, True).cooled() - TwoStreams.exact(66.0, False)
        self.assertLess(wrong, -0.15)


class Properties(unittest.TestCase):
    def test_gas_heat_contents_match_the_janaf_tables_at_1000_k(self):
        for gas, kj in (("co2", 33.397), ("h2o", 26.000), ("n2", 21.463), ("o2", 22.703)):
            self.assertAlmostEqual(float(at(kiln1d.GAS[gas], 1000.0)) / 1e3, kj, delta=0.02)

    def test_calcite_reacts_between_its_equilibrium_temperatures(self):
        low, high = Kiln(ELIZABETH, 10).window["calcite"]
        self.assertAlmostEqual(high, 20474 / math.log(4.137e7) - 273.15, places=6)
        self.assertLess(low, high)
        self.assertLess(Kiln(MUGHER, 10).window["calcite"][1], high)  # thinner air at 2,468 m

    def test_residence_time_is_the_published_formula(self):
        k = Kiln(MUGHER, 60)
        by_hand = 1.77 * math.sqrt(40) * 66 / (math.degrees(math.atan(0.035)) * (4.4 - 2 * 0.23) * 3.855)
        self.assertAlmostEqual(k.minutes, by_hand, places=9)
        self.assertAlmostEqual(k.saeman_minutes / k.minutes, 1.13, delta=0.03)  # a second theory, bed depth and all


class Plants(unittest.TestCase):
    def test_heat_in_is_heat_out(self):
        for name in ("mugher", "elizabeth"):
            self.assertLess(abs(plant(name).balance()), 1e-6)

    def test_the_fitted_wall_gives_back_each_zone(self):
        self.assertLess(plant("mugher").misfit, 0.01)
        self.assertLess(plant("elizabeth").misfit, 0.01)
        self.assertAlmostEqual(plant("elizabeth").discharge(), 1450, delta=0.02)

    def test_twice_the_cells_move_the_answer_by_a_few_degrees(self):
        fine = Kiln(MUGHER, 120).fit(close=False)
        self.assertLess(abs(fine.discharge() - plant("mugher").discharge()), 5)
        self.assertLess(abs(fine.u[0][-1] - plant("mugher").u[0][-1]) * 1e3, 8)

    def test_a_kiln_without_its_brick_does_not_have_the_published_shell(self):
        spread = shell_points(MUGHER)[2].std()
        for coating in (1.0, 0.0):
            k = Kiln(MUGHER, 60, brick_thickness_m=0.0)
            k.wall = plant("mugher").wall * coating
            self.assertGreater(errors(k.solve())[0], 1.5 * spread)

    def test_the_published_shell_cannot_tell_which_way_the_bed_moves(self):
        # A limit of the data, kept here so that nobody reads a good shell as proof of the inside of the kiln.
        k = Kiln(MUGHER, 60, along=True)
        k.wall = plant("mugher").wall
        self.assertLess(errors(k.solve())[0], 0.5 * shell_points(MUGHER)[2].std())
        self.assertGreater(k.u[0][-1] - plant("mugher").u[0][-1], 0.2)  # yet its gas leaves over 200 K hotter
        self.assertLess(abs(k.balance()), 1e-6)  # and it balances

    def test_an_answer_that_did_not_settle_is_an_error(self):
        with self.assertRaises(RuntimeError):
            Kiln(MUGHER, 60).solve(most=3)
        with self.assertRaises(RuntimeError):
            Kiln(MUGHER, 60, secondary_air_c=float("nan")).solve()


if __name__ == "__main__":
    unittest.main()
