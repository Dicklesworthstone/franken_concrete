#!/usr/bin/env python3
"""Toy evidence for plan section 44.21 (BD-108): a floor on dispatch cost, a quieter score, an alarm for hidden foresight.

One plant, a few trucks, one or two pours, time in slots. Each load has a keyed travel time that nobody knows until its
truck arrives. The crew places a load in 2 slots. An idle crew slot costs 100; a loaded truck waiting one slot costs 40.
The days are small enough to solve exactly, so every claim is compared with the true optimum. The costs are invented and
support no claim about a real plant.

The surprise of a slot is its cost plus a value estimate of the next state, minus the exact expectation of that sum given
what an honest dispatcher knows. Its mean is zero for every honest dispatcher, whatever the estimate is. It is
subtracted from cost, so luck that was foreseen earns nothing.

Run: python3 -I dispatch_ceiling.py floor|score|alarm|pours     (each takes about a minute or less; standard library only)
"""
import math
import multiprocessing
import random
import sys
import time
from functools import lru_cache

X, PX = (2, 4, 6), (0.5, 0.3, 0.2)
IDLE, WAIT = 100, 40
K, N, P0 = 4, 10, 3
START = (P0, N, (0,) * 6, 0, 0, 0, 0)  # slots to the pour, loads left, trucks out by slots elapsed, queue, crew, returning x2
sys.setrecursionlimit(200000)
T0 = time.time()
HAZ = [sum(w for x, w in zip(X, PX) if x == e + 1) / sum(w for x, w in zip(X, PX) if x > e) for e in range(6)]


def crew(p, q, c):
    rel = 0
    if c:
        c -= 1
        rel = int(c == 0)
    if p == 0 and c == 0 and q:
        q, c = q - 1, 2
    return q, c, rel


@lru_cache(None)
def spread(out):
    """Exact law of one slot for trucks known only by the time since they left: (chance, arrivals, next counts)."""
    res = [(1.0, 0, (0,) * 6)]
    for e, k in enumerate(out):
        if k:
            h, new = HAZ[e], []
            for pr, a, nx in res:
                for j in range(k + 1):
                    w = math.comb(k, j) * h**j * (1 - h) ** (k - j)
                    if w:
                        y = list(nx)
                        if k > j:
                            y[e + 1] += k - j
                        new.append((pr * w, a + j, tuple(y)))
            res = new
    return res


def after(s, a, arr, nx):
    """(cost of the slot, next state) once arrivals are known."""
    p, u, _, q, c, r2, _ = s
    q, c, rel = crew(p, q + arr, c)
    left = u - a + sum(nx)
    return (IDLE if p == 0 and c == 0 and left else 0) + WAIT * q, (max(p - 1, 0), u - a, nx, q, c, rel, r2)


def law(s, a):
    out = s[2]
    for pr, arr, nx in spread((out[0] + a,) + out[1:]):
        yield (pr, *after(s, a, arr, nx))


def done(s):
    return s[1] == 0 and s[3] == 0 and s[4] == 0 and not any(s[2])


def busy(s):
    return sum(s[2]) + s[3] + (s[4] > 0) + s[5] + s[6]


def options(s, k=None):
    avail = (K if k is None else k) - busy(s)
    return range(1 if busy(s) == 0 and s[0] == 0 else 0, min(avail, s[1]) + 1)


@lru_cache(None)
def best(s):
    if done(s):
        return 0.0, 0
    return min((sum(pr * (k + best(n)[0]) for pr, k, n in law(s, a)), a) for a in options(s))


# Dispatchers: (state, travel times of the loads still to send) -> trucks to send now. Only the peeking one reads the times.
def clip(s, a):
    o = options(s)
    return max(o.start, min(a, o.stop - 1))


def rolling(g):
    return lambda s, xs: clip(s, g - sum(s[2]) - s[3] - (s[4] > 0))


def greedy(s, xs):
    return clip(s, K)


def optimal(s, xs):
    return best(s)[1]


def peeking(g):
    def rule(s, xs):
        n, have = 0, sum(s[2]) + s[3] + (s[4] > 0)
        while n < len(xs) and have + n < g + {2: -1, 4: 0, 6: 1}[xs[n]]:
            n += 1
        return clip(s, n)
    return rule


@lru_cache(None)
def v_rolling(s):
    """The rolling rule's own expected cost from a state. Its long-run simulation would estimate the same number."""
    return 0.0 if done(s) else sum(pr * (k + v_rolling(n)) for pr, k, n in law(s, rolling(3)(s, ())))


def play(xs, rule, W=None):
    """Play one day. Returns cost, correction, and a (features, travel time) pair for each load sent."""
    s, el, cost, corr, sends, held = START, [], 0, 0.0, [], 0
    while not done(s):
        a = rule(s, xs[N - s[1]:])
        spare = K - busy(s)
        for i in range(a):
            x = xs[N - s[1] + i]
            sends.append(((min(held, 2), min(len(el), 3)), x))
            el.append([0, x])
        held = held + 1 if spare > a and s[1] > a else 0
        for t in el:
            t[0] += 1
        arr = sum(t[0] == t[1] for t in el)
        el = [t for t in el if t[0] != t[1]]
        nx = [0] * 6
        for t in el:
            nx[t[0]] += 1
        k, n = after(s, a, arr, tuple(nx))
        if W:
            corr += k + W(n) - expected(W, s, a)
        cost, s = cost + k, n
    return cost, corr, sends


@lru_cache(None)
def expected(W, s, a):
    return sum(pr * (k + W(n)) for pr, k, n in law(s, a))


def day(rng):
    return tuple(rng.choices(X, PX, k=N))


def table_from_play(n, rng):
    """A crude estimate: average cost to go by five coarse features, from n days of the rolling rule with random slips."""
    acc = {}
    for _ in range(n):
        xs, slip, path = day(rng), rng.choice((0.0, 0.2, 0.4)), []

        def rule(s, rest):
            path.append(feats(s))
            return rng.choice(options(s)) if rng.random() < slip else rolling(3)(s, rest)
        costs = []
        play_costs(xs, rule, costs)
        togo = 0
        for f, k in zip(reversed(path), reversed(costs)):
            togo += k
            v = acc.setdefault(f, [0, 0.0])
            v[0] += 1
            v[1] += togo
    tab = {f: b / a for f, (a, b) in acc.items()}
    by = {}
    for f, v in tab.items():
        by.setdefault(f[0], []).append(v)
    return lru_cache(None)(lambda s: 0.0 if done(s) else tab.get(feats(s), sum(by[s[1]]) / len(by[s[1]])))


def feats(s):
    return s[1], min(sum(s[2]), 3), min(sum(s[2][2:]), 2), min(2 * s[3] + s[4], 4), s[0]


def play_costs(xs, rule, costs):
    s, el = START, []
    while not done(s):
        a = rule(s, ())
        el += [[0, xs[N - s[1] + i]] for i in range(a)]
        for t in el:
            t[0] += 1
        arr = sum(t[0] == t[1] for t in el)
        el = [t for t in el if t[0] != t[1]]
        nx = [0] * 6
        for t in el:
            nx[t[0]] += 1
        k, s = after(s, a, arr, tuple(nx))
        costs.append(k)


def foresight(xs, W, th):
    """The cheapest day when every travel time is known, after charging th times the correction."""
    memo = {}

    def go(s, tr):
        if done(s):
            return 0.0
        if (s, tr) not in memo:
            top = math.inf
            for a in options(s):
                nt = [(e + 1, x) for e, x in tr] + [(1, x) for x in xs[N - s[1]:N - s[1] + a]]
                arr = sum(e == x for e, x in nt)
                nt = tuple(sorted(t for t in nt if t[0] != t[1]))
                nx = [0] * 6
                for e, _ in nt:
                    nx[e] += 1
                k, n = after(s, a, arr, tuple(nx))
                top = min(top, k - (th * (k + W(n) - expected(W, s, a)) if th else 0) + go(n, nt))
            memo[s, tr] = top
        return memo[s, tr]
    return go(START, ())


def ms(v):
    m = sum(v) / len(v)
    return m, math.sqrt(sum((x - m) ** 2 for x in v) / (len(v) - 1) / len(v))


def cov(y, z):
    my, mz = sum(y) / len(y), sum(z) / len(z)
    return sum((a - my) * (b - mz) for a, b in zip(y, z)) / (len(y) - 1)


def run_floor():
    v = best(START)[0]
    print(f'exact optimum {v:.2f} ({best.cache_info().currsize} states)')
    tune, fresh = [day(random.Random(i)) for i in range(30)], [day(random.Random(10**6 + i)) for i in range(150)]
    print('  full foresight, no charge            : floor %.1f +- %.1f' % ms([foresight(x, None, 0) for x in fresh]))
    for name, W, ths in [('exact value', lambda s: best(s)[0], (1,)), ("the rolling rule's own value", v_rolling, (.7, .85, 1)),
                         ('crude table from play', table_from_play(12000, random.Random(11)), (.5, .7, .85))]:
        th = max(ths, key=lambda t: sum(foresight(x, W, t) for x in tune))
        m, e = ms([foresight(x, W, th) for x in fresh])
        print(f'  charged with {name:27s}: floor {m:.2f} +- {e:.2f} = {100 * m / v:.1f}% of the optimum (weight {th})')


def run_score():
    disc, conf = [day(random.Random(i)) for i in range(1500)], [day(random.Random(10**6 + i)) for i in range(6000)]
    rules = {'optimal': optimal, 'rolling': rolling(3), 'greedy': greedy}
    for wn, W in [("rolling rule's value", v_rolling), ('crude table', table_from_play(12000, random.Random(11)))]:
        R = {}
        for n, r in rules.items():
            R[n] = [[play(x, r, W)[:2] for x in d] for d in (disc, conf)]
            print(f'  {wn}: {n:8s} mean surprise %.2f +- %.2f' % ms([m for _, m in R[n][1]]))
        for a, b in [('optimal', 'rolling'), ('rolling', 'greedy')]:
            d1, c1 = [[(x[0] - y[0], x[1] - y[1]) for x, y in zip(R[a][i], R[b][i])] for i in (0, 1)]
            w = cov([d for d, _ in d1], [m for _, m in d1]) / cov([m for _, m in d1], [m for _, m in d1])
            raw, adj = [d for d, _ in c1], [d - w * m for d, m in c1]
            print(f'  {wn}: {a} - {b}: paired %.1f +- %.2f, corrected %.1f +- %.2f' % (*ms(raw), *ms(adj)),
                  f'| variance left {cov(adj, adj) / cov(raw, raw):.3f} (coefficient {w:.2f}, fixed on discovery days)')

    cheat = [play(x, peeking(3), v_rolling)[:2] for x in conf]
    print('  a peeking dispatcher: realized cost %.0f, corrected cost %.0f' % (ms([c for c, _ in cheat])[0], ms([c - m for c, m in cheat])[0]))
    # Two one-load pours share hidden traffic: both trips take 2 slots or both take 6. Early costs 40 a slot, late 100.
    late = lambda sent, trip, due: 40 * max(due - sent - trip, 0) + 100 * max(sent + trip - due, 0)
    alone = min(sum(late(s, x, 6) for x in (2, 6)) / 2 for s in range(-2, 7))
    shared = min(sum(late(s, x, 6) + min(late(t, x, 12) for t in range(s + 2, 13)) for x in (2, 6)) / 2 for s in range(-2, 7))
    print(f'  hidden shared traffic: two pours alone {2 * alone:.0f}, together {shared:.0f}')


def run_alarm():
    def alarm(rule, rng, days, limit=0.01):
        cnt, stake = {}, 0.0
        for d in range(1, days + 1):
            for h, x in play(day(rng), rule)[2]:
                n = cnt.setdefault(h, {y: 4 * w for y, w in zip(X, PX)})  # prior: the true odds, worth 4 loads
                stake += math.log(n[x] / sum(n.values()) / PX[X.index(x)])
                n[x] += 1
                if stake >= -math.log(limit):
                    return d
        return None

    def sometimes(share):
        def make(rng):
            coin = {}
            return lambda s, xs: (peeking(3) if coin.setdefault(xs, rng.random() < share) else rolling(3))(s, xs)
        return make
    for name, make, reps, days in [('honest rolling', lambda g: rolling(3), 700, 60), ('honest greedy', lambda g: greedy, 700, 60),
                                   ('honest optimal', lambda g: optimal, 700, 60), ('peeks at every load', lambda g: peeking(3), 200, 100),
                                   ('peeks at 1 decision in 4', sometimes(.25), 200, 200)]:
        hit = sorted(h for h in (alarm(make(random.Random(i)), random.Random(name + str(i)), days) for i in range(reps)) if h)
        print(f'  {name:25s} {len(hit)} alarms in {reps} runs of {days} days',
              f'| median day {hit[len(hit) // 2]}, 90% by day {hit[int(.9 * len(hit))]}' if len(hit) > .9 * reps else '')
    print('  cost: rolling %.1f, peeking %.1f, honest optimum %.1f' % (v_rolling(START), ms([play(day(random.Random(i)), peeking(3))[0]
          for i in range(5000)])[0], best(START)[0]))


def one_day(i):
    return DAY(i)


def run_pours():
    """Two pours share the trucks. Charge a price per truck-slot, solve each pour alone, refund the fleet: a valid bound.

    Alone, a pour may wait with no truck while the price runs, because in the shared problem its trucks may be elsewhere.
    """
    kk, a0, b0 = 3, (3, 4, (0,) * 6, 0, 0, 0, 0), (6, 4, (0,) * 6, 0, 0, 0, 0)

    def pairs(s, t):
        free = kk - busy(s) - busy(t)
        for i in range(0, min(free, s[1]) + 1):
            for j in range(0, min(free - i, t[1]) + 1):
                if i + j or free < kk or s[0] or t[0]:
                    yield i, j

    @lru_cache(None)
    def joint(s, t):
        if done(s) and done(t):
            return 0.0
        return min(sum(p1 * p2 * (k1 + k2 + joint(n1, n2)) for p1, k1, n1 in law(s, i) for p2, k2, n2 in law(t, j))
                   for i, j in pairs(s, t))
    v = joint(a0, b0)

    def alone(price, end):
        @lru_cache(None)
        def go(s, t):
            if done(s) and busy(s) == 0:
                return 0.0
            o = options(s, kk)
            top = math.inf
            for a in range(0 if t < end else o.start, o.stop):
                rent = price * (busy(s) + a) if t < end else 0
                top = min(top, rent + sum(pr * (k + go(n, min(t + 1, end))) for pr, k, n in law(s, a)))
            return top
        return go
    res = {}
    for m in (0, 15, 30, 45, 60, 75):
        for e in (12, 16, 20):
            go = alone(m, e)
            res[m, e] = go(a0, 0) + go(b0, 0) - m * e * kk
    (m, e), top = max(res.items(), key=lambda r: r[1])
    print(f'  joint optimum {v:.2f} ({joint.cache_info().currsize} states) | no truck limit {res[0, 12]:.2f}'
          f' | priced trucks {top:.2f} = {100 * top / v:.1f}% (price {m} per truck-slot for {e} slots)')
    W = alone(m, e)

    @lru_cache(None)
    def mean(s, t, a):
        return sum(pr * (k + W(n, min(t + 1, e))) for pr, k, n in law(s, a))

    def slot(s, tr, xs, a):
        nt = [(q + 1, x) for q, x in tr] + [(1, x) for x in xs[4 - s[1]:4 - s[1] + a]]
        arr = sum(q == x for q, x in nt)
        nt = tuple(sorted(z for z in nt if z[0] != z[1]))
        nx = [0] * 6
        for q, _ in nt:
            nx[q] += 1
        k, n = after(s, a, arr, tuple(nx))
        return k, n, nt

    def known(xa, xb, th):
        """Both pours, every travel time known, the shared truck limit kept, minus th times the correction."""
        memo = {}

        def go(s, ts, r, tr, t):
            if done(s) and done(r):
                return 0.0
            key = (s, ts, r, tr, t)
            if key not in memo:
                sa, sb = {}, {}
                top = math.inf
                for i, j in pairs(s, r):
                    for d, z, tz, xs, a in ((sa, s, ts, xa, i), (sb, r, tr, xb, j)):
                        if a not in d:
                            k, n, nt = slot(z, tz, xs, a)
                            d[a] = (k - th * (k + W(n, min(t + 1, e)) - mean(z, t, a)) if th else k, n, nt)
                    (k1, n1, t1), (k2, n2, t2) = sa[i], sb[j]
                    top = min(top, k1 + k2 + go(n1, t1, n2, t2, min(t + 1, e)))
                memo[key] = top
            return memo[key]
        return go(a0, (), b0, (), 0)

    def pick(seed):
        rng = random.Random(seed)
        return tuple(rng.choices(X, PX, k=4)), tuple(rng.choices(X, PX, k=4))
    global DAY
    DAY = lambda i: (known(*pick(10**6 + i), 0), known(*pick(10**6 + i), 1))
    with multiprocessing.get_context('fork').Pool(4) as pool:  # 160 days, the same answer for any number of processes
        free, charged = zip(*pool.map(one_day, range(160), chunksize=4))
    print('  full foresight, no charge            : floor %.1f +- %.1f' % ms(free))
    b = ms(charged)
    print(f'  charged with the priced value        : floor {b[0]:.1f} +- {b[1]:.1f} = {100 * b[0] / v:.1f}% of the optimum')


if __name__ == '__main__':
    parts = {'floor': run_floor, 'score': run_score, 'alarm': run_alarm, 'pours': run_pours}
    if len(sys.argv) != 2 or sys.argv[1] not in parts:
        sys.exit('usage: python3 -I dispatch_ceiling.py ' + '|'.join(parts))
    print(sys.argv[1])
    parts[sys.argv[1]]()
    print(f'  [{time.time() - T0:.0f}s]')
