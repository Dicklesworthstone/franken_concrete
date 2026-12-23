/**
 * The forms for the core's next lift, standing on the walls that are done: ganged panels inside and out, steel walers and
 * strongbacks, ties with their plates, a working platform along three sides, and hoppers over the wall that the crane's
 * bucket is emptied into. Sizes are ordinary for crane-set gang forms of 3.2 m; no maker's drawing was followed. Metres.
 */
import * as THREE from "three";
import { bar, cyl, node, paint, v3 } from "./kit";
import { HIGH, alu, ply, timber, zinc } from "./building-forms";
import { FRAME } from "./building-size";
import { member, rect, sides, slab } from "./crane-steel";
import { welding } from "./crane-weld";

const { x0, x1, z0, z1, wall, top } = FRAME.core;
export const LIFT = {
  /** The panels lap over the wall below and stand this high over it. */
  lap: 0.12,
  high: 3.3,
  /** Panel with its frame. */
  deep: 0.12,
  /** Platform below the forms' upper edge, and its width. */
  below: 1.05,
  walk: 0.7,
  /** Where the bucket is emptied: the middle of the two side walls, at the rim of the hoppers there. */
  hoppers: [[x0 + wall / 2, -5.6], [x1 - wall / 2, -5.6]] as [x: number, z: number][],
  rim: top + 3.3 + 0.55,
} as const;

export function* coreForms(parent: THREE.Object3D, fine: boolean) {
  const g = new THREE.Group();
  const [frame, face, steel, stick] = [paint("#c9a227", { rough: 0.5, coat: 0.2, dustAmount: 0.7 }), ply(), zinc(), timber()];
  const waler = paint("#8a2f22", { rough: 0.55, coat: 0.15, dustAmount: 0.7 });
  const [low, high] = [top - LIFT.lap, top + LIFT.high];
  const tall = high - low;
  /** One gang from a to b along a wall face; `out` is the way its back looks. */
  const gang = (ax: number, az: number, bx: number, bz: number, ox: number, oz: number, outer: boolean) => {
    const long = Math.hypot(bx - ax, bz - az);
    // In the gang's own frame x runs along the wall, y up and z away from the concrete.
    const n = node(g, ax, low, az, { ry: Math.atan2(ox, oz) });
    const flip = Math.sign(Math.cos(Math.atan2(ox, oz)) * (bx - ax) - Math.sin(Math.atan2(ox, oz)) * (bz - az)) || 1;
    const X = (s: number) => flip * s;
    slab(n, face, long, tall, 0.018, X(long / 2), tall / 2, 0.009);
    const d = LIFT.deep;
    if (!outer) {
      // Inside, only the upper edge can be seen.
      slab(n, frame, long, 0.05, d, X(long / 2), tall - 0.025, d / 2 + 0.018);
      return;
    }
    const bays = Math.max(1, Math.round(long / 1.2));
    for (let i = 0; i <= bays; i++) slab(n, frame, 0.05, tall, d, X(Math.min(long - 0.025, Math.max(0.025, (long * i) / bays))), tall / 2, 0.018 + d / 2);
    const rows = fine ? 11 : 3;
    for (let j = 0; j <= rows; j++) slab(n, frame, long, 0.03, d * 0.8, X(long / 2), 0.015 + ((tall - 0.03) * j) / rows, 0.018 + d * 0.4);
    if (fine) for (let i = 0; i < bays; i++) slab(n, frame, 0.025, tall, d * 0.7, X((long * (i + 0.5)) / bays), tall / 2, 0.018 + d * 0.35);
    // Pairs of channels along the wall, and strongbacks up it.
    for (const y of [0.5, 1.55, 2.65]) {
      for (const s of sides) slab(n, waler, long + 0.24, 0.1, 0.05, X(long / 2), y + s * 0.07, 0.018 + d + 0.025);
      if (fine)
        for (let i = 0; i < bays; i++) {
          const x = X((long * (i + 0.5)) / bays);
          slab(n, steel, 0.12, 0.2, 0.012, x, y, 0.018 + d + 0.056);
          cyl(n, steel, 0.009, 0.14, x, y, 0.018 + d + 0.12, { axis: "z", seg: 6 });
          cyl(n, steel, 0.035, 0.03, x, y, 0.018 + d + 0.075, { axis: "z", seg: 7 });
        }
    }
    for (let i = 0; i < bays; i += 2) for (const s of sides) slab(n, waler, 0.05, tall - 0.3, 0.1, X((long * (i + 0.5)) / bays + s * 0.075), tall / 2, 0.018 + d + 0.1);
    // Lifting eyes for the crane.
    if (fine) for (const s of [0.2, 0.8]) bar(n, steel, v3(X(long * s) - 0.06, tall + 0.01, 0.07), v3(X(long * s) + 0.06, tall + 0.01, 0.07), 0.02, 6);
  };
  yield;
  gang(x0, z0, x1, z0, 0, -1, true);
  yield;
  gang(x0, z1, x1, z1, 0, 1, true);
  yield;
  gang(x0, z0, x0, z1, -1, 0, true);
  yield;
  gang(x1, z0, x1, z1, 1, 0, true);
  // The faces inside, whose upper edges show round the wall: 0.25 m in.
  yield;
  gang(x0 + wall, z0 + wall, x1 - wall, z0 + wall, 0, 1, false);
  yield;
  gang(x0 + wall, z1 - wall, x1 - wall, z1 - wall, 0, -1, false);
  yield;
  gang(x0 + wall, z0 + wall, x0 + wall, z1 - wall, 1, 0, false);
  yield;
  gang(x1 - wall, z0 + wall, x1 - wall, z1 - wall, -1, 0, false);

  yield;
  /* Platform on brackets, with its rail, along the front and both sides. */
  const y = high - LIFT.below;
  const off = LIFT.deep + 0.18;
  const o = off + LIFT.walk;
  const runs: [number, number, number, number, number, number][] = [
    [x0 - o, z1 + off, x1 + o, z1 + o, 0, 1],
    [x0 - o, z0, x0 - off, z1 + off, -1, 0],
    [x1 + off, z0, x1 + o, z1 + off, 1, 0],
  ];
  for (const [a, b, c, d, ox, oz] of runs) {
    slab(g, stick, c - a, 0.045, d - b, (a + c) / 2, y - 0.022, (b + d) / 2);
    const [p, q] = ox ? [v3(ox < 0 ? a : c, y, b), v3(ox < 0 ? a : c, y, d + (oz ? 0 : LIFT.walk))] : [v3(a, y, d), v3(c, y, d)];
    for (const [h, t] of [[1.08, 0.13], [0.56, 0.13], [0.085, 0.16]] as const) member(g, stick, rect(0.026, t), v3(p.x, y + h, p.z), v3(q.x, y + h, q.z), v3(0, 1, 0));
    const n = Math.round(p.distanceTo(q) / 1.9);
    for (let i = 0; i <= n; i++) {
      const s = p.clone().lerp(q, (0.04 + (0.92 * i) / n));
      member(g, steel, rect(0.04, 0.04), s.clone().setY(y - 0.15), s.clone().setY(y + 1.16), v3(1, 0, 0));
      const back = s.clone().add(v3(-ox * LIFT.walk, 0, -oz * LIFT.walk));
      member(g, steel, rect(0.04, 0.07), s.clone().setY(y - 0.08), back.clone().setY(y - 0.08), v3(0, 1, 0));
      if (fine) member(g, steel, rect(0.04, 0.04), s.clone().setY(y - 0.1), back.clone().setY(y - 0.75), v3(1, 0, 0));
    }
  }

  yield;
  /* Hoppers over the side walls: four plates on the forms' upper edge. */
  for (const [x, z] of LIFT.hoppers) {
    const [r, R, h0, h1] = [wall / 2, 0.55, high, LIFT.rim];
    const plate = (a: THREE.Vector3, b: THREE.Vector3, c: THREE.Vector3, d: THREE.Vector3) => {
      const s = new THREE.BufferGeometry().setFromPoints([a, b, c, a, c, d, a, c, b, a, d, c]);
      s.computeVertexNormals();
      g.add(new THREE.Mesh(s, alu()));
    };
    const ring = (k: number, y: number) => [v3(x - k, y, z - Math.max(k, 0.3)), v3(x + k, y, z - Math.max(k, 0.3)), v3(x + k, y, z + Math.max(k, 0.3)), v3(x - k, y, z + Math.max(k, 0.3))];
    const [a, b] = [ring(r, h0 - 0.05), ring(R, h1)];
    for (let i = 0; i < 4; i++) plate(a[i]!, a[(i + 1) % 4]!, b[(i + 1) % 4]!, b[i]!);
    if (fine) for (let i = 0; i < 4; i++) bar(g, steel, b[i]!, b[(i + 1) % 4]!, 0.018, 6);
  }
  // A ladder up to it from the platform below.
  if (fine) {
    const [lx, lz] = [x1 + off + 0.3, z1 + o + 0.02];
    const [a, b] = [v3(lx, top - 1.1, lz + 0.35), v3(lx, y + 1.0, lz)];
    for (const s of sides) bar(g, alu(), a.clone().add(v3(s * 0.2, 0, 0)), b.clone().add(v3(s * 0.2, 0, 0)), 0.018, 6);
    for (let i = 1; i < 14; i++) {
      const p = a.clone().lerp(b, i / 14);
      bar(g, alu(), p.clone().add(v3(-0.2, 0, 0)), p.clone().add(v3(0.2, 0, 0)), 0.012, 5);
    }
  }
  parent.add(yield* welding(g, HIGH));
}
