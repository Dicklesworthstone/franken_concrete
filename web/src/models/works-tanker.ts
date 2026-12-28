/**
 * A cement tanker: a conventional tractor with a dry bulk trailer 42 ft long that holds some 1,200 cu ft, and whose three
 * hoppers are blown empty through a line along its belly. For pictures from 60 m and more: the outlines are the real ones,
 * small parts are left off.
 *
 * Metres, y up. It heads to +z; the origin is on the road under the back of the cab.
 */
import * as THREE from "three";
import { lenses, mats, node, paint, v3 } from "./kit";
import { cabinParts, channel } from "./chassis";
import { CAB } from "./cab";
import { bar, box, cyl, plain, settle, turn } from "./kiln-fuse";
import { concrete, frame } from "./kiln-parts";
import { LIGHT } from "./pump-parts";
import { chassis, lightWheels, polished, WHEEL } from "./running";
import { atOnce } from "./slowly";
import { shadeOf, shadesOf } from "./under";
import { MADE } from "./under-works";

const TANK = { r: 0.98, y: 2.26, front: 0.9, back: -11.9 } as const;
const AXLES = { drive: [0.62, -0.7], trailer: [-9.7, -10.95] } as const;

let made: THREE.Group | undefined;
/** One tanker, a mesh for each material. Built once. */
export function makeTanker(): THREE.Group {
  if (made) return made;
  const g = new THREE.Group();
  const cab = plain(paint("#e8e6df", { rough: 0.36, coat: 0.6 }));
  const tank = plain(paint("#cfd2d3", { rough: 0.34, coat: 0.3, metal: 0.45 }));
  const pane = plain(paint("#10161a", { rough: 0.12, coat: 1 }));
  const lens = lenses();
  atOnce(cabinParts(g, g, cab, LIGHT, lens, CAB.back));

  // Tractor: rails, tanks, stacks, fifth wheel.
  for (const s of [-1, 1]) {
    channel(g, chassis, s, CAB.frameX, CAB.frameTop, 0.27, 0.09, -1.5, 5.2);
    cyl(g, polished, 0.31, 1.5, s * 1.02, 0.78, 2.2, { axis: "z", seg: 16 });
    cyl(g, polished, 0.075, 2.3, s * 1.06, 2.5, 2.42, { seg: 10 });
    box(g, chassis, 0.62, 0.03, 1.3, s * 0.92, 1.14, 0.62), box(g, chassis, 0.62, 0.03, 1.3, s * 0.92, 1.14, -0.7);
    const steer = node(g, s * CAB.steerX, WHEEL.axleY, CAB.steerZ, { ry: s < 0 ? Math.PI : 0 });
    steer.add(lightWheels());
  }
  for (const z of [...AXLES.drive, ...AXLES.trailer]) {
    const axle = node(g, 0, WHEEL.axleY, z);
    axle.add(lightWheels(0.914));
    cyl(axle, chassis, 0.09, 1.9, 0, 0, 0, { axis: "x", seg: 8 });
  }
  box(g, chassis, 0.95, 0.12, 1, 0, 1.2, 0);

  // Trailer: a barrel with dished ends, bands, and hoppers.
  const [mid, half] = [(TANK.front + TANK.back) / 2, (TANK.front - TANK.back) / 2];
  const R = TANK.r;
  turn(g, tank, [[0, -half], [0.62 * R, -half + 0.08], [0.9 * R, -half + 0.3], [R, -half + 0.7], [R, half - 0.7], [0.9 * R, half - 0.3], [0.62 * R, half - 0.08], [0, half]], 0, TANK.y, mid, { axis: "z", seg: 44 });
  for (let z = TANK.back + 1; z < TANK.front; z += 1.18) turn(g, tank, [[R, -0.04], [R + 0.045, -0.04], [R + 0.045, 0.04], [R, 0.04]], 0, TANK.y, z, { axis: "z", seg: 44 });
  for (const z of [-2.7, -5.2, -7.6]) {
    turn(g, tank, [[0.1, 0.62], [0.16, 0.74], [0.9, 1.62], [0.94, 2.1]], 0, 0, z, { seg: 24 });
    cyl(g, mats.steel(), 0.09, 0.4, 0, 0.56, z, { seg: 8 });
  }
  bar(g, mats.steel(), v3(0.1, 0.5, -1.6), v3(0.1, 0.5, -11.6), 0.055, 6);
  bar(g, mats.steel(), v3(-1.02, 1.25, -1.4), v3(-1.02, 1.25, -11), 0.05, 6);
  for (const s of [-1, 1]) {
    box(g, tank, 0.12, 0.34, 3.2, s * 0.5, 1.3, -10.3);
    box(g, tank, 0.12, 0.3, 2.4, s * 0.45, 1.32, 0);
    bar(g, frame, v3(s * 0.75, 1.5, -1.75), v3(s * 0.75, 0.42, -1.75), 0.07, 6);
    box(g, chassis, 0.62, 0.03, 2.7, s * 0.92, 1.12, -10.3);
    box(g, lens.red, 0.3, 0.12, 0.05, s * 0.8, 0.98, -12);
  }
  box(g, chassis, 2.3, 0.14, 0.14, 0, 0.62, -11.95);
  // Walkway with its lids, and the ladder up to it.
  box(g, frame, 0.62, 0.05, half * 2 - 1.8, 0, TANK.y + R + 0.05, mid);
  for (const z of [-2.7, -5.2, -7.6]) turn(g, mats.steel(), [[0.3, 0], [0.3, 0.16], [0.24, 0.24], [0, 0.27]], 0, TANK.y + R + 0.05, z, { seg: 14 });
  for (const s of [-0.22, 0.22]) bar(g, frame, v3(s, 0.8, -12.02), v3(s, TANK.y + R + 0.5, -11.75), 0.03, 4);
  for (let y = 1; y < 3.3; y += 0.4) bar(g, frame, v3(-0.22, y, -12), v3(0.22, y, -12), 0.022, 3);

  g.traverse((o) => {
    const m = o as THREE.Mesh<THREE.BufferGeometry, THREE.MeshStandardMaterial>;
    if (!m.isMesh || m.material === concrete) return;
    m.material = m.material === mats.glass() ? pane : plain(m.material);
  });
  return (made = settle(g, { mudTop: 1.3, mudBottom: 0, mud: 0.5, dust: 0.5 }));
}

export interface Convoy {
  group: THREE.Group;
  /** Puts tanker `i` at a place on the ground, heading `yaw`. */
  place(i: number, x: number, y: number, z: number, yaw: number): void;
}
/** Several tankers in the draw calls of one. */
export function makeConvoy(count: number): Convoy {
  const group = new THREE.Group();
  const meshes = (makeTanker().children as THREE.Mesh[]).map((one) => {
    const m = new THREE.InstancedMesh(one.geometry, one.material, count);
    m.castShadow = m.receiveShadow = true;
    m.frustumCulled = false;
    group.add(m);
    return m;
  });
  const shade = shadesOf(shadeOf(MADE.tanker, "tanker"), count);
  // The middle of the road is higher than its lanes, and would cover half of it.
  shade.position.y = 0.05;
  shade.frustumCulled = false;
  group.add(shade);
  meshes.push(shade as (typeof meshes)[number]);
  const [at, up, turned, whole] = [v3(), v3(0, 1, 0), new THREE.Quaternion(), v3(1, 1, 1)];
  const matrix = new THREE.Matrix4();
  return {
    group,
    place(i, x, y, z, yaw) {
      matrix.compose(at.set(x, y, z), turned.setFromAxisAngle(up, yaw), whole);
      for (const m of meshes) m.setMatrixAt(i, matrix), (m.instanceMatrix.needsUpdate = true);
    },
  };
}

export function exhibit() {
  const c = makeConvoy(2);
  c.place(0, 0, 0, 0, 0);
  c.place(1, 5, 0, -4, 0.2);
  return { object: c.group, reach: 14 };
}
