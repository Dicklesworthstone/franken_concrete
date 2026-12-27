"""Draws media/core.svg, the sawn face of concrete that the drilled cores in the strength chapter show.

  python3 src/art/core_face.py media/core.svg

Angular stones by a size mix from an inch down, none over another, in mortar with sand. The strip wraps round at its
sides, so that each core can show another part of it.
"""
import math, random, sys

W, H = 360, 250  # 100 dots are the four inches across a core
rng = random.Random(4)
stones = []


def gap(a, b):
    dx = abs(a[0] - b[0])
    dx = min(dx, W - dx)
    return math.hypot(dx, a[1] - b[1]) - (a[2] + b[2])


# Sieve by sieve, from an inch down to a quarter: how much of the face each covers.
for low, high, share in ((8.5, 12.5, 0.16), (5.5, 8.5, 0.13), (3.4, 5.5, 0.09), (2.0, 3.4, 0.05)):
    area, tries = 0.0, 0
    while area < share * W * H and tries < 60000:
        tries += 1
        r = rng.uniform(low, high)
        s = (rng.uniform(0, W), rng.uniform(-4, H + 4), r)
        if all(gap(s, o) > 0.9 for o in stones):
            stones.append(s)
            area += math.pi * r * r * 0.8

# Limestone, darker limestone, chert, a little quartzite.
TONES = ["#8f8b84", "#7d7a75", "#a19c92", "#6b6966", "#b3aa9a", "#86796a", "#5c5b5a", "#c1bbb0"]


def shape(x, y, r):
    n = rng.randint(6, 9)
    turn, flat, lean = rng.uniform(0, 6.28), rng.uniform(0.62, 1.0), rng.uniform(0, 3.14)
    points = []
    for i in range(n):
        a = turn + (i + rng.uniform(-0.28, 0.28)) * 2 * math.pi / n
        d = r * rng.uniform(0.86, 1.1)
        px, py = d * math.cos(a), d * math.sin(a) * flat
        points.append((x + px * math.cos(lean) - py * math.sin(lean), y + px * math.sin(lean) + py * math.cos(lean)))
    return points


def outline(points):
    """In half dots and in steps from one corner to the next, which keeps the file small."""
    whole = [(round(2 * x), round(2 * y)) for x, y in points]
    steps = [f"{b[0] - a[0]} {b[1] - a[1]}" for a, b in zip(whole, whole[1:])]
    return f"M{whole[0][0]} {whole[0][1]}l" + " ".join(steps).replace(" -", "-") + "z"


paths = {}
for x, y, r in stones:
    points, tone = shape(x, y, r), rng.choice(TONES)
    for shift in (0, W if x < r * 1.2 else -W if x > W - r * 1.2 else 0):
        if shift or shift == 0 and (tone, x, y, 0) not in paths:
            paths[(tone, x, y, shift)] = outline([(px + shift, py) for px, py in points])
by_tone = {}
for (tone, *_), d in paths.items():
    by_tone.setdefault(tone, []).append(d)
sand = {"#7b776f": [], "#c4bfb4": []}
for _ in range(260):
    x, y = rng.uniform(0, W), rng.uniform(0, H)
    if all(gap((x, y, 0.8), o) > 0 for o in stones):
        sand[rng.choice(list(sand))].append(f"M{2 * x:.0f} {2 * y:.0f}h2v2h-2z")
body = "".join(f'<path fill="{t}" d="{"".join(d)}"/>' for t, d in {**sand, **by_tone}.items())
svg = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {2 * W} {2 * H}"><path fill="#a2a19c" d="M0 0h{2 * W}v{2 * H}H0z"/>{body}</svg>\n'
open(sys.argv[1], "w").write(svg)
print(len(stones), "stones,", len(svg), "bytes")
