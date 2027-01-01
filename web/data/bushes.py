"""Finds the brush round San Antonio's plants: what is lower than the 2.5 m from which the laser survey counts a tree.

    uv run --with numpy --with pillow python data/bushes.py [LOOK]

`make.py` runs it at the end of its step `rounds`. By itself it takes what is in this folder and in ../media/air, and
writes `bushes` into round-0.json to round-6.json. Places and darkness are read off the photograph. How high a bush is, no
record says: it is taken to be a little higher than it is wide, and never as high as the survey's least tree.
"""

import base64, json, pathlib, sys

import numpy as np
import PIL.Image, PIL.ImageDraw

HERE = pathlib.Path(__file__).resolve().parent
# Metres to a side of the photograph, dots that it is read in, and metres to a dot.
WIDE, DOTS = 1600, 1024
STEP = WIDE / DOTS
# A bush is darker than this share of what lies some 20 m round it.
DARK = 0.85


def unpack(text):
    """What `small` in make.py packs: seven bits to a byte, the lowest first."""
    value = shift = 0
    for byte in base64.b64decode(text):
        value |= (byte & 127) << shift
        if byte & 128:
            shift += 7
        else:
            yield value
            value = shift = 0


def pack(numbers):
    out = bytearray()
    for n in numbers:
        while n > 127:
            out.append(n & 127 | 128)
            n >>= 7
        out.append(n)
    return base64.b64encode(bytes(out)).decode()


signed = lambda n: n * 2 if n >= 0 else -n * 2 - 1
back = lambda n: -(n + 1) // 2 if n & 1 else n // 2


def mean(a, r):
    """Of the square that reaches `r` dots to each side."""
    s = np.pad(a, ((r + 1, r), (r + 1, r)), mode="edge").cumsum(0).cumsum(1)
    k = 2 * r + 1
    return (s[k:, k:] - s[:-k, k:] - s[k:, :-k] + s[:-k, :-k]) / k**2


def crowns(text):
    """The survey's trees, metres east and north of the south-west corner, and how wide to each side."""
    n, x, y = list(unpack(text)), 0, 0
    for i in range(0, len(n), 4):
        x, y = x + back(n[i]), y + back(n[i + 1])
        yield x / 2, y / 2, n[i + 3] / 8


def find(photograph, trees):
    """(x, y, crown), m. A bush is the darkest of its neighbours, much darker than the ground, and not beside paving."""
    im = np.asarray(photograph.convert("RGB").resize((DOTS, DOTS), PIL.Image.BOX)).astype(np.float64)
    bright = im @ [0.3, 0.6, 0.1]
    ground = mean(bright, 6)
    warm = (im[..., 0] - im[..., 2]) / np.maximum(bright, 1)
    green = (im[..., 1] - im[..., 0]) / np.maximum(bright, 1)
    paved = (warm < 0.09) & (green < 0.03) & (bright > 120)
    least = np.stack([np.roll(bright, (i, j), (0, 1)) for i in (-1, 0, 1) for j in (-1, 0, 1) if i or j]).min(0)
    found = (bright <= least) & (bright < DARK * ground) & (green > -0.02) & (mean(warm, 6) > 0.06) & (mean(paved.astype(float), 4) < 0.10)
    found[[0, -1]] = found[:, [0, -1]] = False
    north, east = np.mgrid[0:DOTS, 0:DOTS]
    for x, y, crown in trees:
        a, b, r = x / STEP - 0.5, (WIDE - y) / STEP - 0.5, (crown + 1) / STEP
        part = np.s_[max(0, int(b - r)) : int(b + r) + 2, max(0, int(a - r)) : int(a + r) + 2]
        found[part] &= np.hypot(east[part] - a, north[part] - b) > r
    for row, col in zip(*np.nonzero(found)):
        share = bright[row, col] / ground[row, col]
        yield (col + 0.5) * STEP, WIDE - (row + 0.5) * STEP, 0.8 + 1.4 * min(1, (DARK - share) / 0.35)


def add(i, look=None):
    """Writes the bushes of one plant into its file."""
    path = HERE / f"round-{i}.json"
    record = json.loads(path.read_text())
    photograph = PIL.Image.open(HERE / f"../media/air/san-antonio-{i}.webp")
    trees = list(crowns(record["trees"]))
    list_ = sorted(find(photograph, trees), key=lambda b: (b[1] // 40, b[0] * (-1) ** (b[1] // 40)))
    numbers, last = [], (0, 0)
    for x, y, crown in list_:
        x, y = round(x * 2), round(y * 2)
        numbers += [signed(x - last[0]), signed(y - last[1]), round(crown * 8)]
        last = x, y
    record["bushes"] = pack(numbers)
    path.write_text(json.dumps(record, separators=(",", ":"), ensure_ascii=False) + "\n")
    print(f"round-{i}.json: {len(list_)} bushes beside {len(trees)} trees, {len(record['bushes']) / 1000:.0f} kB more")
    if look:
        shown = photograph.convert("RGB")
        draw, k = PIL.ImageDraw.Draw(shown), shown.width / WIDE
        for some, color in ((trees, "#ffd60a"), (list_, "#ff2f6a")):
            for x, y, crown in some:
                a, b, r = x * k, (WIDE - y) * k, crown * k
                draw.ellipse([a - r, b - r, a + r, b + r], outline=color)
        shown.save(pathlib.Path(look) / f"bushes-{i}.png")


if __name__ == "__main__":
    for i in range(7):
        add(i, *sys.argv[1:2])
