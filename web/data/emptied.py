"""Takes the trucks that stood in two of San Antonio's yards on the day of the photograph out of it.

The scene has the plant's own trucks there, at true size and where the dispatcher sends them. Those in the photograph would
lie among them flat on the gravel, each with its shadow. `make.py` calls `emptied` when it saves the photographs round the
plants. Only the places named here are touched, and in them only what stands out from the gravel.
"""

import numpy as np
import PIL.Image
from scipy import ndimage

# Metres to a side of the photograph, whose middle the places are measured from.
WIDE = 1600
# By plant: west, east, south and north edge of each place where trucks or plant stood, m.
PLACES = {3: [(64, 108, -18, 24), (34, 51, -60, -41)], 4: [(66, 146, 124, 141), (-34, 4, 62, 126), (-10, 18, -20, -2), (34, 86, 104, 130)]}
# How far from the gravel round it a dot may be, of 255, before it counts as something that stands there.
APART = 9


def emptied(plant, picture):
    """The photograph of a plant's surroundings with the gravel carried on where something stood."""
    a = np.asarray(picture.convert("RGB"), float)
    n = a.shape[0]
    per = n / WIDE
    # Widths below are in dots of 78 cm. A sharper photograph has more of them to the metre.
    k = per / 1.28
    for west, east, south, north in PLACES.get(plant, []):
        room = round(24 * k)
        x0, x1 = round((west + WIDE / 2) * per) - room, round((east + WIDE / 2) * per) + room
        y0, y1 = round((WIDE / 2 - north) * per) - room, round((WIDE / 2 - south) * per) + room
        part = a[y0:y1, x0:x1]
        inside = np.zeros(part.shape[:2], bool)
        inside[room:-room, room:-room] = True
        grey = part.mean(axis=2)
        # The gravel is the brightest wide thing here, so the upper third of what lies round a dot is gravel.
        gravel = ndimage.gaussian_filter(ndimage.percentile_filter(grey, 66, size=round(47 * k)), 8 * k)
        tinge = np.abs(part - grey[..., None] - np.median((part - grey[..., None]).reshape(-1, 3), axis=0)).max(axis=2)
        stands = inside & ((np.abs(ndimage.gaussian_filter(grey, 0.7 * k) - gravel) > APART) | (tinge > APART))
        # What is a dot or two wide is the gravel's own grain. A truck has a soft edge of two dots.
        stands = inside & ndimage.binary_dilation(ndimage.binary_opening(stands, np.ones((round(2 * k),) * 2)), iterations=round(3 * k))
        open_ = ~stands & (np.abs(grey - gravel) < 2.5 * APART)
        ground, seen = np.zeros_like(part), np.zeros(part.shape[:2])
        for wide in (4, 9, 20):
            weight = ndimage.gaussian_filter(open_.astype(float), wide * k)
            spread = np.stack([ndimage.gaussian_filter(part[..., c] * open_, wide * k) for c in range(3)], axis=2)
            # From as near as there is enough of it.
            take = np.clip(weight / 0.25, 0, 1) * (1 - seen)
            ground += spread / np.maximum(weight, 1e-6)[..., None] * take[..., None]
            seen += take
        ground /= np.maximum(seen, 1e-6)[..., None]
        # The grain of the gravel, as strong as it is where nothing stood.
        rest = (grey - ndimage.gaussian_filter(grey, 2 * k))[open_]
        grain = ndimage.gaussian_filter(np.random.default_rng(plant).normal(size=grey.shape), 0.8 * k)
        grain *= min(0.6 * rest.std(), 2) / grain.std()
        mask = ndimage.gaussian_filter(stands.astype(float), 1.2 * k)[..., None]
        a[y0:y1, x0:x1] = part * (1 - mask) + (ground + grain[..., None]) * mask
    return PIL.Image.fromarray(a.clip(0, 255).round().astype(np.uint8))
