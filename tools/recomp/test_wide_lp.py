"""The known answers for `fconc_core::wide_lp` follow from wide_lp.py, and its proof refuses a changed answer."""
import importlib.util
from pathlib import Path
import unittest

PATH = Path(__file__).resolve().with_name("wide_lp.py")
spec = importlib.util.spec_from_file_location("wide_lp", PATH)
wide_lp = importlib.util.module_from_spec(spec)
spec.loader.exec_module(wide_lp)


class KnownAnswers(unittest.TestCase):
    def test_the_file_is_what_the_program_writes(self):
        self.assertEqual(wide_lp.PATH.read_text(), wide_lp.build())

    def test_no_lot_can_hold_more_than_all_of_it(self):
        for oxides, _ in wide_lp.LOTS:
            self.assertLessEqual(sum(oxides) * 1.06 + 0.02, 100)

    def test_a_changed_answer_is_not_proved(self):
        cost, rows = wide_lp.raw_mix(5, 5, 3)
        kind, point, weights = wide_lp.solve(cost, rows)
        self.assertTrue(wide_lp.proved(cost, rows, kind, point, weights))
        for values in (point, weights):
            at = next(i for i, value in enumerate(values) if value)
            values[at] += 1
            self.assertFalse(wide_lp.proved(cost, rows, kind, point, weights))
            values[at] -= 1


if __name__ == "__main__":
    unittest.main()
