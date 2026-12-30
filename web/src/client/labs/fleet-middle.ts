/**
 * San Antonio from a few hundred metres to a few kilometres up: the same aerial photograph as the whole city's, more than
 * four times as fine. It comes in tiles from `media/grounds`, for the squares that trucks pass, and is laid on one sheet
 * round the place that the reader flies to.
 */
import * as THREE from "three";
import { paper } from "../../models/paper";
import type { Town } from "../../records";
import { bring } from "../sure";
import { type Land, M } from "./fleet-land";
import { clamp, type Room } from "./stage";

/** Where the tiles are, by the column from the west and the row from the north, and which there are. */
declare const GROUNDS: { folder: string; tiles: string[] };
/** How wide a tile is, m, and its points, as `grounds()` in `data/make.py` cut them. */
export const [WIDE, POINTS] = [3072, 512];
/** From between these distances up, the picture of the whole city is as sharp as the screen, and this one goes. */
const [SHARP, ENOUGH] = [120, 300];

/** The north-west corner of a sheet round a place, m, on whole points of the tiles, so that they are laid down as they are. */
export const corner = (t: Pick<Town, "x" | "y" | "tall">, side: number, x: number, y: number): [west: number, north: number] => {
  const point = WIDE / POINTS;
  const top = t.y + t.tall;
  return [t.x + Math.round((x - side / 2 - t.x) / point) * point, top - Math.round((top - y - side / 2) / point) * point];
};
/** The tiles that a sheet touches, and where on it each one starts, in shares of its side. */
export const under = (t: Pick<Town, "x" | "y" | "tall">, side: number, [west, north]: [number, number]) => {
  const top = t.y + t.tall;
  const out: { name: string; u: number; v: number }[] = [];
  for (let b = Math.floor((top - north) / WIDE); top - b * WIDE > north - side; b++)
    for (let a = Math.floor((west - t.x) / WIDE); t.x + a * WIDE < west + side; a++) out.push({ name: `${a}-${b}`, u: (t.x + a * WIDE - west) / side, v: (north - (top - b * WIDE)) / side });
  return out;
};

export interface Middle {
  /** Brings the ground round a place, m. It may be asked again and again, as a truck drives on. */
  round(x: number, y: number): void;
  /** Fades it in and out. `distance` is how far the camera is. While it `leaves` a place, the ground there stays. */
  step(seconds: number, distance: number, leaves: boolean): void;
}

export function makeMiddle(town: Town, land: Land, whole: THREE.Texture, r: Room, light: boolean): Middle {
  const have = new Set(GROUNDS.tiles);
  const side = light ? 9216 : 12_288;
  const points = (side / WIDE) * POINTS;
  const lay = async (from: [number, number]) => {
    const sheet = paper(points, points);
    const g = sheet.getContext("2d")!;
    // Where no truck passes there is no tile, and the city's own picture goes on.
    const city = whole.image as ImageBitmap;
    const [k, l] = [city.width / town.wide, city.height / town.tall];
    g.drawImage(city, (from[0] - town.x) * k, (town.y + town.tall - from[1]) * l, side * k, side * l, 0, 0, points, points);
    await Promise.all(
      under(town, side, from)
        .filter(({ name }) => have.has(name))
        .map(async ({ name, u, v }) => {
          const tile = await createImageBitmap(await bring(`${GROUNDS.folder}/${name}.webp`, (r) => r.blob()));
          g.drawImage(tile, Math.round(u * points), Math.round(v * points));
          tile.close();
        }),
    );
    const t = new THREE.Texture(await createImageBitmap(sheet));
    t.flipY = false;
    t.colorSpace = THREE.SRGBColorSpace;
    t.minFilter = THREE.LinearMipmapLinearFilter;
    t.anisotropy = 8;
    t.needsUpdate = true;
    return t;
  };
  /** The middle of the sheet that is wished for, and the one that is ready to be shown, m. */
  let wish: [number, number] | undefined;
  let next: { sheet: THREE.Texture; at: [number, number] } | undefined;
  let laid: THREE.Texture | undefined;
  let [turn, shown] = [0, 0];
  return {
    round(x, y) {
      if (wish && Math.hypot(x - wish[0], y - wish[1]) < side * 0.2) return;
      const at = (wish = [x, y] as [number, number]);
      const mine = ++turn;
      const from = corner(town, side, x, y);
      void (async () => {
        const sheet = await lay(from);
        if (turn === mine) await r.send(sheet);
        if (turn !== mine) return sheet.dispose();
        next?.sheet.dispose();
        next = { sheet, at: [from[0] + side / 2, from[1] - side / 2] };
        r.poke();
      })().catch((e) => {
        // Without it the city's own picture stays, and whoever comes back gets another try.
        if (wish === at) wish = undefined;
        console.warn(`The ground round ${x.toFixed()}, ${y.toFixed()}: ${e}`);
      });
    },
    step(seconds, distance, leaves) {
      const high = 1 - clamp((distance - SHARP) / (ENOUGH - SHARP));
      // A sheet gives way to the next one unseen: high up, or where the camera is fastest.
      const gives = next && !(leaves && laid);
      shown = clamp(shown + (gives ? -seconds * 6 : laid ? seconds * 2.4 : 0));
      if (next && (!high || (gives && !shown))) {
        laid?.dispose();
        laid = next.sheet;
        land.middle(laid, next.at[0] * M, -next.at[1] * M, (side / 2) * M);
        [next, shown] = [undefined, 0];
      }
      land.spread(shown * high);
    },
  };
}
