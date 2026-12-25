/**
 * The portable scale that a weight inspector lays in front of a wheel: a flat aluminium platform on oil-filled bellows,
 * with a dial at its outer end. Sizes from the operating manual of the Haenni WL 101: 724 x 393 mm over all, 660 x 380 mm
 * to stand on, 17 mm high, 16 kg, and a dial to 10,000 kg. The round housing's own size is ours.
 *
 * Metres. y is up, the wheel rolls along z, and the dial lies towards +x.
 */
import * as THREE from "three";
import { box, cyl, mats, paint, prism } from "./kit";
import { FULL as FULL_DETAIL, copies, weld, type Detail } from "./pump-parts";
import { WEAR, alu, bright, chassis, turn } from "./running";

export const SCALE = { long: 0.724, wide: 0.393, stand: 0.66, high: 0.017, most: 10_000 } as const;
/** The dial's middle, from the middle of the part one stands on, and how far its pointer turns for the full load. */
const DIAL = 0.415;
const FULL = 1.6 * Math.PI;
/** Where its highest mark stands. The gap in the marks lies towards whoever reads it, and the pointer goes round clockwise. */
const START = 0.2 * Math.PI;

export interface Scales {
  /** Lays scale `i` under a wheel, its dial to the left (1) or to the right (-1) of the truck. */
  lay(i: number, x: number, z: number, side: 1 | -1): void;
  /** Turns its pointer to a load in kilograms. */
  read(i: number, kg: number): void;
}
export function makeScales(parent: THREE.Object3D, d: Detail, count: number): Scales {
  const g = new THREE.Group();
  const { wide, stand, high } = SCALE;
  // The platform with its two ramps, and the ribs that a tyre grips.
  prism(g, alu, [[-wide / 2 - 0.012, 0], [wide / 2 + 0.012, 0], [wide / 2 - 0.02, high], [-wide / 2 + 0.02, high]], stand, "zy", 0, { bevel: 0.001 });
  if (d.fine) for (let i = 0; i < 8; i++) box(g, alu, stand - 0.05, 0.0025, 0.012, 0, high + 0.001, -0.1225 + i * 0.035, { r: 0 });
  const yellow = paint("#d9a514", { rough: 0.45, coat: 0.35 });
  // A painted edge, so that a driver sees where to stop.
  for (const s of [1, -1]) box(g, yellow, stand, 0.0025, 0.03, 0, high + 0.0008, s * (wide / 2 - 0.034), { r: 0 });
  // The oil's housing with the dial, and the handle that it is carried by.
  box(g, yellow, 0.05, 0.026, 0.24, stand / 2 + 0.022, 0.013, 0, { r: 0.005 });
  turn(g, yellow, [[0, 0], [0.066, 0], [0.07, 0.006], [0.07, 0.04], [0.064, 0.047], [0.056, 0.047]], DIAL, 0, 0, { seg: d.seg(40) });
  cyl(g, paint("#f3f2ea", { rough: 0.5, coat: 0.2 }), 0.057, 0.003, DIAL, 0.043, 0, { seg: d.seg(40) });
  if (d.fine) {
    for (let i = 0; i <= 10; i++) {
      const a = START + (i / 10) * FULL;
      box(g, mats.black(), 0.011, 0.001, 0.0032, DIAL + 0.047 * Math.cos(a), 0.0452, -0.047 * Math.sin(a), { r: 0, ry: a });
    }
    cyl(g, bright, 0.006, 0.006, DIAL, 0.047, 0, { seg: 12 });
    for (const s of [1, -1]) box(g, chassis, 0.02, 0.012, 0.03, stand / 2 + 0.035, 0.03, s * 0.095, { r: 0.002 });
  }
  const put = copies(parent, weld(d, g, WEAR), count);
  const pointer = new THREE.Group();
  box(pointer, paint("#b3201a", { rough: 0.4 }), 0.05, 0.0022, 0.005, 0.018, 0, 0, { r: 0 });
  const point = copies(parent, weld(d, pointer, {}), count);
  const at = Array.from({ length: count }, () => ({ x: 0, z: 0, side: 1 as 1 | -1 }));
  const m = new THREE.Matrix4();
  return {
    lay(i, x, z, side) {
      at[i] = { x, z, side };
      put(i, m.makeRotationY(side > 0 ? 0 : Math.PI).setPosition(x, 0, z));
    },
    read(i, kg) {
      const { x, z, side } = at[i]!;
      const a = START + (1 - Math.min(1, Math.max(0, kg / SCALE.most))) * FULL;
      point(i, m.makeRotationY(a + (side > 0 ? 0 : Math.PI)).setPosition(x + side * DIAL, 0.0478, z));
    },
  };
}

/** For the studio: two scales, one with its dial to either side. The option is the load in kilograms. */
export function exhibit(option = "4300") {
  const group = new THREE.Group();
  const scales = makeScales(group, FULL_DETAIL, 2);
  ([1, -1] as const).forEach((side, i) => {
    scales.lay(i, 0, i * 0.7, side);
    scales.read(i, Number(option) || 4300);
  });
  return { object: group };
}
