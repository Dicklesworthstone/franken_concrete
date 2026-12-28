"""What a mill's electricity costs in a year on a tariff with charges for the highest load, and how to run it for less: a
second implementation of `mill_bill.rs`, with arrays of numpy.

Each hour of the year lies in one period of the tariff. A period has a price of its energy and a charge for the highest
load that it saw in a month. The rest of the plant is taken to draw the same all the time. Then a mill adds its whole
power to a period's highest load as soon as it runs one hour in it, and the rest of that month is free of the charge.
So the question is not how much to run in the dear hours, but whether to run in them at all.

The mill breaks at random, and nobody knows when. For every hour of the year, every content of the silo, whether the
mill runs and which charges of the month are paid already, `values` works out what the rest of the year costs on
average, from the last hour to the first. Nothing is drawn at random, and no other rule costs less than `best`.

The silo's content is in hundredths of what the mill makes in an hour, so it loses `share` in each hour. Money is in
thousandths of a cent, counts and hours are in millionths. Averages are rounded down in each hour.

mill_bill.py FILE...            answer files such as fixtures/mill/bill.json, one line each (about a minute for a file)
mill_bill.py --check | --write  the answers that `fconc mill bill` is held to, in fixtures/twin/mill_bill_answers.json
"""
from concurrent.futures import ProcessPoolExecutor
import datetime as dt
import json
from math import gcd
from pathlib import Path
import sys

try:
    import numpy as np
except ImportError:  # `read` and what it needs work without it
    np = None

ROOT = Path(__file__).resolve().parents[3]
ANSWERS = ROOT / 'fixtures/twin/mill_bill_answers.json'
ONE = 1_000_000
USD = 100_000


class Mill:
    def __init__(self, share, days, start, gap, repair, lost):
        """`start` is what a start costs, `lost` what an hour of the mill's output costs that is lacking. The mill
        breaks once in `gap` hours of running and then stands for 1 to 2 x `repair` - 1 hours, all equally likely."""
        self.share, self.start, self.gap, self.length, self.lost = share, start, gap, 2 * repair - 1, lost
        self.high = share * 24 * days
        self.unit = gcd(share, 100)


def values(mill, hours, prices, fees, rule):
    """What the year costs on average from each state of its first hour: {name: array[paid][runs][silo]}, and for each
    hour the states in which the mill runs.

    hours: (period, month) of each. prices, fees: of each period, for an hour of the mill and for a month's charge.
    rule: None for the best, or a function (period, runs, silo) -> whether the mill should run, for an array of silos.
    """
    unit, count = mill.unit, len(prices)
    step, gain, top = mill.share // unit, (100 - mill.share) // unit, mill.high // unit
    deep, masks = (mill.length + 1) * step, 1 << count
    names = ['cost', 'starts', 'short', *(f'hours {p}' for p in range(count)), *(f'months {p}' for p in range(count))]
    silo, level = np.arange(-deep, top + 1), np.arange(top + 1)
    lack = np.maximum(-silo, 0)
    lacking = {'cost': lack * (mill.lost * unit // 100), 'short': lack * (unit * ONE // 100)}

    def standing(at):
        """The values of a mill that stands, for a silo that also may be below zero: that is what it lacked till then."""
        wide = {name: np.concatenate([np.repeat(at[name][:, 0, :1], deep, axis=1), at[name][:, 0]], axis=1) for name in names}
        return {name: wide[name] + lacking.get(name, 0) for name in names}

    # What is left at the end is worth the energy that it would take in the cheapest period.
    now = {name: np.zeros((masks, 2, top + 1), dtype=np.int64) for name in names}
    now['cost'][:] = -(level * unit * min(prices) // 100)
    ends = standing(now)
    # later[k]: the values of a mill that stands k + 1 hours from now. After the end nothing more is drawn.
    later = [{name: ends[name][:, np.minimum(np.arange(len(silo)) + k * step, len(silo) - 1)] for name in names}
             for k in range(mill.length)]
    runs = []
    for h in range(len(hours) - 1, -1, -1):
        period, month = hours[h]
        if h + 1 < len(hours) and hours[h + 1][1] != month:
            # Seen from the month before, nothing of the next one is paid, also after a repair that ends in it.
            now = {name: np.repeat(now[name][:1], masks, axis=0) for name in names}
            later = [{name: np.repeat(at[name][:1], masks, axis=0) for name in names} for at in later]
        bit = 1 << period
        unpaid = np.array([not mask & bit for mask in range(masks)])[:, None]
        then = np.arange(masks) | bit
        stand = {name: later[0][name][:, deep - step:len(silo) - step] for name in names}
        broken = {name: sum(later[k][name][:, deep - (k + 1) * step:len(silo) - (k + 1) * step]
                            for k in range(mill.length)) for name in names}
        fits = level + gain <= top
        new = {name: np.empty((masks, 2, top + 1), dtype=np.int64) for name in names}
        chosen = np.zeros((masks, 2, top + 1), dtype=bool)
        for on in (0, 1):
            more = {'cost': prices[period] + (0 if on else mill.start) + unpaid * fees[period], 'starts': 0 if on else ONE,
                    f'hours {period}': ONE, f'months {period}': unpaid * ONE}
            run = {}
            for name in names:
                good = now[name][then, 1][:, np.minimum(level + gain, top)] + more.get(name, 0)
                run[name] = ((mill.gap - 1) * mill.length * good + broken[name]) // (mill.gap * mill.length)
            want = run['cost'] < stand['cost'] if rule is None else rule(period, on, level * unit)
            chosen[:, on] = fits & want
            for name in names:
                new[name][:, on] = np.where(chosen[:, on], run[name], stand[name])
        now = new
        later = [standing(now), *later[:-1]]
        runs.append(chosen)
    return now, runs[::-1]


def until_full(mill):
    """Runs until the silo is full, and again when a third of it is gone."""
    return lambda period, on, silo: bool(on) | (silo <= mill.high * 2 // 3)


def never_in(mill, dearest):
    """Never runs in the period with the highest charge. In all others it keeps the silo nearly full."""
    return lambda period, on, silo: (period != dearest) & (bool(on) | (silo <= mill.high * 9 // 10))


def scaled(word, places):
    whole, _, part = word.partition('.')
    return int(whole + part.ljust(places, '0'))


def calendar(year, rules, holidays):
    """(period, month) of each hour of the year. The first rule that fits decides."""
    rows, day = [], dt.date(year, 1, 1)
    while day.year == year:
        works = day.weekday() < 5 and day.isoformat() not in holidays
        for hour in range(24):
            rows.append((next(period for period, months, weekdays, begins, ends in rules
                              if day.month in months and (works or not weekdays) and begins <= hour < ends), day.month))
        day += dt.timedelta(1)
    return rows


def half_up(a, b):
    return (2 * a + b) // (2 * b)


def decimal(number, places):
    size = f'{abs(number):0{places + 1}}'
    return f"{'-' if number < 0 else ''}{size[:-places]}.{size[-places:]}"


def read(file):
    """The mill, the hours, the prices and the charges of a file, and the charge that every hour of a month brings."""
    kw = int(file['mill']['power_kw'])
    mill = Mill(int(file['mill']['busy_percent']), int(file['silo']['holds_days']), int(file['mill']['start_usd']) * USD,
                int(file['mill']['stops_apart_hours']), int(file['mill']['stop_hours']),
                int(file['silo']['lacking_usd_per_hour']) * USD)
    names = [period['name'] for period in file['periods']]
    prices = [scaled(period['energy_usd_per_kwh'], 5) * kw for period in file['periods']]
    fees = [scaled(period['highest_load_usd_per_kw'], 2) * 1000 * kw for period in file['periods']]
    rules = [(names.index(rule['period']), {int(m) for m in rule.get('months') or range(1, 13)}, bool(rule.get('weekdays')),
              int(rule['from']), int(rule['to'])) for rule in file['hours']]
    hours = calendar(int(file['year']), rules, set(file.get('holidays') or ()))
    return mill, hours, prices, fees, scaled(file.get('any_hour_usd_per_kw') or '0', 2) * 1000 * kw


def blocks(row):
    """[first, last] of each unbroken run of true values."""
    ends = np.flatnonzero(np.diff(np.concatenate([[0], row.astype(np.int64), [0]])))
    return [(int(first), int(after) - 1) for first, after in zip(ends[::2], ends[1::2])]


def limits(mill, hours, fees, runs):
    """For each month and each period but the one with the lowest charge: from and to how many hours of sales in the
    silo a mill that stands begins to run in the first such hour of the first, the middle and the last day that has one,
    if of the month's charges only the lower ones are paid. Often it is one range from 0 on."""
    rows, order = [], sorted(range(len(fees)), key=lambda p: (fees[p], p))
    for month in range(1, 13):
        for place in range(len(fees) - 1, 0, -1):
            period = order[place]
            firsts = {}
            for h, (p, m) in enumerate(hours):
                if (p, m) == (period, month):
                    firsts.setdefault(h // 24, h)
            if not firsts:
                continue
            firsts = [firsts[day] for day in sorted(firsts)]
            row = {'month': str(month), 'period': period}
            for name, h in (('first_day', firsts[0]), ('middle_day', firsts[len(firsts) // 2]), ('last_day', firsts[-1])):
                row[name] = [[decimal(half_up(level * mill.unit * 10, mill.share), 1) for level in block]
                             for block in blocks(runs[h][sum(1 << p for p in order[:place]), 0])]
            rows.append(row)
    return rows


def supplied(file):
    """What `fconc mill bill` says about a file."""
    mill, hours, prices, fees, fixed = read(file)
    names = [period['name'] for period in file['periods']]
    dearest = max(range(len(fees)), key=lambda p: (fees[p], -p))
    half = mill.high // 2 // mill.unit
    fixed *= 12
    ways, first = [], None
    for way, rule in (('until_full', until_full(mill)), ('never_in_dearest', never_in(mill, dearest)), ('best', None)):
        now, runs = values(mill, hours, prices, fees, rule)
        told = {name: int(at[0, 0, half]) for name, at in now.items()}
        total = told['cost'] + half * mill.unit * min(prices) // 100 + fixed
        first = total if first is None else first
        ran, paid = ([told[f'{what} {p}'] for p in range(len(names))] for what in ('hours', 'months'))
        ways.append({
            'way': way, 'total_usd': str(half_up(total, USD)), 'saves_usd': str(half_up(first - total, USD)),
            'saves_percent': decimal(half_up(1000 * (first - total), first), 1),
            'energy_usd': str(half_up(sum(n * price for n, price in zip(ran, prices)), ONE * USD)),
            'highest_load_usd': str(half_up(sum(n * fee for n, fee in zip(paid, fees)) + fixed * ONE, ONE * USD)),
            'starts': str(half_up(told['starts'], ONE)), 'lacking_hours': decimal(half_up(told['short'], ONE // 100), 2),
            'periods': [{'name': name, 'run_hours': decimal(half_up(n, ONE // 10), 1),
                         'months_paid': decimal(half_up(m, ONE // 100), 2)} for name, n, m in zip(names, ran, paid)],
        })
    return {
        'periods': [{'name': name, 'hours': str(sum(p == i for p, _ in hours)), 'one_month_usd': str(half_up(fees[i], USD))}
                    for i, name in enumerate(names)],
        'ways': ways,
        'run_if_silo_holds': [{**row, 'period': names[row['period']]} for row in limits(mill, hours, fees, runs)],
    }


def kept(row):
    """The answer to a row of the file of answers; without an input of its own it is the example's."""
    return supplied(row['input'] or json.loads((ROOT / 'fixtures/mill/bill.json').read_text(encoding='utf-8')))


if __name__ == '__main__':
    if sys.argv[1:] in (['--check'], ['--write']):
        rows = json.loads(ANSWERS.read_text(encoding='utf-8'))
        with ProcessPoolExecutor(len(rows)) as pool:
            found = [{**row, 'data': data} for row, data in zip(rows, pool.map(kept, rows))]
        if sys.argv[1] == '--write':
            ANSWERS.write_text(json.dumps(found, indent=1) + '\n', encoding='utf-8')
        elif found != rows:
            sys.exit(f'{ANSWERS} is stale')
    else:
        for name in sys.argv[1:]:
            print(json.dumps(supplied(json.loads(Path(name).read_text(encoding='utf-8')))), flush=True)
