"""Where the ground along the trucks' ways is paved: car parks, yards and forecourts, as the photograph and its infrared have them.

Leaves send back the near infrared, and soil and dry grass are brown. What is neither, and lies round a building that isn't a
home, is taken for asphalt or concrete. `make.py` calls `paved` in its step `drives`, for ten squares by ten at a time.
"""

import numpy as np
import PIL.Image, PIL.ImageDraw
import scipy.ndimage as nd

# Places to a kilometre while it is worked out, and in the record.
FINE, COARSE = 500, 250
# Half the width of a street with its walks, by its kind, m.
HALF = (12, 10, 5, 6.5, 0)


def paved(seen, leaf, houses, streets):
    """
    A block's photograph in colour and with the infrared in place of red, with two points over on every side; its buildings as
    (x, y, width, depth, turn, height, use); and its streets as (kind, line). All in metres from its south-west corner.
    Gives a yes or no for every four metres, from the north-west.
    """
    n, k = 10 * FINE, FINE / 1000
    step = 10000 / (seen.width - 4)
    edge = 2 + 10000 / step
    a, l = (np.asarray(im.transform((n, n), PIL.Image.EXTENT, (2, 2, edge, edge), PIL.Image.BICUBIC), np.float32) for im in (seen, leaf))
    alive, warm = (l[..., 0] - l[..., 1]) / np.maximum(1, l[..., 0] + l[..., 1]), a[..., 0] - a[..., 2]
    roofs, near, roads = (PIL.Image.new("L", (n, n)) for _ in range(3))
    on = [PIL.ImageDraw.Draw(im) for im in (roofs, near, roads)]
    for x, y, w, d, turn, _, use in houses:
        c, s = np.cos(turn), np.sin(turn)
        for draw, more in zip(on, (0.5, 16)):
            if more > 1 and (use == 1 or w * d <= 150):
                continue
            p, q = w / 2 + more, d / 2 + more
            draw.polygon([((x + e * p * c - f * q * s) * k, n - (y + e * p * s + f * q * c) * k) for e, f in ((-1, -1), (1, -1), (1, 1), (-1, 1))], fill=255)
    for kind, line in streets:
        if HALF[kind]:
            on[2].line([(x * k, n - y * k) for x, y in line], fill=255, width=round(2 * HALF[kind] * k), joint="curve")
    roof, near, road = (np.asarray(im) > 0 for im in (roofs, near, roads))
    bare = (nd.uniform_filter(alive, 3) < -0.01) & (nd.uniform_filter(warm, 3) < 28)
    # A tree or a car leaves no hole in it, and a footpath is not a car park.
    mask = nd.binary_opening(nd.binary_closing(bare | roof, np.ones((3, 3))), np.ones((5, 5))) & ~roof & ~road
    label, many = nd.label(mask)
    size = np.bincount(label.ravel(), minlength=many + 1) / k**2
    touch = np.bincount(label.ravel(), near.ravel(), minlength=many + 1) / k**2
    keep = (size > 250) & (touch > 60) & (touch > 0.05 * size)
    keep[0] = False
    mask = keep[label]
    # The street's walk and the houses are drawn on top of it, and may lie some metres from where the photograph has them.
    mask |= (road | roof) & nd.binary_dilation(mask, iterations=4)
    cells = mask.reshape(10 * COARSE, 2, 10 * COARSE, 2).mean((1, 3)) >= 0.5
    # Single places are noise, and cost as much as a car park.
    return nd.binary_closing(nd.binary_opening(np.pad(cells, 2), np.ones((2, 2))), np.ones((2, 2)))[2:-2, 2:-2]


def runs(cells):
    """Row by row how many places are bare, then how many paved, then bare again."""
    edges = np.flatnonzero(np.diff(np.concatenate([[0], cells.ravel().astype(int), [0]])))
    return np.diff(edges, prepend=0).tolist()
