"""Forecast a month of cement from its working days, its weather and the reports before it (lanes RL-CON-01-WX, -02-WX).

The quantity is a series' change on the year, ln(X[t]/X[t-12]), as USGS first prints it. It appears about ten weeks
after the month, so by the cutoff (45 days after the month) the month's calendar and weather are known.

One linear rule for all series of a lane, fitted anew for each target on every month already printed:
- how the target month differs from the same month a year earlier in four things: working days, Saturdays, rain and
  cold on working days (state_weather.py);
- the series' mean change, the mean of all series, and those four differences, over the 3 and the 12 newest months;
- the change of the year-ago month itself, the mean change around it, and its four differences, because an odd month
  last year makes an odd change this year.

Each series counts by its own spread: a small state that jumps about must not steer the rule. The range comes from the
rule's misses in the 48 newest months, scaled to each series, at levels 0.1, 0.5 and 0.9.

The reference it is scored against has a range too: the same levels of the series' own changes in the 36 newest reports.

`month_weight` makes a volatile calendar month count no more than a quiet one. It comes from the reference's earlier
scores, so it is fixed before the outcome, and both forecasts carry the same.

Only sums, products and square roots of binary floats enter, and long sums are rounded once (math.fsum). So every
machine gets the same digits.
"""

import calendar
import datetime as dt
import math
from operator import mul
import statistics

LEVELS = (0.1, 0.5, 0.9)
WINDOWS = (3, 12)
SPREAD, SPREAD_NEEDS, SPREAD_FLOOR = 60, 12, 0.03  # months behind a series' spread; fewer than 12 take the middle one
FIRST_FIT = 24     # months of history before the first month that is fitted
MISSES = 48        # months whose misses give the range
POOL = 12          # months of the common spread mixed into each series' own
RIDGE = 20.0
CLIP = 1.0         # a change beyond a factor of e counts as that
REFERENCE, REFERENCE_NEEDS = 36, 24
OLDEST = 6         # the newest report may be this many months older than the target
WEIGHT_YEARS, WEIGHT_NEEDS = 5, 3


def index(month):
    year, number = month.split("-")
    return int(year) * 12 + int(number) - 1


def name(t):
    return f"{t // 12}-{t % 12 + 1:02}"


def cutoff(t):
    """45 days after the last day of the month."""
    year, number = t // 12, t % 12 + 1
    return dt.date(year, number, calendar.monthrange(year, number)[1]) + dt.timedelta(45)


def places(label, states):
    """The states whose weather a USGS row gets: those it names, every state for a total, none outside the 48."""
    if label in ("U.S. total", "Total shipments"):
        return sorted(states)
    if label == "District of Columbia":
        return ["Maryland"]
    return [p for p in label.replace(" and ", ", ").split(", ") if p in states]


def picks(values):
    """The inverse empirical distribution at the three levels: the ceil(n*q)-th smallest value."""
    ordered, n = sorted(values), len(values)
    return [ordered[-(-n * q // 10) - 1] for q in (1, 5, 9)]


def score(levels, outcome):
    return math.fsum(max(q * (outcome - v), (q - 1) * (outcome - v)) for q, v in zip(LEVELS, levels))


def mean(values):
    return math.fsum(values) / len(values) if values else None


class Panel:
    """One lane: `changes` {series: {month index: first-printed change}}, `saved` {report's month index: date},
    `weather` {month index: (working days, Saturdays, {state: rain}, {state: cold})}."""

    def __init__(self, changes, saved, weather):
        self.changes, self.saved = changes, saved
        self.series = sorted(changes)
        self.start = min(min(path) for path in changes.values())
        self.clipped = [{t: max(-CLIP, min(CLIP, v)) for t, v in changes[s].items()} for s in self.series]
        states = set(next(iter(weather.values()))[2])
        self.where = [places(s.partition(":")[2], states) for s in self.series]
        self.weather, self.fits, self._differ, self._spread, self._reference = weather, {}, {}, {}, {}

    def newest(self, t):
        """The newest report saved before the cutoff of month `t`, or None if it is too old."""
        cut = cutoff(t)
        known = [at for at, day in self.saved.items() if day < cut and at < t]
        return max(known) if known and t - max(known) <= OLDEST else None

    def differ(self, t):
        """For each series, the four differences between month `t` and the month a year before."""
        if t not in self._differ:
            now, then = self.weather[t], self.weather[t - 12]
            out = []
            for where in self.where:
                sums = [math.fsum((now[k][s] - then[k][s]) / 1000 for s in where) / len(where) if where else 0.0
                        for k in (2, 3)]
                out.append((float(now[0] - then[0]), float(now[1] - then[1]), *sums))
            self._differ[t] = out
        return self._differ[t]

    def spread(self, last):
        """Each series' root mean square distance from its own mean over the 60 months up to `last`."""
        if last not in self._spread:
            out = []
            for path in self.clipped:
                some = [path[t] for t in range(last - SPREAD + 1, last + 1) if t in path]
                middle = mean(some)
                out.append(math.sqrt(math.fsum((v - middle) ** 2 for v in some) / len(some))
                           if len(some) >= SPREAD_NEEDS else None)
            usual = statistics.median(v for v in out if v is not None)
            self._spread[last] = [max(usual if v is None else v, SPREAD_FLOOR) for v in out]
        return self._spread[last]

    def features(self, t, last):
        """{series number: what the rule looks at}, from the reports up to `last`; none where something is missing."""
        now, before = self.differ(t), self.differ(t - 12)
        windows = []
        for length in WINDOWS:
            span = range(last - length + 1, last + 1)
            own = [mean([path[u] for u in span if u in path]) for path in self.clipped]
            weather = [[math.fsum(self.differ(u)[i][k] for u in span) / length for k in range(4)]
                       for i in range(len(self.series))]
            windows.append((own, mean([v for v in own if v is not None]), weather))
        out = {}
        for i, path in enumerate(self.clipped):
            around = mean([path[u] for u in range(t - 15, min(t - 9, last) + 1) if u in path])
            if t - 12 in path and all(own[i] is not None for own, _, _ in windows):
                row = [*now[i], path[t - 12], around, *before[i], 1.0]
                for own, nation, weather in windows:
                    row += [own[i], nation, *weather[i]]
                out[i] = row
        return out

    def forecast(self, t):
        """{series: three levels} for month `t`, from what was public before its cutoff."""
        last = self.newest(t)
        if last is None:
            return {}
        age = t - last
        fit = self.fits.get(age)
        if fit is None or fit.upto > last + 1:
            fit = self.fits[age] = Fit(self, age)
        fit.extend(last)
        if fit.rows == 0:
            return {}
        weights, low, middle, high, width = fit.solve()
        spread, out = self.spread(last), {}
        for i, row in self.features(t, last).items():
            centre = math.fsum(map(mul, weights, row))
            out[self.series[i]] = [centre + spread[i] * width[i] * z for z in (low, middle, high)]
        return out

    def reference(self, t):
        """{series: three levels}: those of its own changes in the 36 newest reports before the cutoff."""
        if t not in self._reference:
            last, out = self.newest(t), {}
            if last is not None:
                cut = cutoff(t)
                reports = sorted(at for at, day in self.saved.items() if day < cut and at <= last)[-REFERENCE:]
                for s in self.series:
                    past = [self.changes[s][at] for at in reports if at in self.changes[s]]
                    if len(past) >= REFERENCE_NEEDS:
                        out[s] = picks(past)
            self._reference[t] = out
        return self._reference[t]

    def reference_score(self, t):
        """The reference's mean score in month `t` over the series that it forecast."""
        some = [score(levels, self.changes[s][t]) for s, levels in self.reference(t).items() if t in self.changes[s]]
        return mean(some)

    def month_weight(self, t):
        """The reference's usual score in all the past 5 years over its usual score in this calendar month of them."""
        last = self.newest(t)
        if last is None:
            return None
        past = {u: self.reference_score(u) for u in range(t - 12 * WEIGHT_YEARS, last + 1)}
        same = [past[u] for u in range(t - 12 * WEIGHT_YEARS, last + 1, 12) if past[u] is not None]
        every = [v for v in past.values() if v is not None]
        return mean(every) / mean(same) if len(same) >= WEIGHT_NEEDS else None


class Fit:
    """The least-squares fit for news of one age, extended month by month."""

    def __init__(self, panel, age):
        self.panel, self.age, self.upto = panel, age, panel.start + FIRST_FIT + age
        self.rows, self.square, self.right, self.months = 0, None, None, []

    def extend(self, last):
        """Take in every month up to `last`."""
        while self.upto <= last:
            t, self.upto = self.upto, self.upto + 1
            spread, who, rows, outcomes = self.panel.spread(t - self.age), [], [], []
            for i, row in self.panel.features(t, t - self.age).items():
                if t in self.panel.clipped[i]:
                    who.append(i)
                    rows.append([v / spread[i] for v in row])
                    outcomes.append(self.panel.clipped[i][t] / spread[i])
            if not rows:
                continue
            columns = list(zip(*rows))
            if self.square is None:
                self.square, self.right = [[0.0] * len(columns) for _ in columns], [0.0] * len(columns)
            for a, left in enumerate(columns):
                self.right[a] += math.fsum(map(mul, left, outcomes))
                for b in range(a + 1):
                    self.square[a][b] += math.fsum(map(mul, left, columns[b]))
            self.rows += len(rows)
            self.months.append((who, rows, outcomes))

    def solve(self):
        """(weights, the misses at the three levels, each series' width), the misses in units of that width."""
        size = [math.sqrt(self.square[a][a] / self.rows) + 1e-9 for a in range(len(self.square))]
        scaled = solve([[self.square[max(a, b)][min(a, b)] / (size[a] * size[b]) + (RIDGE if a == b else 0.0)
                         for b in range(len(size))] for a in range(len(size))],
                       [v / s for v, s in zip(self.right, size)])
        weights = [v / s for v, s in zip(scaled, size)]
        misses = [(i, y - math.fsum(map(mul, weights, row))) for who, rows, outcomes in self.months[-MISSES:]
                  for i, row, y in zip(who, rows, outcomes)]
        common = math.fsum(m * m for _, m in misses) / len(misses)
        each = [[] for _ in self.panel.series]
        for i, m in misses:
            each[i].append(m * m)
        width = [math.sqrt((math.fsum(some) + POOL * common) / (len(some) + POOL)) for some in each]
        return weights, *picks([m / width[i] for i, m in misses]), width


def solve(square, right):
    """Gaussian elimination of a symmetric positive definite system."""
    rows, n = [list(row) + [v] for row, v in zip(square, right)], len(right)
    for a in range(n):
        for b in range(a + 1, n):
            factor = rows[b][a] / rows[a][a]
            if factor:
                for c in range(a, n + 1):
                    rows[b][c] -= factor * rows[a][c]
    out = [0.0] * n
    for a in reversed(range(n)):
        out[a] = (rows[a][n] - math.fsum(rows[a][c] * out[c] for c in range(a + 1, n))) / rows[a][a]
    return out
