/**
 * The shade of a wood on the land it stands on, as a picture of the ground from above, for country that reaches further
 * than the sun's own shadows do. Rays from the sun go through each crown down to the slope, so a tree on a rise that faces
 * the sun has a short shadow and one that leans away from it a long one.
 */
import * as THREE from "three";
import { clamp01, lerp } from "./maths";
import { paper } from "./paper";
import { SPECIES, type Placement } from "./trees";

/** Red is how much of the sun the crowns keep off, green is leaf litter, blue is mown. It comes round again along z. */
export interface Shade {
  picture: THREE.CanvasTexture;
  /** Its corner with the least x and z, and its sides, m. */
  at: readonly [x: number, z: number];
  size: readonly [x: number, z: number];
  /** Whether anything in it is mown. */
  mown?: boolean;
}

/** A ray goes on by this much at a time, m, and gives up after so many steps. */
const STEP = 1.5;
const FURTHEST = 120;
/** Where the ray away from the sun through a point comes down on the land. */
export function lands(x: number, y: number, z: number, sunward: THREE.Vector3, height: (x: number, z: number) => number): [x: number, z: number] | undefined {
  const flat = Math.hypot(sunward.x, sunward.z) || 1e-6;
  const [dx, dy, dz] = [(-sunward.x / flat) * STEP, (-sunward.y / flat) * STEP, (-sunward.z / flat) * STEP];
  let over = y - height(x, z);
  if (over <= 0) return [x, z];
  for (let i = 1; i <= FURTHEST; i++) {
    const left = y + dy * i - height(x + dx * i, z + dz * i);
    if (left <= 0) {
      const back = left / (left - over);
      return [x + dx * (i - back), z + dz * (i - back)];
    }
    over = left;
  }
  return undefined;
}

/** `trees` stand between z = 0 and the picture's length. Each `litter` is a place where old leaves cover the ground, and how far. */
export function* shadeInSteps(o: {
  trees: readonly Placement[];
  litter: readonly (readonly [x: number, z: number, radius: number])[];
  /** From where to where across it the land is mown at a place along z, and round spots that the mower keeps clear of. */
  mown?: { from(z: number): readonly [x0: number, x1: number]; but: readonly (readonly [x: number, z: number, radius: number])[] };
  /** Round things that stand in the sun: where, how high, and how wide from their middle. */
  things?: readonly (readonly [x: number, z: number, high: number, radius: number])[];
  sunward: THREE.Vector3;
  height(x: number, z: number): number;
  at: Shade["at"];
  size: Shade["size"];
  dots: readonly [x: number, z: number];
}): Generator<void, Shade> {
  const canvas = paper(...o.dots);
  const g = canvas.getContext("2d")!;
  g.fillStyle = "#000";
  g.fillRect(0, 0, ...o.dots);
  const [kx, kz] = [o.dots[0] / o.size[0], o.dots[1] / o.size[1]];
  if (o.mown) {
    g.fillStyle = "#00f";
    for (let i = 0; i < o.dots[1]; i++) {
      const [x0, x1] = o.mown.from(o.at[1] + (i + 0.5) / kz);
      if (x1 > x0) g.fillRect((x0 - o.at[0]) * kx, i, (x1 - x0) * kx, 1);
    }
    g.fillStyle = "#000";
    for (const [x, z, radius] of o.mown.but) {
      g.beginPath();
      g.ellipse((x - o.at[0]) * kx, (z - o.at[1]) * kz, radius * kx, radius * kz, 0, 0, Math.PI * 2);
      g.fill();
    }
    yield;
  }
  g.globalCompositeOperation = "lighter";
  /** A round spot with a soft edge, in one color. */
  const spot = (color: string) => {
    const c = paper(64, 64);
    const d = c.getContext("2d")!;
    const fade = d.createRadialGradient(32, 32, 0, 32, 32, 32);
    fade.addColorStop(0, `rgb(${color} / 1)`);
    fade.addColorStop(0.55, `rgb(${color} / 0.8)`);
    fade.addColorStop(1, `rgb(${color} / 0)`);
    d.fillStyle = fade;
    d.fillRect(0, 0, 64, 64);
    return c;
  };
  const press = (what: HTMLCanvasElement, x: number, z: number, radius: number, much: number) => {
    g.globalAlpha = much;
    const [u, w, h] = [(x - radius - o.at[0]) * kx, 2 * radius * kx, 2 * radius * kz];
    const v = (((z - o.at[1]) % o.size[1]) + o.size[1]) % o.size[1] * kz - h / 2;
    for (const round of [-o.dots[1], 0, o.dots[1]]) if (v + round < o.dots[1] && v + round + h > 0) g.drawImage(what, u, v + round, w, h);
  };
  const [dark, brown] = [spot("255 0 0"), spot("0 255 0")];
  let done = 0;
  for (const [x, z, radius] of o.litter) {
    press(brown, x, z, radius, 0.7);
    if (++done % 60 === 0) yield;
  }
  for (const t of o.trees) {
    const kind = SPECIES[t.species];
    const high = t.height ?? kind.height;
    const wide = t.crown ?? (kind.crown * high) / kind.height;
    const foot = t.y ?? o.height(t.x, t.z);
    // The crown as slices, from its lowest limbs to its tip.
    for (let i = 0; i < 5; i++) {
      const up = lerp(kind.base, 1, (i + 0.5) / 5);
      const at = lands(t.x, foot + up * high, t.z, o.sunward, o.height);
      const radius = wide * clamp01(kind.outline((up - kind.base) / (1 - kind.base)));
      if (at && radius > 0.2) press(dark, at[0], at[1], radius, 0.5);
    }
    if (++done % 30 === 0) yield;
  }
  for (const [x, z, high, radius] of o.things ?? [])
    for (const up of [0.15, 0.5, 0.85]) {
      const at = lands(x, o.height(x, z) + up * high, z, o.sunward, o.height);
      if (at) press(dark, at[0], at[1], radius, 0.55);
    }
  yield;
  const picture = new THREE.CanvasTexture(canvas);
  picture.flipY = false;
  picture.wrapT = THREE.RepeatWrapping;
  picture.anisotropy = 8;
  return { picture, at: o.at, size: o.size, mown: !!o.mown };
}
