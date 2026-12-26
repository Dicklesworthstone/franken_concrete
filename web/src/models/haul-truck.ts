/**
 * A quarry's haul truck of the 100-ton class on 27.00R49 tires, for pictures from a few hundred metres away: the
 * outlines are the real ones, small parts are left off.
 *
 * Lengths, widths and heights are those of the 777G's table and side view: wheelbase 4.56 m, 10.5 m overall, canopy 6.2 m
 * wide and 5.2 m up, rails of the body 4.38 m up, body 5.52 m wide, tires 5.22 m over all, body raised to 60 degrees.
 *   https://www.zeppelin.cz/fileadmin/helios_files/JPG/ToM/OHT/777G/777G-RDR_AEXQ2671-00_Tech_Specs_2020.pdf
 * What that table leaves out was scaled off its side and front views.
 *
 * Metres, y up. It heads to +z, with the middle of its rear axle over the origin; +x is its left.
 */
import * as THREE from "three";
import { lenses, mats, node, paint, prism, rail, v3 } from "./kit";
import { bar, box, cyl, plain, settle, turn } from "./kiln-fuse";

type P2 = [z: number, y: number];
export const HAULER = { wheelbase: 4.56, tyre: 1.31, front: 2.085, rear: 1.788, dual: 0.46, hinge: [-0.59, 2.7] as P2, raised: Math.PI / 3 } as const;

/** Blasted limestone. */
export const rubble = plain(paint("#968b78", { rough: 0.96, coat: 0 }));
/** Rock heaped two to one on a rectangle `w` by `d`, up to `most` over its edge. */
export function heaped(parent: THREE.Object3D, mat: THREE.Material, w: number, d: number, most: number, x: number, y: number, z: number) {
  const heap = new THREE.PlaneGeometry(w, d, Math.round(w * 2), Math.round(d * 2.2)).rotateX(-Math.PI / 2);
  const at = heap.getAttribute("position") as THREE.BufferAttribute;
  for (let i = 0; i < at.count; i++) {
    const rim = Math.min(w / 2 - Math.abs(at.getX(i)), d / 2 - Math.abs(at.getZ(i)));
    const lump = Math.sin(i * 12.9898) * 43758.5453;
    at.setY(i, Math.min(most, rim * 0.5) + (rim > 0.05 ? 0.3 * (lump - Math.floor(lump)) : 0));
  }
  const rocks = heap.toNonIndexed();
  rocks.computeVertexNormals();
  const m = new THREE.Mesh(rocks, mat);
  m.position.set(x, y, z);
  parent.add(m);
  return m;
}

interface Parts {
  /** Everything that stays on the frame. */
  rest: THREE.Group;
  /** The body, with its hinge at the origin, and a load of blasted rock in it. */
  body: THREE.Group;
  load: THREE.Group;
}
let made: Parts | undefined;
function parts(): Parts {
  if (made) return made;
  const yellow = plain(paint("#dc9c1c", { rough: 0.5, coat: 0.3 }));
  const dark = plain(paint("#1f2122", { rough: 0.6, coat: 0.1 }));
  const pane = plain(paint("#10171b", { rough: 0.12, coat: 1 }));
  const tread = plain(paint("#1a1a19", { rough: 0.92, coat: 0 }));
  const red = plain(paint("#8e1712", { rough: 0.25, coat: 0.8 }));
  const lens = lenses();
  lens.set(true, 9);

  /* ---------- Frame, wheels, deck and cab ---------- */
  const g = new THREE.Group();
  prism(g, yellow, [[6.7, 1], [6.7, 1.75], [2.4, 1.7], [0.2, 2.15], [-0.9, 2.1], [-0.9, 1.7], [0, 1.6], [2.2, 1.1]], 1.5, "zy", 0);
  const rubber: P2[] = [[0.64, -0.3], [1.08, -0.36], [1.26, -0.31], [HAULER.tyre, -0.2], [HAULER.tyre, 0.2], [1.26, 0.31], [1.08, 0.36], [0.64, 0.3]];
  const wheel = (x: number, z: number, out: number) => {
    const w = node(g, x, HAULER.tyre, z, out < 0 ? { ry: Math.PI } : undefined);
    turn(w, tread, rubber, 0, 0, 0, { axis: "x", seg: 28 });
    turn(w, yellow, [[0.66, 0.29], [0.56, 0.1], [0.36, 0.06], [0.34, 0.3], [0, 0.34]], 0, 0, 0, { axis: "x", seg: 20 });
  };
  for (const s of [1, -1]) {
    wheel(s * HAULER.front, HAULER.wheelbase, s);
    for (const d of [HAULER.dual, -HAULER.dual]) wheel(s * (HAULER.rear + d), 0, s);
    // Tanks between the wheels, the cylinders that raise the body, and the fenders with their steps.
    box(g, yellow, 0.95, 0.75, 1.15, s * 1.35, 1.42, 2.45);
    bar(g, dark, v3(s * 0.78, 1, 1.9), v3(s * 0.78, 2, 1.45), 0.17, 10);
    bar(g, mats.chrome(), v3(s * 0.78, 2, 1.45), v3(s * 0.78, 2.6, 1.2), 0.12, 10);
    prism(g, yellow, [[6.85, 2.05], [6.85, 2.85], [3.2, 2.85], [3.2, 2.7], [6, 2.7], [6.2, 2.05]], 1.75, "zy", s * 2.0);
    bar(g, dark, v3(s * 1.45, 1.25, 7.05), v3(s * 2.2, 3.2, 6.9), 0.05, 5);
    box(g, dark, 0.28, 0.7, 0.12, s * 3.02, 3.95, 6.7);
    bar(g, dark, v3(s * 2.8, 3.3, 6.7), v3(s * 3.02, 3.6, 6.7), 0.04, 5);
    box(g, lens.white, 0.42, 0.2, 0.06, s * 1.28, 1.32, 7.17);
    box(g, lens.white, 0.34, 0.16, 0.06, s * 0.72, 3.28, 7);
    box(g, red, 0.26, 0.16, 0.06, s * 0.62, 1.75, -1.05);
  }
  cyl(g, dark, 0.5, 2.5, 0, HAULER.tyre, 0, { axis: "x", seg: 14 });
  cyl(g, dark, 0.16, 3.5, 0, HAULER.tyre, HAULER.wheelbase, { axis: "x", seg: 10 });
  box(g, yellow, 5.8, 0.24, 3.7, 0, 2.95, 5.05);
  box(g, yellow, 2.2, 2.5, 1.7, 0, 2.2, 6.1);
  box(g, dark, 2.02, 2.35, 0.1, 0, 2.22, 6.97);
  for (let i = 0; i < 5; i++) box(g, yellow, 2.02, 0.05, 0.05, 0, 1.4 + i * 0.4, 7.04);
  box(g, yellow, 3.1, 0.34, 0.3, 0, 1.1, 7.02);
  const cab: P2[] = [[3.95, 3.07], [6.05, 3.07], [5.98, 4.25], [5.6, 4.7], [4.4, 4.73], [4, 4.4]];
  prism(g, dark, cab, 1.6, "zy", 2);
  prism(g, pane, [[4.2, 3.62], [5.82, 3.62], [5.77, 4.2], [5.48, 4.52], [4.5, 4.52], [4.2, 4.28]], 1.66, "zy", 2);
  box(g, pane, 1.38, 0.95, 0.05, 2, 4.02, 6.02, { rx: -0.06 });
  box(g, dark, 1.5, 0.95, 0.8, -1.7, 3.5, 5.2);
  rail(g, dark, [v3(-2.85, 3.07, 3.6), v3(-2.85, 3.07, 5.2), v3(-2.85, 3.07, 6.85), v3(-1.2, 3.07, 6.85), v3(0.2, 3.07, 6.85), v3(1.2, 3.07, 6.85)]);
  // The operator, behind the glass, is a shape and no more from here.
  const rest = settle(g, { mudTop: 2.4, mudBottom: 0, mud: 0.8, dust: 0.9 });

  /* ---------- Body ---------- */
  const [hz, hy] = HAULER.hinge;
  const about = (line: P2[]): P2[] => line.map(([z, y]) => [z - hz, y - hy]);
  const b = new THREE.Group();
  const side: P2[] = [[2.62, 2.44], [3.95, 4.38], [-1.96, 4.38], [-3.06, 3.68], [-3, 3.44], [-0.6, 2.8]];
  const floor: P2[] = [[2.62, 2.44], [-0.6, 2.8], [-3.06, 3.44], [-3.06, 3.6], [-0.6, 2.98], [2.55, 2.64]];
  const wall: P2[] = [[2.62, 2.44], [4.08, 4.4], [4.27, 5.04], [6.43, 5.04], [6.43, 5.2], [4.2, 5.2], [3.86, 4.5], [2.46, 2.62]];
  prism(b, yellow, about(floor), 5.3, "zy", 0);
  prism(b, yellow, about(wall.slice(0, 2).concat(wall.slice(6))), 5.3, "zy", 0);
  prism(b, yellow, about(wall.slice(1, 7)), 6.2, "zy", 0);
  for (const s of [1, -1]) {
    prism(b, yellow, about(side), 0.12, "zy", s * 2.64);
    box(b, yellow, 0.22, 0.2, 5.9, s * 2.68, 4.32 - hy, 1 - hz);
    for (const z of [2.25, 1.25, 0.25, -0.75]) prism(b, yellow, about([[z, 4.3], [z - 0.34, 4.3], [z + 0.02, 2.98], [z + 0.36, 2.98]]), 0.12, "zy", s * 2.73);
  }
  const body = settle(b, { mudTop: 5, mudBottom: 1, mud: 0.25, dust: 1 });

  /* ---------- Load: rock heaped two to one over the rails ---------- */
  const l = new THREE.Group();
  heaped(l, rubble, 5.1, 6.2, 1.15, 0, 4.12 - hy, 0.75 - hz);
  return (made = { rest, body, load: settle(l, { mud: 0, dust: 0.4 }) });
}

export interface Haulers {
  group: THREE.Group;
  /**
   * Puts truck `i` with its rear axle at `at` and its front axle over `ahead`. `load` is how full it is, 0 to 1, and `tip`
   * how far its body is raised, 0 to 1.
   */
  place(i: number, at: THREE.Vector3, ahead: THREE.Vector3, load: number, tip: number): void;
}
/** Several trucks in the draw calls of one. */
export function makeHaulers(count: number): Haulers {
  const group = new THREE.Group();
  const { rest, body, load } = parts();
  const many = (one: THREE.Group) =>
    (one.children as THREE.Mesh[]).map((c) => {
      const m = new THREE.InstancedMesh(c.geometry, c.material, count);
      m.frustumCulled = false;
      group.add(m);
      return m;
    });
  const [frames, bodies, loads] = [many(rest), many(body), many(load)];
  const [x, y, z] = [v3(), v3(), v3()];
  const [stand, hinged, filled] = [new THREE.Matrix4(), new THREE.Matrix4(), new THREE.Matrix4()];
  const put = (meshes: THREE.InstancedMesh[], i: number, m: THREE.Matrix4) => {
    for (const one of meshes) one.setMatrixAt(i, m), (one.instanceMatrix.needsUpdate = true);
  };
  return {
    group,
    place(i, at, ahead, full, tip) {
      z.subVectors(ahead, at).normalize();
      x.set(z.z, 0, -z.x).normalize();
      y.crossVectors(z, x);
      stand.makeBasis(x, y, z).setPosition(at);
      put(frames, i, stand);
      hinged.makeRotationX(-tip * HAULER.raised).setPosition(0, HAULER.hinge[1], HAULER.hinge[0]).premultiply(stand);
      put(bodies, i, hinged);
      // It fills from the floor of the body up.
      filled.makeScale(full ? 1 : 0, full, full ? 1 : 0).premultiply(hinged);
      put(loads, i, filled);
    },
  };
}

export function exhibit() {
  const c = makeHaulers(3);
  c.place(0, v3(0, 0, 0), v3(0, 0, 4.56), 1, 0);
  c.place(1, v3(9, 0, 0), v3(9, 0, 4.56), 0, 0);
  c.place(2, v3(-9, 0, 0), v3(-9, 0, 4.56), 0.5, 1);
  return { object: c.group, reach: 20 };
}
