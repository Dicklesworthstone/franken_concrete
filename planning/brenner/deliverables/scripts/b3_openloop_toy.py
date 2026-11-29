#!/usr/bin/env python3
"""B3 toy for H-B3-C: open-loop day-ahead release schedule vs ETA-feedback release, one pump pour.

Stdlib only. Run: python3 -I deliverables/scripts/b3_openloop_toy.py
All inputs are DESIGN toy values except the truck-hour cost ($78/h, DR:111 via E234/E235).
It shows mechanism and sign, not concrete-industry magnitudes.
"""
import math
import random

LOADS = 20          # DESIGN
DISCHARGE = 12.0    # min per load, DESIGN
TRAVEL_MEAN = 30.0  # min, DESIGN
T0 = 60.0           # pump ready, min after day start, DESIGN
TRUCK_USD_H = 78.0  # E234 (DR:111)
CREW_USD_H = 300.0  # DESIGN: pump + placing crew idle cost (no source)
REPS = 2000


def lognormal(rng, mean, cv):
    if cv == 0:
        return mean
    s2 = math.log(1 + cv * cv)
    return rng.lognormvariate(math.log(mean) - s2 / 2, math.sqrt(s2))


def run(policy, cv, seed):
    rng = random.Random(seed)
    travel = [lognormal(rng, TRAVEL_MEAN, cv) for _ in range(LOADS)]   # keyed per load: CRN across policies
    release = [None] * LOADS
    arrive = [None] * LOADS
    if policy == "open":
        for k in range(LOADS):
            release[k] = T0 - TRAVEL_MEAN + DISCHARGE * k
            arrive[k] = release[k] + travel[k]
    else:
        # ETA feedback: release k when the estimated pump-free time for k minus mean travel <= now.
        # Estimate uses actual arrivals already observed and release+mean travel for trucks en route.
        release[0] = T0 - TRAVEL_MEAN
        arrive[0] = release[0] + travel[0]
        k = 1
        t = release[0]
        while k < LOADS:
            t += 0.5
            free = T0
            for j in range(k):
                eta = arrive[j] if arrive[j] <= t else max(t, release[j] + TRAVEL_MEAN)
                free = max(free, eta) + DISCHARGE
            if free - TRAVEL_MEAN <= t:
                release[k] = t
                arrive[k] = t + travel[k]
                k += 1
    # serve FIFO by arrival
    order = sorted(range(LOADS), key=lambda j: arrive[j])
    pump_free = T0
    wait = 0.0
    idle = 0.0
    age = []
    for j in order:
        start = max(pump_free, arrive[j])
        if arrive[j] > pump_free:
            idle += arrive[j] - pump_free
        wait += start - arrive[j]
        pump_free = start + DISCHARGE
        age.append(start + DISCHARGE - release[j] + 7.0)   # +7 min batching (E252: 7-12 min load-to-leave)
    cost = wait / 60 * TRUCK_USD_H + idle / 60 * CREW_USD_H
    return wait, idle, cost, max(age)


for cv in (0.0, 0.15, 0.30, 0.45):
    res = {p: [run(p, cv, s) for s in range(REPS)] for p in ("open", "feedback")}
    mean = lambda xs: sum(xs) / len(xs)
    o, f = res["open"], res["feedback"]
    diff = [a[2] - b[2] for a, b in zip(o, f)]
    sd = math.sqrt(sum((d - mean(diff)) ** 2 for d in diff) / (len(diff) - 1))
    wins = sum(d > 0 for d in diff) / len(diff)
    print(f"travel CV {cv:.2f}: open wait {mean([x[0] for x in o]):6.1f} idle {mean([x[1] for x in o]):5.1f} "
          f"cost ${mean([x[2] for x in o]):6.1f} maxage {mean([x[3] for x in o]):5.1f} | "
          f"feedback wait {mean([x[0] for x in f]):6.1f} idle {mean([x[1] for x in f]):5.1f} "
          f"cost ${mean([x[2] for x in f]):6.1f} maxage {mean([x[3] for x in f]):5.1f} | "
          f"paired diff ${mean(diff):6.1f} (SD {sd:5.1f}); feedback cheaper in {wins:.1%}")


# ---- Part 2 (added after part 1 showed naive feedback loses): buffered feedback + same-day pour cuts.
MAT_USD_LOAD = 112.0 * 8.5   # E234: material variable $112/yd3 x 8.5 yd3 = $952 per returned load
P_CUT = 0.25                 # DESIGN: share of pours cut short same day
BUF_SIGMAS = 1.0             # DESIGN: release lead = 1 sigma of travel


def run2(policy, cv, seed):
    rng = random.Random(seed)
    travel = [lognormal(rng, TRAVEL_MEAN, cv) for _ in range(LOADS)]
    cut = rng.random() < P_CUT
    K = rng.randint(10, LOADS - 1) if cut else LOADS      # loads actually needed
    sigma = TRAVEL_MEAN * math.sqrt(math.exp(math.log(1 + cv * cv)) - 1) if cv else 0.0
    buf = BUF_SIGMAS * sigma if policy == "feedback_buf" else 0.0
    release = [None] * LOADS
    arrive = [None] * LOADS
    t_call = None
    if policy == "open":
        for k in range(LOADS):
            release[k] = T0 - TRAVEL_MEAN + DISCHARGE * k
            arrive[k] = release[k] + travel[k]
    else:
        release[0] = T0 - TRAVEL_MEAN - buf
        arrive[0] = release[0] + travel[0]
        k = 1
        t = release[0]
        while k < LOADS:
            t += 0.5
            # the customer's cut becomes known when load K-3 starts discharging (approximate with schedule)
            if cut and t_call is None and k > K - 3:
                pass
            free = T0
            starts = []
            for j in range(k):
                eta = arrive[j] if arrive[j] <= t else max(t, release[j] + TRAVEL_MEAN)
                st = max(free, eta)
                starts.append(st)
                free = st + DISCHARGE
            if cut and len(starts) >= K - 2 and starts[K - 3] <= t:
                t_call = starts[K - 3]
                if k >= K:
                    break
            if t_call is not None and k >= K:
                break
            if free - TRAVEL_MEAN - buf <= t:
                release[k] = t
                arrive[k] = t + travel[k]
                k += 1
    used = [j for j in range(LOADS) if release[j] is not None]
    returned = max(0, len(used) - K)
    order = sorted(used, key=lambda j: arrive[j])[:K]
    pump_free = T0
    wait = idle = 0.0
    for j in order:
        start = max(pump_free, arrive[j])
        if arrive[j] > pump_free:
            idle += arrive[j] - pump_free
        wait += start - arrive[j]
        pump_free = start + DISCHARGE
    cost = wait / 60 * TRUCK_USD_H + idle / 60 * CREW_USD_H + returned * MAT_USD_LOAD
    return wait, idle, returned, cost


print("\nPart 2: P_CUT=0.25 same-day cuts; returned load costs $952 (E234 materials); buffered feedback lead = 1 sigma")
for cv in (0.15, 0.30, 0.45):
    res = {p: [run2(p, cv, s) for s in range(REPS)] for p in ("open", "feedback", "feedback_buf")}
    mean = lambda xs: sum(xs) / len(xs)
    line = []
    for p in ("open", "feedback", "feedback_buf"):
        r = res[p]
        line.append(f"{p}: wait {mean([x[0] for x in r]):5.1f} idle {mean([x[1] for x in r]):5.1f} "
                    f"ret {mean([x[2] for x in r]):4.2f} cost ${mean([x[3] for x in r]):6.1f}")
    d = [a[3] - b[3] for a, b in zip(res["open"], res["feedback_buf"])]
    sd = math.sqrt(sum((x - mean(d)) ** 2 for x in d) / (len(d) - 1))
    print(f"CV {cv:.2f} | " + " | ".join(line) + f" | open - feedback_buf ${mean(d):6.1f} (SD {sd:6.1f})")
