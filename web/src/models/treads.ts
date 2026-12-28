/**
 * What a tire presses into rolled stone dust, as a picture of the ground: every lug at its true size and slant, as far
 * apart as the wheel's own turning sets them down. Gray is untouched ground, and darker is deeper. The shape of a lug is
 * the "rock" tread of `tyreGeometry` in kit.ts.
 */
import * as THREE from "three";
import { rng } from "./kit";
import { paper } from "./paper";

export interface Tread {
  /** Outer diameter and width of the tire, m, and its lugs on each side. */
  od: number;
  width: number;
  lugs: number;
}
/** Where the middle of a wheel's print lies, which way the machine faces there, and how far the wheel has rolled. */
export type Step = readonly [x: number, z: number, heading: number, rolled: number];
export interface Print {
  steps: readonly Step[];
  /** How much of it is still there, 0 to 1. */
  fresh: number;
}
export interface Treads {
  picture: THREE.DataTexture;
  /** The ground it shows, m, and the side of a dot. */
  at: { x0: number; x1: number; z0: number; z1: number };
  dot: number;
}

/** Later prints lie on top of earlier ones. */
export function* treadsInSteps(at: Treads["at"], tread: Tread, prints: readonly Print[], dots = 2048): Generator<void, Treads> {
  const [wide, deep] = [at.x1 - at.x0, at.z1 - at.z0];
  const dot = Math.max(wide, deep) / dots;
  const [nx, nz] = [Math.round(wide / dot), Math.round(deep / dot)];
  const canvas = paper(nx, nz);
  const g = canvas.getContext("2d", { willReadFrequently: true })!;
  g.fillStyle = "rgb(128 128 128)";
  g.fillRect(0, 0, nx, nz);
  g.setTransform(nx / wide, 0, 0, nz / deep, (-at.x0 * nx) / wide, (-at.z0 * nz) / deep);
  g.lineCap = "butt";
  const r = rng(77);
  const pitch = (Math.PI * tread.od) / tread.lugs;
  const half = tread.width / 2;
  /** A lug from beside the middle of the tire out to its shoulder: it leans back and grows wider on the way. */
  const lug = ([x, z, a]: Step, side: 1 | -1) => {
    const [s, c] = [Math.sin(a), Math.cos(a)];
    const spot = (out: number, along: number) => [x + c * out + s * along, z - s * out + c * along] as const;
    const edge = [0, 1].map((t) => {
      const [out, middle, w] = [side * half * (-0.06 + 1.06 * t), -0.45 * pitch * t, (pitch * 0.56 * (0.82 + 0.3 * t)) / 2];
      return [spot(out, middle + w), spot(out, middle - w)] as const;
    }) as [readonly [readonly [number, number], readonly [number, number]], readonly [readonly [number, number], readonly [number, number]]];
    g.beginPath();
    g.moveTo(...edge[0][0]);
    g.lineTo(...edge[1][0]);
    g.lineTo(...edge[1][1]);
    g.lineTo(...edge[0][1]);
    g.closePath();
    g.fill();
  };
  let drawn = 0;
  for (const { steps, fresh } of prints) {
    // The tire flattens what lay there before, and leaves a low rim of dust along both sides.
    for (const [width, gray, much] of [[tread.width + 0.16, 156, 0.5], [tread.width, 98, 0.85]] as const) {
      g.strokeStyle = `rgb(${gray} ${gray} ${gray} / ${much * fresh})`;
      g.lineWidth = width;
      g.beginPath();
      for (let i = 0; i < steps.length; i += 8) g.lineTo(steps[i]![0], steps[i]![1]);
      g.stroke();
    }
    yield;
    for (const side of [1, -1] as const) {
      const shift = side > 0 ? 0 : 0.5;
      for (let i = 1; i < steps.length; i++) {
        if (Math.floor(steps[i]![3] / pitch + shift) === Math.floor(steps[i - 1]![3] / pitch + shift)) continue;
        // No lug takes hold as well as the next.
        g.fillStyle = `rgb(8 8 8 / ${fresh * (0.45 + 0.5 * r())})`;
        lug(steps[i]!, side);
        if (++drawn % 200) continue;
        // Reading a dot has the strokes so far painted, or all of them would be when the picture is read at the end.
        g.getImageData(0, 0, 1, 1);
        yield;
      }
    }
  }
  yield;
  const data = new Uint8Array(nx * nz);
  for (let row = 0; row < nz; row += 128) {
    const rows = Math.min(128, nz - row);
    const own = g.getImageData(0, row, nx, rows).data;
    for (let i = 0; i < nx * rows; i++) data[row * nx + i] = own[i * 4]!;
    yield;
  }
  const picture = new THREE.DataTexture(data, nx, nz, THREE.RedFormat, THREE.UnsignedByteType);
  // A row's length need not be a multiple of four.
  picture.unpackAlignment = 1;
  picture.generateMipmaps = true;
  picture.minFilter = THREE.LinearMipmapLinearFilter;
  picture.magFilter = THREE.LinearFilter;
  picture.anisotropy = 8;
  picture.needsUpdate = true;
  return { picture, at, dot };
}
