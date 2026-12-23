#!/usr/bin/env python3
"""The alarm on dispatchers that know nothing in advance and on some that do (plan §44.21, use 3; BD-108).

    python3 -I test_alarm.py
"""

import multiprocessing
import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import alarm as model  # noqa: E402
import day as world  # noqa: E402
import test_ceiling  # noqa: E402

DAYS = range(1, 7)


def timed(peek_trip, peek_pour):
    """`nearest`, but it times each load by the drawn times that the two rules let it see."""
    def drawn(game, leg, order, load, mean, peek):
        if not peek(order, load):
            return mean
        return world.around(world.draw(game.day.seed, leg, order, load), mean, world.SPREAD[leg])

    def rule(game):
        actions, idle, plants = [], {}, game.day.plants
        for t in sorted(game.trucks.values(), key=lambda t: (t.since, t.number)):
            if t.phase == "idle":
                idle.setdefault(t.plant, []).append(t.number)
        for s in sorted(game.sites.values(), key=lambda s: (s.order.called, s.order.booking)):
            b, left, load = s.order.booking, game.wanted(s), s.loads
            p = min(range(len(plants)), key=lambda p: (world.road(plants[p], s.order.site), p))
            legs = ("batch", world.BATCH), ("yard", world.YARD), ("out", world.out_mean(plants[p], s.order.site))
            while left > 0 and idle.get(p) and game.now < world.CLOSES:
                due = s.order.start + sum(drawn(game, "pour", b, k, world.POUR, peek_pour) for k in range(load))
                if game.now < due - sum(drawn(game, leg, b, load, mean, peek_trip) for leg, mean in legs):
                    break
                actions.append(("load", idle[p].pop(0), b))
                left, load = left - world.CAPACITY, load + 1
        return actions
    return rule


def never(*_):
    return False


def always(*_):
    return True


HONEST = {"nearest": lambda _: world.nearest, "rolling": lambda _: world.rolling, "careless": test_ceiling.careless}
CHEATS = {
    "foreseeing": lambda _: test_ceiling.foreseeing,
    "trips": lambda _: timed(always, never),
    "pours": lambda _: timed(never, always),
}


def played(seed):
    day, logs = world.Day(seed), {}
    for name, policy in (HONEST | CHEATS).items():
        logs[name] = world.play(day, policy(seed)).log
    return day, logs


class SixDays(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        with multiprocessing.get_context("fork").Pool(3) as pool:
            cls.days = pool.map(played, DAYS, chunksize=1)

    def highest(self, name):
        alarm, top = model.Alarm(), 0
        for day, logs in self.days:
            for bet in model.bets(day, logs[name]):
                alarm.bet(*bet)
                top = max(top, alarm.stake)
        return top

    def test_it_is_quiet_for_those_who_know_nothing(self):
        for name in HONEST:
            self.assertLess(self.highest(name), model.LIMIT, name)

    def test_it_catches_those_who_know(self):
        for name in CHEATS:
            self.assertGreaterEqual(self.highest(name), model.LIMIT, name)

    def test_no_bet_looks_at_anything_later(self):
        """A log that ends in any second gives the same leans, in the same order, as the whole log."""
        for name in ("careless", "trips"):
            day, logs = self.days[0]
            log = logs[name]
            whole = [(lean, most) for lean, _, most in model.bets(day, log)]
            self.assertGreater(len(whole), 100)
            for end in range(0, len(log), 97):
                until = [(lean, most) for lean, _, most in model.bets(day, log[:end])]
                self.assertEqual(until, whole[:len(until)], (name, end))
                begun = sum(event[1] in ("sent", "pouring") for event in log[:end])
                self.assertEqual(len(until), begun, "one bet for each load sent and each pour begun")

    def test_every_outcome_lies_within_what_was_said(self):
        for day, logs in self.days:
            for name, log in logs.items():
                for lean, slow, most in model.bets(day, log):
                    self.assertLessEqual(abs(lean), model.UNIT, name)
                    self.assertLessEqual(abs(slow), most, name)


class TheStake(unittest.TestCase):
    def test_what_is_drawn_is_as_often_slow_as_fast(self):
        """Each leg's drawn times are equally likely and lie evenly around the middle that the bets are settled by."""
        for leg, mean in (("batch", world.BATCH), ("yard", world.YARD), ("out", 1053), ("pour", world.pour_mean(5))):
            low, high = model.model.ends(leg, mean)
            drawn = [world.around(number, mean, world.SPREAD[leg]) for number in range(0, 2**32, 2**32 // 9973)]
            self.assertEqual((min(drawn), max(drawn)), (low, high))
            self.assertEqual(sum(2 * spent - (low + high) for spent in range(low, high + 1)), 0)

    def test_two_bets_by_hand(self):
        """The first bet risks nothing, since nothing was won yet. It would have won 1, so the next risks 1 / (10 + 1)."""
        alarm = model.Alarm()
        alarm.bet(model.UNIT, 30, 30)
        self.assertEqual((alarm.stake, alarm.won, alarm.size), (model.START, model.UNIT, model.UNIT))
        alarm.bet(-model.UNIT // 2, -20, 40)
        self.assertEqual(alarm.stake, model.START * (10**12 + 90_909 * 250_000) // 10**12)
        alarm.bet(model.UNIT, -30, 30)
        share = 1_250_000 * 10**6 // (10 * 10**6 + 1_062_500)
        before = model.START * (10**12 + 90_909 * 250_000) // 10**12
        self.assertEqual(alarm.stake, before * (10**12 - share * 10**6) // 10**12)

    def test_the_stake_never_goes_below_zero_or_above_the_cut(self):
        alarm = model.Alarm()
        for _ in range(2_000):
            alarm.bet(model.UNIT, 1, 1)
        self.assertEqual(alarm.stake, model.MOST)
        for _ in range(2_000):
            alarm.bet(model.UNIT, -1, 1)
        self.assertGreaterEqual(alarm.stake, 0)


if __name__ == "__main__":
    unittest.main()
