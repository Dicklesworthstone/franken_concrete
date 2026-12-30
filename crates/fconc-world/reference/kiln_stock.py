"""A cement plant from today's stock on, day by day: a second implementation of `kiln_stock.rs` and of its command.

    python3 crates/fconc-world/reference/kiln_stock.py FILE...           what `fconc kiln stock` must say about a file
    python3 crates/fconc-world/reference/kiln_stock.py --check | --write  the kept answers for the examples

Each play has the next 365 days once. The kiln goes on from a drawn minute of its record in which it did what it does
now. Sales miss the plan as those of a real region did in two years in a row: the first for the rest of this year of the
calendar, the second for the months of the next. So each month misses the same month of the year before, which is known
today. `one_plant` has the same plays with sales that also miss as the output of a plant missed its region's in two years
in a row. The table is that of `kiln_year.py`, and so are the units: grams of clinker, kilograms of cement, minutes.
Each of several kilns goes on from a minute of its own.
"""
from bisect import bisect_right
from calendar import monthrange
from datetime import date, timedelta
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from day import between, draw, shared  # noqa: E402
from kiln_year import half_up, minutes, scaled  # noqa: E402

ROOT = Path(__file__).resolve().parents[3]
TABLE = ROOT / 'archive/twin/kiln_year.json'
EXAMPLES = ROOT / 'fixtures/kiln_stock'
ANSWERS = ROOT / 'fixtures/twin/kiln_stock_answers.json'
PLAYS = 1000
DAYS = 365


def rest_of(stops, now, minute):
    """The record from the `minute`-th minute on in which the kiln did what it does `now` (None: any minute)."""
    kinds = [(at, kind, length) for at, pair in enumerate(stops) for kind, length in zip(('runs', 'stands'), pair)
             if now in (kind, None)]
    for at, kind, length in kinds:
        if minute < length:
            run, stop = stops[at]
            head = (length - minute, stop) if kind == 'runs' else (0, length - minute)
            return [head, *stops[at + 1:], *stops[:at + 1]]
        minute -= length
    raise ValueError('the record has no such minute')


def course(plant, clinker, cement, bought, made, wants, starts):
    """(kilograms short, the first day on which some was, grams without room, the stock at the end of each day). `made`
    has a list for each kiln, and `starts` the day on which its overhaul begins, or None."""
    short, first, over, stock = 0, None, 0, []
    for day, wanted in enumerate(wants):
        clinker += bought.get(day, 0) + sum(kiln[day] for kiln, start in zip(made, starts)
                                            if start is None or not 0 <= day - start < plant['overhaul'])
        ground = min(plant['mills'], plant['silos'] - cement + wanted, clinker // plant['factor'])
        clinker -= ground * plant['factor']
        lost = max(0, clinker - plant['store'])
        clinker, over = clinker - lost, over + lost
        there = cement + ground
        lacking = max(0, wanted - there)
        cement = max(0, there - wanted)
        if lacking and first is None:
            first = day
        short += lacking
        stock.append(cement + clinker // plant['factor'])
    return short, first, over, stock


def units(value, places):
    whole, _, part = value.partition('.')
    return int(whole + part.ljust(places, '0'))


def supplied(file, table):
    """What `fconc kiln stock` says about a file, without what it copies from the table."""
    today = date.fromisoformat(file['today'])
    dates = [today + timedelta(day) for day in range(DAYS)]
    kiln, sales, overhaul = file['kiln'], file['sales'], file.get('overhaul')
    runs = kiln.get('runs_percent')
    stops = scaled([(int(run), int(stop)) for run, stop in table['kiln']['stops']], runs and units(runs, 1))
    if 'months' in sales:
        months = [int(tons) * 1000 for tons in sales['months']]
    else:
        region = next(row for row in table['regions'] if row['name'] == sales['like'])
        months = shared([int(part) for part in region['share_ppm']], int(sales['year_tons']) * 1000)
    store, silos, mills = file['clinker_store'], file['cement_silos'], file['mills']
    plant = {'store': int(store['holds_tons']) * 10**6, 'silos': int(silos['holds_tons']) * 1000,
             'mills': units(mills['tons_per_day'], 1) * 100, 'factor': units(mills['clinker_per_ton'], 3),
             'overhaul': int(overhaul['days']) if overhaul else 0}
    clinker, cement = int(store['has_tons']) * 10**6, int(silos['has_tons']) * 1000
    bought = {}
    for row in file.get('clinker_bought') or []:
        day = (date.fromisoformat(row['on']) - today).days
        bought[day] = bought.get(day, 0) + int(row['tons']) * 10**6
    misses = {(name, int(year)): [int(part) for part in parts.split()] for name, year, parts in table['sales']}
    pairs = [(misses[name, int(year)], misses[name, int(year) + 1]) for name, year, _ in table['sales']
             if (name, int(year) + 1) in misses]
    each = kiln.get('tons_per_day_each')
    rates = [units(rate, 1) * 100_000 for rate in each or [kiln['tons_per_day']]]
    now = (kiln.get('now_each') or [None] * len(rates)) if each else [kiln.get('now')]
    ran, stood = sum(run for run, _ in stops), sum(stop for _, stop in stops)
    among = {'runs': ran, 'stands': stood, None: ran + stood}
    own = [two for row in table['plants'] for years in [[int(part) for part in row.split()]] for two in zip(years, years[1:])]
    region, alone, lasts = [], [], [monthrange(d.year, d.month)[1] for d in dates]
    for seed in range(PLAYS):
        rings = [rest_of(stops, does, between(draw(seed, 'stops', at), 0, among[does] - 1)) for at, does in enumerate(now)]
        pair = pairs[between(draw(seed, 'size', 0), 0, len(pairs) - 1)]
        made = [[rate * part // 1440 for part in minutes(ring, 0, DAYS)] for rate, ring in zip(rates, rings)]
        for plays, more in ((region, (1000, 1000)), (alone, own[between(draw(seed, 'size', 1), 0, len(own) - 1)])):
            plays.append((made, [months[d.month - 1] * pair[d.year - today.year][d.month - 1] * more[d.year - today.year]
                                 // (10**6 * days) for d, days in zip(dates, lasts)]))

    def tons(kg):
        return str(half_up(kg, 1000))

    def courses(plays, starts):
        return [course(plant, clinker, cement, bought, *play, starts) for play in plays]

    def shortage(found):
        short = sorted(one[0] for one in found)
        return {'plays_short': str(sum(kg > 0 for kg in short)), 'short_tons': tons(half_up(sum(short), PLAYS)),
                'one_in_ten_tons': tons(short[PLAYS * 9 // 10 - 1])}

    def stock(found, day):
        """Less than this in one play of ten, in half of them, in nine of ten."""
        held = sorted(one[3][day] for one in found)
        return [tons(held[at]) for at in (PLAYS // 10, (PLAYS - 1) // 2, PLAYS * 9 // 10 - 1)]

    def plan(found):
        firsts = sorted(one[1] for one in found if one[1] is not None)
        ends = [day for day, d in enumerate(dates) if day == DAYS - 1 or d.month != dates[day + 1].month]
        by = lambda n: str(dates[firsts[n - 1]]) if len(firsts) >= n else None
        return shortage(found) | {
            'one_in_ten_short_by': by(PLAYS // 10), 'half_short_by': by(PLAYS // 2),
            'no_room_tons': str(half_up(sum(one[2] for one in found), 10**6 * PLAYS)),
            'stock': [{'at_end_of': str(dates[day]), 'plays_short': str(bisect_right(firsts, day))}
                      | dict(zip(('one_in_ten_tons', 'median_tons', 'nine_in_ten_tons'), stock(found, day)))
                      for day in ends]}

    planned = (overhaul.get('starts_each') or [overhaul['starts']]) if overhaul else [None] * len(rates)
    begins = [start and (date.fromisoformat(start) - today).days for start in planned]

    def offers(plays, planned):
        """The plan with the offered clinker as one more delivery, on each seventh day from today on."""
        rows = []
        for on in range(0, DAYS, 7):
            more = bought | {on: bought.get(on, 0) + int(file['clinker_offered']['tons']) * 10**6}
            found = [course(plant, clinker, cement, more, *play, begins) for play in plays]
            told = shortage(found)
            rows.append({'on': str(dates[on])} | told | {
                'saves_tons': str(int(planned['short_tons']) - int(told['short_tons'])),
                'no_room_tons': str(half_up(sum(one[2] for one in found), 10**6 * PLAYS)),
                'left_tons': stock(found, DAYS - 1)[1]})
        most = max(int(row['saves_tons']) for row in rows)
        good = [row['on'] for row in rows if most > 0 and 10 * int(row['saves_tons']) >= 9 * most]
        return {'nearly_as_good': good, 'arrivals': rows}

    def moved(plays, at):
        """One kiln's overhaul from each week on, if it is still to come; the others stay as planned."""
        rows = []
        if begins[at] is not None and begins[at] >= 0:
            for start in range(0, DAYS - plant['overhaul'] + 1, 7):
                found = courses(plays, begins[:at] + [start] + begins[at + 1:])
                rows.append({'starts': str(dates[start])} | shortage(found) | {'left_tons': stock(found, DAYS - 1)[1]})
        return rows

    def told(plays):
        planned = plan(courses(plays, begins))
        without = shortage(courses(plays, [None] * len(rates))) if overhaul else None
        return {'plan': planned, 'without_overhaul': without, 'starts': [] if each else moved(plays, 0),
                'moves': [{'kiln': str(at + 1), 'starts': moved(plays, at)} for at in range(len(rates))] if each else None,
                'offered': offers(plays, planned) if file.get('clinker_offered') else None}

    share = half_up(1000 * ran, ran + stood)
    return {
        'today': str(today), 'until': str(dates[-1]), 'runs_percent': f'{share // 10}.{share % 10}',
        'plays': str(PLAYS), **told(region), 'one_plant': told(alone),
    }


def answers():
    table = json.loads(TABLE.read_text(encoding='utf-8'))
    rows = [{'file': path.name, 'data': supplied(json.loads(path.read_text(encoding='utf-8')), table)}
            for path in sorted(EXAMPLES.glob('*.json'))]
    return '[\n' + ',\n'.join(json.dumps(row) for row in rows) + '\n]\n'


if __name__ == '__main__':
    if sys.argv[1:] == ['--check']:
        sys.exit(0 if ANSWERS.read_text(encoding='utf-8') == answers() else f'{ANSWERS} is stale')
    if sys.argv[1:] == ['--write']:
        ANSWERS.write_text(answers(), encoding='utf-8')
        sys.exit()
    record = json.loads(TABLE.read_text(encoding='utf-8'))
    for name in sys.argv[1:]:
        print(json.dumps(supplied(json.loads(Path(name).read_text(encoding='utf-8')), record)))
