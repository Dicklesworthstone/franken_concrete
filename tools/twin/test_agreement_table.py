"""tools/twin/agreement_table.py: the words of the agreement of 1979 between MSHA and OSHA, and the reading of them."""

import importlib.util
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("agreement_table", ROOT / "tools/twin/agreement_table.py")
tool = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tool)
PAGE = (tool.EXTRACT / tool.source()["file"]).read_bytes()


def read(activity, place=None, side=None):
    return tool.read(activity, place, side)


class Table(unittest.TestCase):
    def test_the_files_are_what_the_program_makes(self):
        import json
        self.assertEqual(tool.TABLE.read_text(encoding="utf-8"),
                         json.dumps(tool.table(), ensure_ascii=False, indent=1) + "\n")
        self.assertEqual(tool.ANSWERS.read_text(encoding="utf-8"), tool.lines(tool.answers()))

    def test_the_words_stand_in_the_page(self):
        text = " ".join(PAGE.decode("utf-8").split())
        for row in tool.table()["clauses"]:
            self.assertIn(f"<p>{row['words']}</p>", text, row["id"])

    def test_the_labels_are_the_places_in_the_page(self):
        places = dict((words, place) for place, words in tool.paragraphs())
        for row in tool.table()["clauses"]:
            place = places[row["words"]]
            self.assertEqual(row["clause"], ".".join(place) if place else "App. A", row["id"])

    def test_another_page_is_refused(self):
        changes = (
            (b"alumina and cement plants.", b"alumina plants."),
            (b"whether or not located on mine property: ", b"if not located on mine property: "),
            (b"<p>Concrete Ready-Mix or Batch Plants</p>", b"<p>Concrete Plants</p>"),
            (b"Dated: March 29, 1979", b"Dated: March 29, 1989"),
            (b"Following is a list indicating mining operations", b"Here is a list indicating mining operations"),
        )
        for old, new in changes:
            self.assertGreater(PAGE.count(old), 0, old)
            with self.assertRaises(tool.Refusal, msg=old):
                tool.table(PAGE.replace(old, new))


class Reading(unittest.TestCase):
    def test_the_four_cases_of_the_plan(self):
        """GATE-REG-03: cement plant, batch plant, off-mine terminal, ready-mix after the stockpile."""
        self.assertEqual(read("cement_plant"), ("MSHA", "cement-plant"))
        for place in (True, False, None):
            self.assertEqual(read("concrete_plant", place), ("OSHA", "concrete-plant"))
            self.assertEqual(read("concrete_plant", place, "after_stockpile"), ("OSHA", "stockpile"))
        self.assertEqual(read("cement_terminal", False), ("OSHA", "concrete-plant"))

    def test_what_the_words_leave_open_stays_open(self):
        self.assertEqual(read("cement_terminal", True), ("undecided", "doubt"))
        self.assertEqual(read("other", False), ("undecided", "doubt"))
        self.assertEqual(read("cement_terminal"), ("missing", None))
        self.assertEqual(read(None, True, "after_stockpile"), ("missing", None))

    def test_every_row_of_the_reading_is_used_and_names_a_clause_of_its_agency(self):
        agencies = {row["id"]: row["agency"] for row in tool.table()["clauses"]}
        used = set()
        for row in tool.answers():
            facts = (row["activity"], row["on_mine_property"], row["work"])
            used.add(next(n for n, want in enumerate(tool.READING)
                          if all(a in ("*", b) for a, b in zip(want, facts))))
            if row["clause"] is None:
                self.assertEqual(row["agency"], "missing")
            elif row["agency"] == "undecided":
                self.assertIsNone(agencies[row["clause"]])
            elif row["work"] != "before_stockpile":
                self.assertEqual(agencies[row["clause"]], row["agency"], facts)
        self.assertEqual(used, set(range(len(tool.READING))))


if __name__ == "__main__":
    unittest.main()
