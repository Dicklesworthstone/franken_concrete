#!/usr/bin/env python3
"""One ready-mix dispatch day, played by a dispatcher: the reference for `fconc-world` (plan §44.10, BD-099).

This file and the Rust crate were written to one specification, and `tests/reference.rs` requires equal event logs. It
exists so that the engine has a second implementation, and so that a policy can be tried without a build.

    python3 -I day.py play SEED [POLICY]                   the event log and the score of one day
    python3 -I day.py compare FIRST COUNT                  every policy on the same days, and each paired with the next
    python3 -I day.py digests FIRST COUNT                  one line per day and policy, for tests/reference.rs
    python3 -I day.py fork SEED TIME OTHER POLICY          the digest of SEED's day until TIME, then OTHER's
    python3 -I day.py on GROUND ...                        any of these on real ground, like archive/twin/ground.json
    python3 -I day.py test ...                             any of these, and each site tests the slump of every load
    python3 -I day.py us ...                               any of these, with US-sized orders in 10-yard trucks
    python3 -I day.py late ...                             any of these, with sites that are not always ready on time
    python3 -I day.py busy PERCENT ...                     any of these, with so many of the usual orders
    python3 -I day.py trucks COUNT ...                     any of these, with so many trucks
    python3 -I day.py think half|yes|double ...            any of these, and the world goes on while a dispatcher thinks
    python3 -I day.py think yes thoughts COUNT ...         the same with so many tokens of thought before each answer;
                                                           with `allows` after it the two planners allow for them;
                                                           the words go in this order: on GROUND, test, us, late,
                                                           busy PERCENT, trucks COUNT, think PACE, thoughts COUNT
    python3 -I day.py think PACE transcript SEED POLICY    a day's requests of a program outside, and their times
    python3 -I day.py [late] own FILE average POLICY       a supplied day (the input of `fconc gym day`) on mean times
    python3 -I day.py [late] own FILE log POLICY SEED      the same with drawn times
    python3 -I day.py [late] own FILE COUNT POLICY         what so many draws of it do to each order
    python3 -I day.py [late] own FILE fleets POLICY COUNT  and with fewer and more trucks
    python3 -I day.py match FIRST COUNT                    how trucks and crews wait, beside measured pours

Everything is a whole number: seconds since midnight, metres, half cubic yards and cents. Every random number is keyed
by seed, stream, entity and index, so two policies meet the same orders, traffic and pours however they choose.
"""

import contextlib
import functools
import heapq
import itertools
import json
import math
import multiprocessing
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import slump  # noqa: E402


class Alone:
    """Does the work of a pool in this process."""

    @staticmethod
    def map(work, items, chunksize=1):
        return [work(item) for item in items]

    @staticmethod
    def imap(work, items):
        return map(work, items)


@contextlib.contextmanager
def pool(count, method=None):
    """Processes that share the work. A system that has no semaphore left, as when /dev/shm is over its quota, gives none;
    then this process does all of it, more slowly and with the same results."""
    try:
        workers = multiprocessing.get_context(method).Pool(count)
    except OSError:
        yield Alone
        return
    with workers:
        yield workers


# ---------------------------------------------------------------------------------------------------------- the world
HOUR = 3600
OPENS, CLOSES = 5 * HOUR + HOUR // 2, 20 * HOUR  # first shift; no truck is loaded from CLOSES on
SWEEP = 300  # the dispatcher is asked at least this often while it could act
CAPACITY = 17  # half cubic yards that a truck of the toy holds: 8.5 yd3, the average US load of 2023
LIMIT = 90 * 60  # the purchaser refuses a load whose discharge has not begun this long after batching began
MAX_GAP = 45 * 60  # a longer pause inside a pour makes a cold joint
DISPOSE = 15 * 60  # emptying returned concrete at the plant
SHIFT = 10 * HOUR
TRUCKS = 35
PLANTS = ((-13000, -7500), (13000, -7500), (0, 15000))  # metres
REGION = 34000  # sites lie in a square, this far each way from the middle: with it, a load from the nearest plant
# drives 24.6 minutes out and 28.4 back on days 1 to 60, against 25 and 29 in the US (MIT CSHub, 2023)
DETOUR_PCT = 130  # road distance over straight distance
OUT_MM_S, BACK_MM_S = 15020, 12950  # 14 miles in 25 minutes out and in 29 minutes back
BATCH, YARD, POUR, WASH = 360, 660, 960, 480  # mean seconds; POUR is for 8.5 yd3
SPREAD = {"batch": 540_000, "yard": 360_000, "out": 300_000, "pour": 420_000, "wash": 670_000, "back": 300_000}  # ±ppm
STOP_LASTS = HOUR // 2, 2 * HOUR  # a plant that stops, both ends included
SIZES = ((0, 23), (100_000, 38), (200_000, 54), (300_000, 72), (400_000, 94), (500_000, 119), (600_000, 150),
         (700_000, 190), (800_000, 246), (900_000, 342), (950_000, 400), (1_000_000, 400))  # ppm, half cubic yards
ORDERS = 10, 17  # orders of a day with three plants, both ends included
# Orders that give the average US load, 8.5 yd3 in 2023 (NRMCA), in trucks of 10 yd3. Both the trucks' size and the shape
# are assumed: 1 yd3 and an exponential above it, cut at 200. As many orders as give the toy's volume on average.
US_HOLDS, US_ORDERS = 20, (26, 45)
US_SIZES = ((0, 2), (100_000, 8), (200_000, 14), (300_000, 22), (400_000, 31), (500_000, 41),
            (600_000, 53), (700_000, 69), (800_000, 92), (850_000, 108), (900_000, 131), (930_000, 151),
            (960_000, 182), (980_000, 221), (990_000, 260), (995_000, 299), (1_000_000, 400))
# How long after the ordered time a site is ready: 10 minutes on average, an exponential cut at an hour. The mean is set
# by 176 measured pours of less than 20 m3, on 37% of which trucks waited more than 10 minutes (CONTRACT.md).
LATE = ((0, 0), (100_000, 63), (200_000, 134), (300_000, 214), (400_000, 306), (500_000, 416), (600_000, 550),
        (700_000, 722), (800_000, 966), (900_000, 1382), (950_000, 1797), (980_000, 2347), (990_000, 2763),
        (1_000_000, 3600))  # ppm, seconds
LATE_MEAN = 600
STREAMS = ("orders", "site_x", "site_y", "size", "start", "same_day", "called", "cancels", "cancelled", "stops",
           "stopped", "stop_length", "batch", "yard", "out", "pour", "wash", "back", "slump", "weight", "water",
           "ready")

IV = (0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A, 0x510E527F, 0x9B05688C, 0x1F83D9AB, 0x5BE0CD19)
PERMUTE = (2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8)
QUARTERS = ((0, 4, 8, 12), (1, 5, 9, 13), (2, 6, 10, 14), (3, 7, 11, 15),
            (0, 5, 10, 15), (1, 6, 11, 12), (2, 7, 8, 13), (3, 4, 9, 14))


def blake3_word(message):
    """The first four bytes, little-endian, of the BLAKE3 hash of a message of at most 64 bytes."""
    m = [int.from_bytes(message.ljust(64, b"\0")[i:i + 4], "little") for i in range(0, 64, 4)]
    v = [*IV, *IV[:4], 0, 0, len(message), 1 | 2 | 8]  # chunk start, chunk end, root
    for _ in range(7):
        for k, (a, b, c, d) in enumerate(QUARTERS):
            for x, r, s in ((m[2 * k], 16, 12), (m[2 * k + 1], 8, 7)):
                v[a] = (v[a] + v[b] + x) & 0xFFFFFFFF
                t = v[d] ^ v[a]
                v[d] = (t >> r | t << 32 - r) & 0xFFFFFFFF
                v[c] = (v[c] + v[d]) & 0xFFFFFFFF
                t = v[b] ^ v[c]
                v[b] = (t >> s | t << 32 - s) & 0xFFFFFFFF
        m = [m[i] for i in PERMUTE]
    return v[0] ^ v[8]


def draw(seed, stream, entity, index=0):
    """A whole number below 2**32, uniform, fixed by its key alone."""
    key = b"fcworld1" + b"".join(n.to_bytes(8, "little") for n in (seed, STREAMS.index(stream), entity, index))
    return blake3_word(key)


def between(u, low, high):
    """`low` to `high`, both included."""
    return low + (u * (high - low + 1) >> 32)


def slump_off(seed, order, load):
    """How far the slump that a plant gives a load is from what it wanted, in micrometres."""
    return between(draw(seed, "slump", order, load), -slump.TOLERANCE_UM, slump.TOLERANCE_UM)


def along(table, u):
    """What a table of (ppm, value) gives a draw, on straight lines between its rows."""
    ppm = u * 1_000_000 >> 32
    for (q0, v0), (q1, v1) in zip(table, table[1:]):
        if q0 <= ppm < q1:
            return v0 + (v1 - v0) * (ppm - q0) // (q1 - q0)


def ends(leg, mean):
    """The shortest and the longest time that can be drawn; every whole second between them is equally likely."""
    return mean * (1_000_000 - SPREAD[leg]) // 1_000_000, mean * (1_000_000 + SPREAD[leg]) // 1_000_000


def around(u, mean, spread_ppm):
    return between(u, mean * (1_000_000 - spread_ppm) // 1_000_000, mean * (1_000_000 + spread_ppm) // 1_000_000)


class Plant(tuple):
    """A plant on real ground: its point, and in `roads` the metres by road to each site."""


def read_ground(path):
    """([Plant], [(point, new homes)]) of a table like archive/twin/ground.json."""
    with open(path, encoding="utf-8") as f:
        table = json.load(f)
    plants = [Plant(plant["at"]) for plant in table["plants"]]
    for number, plant in enumerate(plants):
        plant.roads = {(x, y): roads[number] for x, y, _, _, roads in table["homes"]}
    return plants, [((x, y), new) for x, y, new, _, _ in table["homes"]]


def road(a, b):
    """Metres by road from a plant to a site."""
    if isinstance(a, Plant):
        return a.roads[b]
    return math.isqrt((a[0] - b[0]) ** 2 + (a[1] - b[1]) ** 2) * DETOUR_PCT // 100


def out_mean(plant, site):
    return road(plant, site) * 1000 // OUT_MM_S


def back_mean(plant, site):
    return road(plant, site) * 1000 // BACK_MM_S


def pour_mean(volume, pace=(POUR, CAPACITY)):
    """`pace` is (seconds, half cubic yards)."""
    return pace[0] * volume // pace[1]


def clock(word):
    """Seconds since midnight of "07:30"."""
    hours, minutes = word.split(":")
    return int(hours) * HOUR + int(minutes) * 60


def half_yards(word):
    whole, _, half = word.partition(".")
    return 2 * int(whole) + {"": 0, "0": 0, "5": 1}[half]


class Order:
    def __init__(self, booking, site, volume, start, called, cancelled, pace=(POUR, CAPACITY), limit=LIMIT, own=False):
        self.booking, self.site, self.volume = booking, site, volume
        self.start, self.called, self.cancelled = start, called, cancelled
        self.pace, self.limit, self.own = pace, limit, own  # own: a supplied order, whose limit rules plants out

    def pours(self, volume):
        return pour_mean(volume, self.pace)

    def served(self, day):
        """The plants that may load for it: of a supplied day those whose mean way leaves `EARLY` before the limit."""
        ways = [day.batch + day.yard + out_mean(plant, self.site) for plant in day.plants]
        return [p for p, way in enumerate(ways) if not self.own or way + EARLY <= self.limit]

    def reach(self, day):
        """Mean seconds from the start of loading to the site from the farthest plant that may load for it. 0 on a drawn
        day, whose region is small."""
        return max((day.batch + day.yard + out_mean(day.plants[p], self.site) for p in self.served(day)), default=0) \
            if self.own else 0


# What an answer costs: so many milliseconds, and so many more for each token of it (plan 27.16, OPEN-GYM-3). The world
# counts the tokens itself, one for every four bytes, and the dispatcher cannot say how long it took.
ANSWER_MS, TOKEN_MS, TOKEN_BYTES = 30_000, 50, 4
PACES = {"half": 1, "yes": 2, "double": 4}  # halves of that cost


def tokens(actions):
    """Of the step that a program outside would send for these actions, without blanks."""
    named = [{kind: {"truck": str(truck), {"load": "order", "return": "plant"}[kind]: str(other)}}
             for kind, truck, other in actions]
    return -(-len(json.dumps({"step": named}, separators=(",", ":"))) // TOKEN_BYTES)


def seconds(pace, count):
    """What an answer of `count` tokens costs, rounded up."""
    return -(-(ANSWER_MS + TOKEN_MS * count) * pace // 2000)


class Day:
    """Everything the dispatcher's choices cannot change."""

    def __init__(self, seed, later=None, ground=None, tests=False, us=False, late=False, busy=100, trucks=None,
                 think=None, thoughts=0, allows=False):
        """`later` = (time, seed2): the same day up to `time`, and another future after it. On real ground there are as
        many trucks and orders for each plant as on the toy's, and sites lie where homes were built. With `tests` a site
        takes only concrete within C94's tolerance for slump, and the plant aims at that (`slump.py`). With `us` the
        orders are as large as US loads suggest, and trucks hold 10 yd3. With `late` a site may be ready only some time
        after the ordered one, and nobody knows when until it is. `busy` is the percentage of the usual orders, and
        `trucks` how many there are in place of the usual ones. With `think`, one of `PACES`, the world goes on while the
        dispatcher thinks, and it thinks `thoughts` tokens before each answer. With `allows` the two planners know how
        long that takes."""
        self.seed, self.later, self.tests, self.late = seed, later, tests, late
        self.think, self.thoughts = think, thoughts
        self.delay = seconds(PACES[think], tokens([]) + thoughts) if think and allows else 0
        self.opens, self.closes, self.varies = OPENS, CLOSES, True
        self.batch, self.yard, self.wash = BATCH, YARD, WASH
        self.holds, self.sizes, (low, high) = (US_HOLDS, US_SIZES, US_ORDERS) if us else (CAPACITY, SIZES, ORDERS)
        self.plants, self.homes = ground or (list(PLANTS), None)
        count, few = len(self.plants), len(PLANTS)
        self.trucks = [(n, n % count, OPENS + n // count % 4 * HOUR // 2)
                       for n in range(TRUCKS * count // few if trucks is None else trucks)]
        low, high = (orders * count // few * busy // 100 for orders in (low, high))
        self.orders = [self._order(b) for b in range(between(draw(seed, "orders", 0), low, high))]
        self.stops = [s for p in range(count) for s in self._stop(p)]

    @classmethod
    def supplied(cls, seed, table, late=False, varies=True):
        """A day of somebody's own plants, trucks and orders, from the input of `fconc gym day`. The seed draws only how
        long things take."""
        day = cls.__new__(cls)
        day.seed, day.later, day.tests, day.late, day.varies = seed, None, False, late, varies
        day.think, day.thoughts, day.delay = None, 0, 0
        day.holds = half_yards(table["truck_holds_yd3"])
        day.batch, day.yard, day.wash = (int(table[key]) * 60 if key in table else usual for key, usual in (
            ("load_minutes", BATCH), ("yard_minutes", YARD), ("wash_minutes", WASH)))
        names = [plant["id"] for plant in table["plants"]]
        day.plants = [Plant((0, 0)) for _ in names]
        for plant in day.plants:
            plant.roads = {}
        groups = [(names.index(g["plant"]), int(g["count"]), clock(g["on_duty"])) for g in table["trucks"]]
        day.trucks = [(n, plant, at) for n, (plant, at) in enumerate(
            (plant, at) for plant, count, at in groups for _ in range(count))]
        day.opens, day.closes = min(at for _, _, at in groups), clock(table["closes"])
        day.orders = []
        for n, o in enumerate(table["orders"]):
            site = (n, 0)  # a name for the place: its ways are supplied
            for name, plant in zip(names, day.plants):
                plant.roads[site] = -(-int(o["drive_minutes"][name]) * 60 * OUT_MM_S // 1000)
            pace = (1800, int(o["yd3_an_hour"])) if "yd3_an_hour" in o else (POUR, CAPACITY)
            called = max(day.opens, clock(o["called"])) if "called" in o else day.opens
            day.orders.append(Order(n, site, half_yards(o["yd3"]), clock(o["start"]), called, None, pace,
                                    int(o["begin_within_minutes"]) * 60, True))
        day.stops = [(names.index(s["plant"]), max(day.opens, clock(s["from"])), clock(s["to"]))
                     for s in table.get("stops", ()) if clock(s["to"]) > day.opens]
        return day

    def _site(self, seed, b):
        if self.homes is None:
            return tuple(between(draw(seed, s, b), -REGION, REGION) for s in ("site_x", "site_y"))
        home = draw(seed, "site_x", b) * sum(new for _, new in self.homes) >> 32
        for site, new in self.homes:
            if home < new:
                return site
            home -= new

    def _order(self, b):
        def make(seed):
            site = self._site(seed, b)
            volume = along(self.sizes, draw(seed, "size", b))
            latest = max(7 * HOUR, min(14 * HOUR, 17 * HOUR - pour_mean(volume)))
            start = between(draw(seed, "start", b), 7 * HOUR, latest) // 900 * 900
            called = OPENS
            if draw(seed, "same_day", b) * 100 >> 32 < 20 and start - 2 * HOUR > OPENS:
                called = between(draw(seed, "called", b), OPENS, start - 2 * HOUR)
            cancelled = None
            if draw(seed, "cancels", b) * 100 >> 32 < 10:
                cancelled = max(called, between(draw(seed, "cancelled", b), start - 3 * HOUR, start + HOUR))
            return Order(b, site, volume, start, called, cancelled)

        now = make(self.seed)
        if self.later is None:
            return now
        time, other = self.later
        then = make(other)
        if now.called > time:  # not known yet, so the whole order may differ
            return then if then.called > time else now
        if now.cancelled is None or now.cancelled > time:
            now.cancelled = then.cancelled if then.cancelled is not None and then.cancelled > time else None
        return now

    def _stop(self, p):
        def make(seed):
            if draw(seed, "stops", p) * 100 >> 32 >= 10:
                return None
            start = between(draw(seed, "stopped", p), 7 * HOUR, 15 * HOUR)
            return p, start, start + between(draw(seed, "stop_length", p), *STOP_LASTS)

        now = make(self.seed)
        if self.later is not None:
            time, other = self.later
            if now is None or now[1] > time:
                then = make(other)
                now = then if then is not None and then[1] > time else None
            elif now[2] > time:
                now = now[0], now[1], time + 1 + (draw(other, "stop_length", p) * HOUR >> 32)
        return [] if now is None else [now]

    def ready(self, order):
        """When the crew can begin."""
        if not self.late:
            return order.start
        if not self.varies:
            return order.start + LATE_MEAN
        at = order.start + along(LATE, draw(self.seed, "ready", order.booking))
        if self.later is not None and at > self.later[0]:
            time, other = self.later
            at = max(time + 1, order.start + along(LATE, draw(other, "ready", order.booking)))
        return at

    def takes(self, leg, order, load, mean, begins):
        """Seconds that one phase takes. It is fixed by the order, the load's number and the leg, not by the truck."""
        if not self.varies:
            return mean
        spent = around(draw(self.seed, leg, order, load), mean, SPREAD[leg])
        if self.later is not None:
            time, other = self.later
            if begins > time:
                return around(draw(other, leg, order, load), mean, SPREAD[leg])
            if begins + spent > time:
                return time + 1 - begins + (draw(other, leg, order, load) * mean >> 32)
        return spent


# --------------------------------------------------------------------------------------------------------- the engine
class Refused(Exception):
    """An action the rules do not allow; nothing changed."""


class Truck:
    __slots__ = ("number", "phase", "since", "plant", "order", "load", "volume", "batched", "on_duty", "full",
                 "loaded", "first", "mixed")

    def __init__(self, number, home, on_duty):
        self.number, self.plant, self.on_duty = number, home, on_duty
        self.phase, self.since = "off duty", 0
        self.order = self.load = self.batched = None
        self.volume, self.full = 0, False
        self.loaded = self.first = self.mixed = None  # when loading ended, the slump at first, when its water is in


class Site:
    """What has happened at one order."""
    __slots__ = ("order", "known", "ready", "cancelled", "sent", "poured", "loads", "queue", "pouring")

    def __init__(self, order):
        self.order, self.known, self.ready, self.cancelled = order, False, False, False
        self.sent = 0  # half cubic yards assigned to trucks and not refused, the poured part included
        self.poured, self.loads = 0, 0
        self.queue, self.pouring = [], None


class Game:
    """`seen()` until it returns None; `act(actions)` after each."""

    def __init__(self, day):
        self.day, self.now, self.log = day, day.opens, []
        self.trucks = {n: Truck(n, home, on_duty) for n, home, on_duty in day.trucks}
        self.sites = {o.booking: Site(o) for o in day.orders}
        self.bays = [None] * len(day.plants)
        self.lines = [[] for _ in day.plants]
        self.stopped = [False] * len(day.plants)
        self.future = []
        self.passed = False  # whether anything happened while the dispatcher thought
        self.owed = 0  # seconds of refused answers, which the next one pays for
        self.answers = self.thought = self.lapsed = 0
        for t in self.trucks.values():
            self._later(t.on_duty, "on duty", t.number)
        for o in day.orders:
            self._later(o.called, "called", o.booking)
            self._later(day.ready(o), "ready", o.booking)
            if o.cancelled is not None:
                self._later(o.cancelled, "cancelled", o.booking)
        for p, start, end in day.stops:
            self._later(start, "stopped", p)
            self._later(end, "resumed", p)
        for at in range(day.opens, day.closes, SWEEP):
            self._later(at, "sweep", 0)

    ORDER = ("loaded", "left", "arrived", "poured", "washed", "back", "disposed", "resumed", "on duty", "called",
             "cancelled", "stopped", "sweep", "mixed", "ready")

    def _later(self, at, what, key):
        heapq.heappush(self.future, (at, self.ORDER.index(what), 0, 0, key))

    def _ends(self, t, what, spent):
        """Two trucks in the same second go in the order of their loads, so a truck's number decides nothing."""
        heapq.heappush(self.future, (self.now + spent, self.ORDER.index(what), t.order, t.load, t.number))

    def _note(self, what, truck=None, order=None, plant=None):
        t = self.trucks[truck] if truck is not None else None
        self.log.append((self.now, what, truck, order if t is None else t.order, None if t is None else t.load,
                         plant, 0 if t is None else t.volume))

    def seen(self):
        """Runs to the next moment at which the dispatcher could do something, or to the end of the day (None)."""
        passed, self.passed = self.passed, False
        if passed and self._could_act():
            return self
        while self.future:
            self._next_second()
            if self._could_act():
                return self
        return None

    def _next_second(self):
        """The next second in which something happens."""
        self.now = self.future[0][0]
        while self.future and self.future[0][0] == self.now:
            _, what, _, _, key = heapq.heappop(self.future)
            getattr(self, "_" + self.ORDER[what].replace(" ", "_"))(key)
        self._start_everything()

    def _could_act(self):
        if any(t.phase == "leaving" for t in self.trucks.values()):
            return True
        return self.now < self.day.closes and any(t.phase == "idle" for t in self.trucks.values()) \
            and any(self.wanted(s) > 0 for s in self.sites.values())

    @staticmethod
    def wanted(site):
        """Half cubic yards of a known order that no truck has been given yet."""
        return site.order.volume - site.sent if site.known and not site.cancelled else 0

    def answer(self, actions, spent=0):
        """("load", truck, booking) or ("return", truck, plant). All of them are checked before any is applied. They are
        applied `spent` seconds later, and until then the world goes on. Returns the trucks whose loads lapsed: their
        order was called off meanwhile, or the plants closed. A refused answer changes nothing, and the next one takes
        its seconds too."""
        spent, self.owed = self.owed + spent, 0
        try:
            self._check(actions)
        except Refused:
            self.owed = spent
            raise
        asked, lapsed = self.now, []
        if spent > 0:
            while self.future and self.future[0][0] <= asked + spent:
                self._next_second()
                self.passed = True
            self.now = asked + spent
        for kind, truck, what in actions:
            if kind == "return":
                self._drive_back(self.trucks[truck], what)
            elif self.now >= self.day.closes or self.wanted(self.sites[what]) <= 0:
                lapsed.append(truck)
            else:
                self._send(self.trucks[truck], self.sites[what])
        for t in self.trucks.values():
            if t.phase == "leaving" and t.since <= asked:  # whoever came since then is asked about next
                self._drive_back(t, t.plant)
        self._start_everything()
        self.answers, self.thought, self.lapsed = self.answers + 1, self.thought + spent, self.lapsed + len(lapsed)
        return lapsed

    def _check(self, actions):
        used, left = set(), {}
        for kind, truck, what in actions:
            t = self.trucks.get(truck)
            if t is None or truck in used:
                raise Refused(f"truck {truck} does not exist or was given two orders")
            used.add(truck)
            if kind == "load":
                if t.phase != "idle":
                    raise Refused(f"truck {truck} is {t.phase}, not idle")
                if self.now >= self.day.closes:
                    raise Refused("the plants are closed")
                s = self.sites.get(what)
                left.setdefault(what, self.wanted(s) if s else 0)
                if left[what] <= 0:
                    raise Refused(f"order {what} needs no more concrete")
                left[what] -= self.day.holds
            elif kind == "return":
                if t.phase != "leaving":
                    raise Refused(f"truck {truck} is {t.phase}, not leaving a site")
                if not 0 <= what < len(self.day.plants):
                    raise Refused(f"there is no plant {what}")
            else:
                raise Refused(f"unknown action {kind}")

    def act(self, actions):
        """The same without a pause."""
        self.answer(actions)

    def _set(self, t, phase):
        t.phase, t.since = phase, self.now

    # ------------------------------------------------------------------------------------ what a dispatcher starts
    def _send(self, t, s):
        t.order, t.load, t.volume = s.order.booking, s.loads, min(self.day.holds, self.wanted(s))
        s.loads += 1
        s.sent += t.volume
        self._set(t, "in line")
        self.lines[t.plant].append(t.number)
        self._note("sent", t.number, plant=t.plant)

    def _drive_back(self, t, plant):
        t.plant = plant
        self._set(t, "driving back")
        self._note("returning", t.number, plant=plant)
        site = self.sites[t.order].order.site
        mean = back_mean(self.day.plants[plant], site)
        self._ends(t, "back", self.day.takes("back", t.order, t.load, mean, self.now))

    def _start_everything(self):
        for p, line in enumerate(self.lines):
            if line and self.bays[p] is None and not self.stopped[p]:
                t = self.trucks[line.pop(0)]
                self.bays[p], t.batched, t.full = t.number, self.now, True
                self._set(t, "loading")
                self._note("loading", t.number, plant=p)
                self._ends(t, "loaded", self.day.takes("batch", t.order, t.load, self.day.batch, self.now))
        for b in sorted(self.sites):
            self._pour(self.sites[b])

    def _pour(self, s):
        while s.queue and s.pouring is None and (s.ready or s.cancelled):
            t = self.trucks[s.queue[0]]
            if t.mixed is not None and self.now < t.mixed and not s.cancelled:
                return  # its water is being mixed in, and the site waits
            taken = not s.cancelled and self.now - t.batched <= s.order.limit
            if taken and self.day.tests:
                turning = self.now - t.loaded
                if t.mixed is None and slump.stiff(t.first, turning):  # a stiff load gets water once
                    t.first = slump.after_water(t.first, turning, draw(self.day.seed, "water", t.order, t.load))
                    t.mixed = self.now + slump.TURNS_S
                    self._later(t.mixed, "mixed", 0)
                    self._note("watered", t.number)
                    return
                taken = slump.fits(t.first, turning)
            s.queue.pop(0)
            if not taken:
                s.sent -= t.volume
                self._note("refused", t.number)
                self._set(t, "leaving")
                continue
            s.pouring = t.number
            self._set(t, "pouring")
            self._note("pouring", t.number)
            self._ends(t, "poured", self.day.takes("pour", t.order, t.load, s.order.pours(t.volume), self.now))

    # -------------------------------------------------------------------------------------------- what time brings
    def _on_duty(self, n):
        self._set(self.trucks[n], "idle")

    def _called(self, b):
        self.sites[b].known = True
        self._note("called", order=b)

    def _ready(self, b):
        s = self.sites[b]
        s.ready = True
        if self.now > s.order.start and not s.cancelled:  # an event only if the site is late
            self._note("ready", order=b)

    def _sweep(self, _):
        pass

    def _mixed(self, _):
        pass  # the water is in, and `_start_everything` tests the load again

    def _cancelled(self, b):
        s = self.sites[b]
        if s.poured >= s.order.volume:
            return  # finished before the customer could cancel
        s.cancelled = True
        self._note("cancelled", order=b)
        for p, line in enumerate(self.lines):  # nothing has been batched for a truck that is still in line
            for n in [n for n in line if self.trucks[n].order == b]:
                line.remove(n)
                t = self.trucks[n]
                s.sent -= t.volume
                self._note("unsent", n, plant=p)
                self._set(t, "idle")

    def _stopped(self, p):
        self.stopped[p] = True  # a load already in the bay is finished
        self._note("stopped", plant=p)

    def _resumed(self, p):
        self.stopped[p] = False
        self._note("resumed", plant=p)

    def _loaded(self, n):
        t = self.trucks[n]
        self.bays[t.plant] = None
        self._set(t, "in the yard")
        self._note("loaded", n, plant=t.plant)
        t.loaded, t.mixed = self.now, None
        if self.day.tests:
            way = YARD + out_mean(self.day.plants[t.plant], self.sites[t.order].order.site)
            t.first = slump.first(way, slump_off(self.day.seed, t.order, t.load))
        self._ends(t, "left", self.day.takes("yard", t.order, t.load, self.day.yard, self.now))

    def _left(self, n):
        t = self.trucks[n]
        s = self.sites[t.order]
        if s.cancelled:  # it never leaves the plant, and its concrete is emptied there
            s.sent -= t.volume
            self._note("refused", n)
            self._set(t, "disposing")
            self._ends(t, "disposed", DISPOSE)
            return
        self._set(t, "driving out")
        self._note("left", n, plant=t.plant)
        mean = out_mean(self.day.plants[t.plant], s.order.site)
        self._ends(t, "arrived", self.day.takes("out", t.order, t.load, mean, self.now))

    def _arrived(self, n):
        t = self.trucks[n]
        self._set(t, "waiting")
        self._note("arrived", n)
        self.sites[t.order].queue.append(n)

    def _poured(self, n):
        t = self.trucks[n]
        s = self.sites[t.order]
        s.poured += t.volume
        s.pouring, t.full = None, False
        self._set(t, "washing")
        self._note("poured", n)
        self._ends(t, "washed", self.day.takes("wash", t.order, t.load, self.day.wash, self.now))

    def _washed(self, n):
        self._set(self.trucks[n], "leaving")
        self._note("washed", n)

    def _back(self, n):
        t = self.trucks[n]
        self._note("back", n, plant=t.plant)
        if t.full:
            self._set(t, "disposing")
            self._ends(t, "disposed", DISPOSE)
        else:
            self._set(t, "idle")

    def _disposed(self, n):
        t = self.trucks[n]
        self._note("disposed", n, plant=t.plant)
        t.full = False
        self._set(t, "idle")


# ----------------------------------------------------------------------------------------------------------- policies
def nearest(game):
    """BL-C0: the plant nearest the site, orders first come first served, on the clock the customer asked for."""
    actions, idle, holds = [], {}, game.day.holds
    for t in sorted(game.trucks.values(), key=lambda t: (t.since, t.number)):
        if t.phase == "idle":
            idle.setdefault(t.plant, []).append(t.number)
    for s in sorted(game.sites.values(), key=lambda s: (s.order.called, s.order.booking)):
        left, load = game.wanted(s), s.sent // holds
        plants = game.day.plants
        p = min(range(len(plants)), key=lambda p: (road(plants[p], s.order.site), p))
        lead = game.day.batch + game.day.yard + out_mean(plants[p], s.order.site)
        due = s.order.start + load * s.order.pours(holds) - lead
        while left > 0 and idle.get(p) and game.now >= due and game.now < game.day.closes:
            actions.append(("load", idle[p].pop(0), s.order.booking))
            left, due = left - holds, due + s.order.pours(holds)
    return actions


LOOK = 3 * HOUR
EARLY = 6 * 60
STOP_GUESS = 45 * 60
TRUCK_CENTS_H, CREW_CENTS_H = 7800, 60000


def left_over(now, since, low, high):
    """When something ends on average that takes `low` to `high`, all equally likely, and has not ended yet."""
    return since + (low + high) // 2 if now - since < low else max(now, (now + since + high) // 2)


def lateness(slack, width):
    """Expected seconds late with this much slack, if the arrival is up to `width` off either way, all equally likely."""
    if abs(slack) >= width:
        return max(0, -slack)
    return (width - slack) ** 2 // (4 * width)


def rolling(game):
    """BL-C3: at each decision, plan every load due in the next hours on expected durations, then start only what must
    start now. Trucks at a site are planned back to the plant where the plan needs them."""
    return planned(game, False)


def punctual(game):
    """`rolling` with a plan that is right about time. The load that must start first is planned first, not the one that
    is due first: a far site's load starts long before a near one's that is due earlier. A truck, a batch or a stop that
    lasts longer than usual is expected to last some time more, and not to end this second. And a load that will only
    just be in time is charged for the chance that it comes late."""
    return planned(game, True)


def planned(game, wise):
    # Its answer takes effect `delay` seconds from now, and the next one as long after that.
    then, latest = game.now + game.day.delay, game.now + 2 * game.day.delay
    now, plants, sites, holds = game.now, game.day.plants, game.sites, game.day.holds
    batch, yard, wash = game.day.batch, game.day.yard, game.day.wash
    bay = [then] * len(plants)
    for p, stopped in enumerate(game.stopped):
        if stopped:
            since = max(at for at, what, _, _, _, plant, _ in game.log if what == "stopped" and plant == p)
            # Only a supplied day has longer stops. Such a one is expected to last as long again as it has lasted.
            longer = 2 * now - since if now - since >= STOP_LASTS[1] else left_over(now, since, *STOP_LASTS)
            bay[p] = max(then, longer if wise else now + STOP_GUESS)
    arriving = {}  # booking: [(expected arrival, expected pour)] of the loads already on their way
    free = []  # (truck, when, plant or None, site) where the truck can next be loaded
    for n in sorted(game.trucks):
        t = game.trucks[n]
        due_end = lambda leg, mean: left_over(now, t.since, *ends(leg, mean)) if wise else max(now, t.since + mean)
        site = sites[t.order].order.site if t.order is not None else None
        if t.phase == "off duty":
            free.append((n, t.on_duty, t.plant, None))
        elif t.phase == "idle":
            free.append((n, now, t.plant, None))
        elif t.phase == "driving back":
            free.append((n, due_end("back", back_mean(plants[t.plant], site)) + (DISPOSE if t.full else 0), t.plant, None))
        elif t.phase == "disposing":
            free.append((n, max(now, t.since + DISPOSE), t.plant, None))
        elif t.phase in ("washing", "leaving"):
            free.append((n, due_end("wash", wash) if t.phase == "washing" else now, None, site))
        elif t.phase == "pouring":
            free.append((n, due_end("pour", sites[t.order].order.pours(t.volume)) + wash, None, site))
        else:
            if t.phase == "loading":
                bay[t.plant] = max(bay[t.plant], due_end("batch", batch))
            out = out_mean(plants[t.plant], site)
            arrives = {"loading": due_end("batch", batch) + yard + out, "in the yard": due_end("yard", yard) + out,
                       "driving out": due_end("out", out), "waiting": now}.get(t.phase)
            if arrives is not None:
                arriving.setdefault(t.order, []).append((arrives, sites[t.order].order.pours(t.volume), n))
    for p, line in enumerate(game.lines):
        for n in line:
            t = game.trucks[n]
            bay[p] += batch
            arriving.setdefault(t.order, []).append(
                (bay[p] + yard + out_mean(plants[p], sites[t.order].order.site), sites[t.order].order.pours(t.volume), n))
    free = [(n, max(then, when), where, last) for n, when, where, last in free]
    # Three hours ahead, or an hour beyond the longest way to a supplied order.
    until = now + max([LOOK] + [s.order.reach(game.day) + EARLY + HOUR for s in sites.values() if game.wanted(s) > 0])
    want = []
    for b in sorted(sites):
        s = sites[b]
        at = max(then, s.order.start)
        if s.pouring is not None:
            t = game.trucks[s.pouring]
            mean = s.order.pours(t.volume)
            at = max(at, left_over(now, t.since, *ends("pour", mean)) if wise else t.since + mean)
        for arrives, pour, n in sorted(arriving.get(b, ())):
            at = max(at, arrives) + pour
            free.append((n, at + wash, None, s.order.site))
        left = game.wanted(s)
        while left > 0 and at <= until:
            want.append((at, b))
            at += s.order.pours(min(left, holds))
            left -= holds
    actions, going = [], {}
    ways_back = functools.cache(lambda site: [back_mean(plant, site) for plant in plants])
    served = functools.cache(lambda b: sites[b].order.served(game.day))
    nearest_out = functools.cache(lambda b: min(out_mean(plant, sites[b].order.site) for plant in plants))
    for due, b in sorted(want, key=lambda w: (w[0] - nearest_out(w[1]), *w) if wise else w):
        site, best = sites[b].order.site, None
        leads, backs = [batch + yard + out_mean(plant, site) for plant in plants], ways_back(site)
        for i, (n, when, where, last) in enumerate(free):
            for p in served(b) if where is None else [p for p in served(b) if p == where]:
                there = when if where is not None else when + ways_back(last)[p]
                lead = leads[p]
                start = max(there, bay[p], due - lead - EARLY)
                slack = due - start - lead
                late = lateness(slack, lead // 3) if wise else max(0, -slack)
                drive = lead + backs[p] + (there - when)
                cost = drive * TRUCK_CENTS_H + late * CREW_CENTS_H
                key = cost, -there, n, p
                if best is None or key < best[0]:
                    best = key, i, start, p, lead
        if best is None:
            continue  # no truck at all, or on a supplied day none that may load for it
        (_, _, n, p), i, start, _, lead = best
        t = game.trucks[n]
        if t.phase == "idle" and start <= latest and now < game.day.closes:
            actions.append(("load", n, b))
        if t.phase == "leaving" and n not in going:
            going[n] = p
        bay[p] = start + batch  # `start` is never before the bay is free
        free[i] = n, max(due, start + lead) + sites[b].order.pours(holds) + wash, None, site
    for n in sorted(game.trucks):
        t = game.trucks[n]
        if t.phase == "leaving":
            home = min(range(len(plants)), key=lambda p: (road(plants[p], sites[t.order].order.site), p))
            actions.append(("return", n, going.get(n, home)))
    return actions


POLICIES = {"nearest": nearest, "rolling": rolling, "punctual": punctual}


def play(day, policy):
    game = Game(day)
    while game.seen() is not None:
        actions = policy(game)
        game.answer(actions, seconds(PACES[day.think], tokens(actions) + day.thoughts) if day.think else 0)
    return game


# ---------------------------------------------------------------------------------------------------------- the score
PRICE, MATERIAL = 18500, 11200  # cents per cubic yard
OVERTIME_CENTS_H = 3900
COLD_JOINT, DUMPING, SHORT = 250_000, 3000, 10_000  # cents each; per cubic yard; per cubic yard


def score(day, log):
    """Cents by line, from the event log alone."""
    out = dict.fromkeys(("sales", "materials", "trucks", "overtime", "crew waiting", "cold joints", "dumping",
                         "short"), 0)
    began, free, poured, cancelled = {}, {}, {}, set()
    on_duty = {n: at for n, _, at in day.trucks}
    orders = {o.booking: o for o in day.orders}
    ready = {b: o.start for b, o in orders.items()}  # a crew that is late waits for nobody
    refused = set()
    for at, what, truck, order, load, plant, volume in log:
        if what == "loading":
            began[truck] = at
            out["materials"] -= volume * MATERIAL // 2
        elif what == "pouring":
            idle = at - (free[order] if order in free else ready[order])
            out["crew waiting"] -= idle * CREW_CENTS_H // HOUR
            if order in free and idle > MAX_GAP:
                out["cold joints"] -= COLD_JOINT
        elif what == "ready":
            ready[order] = at
        elif what == "poured":
            free[order] = at
            poured[order] = poured.get(order, 0) + volume
            out["sales"] += volume * PRICE // 2
        elif what == "refused":
            refused.add(truck)
            out["dumping"] -= volume * DUMPING // 2
        elif what == "cancelled":
            cancelled.add(order)
        elif what in ("back", "disposed"):
            if what == "back" and truck in refused:
                continue
            refused.discard(truck)
            out["trucks"] -= (at - began[truck]) * TRUCK_CENTS_H // HOUR
            late = at - max(began[truck], on_duty[truck] + SHIFT)
            out["overtime"] -= max(0, late) * OVERTIME_CENTS_H // HOUR
    for b, o in orders.items():
        if b not in cancelled:
            out["short"] -= (o.volume - poured.get(b, 0)) * SHORT // 2
    return out


def transcript(seed, policy, kind):
    """Requests of a program outside that thinks aloud for one day, then what each of them must do to the clock:
    [second when asked, seconds of this answer, trucks whose loads lapsed or "refused"]. How much it says differs from
    answer to answer. The last line has the seconds of the whole day, its cents and the digest of its log."""
    day, trace, lines = Day(seed, **kind), [], [{"reset": str(seed)}]
    game = Game(day)
    while game.seen() is not None:
        actions, n = POLICIES[policy](game), len(trace)
        if n % 60 == 30:  # a step that the rules forbid: there is no such truck
            lines.append({"step": [{"load": {"truck": "999", "order": "0"}}]})
            spent = seconds(PACES[day.think], tokens([("load", 999, 0)]))
            trace.append([str(game.now), str(spent), "refused"])
            try:
                game.answer([("load", 999, 0)], spent)
                raise SystemExit("the rules allowed truck 999")
            except Refused:
                pass
        thoughts = "so " * (0 if n % 4 == 0 else 300 + 37 * n % 300 if n % 25 == 1 else 37 * n % 60)
        named = [{kind: {"truck": str(truck), {"load": "order", "return": "plant"}[kind]: str(other)}}
                 for kind, truck, other in actions]
        lines.append({"step": named, **({"thoughts": thoughts} if thoughts else {})})
        spent = seconds(PACES[day.think], tokens(actions) + -(-len(thoughts) // TOKEN_BYTES))
        trace.append([str(game.now), str(spent), [str(truck) for truck in game.answer(actions, spent)]])
    for request in lines:
        print(json.dumps(request, separators=(",", ":")))
    print(json.dumps(trace, separators=(",", ":")))
    print(json.dumps({"answers": str(game.answers), "seconds": str(game.thought), "lapsed": str(game.lapsed),
                      "cents": str(sum(score(day, game.log).values())), "log": digest(game.log)}, separators=(",", ":")))


def line(entry):
    return " ".join("-" if x is None else str(x).replace(" ", "_") for x in entry)


def digest(log):
    """FNV-1a, 64 bits, over the log's lines."""
    h = 0xCBF29CE484222325
    for byte in "".join(line(e) + "\n" for e in log).encode():
        h = (h ^ byte) * 0x100000001B3 & 0xFFFFFFFFFFFFFFFF
    return f"{h:016x}"


def both(seed, **kind):
    day = Day(seed, **kind)
    games = {name: play(day, policy) for name, policy in POLICIES.items()}
    return seed, {name: (score(day, g.log), digest(g.log), facts(day, g.log), pours(day, g.log))
                  for name, g in games.items()}


def pours(day, log):
    """(half cubic yards, loads, idle, there, wait) of each order that was poured whole. `idle` is the share of its
    pour, from the first load's start to the last one's end, without a truck discharging. `there` is what its trucks spent at
    the site up to the end of their own discharge, as a share of the same. `wait` is the mean seconds from arriving to
    discharging."""
    came, begun, loads, gone = {}, {}, {}, set()
    for at, what, truck, order, _, _, _ in log:
        if what == "arrived":
            came[truck] = at
        elif what == "pouring":
            begun[truck] = at
        elif what == "poured":
            loads.setdefault(order, []).append((came[truck], begun[truck], at))
        elif what == "cancelled":
            gone.add(order)
    out = []
    for o in day.orders:
        mine = loads.get(o.booking, [])
        if o.booking in gone or sum(e[6] for e in log if e[1] == "poured" and e[3] == o.booking) != o.volume:
            continue
        whole = mine[-1][2] - mine[0][1]
        out.append((o.volume, len(mine), sum(b[1] - a[2] for a, b in zip(mine, mine[1:])) / whole,
                    sum(end - came for came, _, end in mine) / whole,
                    sum(start - came for came, start, _ in mine) / len(mine)))
    return out


def show_match(days):
    """The two measured samples are of Hong Kong, 1999-2000 and 2018-2020 (CONTRACT.md)."""
    share = lambda values, test: f"{100 * sum(map(test, values)) / max(1, len(values)):.0f}%"
    print("pours of more than 20 m3 and 4 loads:   crew idle  under 10%  under 40%   trucks there  under 150%"
          "   trucks wait over 10 min, above and below 20 m3")
    print("measured, 118 pours                          13%        57%        95%           127%         80%   52% 37%")
    print("measured, 77 pours                           24%        30%        82%           116%         95%")
    for name in POLICIES:
        every = [pour for _, by in days for pour in by[name][3]]
        above, below = ([p for p in every if (p[0] * 0.764555 / 2 > 20) == large] for large in (True, False))
        pour = [p for p in above if p[1] >= 4]
        idle, there = [p[2] for p in pour], [p[3] for p in pour]
        print(f"{name}, {len(pour)} pours".ljust(43), f"{100 * sum(idle) / len(pour):4.0f}%",
              share(idle, lambda x: x < .1).rjust(10), share(idle, lambda x: x < .4).rjust(10),
              f"{100 * sum(there) / len(pour):13.0f}%", share(there, lambda x: x < 1.5).rjust(11), " ",
              share([p[4] for p in above], lambda x: x > 600), share([p[4] for p in below], lambda x: x > 600))


def facts(day, log):
    """What the day looked like, to set beside published averages."""
    at, spent, loads = {}, {}, 0
    for t, what, truck, order, load, plant, volume in log:
        if truck is None:
            continue
        if what != "sent" and truck in at:
            since, name = at[truck]
            spent[name] = spent.get(name, 0) + t - since
        at[truck] = t, what
        loads += what == "poured"
    return loads, len(day.orders), spent


def outcomes(day, log):
    """What became of each order: seconds from the crew's being ready to the first pour (None if there was none),
    seconds that the crew waited in all, its longest pause, loads refused, half cubic yards never poured, last second of
    pouring (None if some never was poured). Who does not get all of the concrete waits until the plants close."""
    ready = [o.start for o in day.orders]
    late, free = [None] * len(ready), [None] * len(ready)
    wait, gap, refused = ([0] * len(ready) for _ in range(3))
    short = [o.volume for o in day.orders]
    for at, what, _, order, _, _, volume in log:
        if what == "ready":
            ready[order] = at
        elif what == "refused":
            refused[order] += 1
        elif what == "poured":
            free[order], short[order] = at, short[order] - volume
        elif what == "pouring":
            idle = at - (ready[order] if free[order] is None else free[order])
            wait[order] += idle
            if free[order] is None:
                late[order] = idle
            else:
                gap[order] = max(gap[order], idle)
    for order, missing in enumerate(short):
        if missing:
            idle = max(0, day.closes - (ready[order] if free[order] is None else free[order]))
            wait[order] += idle
            if free[order] is not None:
                gap[order] = max(gap[order], idle)
            free[order] = None
    return list(zip(late, wait, gap, refused, short, free))


def trucks_out(log):
    """Seconds that trucks were out in all, from the start of loading until they stand empty at a plant; the most that
    were out at once; and when the last came home (None if none went out)."""
    out, full, spent, most, last = {}, set(), 0, 0, None
    for at, what, truck, *_ in log:
        if what == "loading":
            out[truck] = at
            most = max(most, len(out))
        elif what == "refused":
            full.add(truck)
        elif what == "disposed" or what == "back" and truck not in full:
            full.discard(truck)
            spent, last = spent + at - out.pop(truck), at
    return spent, most, last


def rank(values, percent):
    """The least value that at least `percent` of 100 do not exceed. None, for never, is above every number."""
    values = sorted(values, key=lambda v: (v is None, v or 0))
    return values[(percent * len(values) + 99) // 100 - 1]


def shared(counts, total):
    """So many trucks in place of the listed ones, over the same shifts by largest remainder, the first on a tie."""
    every = sum(counts)
    out = [count * total // every for count in counts]
    for at in sorted(range(len(counts)), key=lambda at: (-(counts[at] * total % every), at))[:total - sum(out)]:
        out[at] += 1
    return out


def fleets(table, days, policy, late):
    """The last line of `report` with 60 to 120 percent of the trucks, each with their number in front."""
    counts = [int(group["count"]) for group in table["trucks"]]
    totals = [max(1, (sum(counts) * percent + 50) // 100) for percent in (60, 70, 80, 90, 100, 110, 120)]
    for total in dict.fromkeys(totals):
        trucks = [{**group, "count": str(count)} for group, count in zip(table["trucks"], shared(counts, total))]
        yield total, *list(report({**table, "trucks": trucks}, days, policy, late))[-1][1:]


def report(table, days, policy, late):
    """One line for each order of a supplied day and one for all: the figures of `fconc gym day`."""
    gaps = [int(o["longest_gap_minutes"]) * 60 if "longest_gap_minutes" in o else None for o in table["orders"]]
    played = [(day, play(day, policy).log) for day in (Day.supplied(n, table, late) for n in range(days))]
    each, whole = [outcomes(*one) for one in played], [trucks_out(log) for _, log in played]
    for n, gap in enumerate(gaps):
        lates, waits, longest, refused, short, ends = zip(*(one[n] for one in each))
        yield (n, rank(lates, 50), rank(lates, 90), rank(waits, 50), rank(waits, 90),
               None if gap is None else sum(g > gap for g in longest), sum(r > 0 for r in refused),
               sum(v > 0 for v in short), rank(ends, 50), rank(ends, 90))
    waits = [sum(one[1] for one in every) for every in each]
    bad = [sum(any(test(one, gap) for one, gap in zip(every, gaps)) for every in each) for test in (
        lambda one, gap: gap is not None and one[2] > gap, lambda one, _: one[3] > 0, lambda one, _: one[4] > 0)]
    yield ("all", sum(waits), rank(waits, 50), rank(waits, 90), *bad, sum(w[0] for w in whole), rank([w[1] for w in whole], 90),
           rank([w[2] for w in whole], 90), sum(one[4] for every in each for one in every))


def main(args):
    kind = {"ground": None, "tests": False, "us": False, "late": False, "busy": 100, "trucks": None, "think": None,
            "thoughts": 0, "allows": False}
    if args[0] == "on":
        kind["ground"], args = read_ground(args[1]), args[2:]
    if args[0] == "test":
        kind["tests"], args = True, args[1:]
    if args[0] == "us":
        kind["us"], args = True, args[1:]
    if args[0] == "late":
        kind["late"], args = True, args[1:]
    for word in ("busy", "trucks", "think", "thoughts"):
        if args[0] == word:
            kind[word], args = args[1] if word == "think" else int(args[1]), args[2:]
    if args[0] == "allows":
        kind["allows"], args = True, args[1:]
    if args[0] == "transcript":
        transcript(int(args[1]), args[2], kind)
        return
    if args[0] == "own":
        with open(args[1], encoding="utf-8") as f:
            table = json.load(f)
        if args[2] == "average":
            log = play(Day.supplied(0, table, kind["late"], varies=False), POLICIES[args[3]]).log
        elif args[2] == "log":
            log = play(Day.supplied(int(args[4]), table, kind["late"]), POLICIES[args[3]]).log
        elif args[2] == "fleets":
            log = fleets(table, int(args[4]), POLICIES[args[3]], kind["late"])
        else:
            log = report(table, int(args[2]), POLICIES[args[3]], kind["late"])
        for entry in log:
            print(line(entry))
        return
    if args[0] == "play":
        day = Day(int(args[1]), **kind)
        game = play(day, POLICIES[args[2] if len(args) > 2 else "rolling"])
        for e in game.log:
            print(line(e))
        lines = score(day, game.log)
        print(lines, sum(lines.values()) / 100, digest(game.log))
        return
    if args[0] == "fork":
        seed, time, other = (int(a) for a in args[1:4])
        print(digest(play(Day(seed, (time, other), **kind), POLICIES[args[4]]).log))
        return
    seeds = range(int(args[1]), int(args[1]) + int(args[2]))
    with pool(4) as workers:
        days = workers.map(functools.partial(both, **kind), seeds, chunksize=4)
    if args[0] == "digests":
        for seed, by in days:
            for name, (lines, d, _, _) in by.items():
                print(seed, name, sum(lines.values()), d)
        return
    if args[0] == "match":
        show_match(days)
        return
    n = len(days)
    for name in POLICIES:
        rows = [by[name] for _, by in days]
        total = [sum(r[0].values()) / 100 for r in rows]
        loads = sum(r[2][0] for r in rows) / n
        spent = {}
        for r in rows:
            for k, v in r[2][2].items():
                spent[k] = spent.get(k, 0) + v
        trips = sum(r[2][0] for r in rows)
        orders = sum(r[2][1] for r in rows) / n
        print(name, f"mean ${sum(total) / n:,.0f} a day, {loads:.1f} loads, {orders:.1f} orders")
        print("  dollars by line:", {k: round(sum(r[0][k] for r in rows) / n / 100) for k in rows[0][0]})
        print("  minutes per load after each event:", {k: round(v / trips / 60, 1) for k, v in spent.items()})
    var = lambda v: sum((x - sum(v) / n) ** 2 for x in v) / (n - 1)
    for one, other in itertools.pairwise(POLICIES):
        a, b = ([sum(by[name][0].values()) / 100 for _, by in days] for name in (one, other))
        d = [y - x for x, y in zip(a, b)]
        print(f"{other} - {one}: ${sum(d) / n:,.0f} a day, standard error {(var(d) / n) ** 0.5:,.0f},"
              f" sd {var(d) ** 0.5:,.0f}; unpaired over paired variance {(var(a) + var(b)) / var(d):.2f};"
              f" {other} worse on {sum(x < 0 for x in d)} of {n}")


if __name__ == "__main__":
    main(sys.argv[1:])
