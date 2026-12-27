"""Tests of `leaks.py`: the invented morning by hand, clean bills, and the files that the program is held to."""
import copy
from fractions import Fraction
import json
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import leaks


def right_bills(book, billing):
    """Each delivered load billed for the most that was due, and nothing else. An order whose size or contract is open
    gets no line for its size."""
    clock, lines, trips = leaks.Clock(billing["clock"]), [], leaks.tickets(book)
    small = {}
    for entry in trips:
        contract = next(iter(leaks.covering(entry, billing, clock)), None)
        entry["contract"], entry["end"] = contract and contract["contract_id"], leaks.ended(entry)
        if contract is None or entry["end"][0] != "yes":
            continue
        for charge, (told, _) in leaks.due(entry, entry["end"][1], contract, clock).items():
            if told and told[1]:
                lines.append((entry["id"], charge, told[1]))
        if contract["short_load"] and contract["short_load"]["per"] == "order":
            small.setdefault((entry["order"], contract["contract_id"]), (entry["id"], contract))
    for (order, _), (ticket, contract) in small.items():
        fee = leaks.size_fee(order, contract, trips)
        if fee and fee[1]:
            lines.append((ticket, "short_load", fee[1]))
    rows = [{"ticket_id": ticket, "charge": charge, "quantity": "1", "usd_each": leaks.money(amount),
             "usd": leaks.money(amount)} for ticket, charge, amount in lines]
    return dict(billing, invoices=[{"invoice_id": "I", "lines": rows}], credits=[])


class Leaks(unittest.TestCase):
    def test_the_files_are_the_ones_that_it_writes(self):
        for name, text in leaks.files().items():
            self.assertEqual((leaks.FOLDER / name).read_text(), text, name)

    def test_the_morning_by_hand(self):
        book = json.loads(leaks.MORNING.read_text())
        found = leaks.answer(book, json.loads((leaks.FOLDER / "morning.json").read_text()))
        rows = {(item["ticket_ids"][0][-2:], item["kind"], item["charge"]): item["usd"] for item in found["items"]}
        self.assertEqual(rows, {
            ("1b", "charge_missing", "after_hours"): "50.00",      # a Saturday
            ("1b", "credit_without_cause", "haul"): "25.00",
            ("1e", "billed_short", "concrete"): "27.00",           # 9 yd3 at $118 instead of $121
            ("22", "billed_over", "concrete"): "60.50",            # 8 yd3 billed and 7.5 signed for
            ("22", "charge_missing", "waiting"): "6.00",           # 33 minutes, and 4 for each of 7.5 yd3 are free
            ("22", "charge_missing", "returned"): "30.00",         # half a cubic yard at $60
            ("28", "ticket_not_billed", None): "801.00"})          # 6 yd3 at $121, haul 25, Saturday 50
        summary = found["summary"]
        self.assertEqual((summary["undercharged_usd"], summary["overcharged_usd"], summary["to_ask_usd"]),
                         ("914.00", "60.50", "25.00"))
        self.assertEqual((summary["delivered"], summary["yd3"], summary["undercharged_usd_per_yd3"]),
                         ("4", "30.5", "29.967"))
        # The refused load was billed and credited in full, so it is no item; the late one was let off $40.
        self.assertEqual([(row["credit_id"], row["cause"]) for row in found["conceded"]], [("K-2", "late")])
        self.assertEqual([(row["ticket_id"] or "")[-2:] for row in found["unsettled"]], ["29", ""])

    def test_clean_bills_give_no_items(self):
        for seed in range(100, 140):
            book, billing = leaks.draw(seed)
            found = leaks.answer(book, right_bills(book, billing))
            kinds = {item["kind"] for item in found["items"]}
            self.assertLessEqual(kinds, {"return_without_reason"}, seed)
            self.assertEqual(found["summary"]["undercharged_usd"], "0.00")
            self.assertEqual(found["summary"]["overcharged_usd"], "0.00")

    def test_a_line_left_out_or_changed_is_found_with_its_amount(self):
        book, billing = leaks.draw(7)
        clean = right_bills(book, billing)
        lines = clean["invoices"][0]["lines"]
        tickets = [line["ticket_id"] for line in lines]
        for place, line in enumerate(lines):
            for change in (-leaks.cents(line["usd"]), 500):
                wrong = copy.deepcopy(clean)
                wrong["invoices"][0]["lines"][place]["usd"] = leaks.money(leaks.cents(line["usd"]) + change)
                items = [item for item in leaks.answer(book, wrong)["items"] if item["usd"]]
                if change == 500:
                    self.assertEqual([(item["kind"], item["usd"]) for item in items], [("billed_over", "5.00")])
                    continue
                # Up to what may be rounded away, which can be all of it.
                least = Fraction(items[0]["due_usd"]["least"]) if items else 0
                self.assertEqual([item["kind"] for item in items], ["billed_short"] * bool(least))
                self.assertIn(line["ticket_id"], items[0]["ticket_ids"] if items else tickets)
                self.assertEqual(sum(Fraction(item["usd"]) for item in items), least)

    def test_the_drawn_answer_has_every_kind(self):
        found = json.loads((leaks.FOLDER / "drawn_answer.json").read_text())
        self.assertEqual({item["kind"] for item in found["items"]}, {
            *leaks.UNDER, *leaks.OVER, "credit_without_cause", "credit_not_borne_out", "return_without_reason"})
        self.assertIn("short_load", {row["charge"] for row in found["unsettled"]})
        self.assertEqual({row["cause"] for row in found["conceded"]}, {"goodwill", "late"})

    def test_the_drawn_loads_have_every_turn_of_a_story(self):
        book, billing = (json.loads((leaks.FOLDER / f"drawn_{name}.json").read_text()) for name in ("loads", "billing"))
        trips, clock = leaks.tickets(book), leaks.Clock(billing["clock"])
        self.assertTrue(any("Split" in entry["after"] for entry in trips))
        # One number for two trips; a print after the arrival; leftover of a ticket in cubic metres.
        self.assertTrue(any(entry["twice"] for entry in trips))
        self.assertTrue(any(entry["own"][0]["event"] == "Arrived" for entry in trips))
        self.assertTrue(any(entry["print"]["quantity"]["unit"] == "m3" and leaks.ended(entry)[0] == "yes"
                            and entry["after"].get("Returned", {}).get("reason_code") == "Leftover" for entry in trips))
        # A small order that lies under two contracts, all of whose loads were delivered.
        of_order = {}
        for entry in trips:
            names = [each["contract_id"] for each in leaks.covering(entry, billing, clock)]
            of_order.setdefault(entry["order"], []).append((names, leaks.ended(entry)))
        self.assertTrue(any(
            {name for names, end in each if end[0] == "yes" for name in names} == {"A", "E"}
            and all(end[0] != "open" for _, end in each) and sum(end[1] or 0 for _, end in each) < 6
            for each in of_order.values()))


if __name__ == "__main__":
    unittest.main()
