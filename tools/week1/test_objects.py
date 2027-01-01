#!/usr/bin/env python3
"""The object store: what `verify` reports for good, missing, truncated, altered and lost objects."""
import contextlib
import datetime as dt
import hashlib
import io
import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import objects

NOW = dt.datetime(2026, 12, 22, 17, tzinfo=dt.timezone.utc)
DAY = dt.timedelta(days=1)


class Store(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.stores = [self.root / "a", self.root / "b"]
        self.manifest, self.lost = self.root / "MANIFEST.jsonl", self.root / "losses.jsonl"
        self.sha, rows = {}, []
        for name in ("one.zip", "two.zip", "three.zip"):
            body = name.encode() * 100
            self.sha[name] = hashlib.sha256(body).hexdigest()
            (self.root / name).write_bytes(body)
            objects.put(self.root / name, self.sha[name], f"$BIG_SCRATCH/x/{name}", self.stores)
            rows.append({"source_id": name[:-4], "store": "local", "path": f"$BIG_SCRATCH/x/{name}",
                         "bytes": len(body), "sha256": self.sha[name], "captured_at": "2026-12-01T00:00:00Z"})
        rows.append({"source_id": "in git", "store": "repo", "path": "archive/x", "bytes": 1, "sha256": "c" * 64})
        self.manifest.write_text("".join(json.dumps(r) + "\n" for r in rows))

    def path(self, name, store=0):
        return objects.place(self.stores[store], self.sha[name], name)

    def check(self, now=NOW, full=False, stores=None):
        doc = objects.verify(now, full, stores or self.stores, self.manifest, self.lost)
        return doc["exit"], {o["source_id"]: (o["state"], o["copies"]) for o in doc["objects"]}, doc

    def damage(self, path, body):
        path.chmod(0o644)
        path.write_bytes(body)

    def test_fx_archive_dur_01_one_missing_one_truncated_and_one_altered_object_each_fail(self):
        good = {k: ("Good", 2) for k in ("one", "two", "three")}
        self.assertEqual(self.check()[:2], (0, good))
        same_size = bytearray(self.path("three.zip").read_bytes())
        same_size[7] ^= 1
        for name, do, words in (("one.zip", lambda p: p.unlink(), "missing from"),
                                ("two.zip", lambda p: self.damage(p, p.read_bytes()[:-1]), "bytes, not 700, in"),
                                ("three.zip", lambda p: self.damage(p, bytes(same_size)), "altered in")):
            with self.subTest(name):
                body = self.path(name).read_bytes()
                do(self.path(name))
                code, states, doc = self.check(full=True)
                self.assertEqual((code, states), (8, {**good, name[:-4]: ("Bad", 1)}))
                problem = next(o["problems"] for o in doc["objects"] if o["name"] == name)
                self.assertEqual(len(problem), 1)
                self.assertIn(words, problem[0])
                self.assertTrue(problem[0].endswith(str(self.stores[0])))
                self.damage(self.path(name), body) if self.path(name).exists() else self.path(name).write_bytes(body)
        self.assertEqual(self.check(full=True)[:2], (0, good))

    def test_bytes_are_hashed_again_after_30_days_and_not_before(self):
        self.assertEqual(self.check()[0], 0)
        body = bytearray(self.path("one.zip").read_bytes())
        body[0] ^= 1
        self.damage(self.path("one.zip"), bytes(body))
        self.assertEqual(self.check(NOW + 30 * DAY)[0], 0)
        self.assertEqual(self.check(NOW + 30 * DAY + dt.timedelta(microseconds=1))[0], 8)

    def test_a_loss_record_explains_a_missing_object_but_never_a_damaged_or_present_one(self):
        sha = self.sha["one.zip"]
        lose = lambda digest, cause="scratch was cleaned", by=None: objects.lose(  # noqa: E731
            digest, cause, "a crosswalk", by, NOW, self.stores, self.manifest, self.lost)
        with self.assertRaisesRegex(ValueError, "still in a store"):
            lose(sha)
        for store in (0, 1):
            self.path("one.zip", store).unlink()
        self.assertEqual(self.check()[0], 8)
        for args, words in (((sha, " "), "a cause"), (("d" * 64,), "object of the manifest"),
                            ((sha, "x", sha), "replacement"), ((sha, "x", "e" * 64), "replacement")):
            with self.assertRaisesRegex(ValueError, words):
                lose(*args)
        lose(sha, by=self.sha["two.zip"])
        self.assertEqual(self.check()[:2], (0, {"one": ("Lost", 0), "two": ("Good", 2), "three": ("Good", 2)}))
        with self.assertRaisesRegex(ValueError, "already recorded"):
            lose(sha)
        # The same object with a wrong copy in a store is still reported.
        self.path("one.zip").write_bytes(b"something else")
        self.assertEqual(self.check()[1]["one"], ("Bad", 0))

    def test_put_refuses_wrong_bytes_and_leaves_nothing_behind(self):
        with self.assertRaisesRegex(ValueError, "unexpected bytes"):
            objects.put(self.root / "one.zip", "f" * 64, "one.zip", self.stores)
        self.assertEqual([p.name for p in self.stores[0].rglob("tmp*")], [])
        for digest, name in (("../up", "x"), ("a" * 64, ".."), ("A" * 64, "x")):
            with self.assertRaises(ValueError):
                objects.place(self.stores[0], digest, name)

    def test_a_second_store_that_takes_nothing_costs_the_copy_and_not_the_object(self):
        body = b"only today" * 50
        source, digest = self.root / "new.zip", hashlib.sha256(body).hexdigest()
        source.write_bytes(body)
        # A file where the store's folder should be keeps root out as well, which a folder without rights does not.
        shut = self.root / "shut"
        shut.write_bytes(b"")
        told = io.StringIO()
        with contextlib.redirect_stderr(told):
            done = objects.put(source, digest, "new.zip", [self.stores[0], shut / "store", self.stores[1]])
        self.assertEqual(done, [objects.place(root, digest, "new.zip") for root in self.stores])
        self.assertIn(f"NO COPY in {shut / 'store'}", told.getvalue())
        with self.assertRaises(OSError):
            objects.put(source, digest, "new.zip", [shut / "store", self.stores[0]])

    def test_objects_that_no_row_names_are_mirrored_and_checked_by_their_folder_name(self):
        body = b"a table was built from this" * 40
        digest = hashlib.sha256(body).hexdigest()
        first, second = (objects.place(root, digest, "prices.csv") for root in self.stores)
        first.parent.mkdir()
        first.write_bytes(body)
        self.assertEqual(self.check()[0], 8)
        self.assertEqual(self.check()[1]["-"], ("Bad", 1))
        self.assertEqual(objects.mirror(self.stores, self.manifest), (4, 4))
        self.assertEqual(second.read_bytes(), body)
        self.assertEqual((self.check(full=True)[0], self.check()[1]["-"]), (0, ("Good", 2)))
        changed = b"b" + body[1:]
        for store, wrong, words in ((second, body[:-1], "1079 bytes, not 1080, in"), (first, body[:-1], "1079 bytes, not 1080, in"),
                                    (second, changed, "altered in"), (first, changed, "altered in")):
            with self.subTest(words, store=store):
                self.damage(store, wrong)
                code, states, doc = self.check(full=True)
                self.assertEqual((code, states["-"]), (8, ("Bad", 1)))
                problem = next(o["problems"] for o in doc["objects"] if o["source_id"] == "-")
                self.assertEqual(problem, [f"{words} {store.parents[1]}"])
                self.damage(store, body)
        # A damaged original is not copied over a good one, and a damaged copy is told, not kept quiet.
        self.damage(first, changed)
        with self.assertRaisesRegex(ValueError, "unexpected bytes"):
            objects.mirror(self.stores, self.manifest)
        self.assertEqual(second.read_bytes(), body)

    def test_a_store_that_is_not_there_is_one_line_and_other_faults_stay_visible(self):
        self.stores[1].rename(self.root / "unplugged")
        self.damage(self.path("two.zip"), b"cut")
        doc = self.check()[2]
        self.assertEqual((doc["exit"], doc["volumes"]), (8, 1))
        self.assertEqual(objects.problems(doc, self.stores), [
            f"the store {self.stores[1]} is not there: is its disk attached?",
            f"two two.zip: 3 bytes, not 700, in {self.stores[0]}"])

    def test_the_committed_store_list_is_not_scratch_and_its_objects_are_read_by_digest(self):
        for root in objects.roots():
            self.assertTrue(root.is_absolute())
            self.assertNotIn("scratch", str(root).lower())
            self.assertFalse(str(root).startswith(("/tmp", "/private/tmp", "/var")))
        self.assertGreaterEqual(len(objects.wanted()), 5)
        row = {"sha256": self.sha["one.zip"], "path": f"objects/{self.sha['one.zip']}/one.zip"}
        self.assertEqual(objects.find(row, self.stores), self.path("one.zip"))
        self.path("one.zip").unlink()
        self.assertEqual(objects.find(row, self.stores), self.path("one.zip", 1))


if __name__ == "__main__":
    unittest.main()
