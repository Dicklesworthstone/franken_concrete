/**
 * The seals at both ends, which stand still while the kiln turns in them. Inlet: graphite blocks held on a drum by weighted
 * wire ropes. Outlet: overlapping spring-steel lamellae on the nose drum, with the air ring that cools the nose. Kiln frame.
 */
import * as THREE from "three";
import { mats, node, v3 } from "./kit";
import { CUT } from "./kiln-dims";
import { RAD, TAU, add, bar, bolt, box, cyl, forged, frame, hoop, machine, motor, plain, revolve, spoke, volute } from "./kiln-parts";

const spring = plain(new THREE.MeshStandardMaterial({ color: "#8f8a80", metalness: 0.85, roughness: 0.38, name: "spring steel" }));
/** Radius of the drums the seals run on. */
const [IN, OUT] = [2.62, 2.73];

function rope(g: THREE.Object3D, r: number, x: number, from: number, length: number, seg: number) {
  const t = add(g, forged, new THREE.TorusGeometry(r, 0.011, 6, seg, length));
  // A torus starts on its own x axis and turns towards y: lay those on the kiln's y and z.
  t.matrixAutoUpdate = false;
  t.matrix.makeBasis(v3(0, 1, 0), v3(0, 0, 1), v3(1, 0, 0)).setPosition(x, 0, 0).multiply(new THREE.Matrix4().makeRotationZ(from));
}

export function makeSeals(o: { from: number; open: boolean; light: boolean; hood: boolean }): THREE.Group {
  const g = new THREE.Group();
  const seg = o.light ? 28 : 72;
  if (o.from === 0) {
    // Housing: two flanges and the ring that joins them to the inlet chamber.
    hoop(g, machine, IN + 0.05, IN + 0.4, 0.33, 0.35, seg);
    hoop(g, machine, IN + 0.05, IN + 0.3, 0.62, 0.64, seg);
    hoop(g, machine, IN + 0.38, IN + 0.4, -0.1, 0.35, seg);
    if (!o.light) {
      const n = 40;
      for (let i = 0; i < n; i++) {
        const a = (i * TAU) / n;
        hoop(g, mats.black(), IN + 0.004, IN + 0.13, 0.36, 0.61, 160, a, TAU / n - 0.004);
        if (i % 2) continue;
        // Tie rods between the flanges, outside the ropes.
        cyl(spoke(g, a, 0.485, IN + 0.22), forged, 0.012, 0.36, 0, 0, 0, { axis: "x", seg: 6 });
        for (const e of [0.31, 0.655]) bolt(spoke(g, a, e, IN + 0.22), 0, 0, 0, "x", 0.02, e < 0.4 ? -1 : 1);
      }
      for (const [x, s] of [[0.43, 1], [0.54, -1]] as const) {
        rope(g, IN + 0.142, x, 0, TAU, 96);
        // The rope's ends hang down on both sides with their weights.
        const z = s * (IN + 0.142);
        bar(g, forged, v3(x, 0, z), v3(x, -2.9, z), 0.011, 6);
        cyl(g, machine, 0.13, 0.34, x, -3.05, z, { seg: 18 });
        for (let k = 0; k < 3; k++) cyl(g, machine, 0.138, 0.09, x, -3.16 + k * 0.115, z, { seg: 18 });
      }
    }
  }

  const [from, length] = o.open ? [CUT.a1, TAU - (CUT.a1 - CUT.a0)] : [0, TAU];
  const x = 71.28;
  // Flange on the hood, lamellae held down by two ropes.
  add(g, machine, revolve([[2.86, x], [3.16, x], [3.16, x + 0.03], [2.86, x + 0.03], [2.86, x]], seg, from, length));
  add(g, machine, revolve([[2.95, x - 0.05], [2.95, x], [2.93, x], [2.93, x - 0.05], [2.95, x - 0.05]], seg, from, length));
  if (o.light) {
    add(g, spring, revolve([[OUT + 0.01, x - 0.52], [2.95, x - 0.02]], seg, from, length));
  } else {
    const n = 72;
    const pos: number[] = [];
    const line: [number, number][] = [[2.957, x - 0.005], [2.952, x - 0.06], [2.885, x - 0.2], [2.80, x - 0.33], [2.752, x - 0.42], [2.738, x - 0.5], [2.75, x - 0.56]];
    for (let i = 0; i < n; i++) {
      const a = from + (length * i) / n;
      const w = (length / n) * 1.45;
      for (let k = 0; k + 1 < line.length; k++) {
        const [[r0, x0], [r1, x1]] = [line[k]!, line[k + 1]!];
        const at = (r: number, q: number, b: number, up: number) => [q, (r + up) * Math.cos(b), (r + up) * Math.sin(b)] as const;
        // Each leaf lies under the next, like a fish's scales.
        const [p, q, s, t] = [at(r0, x0, a, 0.0), at(r0, x0, a + w, 0.007), at(r1, x1, a + w, 0.007), at(r1, x1, a, 0.0)];
        for (const v of [p, q, s, p, s, t, p, s, q, p, t, s]) pos.push(...v);
      }
      if (i % 2 === 0) bolt(spoke(g, a + w / 2, x - 0.03, 2.962), 0, 0, 0, "y", 0.015);
    }
    const leaf = new THREE.BufferGeometry();
    leaf.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
    leaf.computeVertexNormals();
    add(g, spring, leaf);
    rope(g, 2.83, x - 0.33, from, length, 80);
    rope(g, 2.775, x - 0.44, from, length, 80);
  }

  // Air ring and nozzles for the nose, blowing under the drum, with its fan.
  // Set back so that its nozzles clear the drum when the kiln has moved uphill.
  const ax = 69.86;
  add(g, machine, revolve([[2.95, ax - 0.13], [3.2, ax - 0.13], [3.2, ax + 0.13], [2.95, ax + 0.13], [2.95, ax - 0.13]], seg, from, length));
  if (!o.light)
    for (let i = 0; i <= 14; i++) {
      const s = spoke(g, from + 0.06 + ((length - 0.12) * i) / 14, ax, 3.0);
      bar(s, machine, v3(0.08, 0, 0), v3(0.38, -0.34, 0), 0.05, 10);
      bar(s, machine, v3(0.38, -0.34, 0), v3(0.58, -0.4, 0), 0.05, 10, 0.035);
    }
  const low = o.hood ? -4.05 : -4.4;
  const foot = 206 * RAD;
  const top = v3(ax, 3.2 * Math.cos(foot), 3.2 * Math.sin(foot));
  const fan = node(g, ax, low + 0.62, top.z);
  volute(fan, machine, 0, 0, 0, 0.36, 0.26, -Math.PI / 2, o.light ? 12 : 26);
  motor(g, machine, ax - 0.62, low + 0.62, top.z, 0.6, 0.17, 1, o.light ? 0 : 16);
  box(g, frame, 1.5, 0.24, 0.7, ax - 0.3, low + 0.12, top.z, { r: 0.01 });
  if (!o.hood)
    // With no hood to carry them, the rings stand on two posts.
    for (const s of [-1, 1])
      for (const px of [ax, x + 0.015]) {
        const y = -Math.sqrt(3.1 ** 2 - 1.75 ** 2);
        if (s > 0 && o.open && px === ax) continue;
        box(g, frame, 0.12, y + 5.9, 0.12, px, (y - 5.9) / 2, s * 1.75, { r: 0.008 });
      }
  return g;
}
