/**
 * The fine ground round the plant that the reader flies to, more than five times as fine as the map of the whole country. It
 * comes in tiles from `media/near`, fetched on the way there and laid on one sheet, which the ground then fades over to.
 */
import * as THREE from "three";
import { paper } from "../../models/paper";
import type { Country } from "../../records";
import type { Ground } from "./country-land";
import { clamp, mix, type Room } from "./stage";

/** Where the tiles are, by the column from the west and the row from the north, and which there are. */
declare const NEAR: { folder: string; tiles: string[] };
/** How wide a tile is, km, and its points, as `near()` in `data/make.py` cut them. */
const [WIDE, POINTS] = [240, 512];
/** The sheet's side, km, and how much of it lies south of the plant. The reader looks north. */
const [SIDE, SOUTH] = [960, 270];

/** The corner of the sheet for a plant, km, on whole points of the tiles, so that they are laid down as they are. */
export const corner = (c: Pick<Country, "west" | "north">, x: number, y: number): [west: number, north: number] => {
  const point = WIDE / POINTS;
  return [c.west + Math.round((x - SIDE / 2 - c.west) / point) * point, c.north - Math.round((c.north - (y - SOUTH + SIDE)) / point) * point];
};
/** The tiles that a sheet touches, and where on it each one starts, in shares of its side. */
export const under = (c: Pick<Country, "west" | "north">, [west, north]: [number, number]) => {
  const [i, j] = [Math.floor((west - c.west) / WIDE), Math.floor((c.north - north) / WIDE)];
  const out: { name: string; u: number; v: number }[] = [];
  for (let b = j; c.north - b * WIDE > north - SIDE; b++)
    for (let a = i; c.west + a * WIDE < west + SIDE; a++) out.push({ name: `${a}-${b}`, u: (c.west + a * WIDE - west) / SIDE, v: (north - (c.north - b * WIDE)) / SIDE });
  return out;
};

/** Gives a function that brings the fine ground round a plant, or takes it away for -1. */
export function nearby(c: Country, ground: Ground, r: Room, light: boolean, shade: { of: { picture: CanvasImageSource; x: number; z: number; w: number; d: number }; feet: THREE.Vector3[]; size: number[] }) {
  const have = new Set(NEAR.tiles);
  // A phone shows the same land on a smaller sheet.
  const points = light ? 1536 : 2048;
  const lay = async (corner: [number, number]) => {
    const sheet = paper(points, points);
    const g = sheet.getContext("2d")!;
    const wide = (WIDE / SIDE) * points;
    await Promise.all(
      under(c, corner)
        .filter(({ name }) => have.has(name))
        .map(async ({ name, u, v }) => {
          const answer = await fetch(`${NEAR.folder}/${name}.webp`);
          if (!answer.ok) throw Error(`The ground at ${name}: ${answer.status}`);
          const tile = await createImageBitmap(await answer.blob());
          g.drawImage(tile, u * points, v * points, wide, wide);
          tile.close();
        }),
    );
    // The plants' shadows lie on this ground, so that they follow every slope of it.
    const dots = points / (ground.X(SIDE) - ground.X(0));
    g.globalAlpha = 0.6;
    shade.feet.forEach((f, i) => {
      const [s, o] = [shade.size[i]! * dots, shade.of];
      g.drawImage(o.picture, (f.x - ground.X(corner[0])) * dots + o.x * s, (f.z - ground.Z(corner[1])) * dots + o.z * s, o.w * s, o.d * s);
    });
    const t = new THREE.Texture(await createImageBitmap(sheet));
    t.flipY = false;
    t.colorSpace = THREE.SRGBColorSpace;
    t.minFilter = THREE.LinearMipmapLinearFilter;
    t.anisotropy = 8;
    t.needsUpdate = true;
    return t;
  };

  /** The plant that is wished for, the one whose ground is laid, and how often the wish has changed. */
  let [wish, laid, turn] = [-1, -1, 0];
  let shown: THREE.Texture | undefined;
  let out = 0;
  let over = () => {};
  const fade = (to: number, ms: number) => {
    // A fade that a newer one takes over never gets to its end, and whoever waits for it has to hear of it.
    over();
    const from = out;
    return new Promise<void>((done) => {
      over = done;
      r.move("near", ms, (t) => {
        ground.sharp((out = mix(from, to, clamp(t))));
        if (t === 1) done();
      });
    });
  };
  return async (plant: number) => {
    if (plant === wish) return;
    wish = plant;
    const mine = ++turn;
    if (plant === laid && plant >= 0) return fade(1, 500);
    const gone = out ? fade(0, 400) : undefined;
    if (plant < 0) return;
    const [, , x, y] = c.plants[plant]!;
    const at = corner(c, x, y);
    const next = await lay(at).catch((e) => {
      // Whoever asks for this plant again gets another try.
      if (turn === mine) wish = -1;
      throw e;
    });
    if (turn === mine) await r.send(next);
    await gone;
    if (turn !== mine) return next.dispose();
    ground.near(next, ...at, SIDE);
    shown?.dispose();
    [shown, laid] = [next, plant];
    await fade(1, 700);
  };
}
