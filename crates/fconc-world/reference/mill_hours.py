"""When to run a mill that fills a silo, at prices that change by the hour: a second implementation of `mill_hours.rs`.

A mill runs or stands for whole hours. While it runs, `rate` goes into the silo each hour; what is drawn from the silo
goes on all the time. Amounts may have any unit as long as it is the same one throughout. Prices are whole cents per
MWh, power is in kW, so money is in thousandths of a cent. A start costs something, a silo below the amount to keep back
costs SHORT for each unit and hour, and what is in the silo at the end counts at the price of one hour of the plan.

`year` plays a span of hours four ways with the same breakdowns:
  full       looks at no price: runs until the silo is full, starts again when a third of it is gone;
  timetable  stands for the same hours every day;
  ahead      plans at 13:00, when the next day's prices are out, and takes the days after to be like the past ones;
  told       the same, but the days after are known too, which nobody can know.
"""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from day import between, draw  # noqa: E402

FAR = 1 << 100
SHORT = 200_000 * 1000
OUT = 13                     # the hour at which the next day's prices are known
LOOK = 72                    # hours that a plan covers
LIKE = 14                    # days whose mean stands for a day not yet known
BACK = 30                    # percent of the silo that a plan keeps back for breakdowns


def plan(prices, drawn, rate, kw, level, low, high, on, start, share, barred=()):
    """(1 or 0 for each hour, cost): the cheapest hours to run. `share` is the percent of the hours that a mill needs.
    In the hours that `barred` names it has to stand.

    Of plans that cost the same, the one that stands in the last hour, then the one with the fewest hours, is taken; and
    going back from there, standing before running if the hour itself stands, running before standing if it runs.
    """
    hours = len(prices)
    worth = sorted(prices)[(hours - 1) * share // 100] * kw
    stand, run = [FAR] * (hours + 1), [FAR] * (hours + 1)
    (run if on else stand)[0] = 0
    came, gone = [], 0
    for h, price in enumerate(prices):
        gone += drawn[h]
        next_stand, next_run = [FAR] * (hours + 1), [FAR] * (hours + 1)
        from_run, stayed = [False] * (hours + 1), [False] * (hours + 1)
        for k in range(h + 2):                               # hours run up to and with this one
            after = level + k * rate - gone
            short = max(low - after, 0) * SHORT
            from_run[k] = run[k] < stand[k]
            best = min(run[k], stand[k])
            if best < FAR:
                next_stand[k] = best + short
            if k and after <= high and h not in barred:
                stayed[k] = run[k - 1] <= stand[k - 1] + start
                best = min(run[k - 1], stand[k - 1] + start)
                if best < FAR:
                    next_run[k] = best + price * kw + short
        stand, run = next_stand, next_run
        came.append((from_run, stayed))
    best = None
    for state, costs in enumerate((stand, run)):
        for k, cost in enumerate(costs):
            if cost < FAR:
                total = cost * rate - (level + k * rate - gone) * worth
                if best is None or total < best[0]:
                    best = (total, state, k, cost)
    _, state, k, cost = best
    chosen = []
    for from_run, stayed in reversed(came):
        chosen.append(state)
        if state:
            state = int(stayed[k])
            k -= 1
        else:
            state = int(from_run[k])
    return chosen[::-1], cost


def half_up(a, b):
    """a / b to the nearest whole number, for b above 0; halves go up."""
    return (2 * a + b) // (2 * b)


def standing(prices, clock, share):
    """The hours at which a timetable stands: one block a day, where these prices were highest on average.

    The mill gets 8% more hours than it needs, so that it can make up for breakdowns.
    """
    need = min(24, share * 24 * 108 // 10_000 + 1)
    total = [sum(p for p, c in zip(prices, clock) if c == hour) for hour in range(24)]
    count = [max(1, clock.count(hour)) for hour in range(24)]
    mean = [half_up(t, c) for t, c in zip(total, count)]
    blocks = [{(first + i) % 24 for i in range(24 - need)} for first in range(24)]
    return max(blocks, key=lambda block: sum(mean[hour] for hour in block))


def year(prices, clock, begin, way, share, days, kw, start, seed, gap=100, repair=6):
    """Plays the hours from `begin` on. `clock` is the hour of the day of each price, 0 to 23, or 24 on the longest day.

    Amounts are in hundredths of what the mill makes in an hour, so the silo loses `share` each hour. A running mill
    breaks once in `gap` hours and stands for 1 to 2 x `repair` - 1 hours, even if the silo runs empty meanwhile.
    """
    high = share * 24 * days
    low = high * BACK // 100
    level, on, down, ahead = high // 2, False, 0, []
    ran = starts = short = spent = 0
    block = standing(prices[:begin], clock[:begin], share) if way == 'timetable' else set()
    known = begin
    for h in range(begin, len(prices)):
        if way in ('ahead', 'told'):
            if h == begin or clock[h] == OUT:
                ahead, nights = [], 0
                known = h + 1
                while known < len(prices) and nights + (clock[known] == 0) < (2 if clock[h] == OUT else 1):
                    nights += clock[known] == 0
                    known += 1
            if not down and not ahead:
                last = max(known, min(h + LOOK, len(prices)))
                if way == 'told':
                    seen = prices[h:last]
                else:
                    past = range(max(0, known - LIKE * 24), known)
                    like = {}
                    for j in past:
                        like.setdefault(clock[j], []).append(prices[j])
                    whole = [prices[j] for j in past]
                    seen = prices[h:known] + [
                        half_up(sum(like.get(clock[j], whole)), len(like.get(clock[j], whole)))
                        for j in range(known, last)
                    ]
                ahead = plan(seen, [share] * len(seen), 100, kw, level, low, high, on, start, share)[0]
        broken = down > 0
        if broken:
            want, down, ahead = False, down - 1, []
        elif way == 'full':
            want = on or level <= high * 2 // 3
        elif way == 'timetable':
            want = clock[h] % 24 not in block or level < high // 4
        else:
            want = bool(ahead.pop(0))
        if level + 100 - share > high:
            want = False
        elif not broken and level < share and way not in ('ahead', 'told'):
            want = True
        if want and between(draw(seed, 'stops', h), 1, gap) == 1:
            want, down, ahead = False, between(draw(seed, 'stop_length', h), 1, 2 * repair - 1) - 1, []
        starts += want and not on
        on = want
        ran += want
        spent += prices[h] * kw * want
        level += 100 * want - share
        if level < 0:
            short, level = short - level, 0
    return {'spent': spent + starts * start, 'ran': ran, 'starts': starts, 'short': short, 'level': level,
            'hours': len(prices) - begin}


def until_full(drawn, rate, level, low, high, on, barred=()):
    """The hours that a mill runs whose crew looks at no price: until the silo is full, and again when a third is gone
    or less is left than should be kept back."""
    chosen = []
    for h, out in enumerate(drawn):
        on = h not in barred and level + rate - out <= high and (on or level * 3 <= high * 2 or level < low)
        chosen.append(int(on))
        level += rate * on - out
    return chosen


def tally(chosen, prices, drawn, rate, kw, level, low, on, start):
    """What the chosen hours come to: (levels after each hour, thousandths of a cent for power, starts)."""
    levels, power, starts = [], 0, 0
    for run, price, out in zip(chosen, prices, drawn):
        level += rate * run - out
        levels.append(level)
        power += price * kw * run
        starts += run and not on
        on = bool(run)
    return levels, power, starts


def scaled(word, places):
    """A decimal as a whole number of units of its last place."""
    sign, size = (-1, word[1:]) if word.startswith('-') else (1, word)
    whole, _, part = size.partition('.')
    return sign * int(whole + part.ljust(places, '0'))


def with_places(number, places):
    size = f"{abs(number):0{places + 1}}"
    return f"{'-' if number < 0 else ''}{size[:-places]}.{size[-places:]}"


def supplied(file):
    """What `fconc mill hours` says about a file: when to run a mill of one's own."""
    mill, silo, rows = file['mill'], file['silo'], file['hours']
    rate, kw = scaled(mill['tons_per_hour'], 1), int(mill['power_kw'])
    start, on = int(mill.get('start_usd') or 0) * 100_000, mill['runs_now']
    high, level, low = (scaled(silo[key], 1) for key in ('holds_tons', 'in_it_tons', 'keep_tons'))
    prices = [scaled(row['price_usd_per_mwh'], 2) for row in rows]
    drawn = [scaled(row['drawn_tons'], 1) for row in rows]
    barred = {h for h, row in enumerate(rows) if row.get('must_stand')}
    share = min(100, half_up(100 * sum(drawn), rate * len(rows)))
    worth = sorted(prices)[(len(prices) - 1) * share // 100]
    ways = {}
    for name, chosen in (('plan', plan(prices, drawn, rate, kw, level, low, high, on, start, share, barred)[0]),
                         ('until_full', until_full(drawn, rate, level, low, high, on, barred))):
        levels, power, starts = tally(chosen, prices, drawn, rate, kw, level, low, on, start)
        ways[name] = (chosen, levels, power, starts)

    def said(name):
        chosen, levels, power, starts = ways[name]
        return {
            'run_hours': str(sum(chosen)), 'starts': str(starts),
            'energy_usd': with_places(half_up(power, 1000), 2),
            'total_usd': with_places(half_up(power + starts * start, 1000), 2),
            'ends_with_tons': with_places(levels[-1], 1),
            'least_tons': with_places(min(levels), 1),
            'hours_below_keep': str(sum(at < low for at in levels)),
        }
    (_, mine, power, starts), (_, other, dear, often) = ways['plan'], ways['until_full']
    more = (dear - power + (often - starts) * start) * rate - (other[-1] - mine[-1]) * worth * kw
    empty = next((rows[h]['starts'] for h, at in enumerate(mine) if at < 0), None)
    return {
        'busy_percent': str(share), 'left_counts_at_usd_per_mwh': with_places(worth, 2),
        'plan': said('plan'), 'until_full': said('until_full'),
        'saves_usd': with_places(half_up(more, 1000 * rate), 2), 'runs_empty_at': empty,
        'hours': [{'starts': row['starts'], 'price_usd_per_mwh': with_places(price, 2), 'run': bool(run),
                   'tons_after': with_places(at, 1)}
                  for row, price, run, at in zip(rows, prices, ways['plan'][0], mine)],
    }


if __name__ == '__main__':
    import json
    for name in sys.argv[1:]:
        print(json.dumps(supplied(json.loads(Path(name).read_text(encoding='utf-8')))))
