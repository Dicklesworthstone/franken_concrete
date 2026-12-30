"""A cement plant's year, day by day, with one overhaul of each kiln: a second implementation of `kiln_year.rs`.

The kiln makes clinker into a store, the mills grind it into the cement silos, and sales leave these. Clinker is in
grams, cement in kilograms, the kiln's hours in minutes, so nothing is rounded but the parts below one gram or
kilogram of a day. A year has 365 days.

A play is one year that comes again and again, so the first pass only fills the stores as that year would:
  the kiln stops as a real one did, from a drawn stop of its record on, and besides for its overhaul;
  each month's sales miss the plan as those of a real region missed the same month of the year before.
All starts of the overhaul are played with the same PLAYS years, so they differ by the start alone. Each of several
kilns stops from a stop of its own on.
"""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from day import between, draw, shared  # noqa: E402

DAYS = (31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31)
MONTHS = ('January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November',
          'December')
OF_DAY = [m for m, days in enumerate(DAYS) for _ in range(days)]
YEAR = 365
WEEKS = range(0, YEAR - 1, 7)
PLAYS = 200
STORES = (50, 100, 200, 300)  # percent of the clinker store
NEAR = 5                      # thousandths of a year's sales


def half_up(a, b):
    return (2 * a + b) // (2 * b)


def scaled(stops, runs):
    """(minutes run, minutes stood) in the record's order; with `runs` tenths of a percent, all stops are stretched or
    shortened alike until the kiln runs for that part of the time."""
    ran, stood = sum(run for run, _ in stops), sum(stop for _, stop in stops)
    up, down = (1, 1) if runs is None else (ran * (1000 - runs), runs * stood)
    return [(run * 60, half_up(stop * 60 * up, down)) for run, stop in stops]


def minutes(stops, first, days):
    """How long the kiln runs on each day, when the first begins with the run before stop `first`."""
    edges, at, k = [], 0, first
    while at < days * 1440:
        run, stop = stops[k % len(stops)]
        edges.append((at, at + run))
        at, k = at + run + stop, k + 1
    out = [0] * days
    for begin, end in edges:
        for day in range(begin // 1440, min(days, (end + 1439) // 1440)):
            out[day] += min(end, (day + 1) * 1440) - max(begin, day * 1440)
    return out


def year(plant, starts, made, wants):
    """The second pass of one play: (kg of cement short, grams of clinker not made for want of room, kg of cement and of
    clinker as cement in stock at the end of each month). `made` has a list for each kiln, and `starts` a day for each,
    or is None for a year without an overhaul."""
    out = [sum(day) for day in zip(*made)]
    for start, kiln in zip(starts or (), made):
        for day in range(start - YEAR, 2 * YEAR, YEAR):
            for stands in range(max(day, 0), min(day + plant['overhaul'], 2 * YEAR)):
                out[stands] -= kiln[stands]
    clinker, cement, short, over, ends = plant['store'] // 2, plant['silos'] // 2, 0, 0, []
    for day in range(2 * YEAR):
        if day == YEAR:
            short = over = 0
        date = day % YEAR
        clinker += out[day]
        ground = min(plant['mills'], plant['silos'] - cement + wants[date], clinker // plant['factor'])
        clinker -= ground * plant['factor']
        if clinker > plant['store']:
            over, clinker = over + clinker - plant['store'], plant['store']
        cement += ground
        sold = min(cement, wants[date])
        cement, short = cement - sold, short + wants[date] - sold
        if day >= YEAR and (date + 1 == YEAR or OF_DAY[date + 1] != OF_DAY[date]):
            ends.append(cement + clinker // plant['factor'])
    return short, over, ends


def date_of(start):
    month = OF_DAY[start]
    return f'{month + 1:02}-{start - sum(DAYS[:month]) + 1:02}'


def day_of(date):
    month, day = int(date[:2]) - 1, int(date[3:])
    return sum(DAYS[:month]) + day - 1


def supplied(file, table):
    """What `fconc kiln year` says about a file, without what it copies from the table."""
    def units(value, places):
        whole, _, part = value.partition('.')
        return int(whole + part.ljust(places, '0'))

    kiln, sales = file['kiln'], file['sales']
    runs = kiln.get('runs_percent')
    stops = scaled([(int(run), int(stop)) for run, stop in table['kiln']['stops']], runs and units(runs, 1))
    if 'months' in sales:
        months = [int(tons) * 1000 for tons in sales['months']]
    else:
        region = next(row for row in table['regions'] if row['name'] == sales['like'])
        months = shared([int(part) for part in region['share_ppm']], int(sales['year_tons']) * 1000)
    plant = {'store': int(file['clinker_store']['holds_tons']) * 10**6, 'silos': int(file['cement_silos']['holds_tons']) * 1000,
             'mills': units(file['mills']['tons_per_day'], 1) * 100, 'factor': units(file['mills']['clinker_per_ton'], 3),
             'overhaul': int(file['overhaul']['days'])}
    each = kiln.get('tons_per_day_each')
    rates = [units(rate, 1) * 100_000 for rate in each or [kiln['tons_per_day']]]
    misses = [[int(part) for part in row[2].split()] for row in table['sales']]
    own = [int(part) for row in table['plants'] for part in row.split()]
    region, alone = [], []
    for seed in range(PLAYS):
        firsts = [between(draw(seed, 'stops', at), 0, len(stops) - 1) for at in range(len(rates))]
        miss = misses[between(draw(seed, 'size', 0), 0, len(misses) - 1)]
        made = [[rate * ran // 1440 for ran in minutes(stops, first, 2 * YEAR)] for rate, first in zip(rates, firsts)]
        for plays, more in ((region, 1000), (alone, own[between(draw(seed, 'size', 1), 0, len(own) - 1)])):
            plays.append((made, [months[m] * miss[m] * more // (10**6 * DAYS[m]) for m in OF_DAY]))
    every = sum(months)

    def all_years(start, plant=plant, plays=region):
        starts = start if start is None or isinstance(start, tuple) else (start,) * len(rates)
        return [year(plant, starts, *play) for play in plays]

    def tons(kg):
        return str(half_up(kg, 1000))

    def row(start, years):
        short = sorted(y[0] for y in years)
        return {'starts': date_of(start), 'short_tons': tons(half_up(sum(short), PLAYS)),
                'one_in_ten_tons': tons(short[PLAYS * 9 // 10 - 1]),
                'not_made_tons': str(half_up(sum(y[1] for y in years), 10**6 * PLAYS))}

    def whole(start, years):
        ends = [sorted(y[2][m] for y in years) for m in range(12)]
        days = [[half_up(10 * YEAR * end[at], every) for at in (PLAYS // 10, (PLAYS - 1) // 2, PLAYS * 9 // 10 - 1)] for end in ends]
        return row(start, years) | {
            'years_short': str(sum(y[0] > 0 for y in years)),
            'stock_days': [{'end_of': name, **{key: f'{n // 10}.{n % 10}' for key, n in zip(('one_in_ten', 'median', 'nine_in_ten'), three)}}
                           for name, three in zip(MONTHS, days)]}

    def with_store(part, plays=region):
        other = plant | {'store': plant['store'] * part // 100}
        at_best = row(best, all_years(best, other, plays))
        return {'holds_tons': str(other['store'] // 10**6), 'short_tons': at_best['short_tons'],
                'yours_short_tons': mine and row(day_of(mine), all_years(day_of(mine), other, plays))['short_tons'],
                'not_made_tons': at_best['not_made_tons']}

    def without(plays):
        return tons(half_up(sum(y[0] for y in all_years(None, plays=plays)), PLAYS))

    known = {}

    def cost(starts):
        if starts not in known:
            years = all_years(starts)
            known[starts] = sum(y[0] for y in years), sum(y[1] for y in years), starts
        return known[starts]

    def descend(starts):
        """One kiln after the other goes to its best week, until none has a better one."""
        while True:
            before = starts
            for at in range(len(starts)):
                starts = min((starts[:at] + (day,) + starts[at + 1:] for day in (starts[at], *WEEKS)), key=cost)
            if starts == before:
                return starts

    def way(name, starts):
        return {'way': name, 'starts': [date_of(start) for start in starts]} | {
            key: told for key, told in row(0, all_years(starts)).items() if key != 'starts'} | {
            'one_plant_short_tons': row(0, all_years(starts, plays=alone))['short_tons']}

    def ways(together, given):
        count = len(rates)
        turn = min((tuple((week + at * plant['overhaul']) % YEAR for at in range(count)) for week in WEEKS), key=cost)
        apart = min((tuple((week + at * YEAR // count) % YEAR for at in range(count)) for week in WEEKS), key=cost)
        free = min((together, descend(turn), descend(apart)), key=cost)
        told = [('together', together), ('in turn', turn), ('spread evenly', apart), ('each at its best', free)]
        return [way(name, starts) for name, starts in told + ([('yours', given)] if given else [])]

    found = {start: all_years(start) for start in WEEKS}
    order = {start: (sum(y[0] for y in years), sum(y[1] for y in years), start) for start, years in found.items()}
    best = min(order, key=order.get)
    limit = order[best][0] + PLAYS * every * NEAR // 1000
    mine = file['overhaul'].get('starts')
    given = mine and [mine] * len(rates) or file['overhaul'].get('starts_each')
    ran, stood = sum(run for run, _ in stops), sum(stop for _, stop in stops)
    stands = lambda day: (day - best) % YEAR < plant['overhaul']
    return {
        'runs_percent': (lambda n: f'{n // 10}.{n % 10}')(half_up(1000 * ran, ran + stood)),
        'kiln_makes_tons': str(half_up(sum(one[day] for made, _ in region for one in made for day in range(YEAR, 2 * YEAR) if not stands(day)), 10**6 * PLAYS)),
        'sales_need_tons': str(half_up(every * plant['factor'], 10**6)),
        'best': whole(best, found[best]),
        'yours': mine and whole(day_of(mine), all_years(day_of(mine))),
        'nearly_as_good': [date_of(start) for start in found if order[start][0] <= limit],
        'without_overhaul_short_tons': without(region),
        'starts': [row(start, years) for start, years in found.items()],
        'ways': ways((best,) * len(rates), given and tuple(map(day_of, given))) if each else None,
        'stores': [with_store(part) for part in STORES],
        'one_plant': {'without_overhaul_short_tons': without(alone), 'stores': [with_store(part, alone) for part in STORES]},
    }


if __name__ == '__main__':
    import json
    record = json.loads((Path(__file__).resolve().parents[3] / 'archive/twin/kiln_year.json').read_text(encoding='utf-8'))
    for name in sys.argv[1:]:
        print(json.dumps(supplied(json.loads(Path(name).read_text(encoding='utf-8')), record)))
