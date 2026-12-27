"""The problems of solver_oracle.py: its rows on inputs with known answers, and what each family is named for."""
from fractions import Fraction as F
import importlib.util
import json
from pathlib import Path
import unittest

HERE = Path(__file__).resolve()
spec = importlib.util.spec_from_file_location("solver_oracle", HERE.with_name("solver_oracle.py"))
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)
FIXTURES = HERE.parents[2] / "fixtures"
FILE = json.loads(oracle.PATH.read_text())


def read(name):
    return json.loads((FIXTURES / name).read_text())


def least(cost, rows):
    kind, point, proof = oracle.wide_lp.solve(cost, rows)
    assert oracle.wide_lp.proved(cost, rows, kind, point, proof)
    return kind, point, oracle.dot(cost, point) if kind == "Optimal" else None


class Rows(unittest.TestCase):
    def test_a_raw_mix_that_can_be_worked_out_by_hand(self):
        document = read("rawmix/finite.json")
        self.assertEqual(least(*oracle.raw_rows(document)), ("Optimal", [25, 75], 1300))
        document["members"] = document["members"][:1]
        self.assertEqual(least(*oracle.raw_rows(document)), ("Optimal", [50, 50], 1200))

    def test_a_concrete_that_can_be_worked_out_by_hand(self):
        # 300 kg of binder, half of it slag; the stone fills what they, 150 kg of water and 2% of air leave.
        stone = (1 - F("0.02") - F("0.15") - F(150, 3000) - F(150, 2500)) * 2550 / F("1.02")
        point = [150, 150, stone, 150 - F("0.02") * stone]
        cost = 150 * F("0.12") + 150 * F("0.06") + stone * F("0.01") + point[3] * F("0.002")
        self.assertEqual(least(*oracle.concrete_rows(read("mix/absolute_volume.json"))), ("Optimal", point, cost))


class Problems(unittest.TestCase):
    def test_a_hundred_mixes_have_a_least_cost_and_some_have_no_recipe(self):
        kinds = [(problem["command"], problem["highs"]["kind"]) for problem in FILE["mixes"]]
        for command, sizes in (("rawmix solve", oracle.RAW), ("mix solve", oracle.CONCRETE)):
            self.assertEqual(kinds.count((command, "Optimal")), sum(sizes.values()))
            self.assertEqual(kinds.count((command, "Infeasible")), oracle.NONE_KEPT)
        self.assertEqual(sum(kind == "Optimal" for _, kind in kinds), 100)

    def test_each_family_holds_only_its_own(self):
        found = {}
        for problem in FILE["families"]:
            cost = [F(value) for value in problem["cost"]]
            rows = [([F(value) for value in row["a"]], F(row["limit"])) for row in problem["rows"]]
            pivots = []
            kind, point, proof = oracle.wide_lp.solve(cost, rows, pivots)
            self.assertTrue(oracle.wide_lp.proved(cost, rows, kind, point, proof), problem["name"])
            self.assertEqual(kind, problem["kind"])
            self.assertEqual(None if kind != "Optimal" else str(oracle.dot(cost, point)), problem["least_cost"])
            for family in oracle.FAMILIES:
                if oracle.belongs(family, cost, rows, kind, point, pivots):
                    found.setdefault((problem["family"], family), []).append(problem["name"])
        for family in oracle.FAMILIES:
            self.assertEqual(len(found[family, family]), oracle.EACH, family)
        self.assertNotIn(("infeasible", "unbounded"), found)
        self.assertNotIn(("degenerate", "tiny-pivot"), found)
        self.assertNotIn(("degenerate", "ill-conditioned"), found)

    def test_the_condition_number_is_the_known_one(self):
        # Hilbert's matrix of order 5 has 943,656 and that of order 8 has 33,872,791,095.
        for order, known in ((5, 943_656), (8, 33_872_791_095)):
            rows = [[F(1, i + j + 1) for j in range(order)] for i in range(order)]
            self.assertEqual(oracle.spread([(a, sum(a)) for a in rows], [F(1)] * order), known)

    def test_a_program_without_a_least_is_proved_by_a_direction(self):
        cost, rows = [F(-1), F(0)], [([F(1), F(-1)], F(2))]
        kind, point, way = oracle.wide_lp.solve(cost, rows)
        self.assertEqual((kind, point, way), ("Unbounded", [2, 0], [1, 1]))
        self.assertTrue(oracle.wide_lp.proved(cost, rows, kind, point, way))
        for wrong in ([F(1), F(0)], [F(0), F(1)], [F(-1), F(-1)]):
            self.assertFalse(oracle.wide_lp.proved(cost, rows, kind, point, wrong))


class Oracle(unittest.TestCase):
    def test_a_cost_that_is_off_by_a_little_is_another_answer(self):
        told = {"kind": "Optimal", "cost": "1000"}
        self.assertTrue(oracle.same(told, {"kind": "Optimal", "cost": "1000.0000009"}))
        self.assertFalse(oracle.same(told, {"kind": "Optimal", "cost": "1000.0000011"}))
        self.assertFalse(oracle.same(told, {"kind": "Infeasible", "cost": None}))

    def test_highs_still_answers_the_mixes_in_the_same_way(self):
        try:
            oracle.highs_version()
        except ImportError:
            self.skipTest("SciPy, which brings HiGHS, is not at hand")
        for problem in FILE["mixes"]:
            answer = oracle.ask_highs(*oracle.MADE[problem["command"]][1](problem["input"]))
            self.assertTrue(oracle.same(problem["highs"], answer), problem["draw"])


if __name__ == "__main__":
    unittest.main()
