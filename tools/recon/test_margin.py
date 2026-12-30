"""Tests of `margin.py`: the plan's loads by hand, sums that lose nothing, and files in which every turn happens."""
from fractions import Fraction
import json
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import leaks
import margin


def read(name):
    return json.loads((margin.FOLDER / name).read_text())


def cents(text):
    return int(text.replace(".", ""))


COSTS = read("costs.json")


class Margin(unittest.TestCase):
    def test_the_files_are_the_ones_that_it_writes(self):
        for name, text in margin.files().items():
            self.assertEqual((margin.FOLDER / name).read_text(), text, name)

    def test_the_plans_loads_by_hand(self):
        rows = margin.answer(read("plan_loads.json"), read("plan_billing.json"), read("plan_costs.json"))["batches"]
        # KAT-CON-13: yards at $185 less $112, and hours at $78. The small load is billed $913 and gets $30 back.
        by_hand = [Fraction("8.5") * 73 - Fraction("1.65") * 78, 7 * 73 - Fraction("2.4") * 78,
                   883 - 4 * 112 - Fraction("2.15") * 78]
        self.assertEqual([Fraction(row["left_usd"]) for row in rows], by_hand)
        self.assertEqual([row["left_usd"] for row in rows], ["491.80", "323.80", "267.30"])

    def test_the_sums_lose_nothing(self):
        for seed in range(200, 215):
            book, billing = leaks.draw(seed)
            for these in (book, margin.busy(book, 20, 2, 3)):
                found = margin.answer(these, billing, COSTS)
                every = found["summary"]
                self.assertGreater(int(every["batches"]), 5)
                self.assertEqual(cents(every["left_usd"]), cents(every["charged_usd"]) - sum(
                    cents(every[f"{name}_usd"]) for name in ("credited", "materials", "truck", "other")))
                for part in ("orders", "customers"):
                    self.assertEqual(sum(cents(row["left_usd"]) for row in found[part])
                                     + cents(every["between_orders"]["left_usd"]), cents(every["left_usd"]), seed)
                billed = sum(cents(line["usd"]) for invoice in billing["invoices"] for line in invoice["lines"])
                self.assertEqual(cents(every["charged_usd"]) + cents(every["not_counted"]["charged_usd"]), billed)
                hours = [float(row["left_usd_per_truck_hour"]) for row in found["orders"]
                         if row["left_usd_per_truck_hour"]]
                self.assertEqual(hours, sorted(hours))

    def test_a_dearer_price_is_worth_the_yards_that_were_delivered(self):
        book, billing = read("plan_loads.json"), read("plan_billing.json")
        costs, before = read("plan_costs.json"), None
        for price in ("185.00", "190.00"):
            for contract in billing["contracts"]:
                contract["prices"][0]["usd_per_yd3"] = price
            found = margin.answer(book, dict(billing, invoices=[], credits=[]), costs, True)
            left = [cents(row["left_usd"]) for row in found["batches"]]
            if before:
                self.assertEqual([now - then for now, then in zip(left, before)], [4250, 3500, 2000])
            before = left

    def test_every_turn_happens_in_the_files(self):
        drawn, busy, billing = read("drawn_loads.json"), read("busy_loads.json"), read("drawn_billing.json")
        for book in (drawn, busy):
            stays = [margin.stays(family)[0] for family in margin.families(book)]
            self.assertTrue(any(len(each) > 1 for each in stays), "a part in another truck")
            self.assertTrue(any(not each[0].done for each in stays), "no end")
        starts = sorted((stay.truck, stay.since, stay.until, stay.done, max(stay.ways, default=0))
                        for family in margin.families(busy) for stay in margin.stays(family)[0])
        pairs = [(one, two) for one, two in zip(starts, starts[1:]) if one[0] == two[0] and one[3]]
        self.assertTrue(any(two[1] < one[2] for one, two in pairs), "loaded again before it was done")
        self.assertTrue(any(one[2] <= two[1] < one[2] + one[4] for one, two in pairs), "loaded again on its way back")
        for book in (drawn, busy):
            for agreed in (False, True):
                found = margin.answer(book, billing, COSTS, agreed)
                every, rows = found["summary"], found["batches"]
                self.assertTrue(0 < int(every["open"]) < int(every["batches"]))
                self.assertNotEqual(every["nothing_delivered"]["batches"], "0")
                self.assertNotEqual(every["between_orders"]["batches"], "0")
                self.assertTrue(any(len(row["ticket_ids"]) > 1 and row["left_usd"] for row in rows))
                self.assertTrue(any(row["customer_id"] is None for row in found["customers"]))
            self.assertNotEqual(every["open_order_charges"], "0")


if __name__ == "__main__":
    unittest.main()
