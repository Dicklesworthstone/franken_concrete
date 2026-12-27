/**
 * The powder side of the batch plant: cement silos with their filters, fill pipes, valves and ladders, the screw
 * conveyors that empty them, the cement scale over the truck, and the dust collector.
 *
 * Sources: silos 12 ft across and 2,860 cu ft, within the 1,600 to 2,940 cu ft of the CON-E-CO LO-PRO 12 sheet, which
 * also gives the 9 in feeder screws at 15 hp; silo filter 800 mm across and 1,100 mm high with 24.5 m² of cartridges
 * (WAM SILOTOP). Screw pitch is two thirds of the flight, as is usual on a slope, with a hanger bearing every 10 ft.
 *
 * Metres. y is up.
 */
import * as THREE from "three";
import { node, v3, type V3 } from "./kit";
import { bar, box, cyl, rail, sphere, tube, turn } from "./plant-draw";
import { motor } from "./plant-belt";
import { COAT, DEG, PLAIN, TAU, angle, band, basePlate, bolt, boltRing, cageLadder, channel, gratingDeck, gusset, member, stain, strap, tubing } from "./plant-kit";
import { words } from "./lettering";
import { PLANT } from "./plant-size";

const UP = v3(0, 1, 0);
const compass = (az: number, r: number, y = 0) => v3(Math.sin(az) * r, y, Math.cos(az) * r);

/** Cement as it lies: a lathe whose surface can be set to any height, dished where it is drawn down. */
export function powder(parent: THREE.Object3D, at: V3, wall: (y: number) => number, low: number, high: number, color: string, from = 0, length = TAU) {
  const [rows, seg] = [14, 30];
  const pos = new Float32Array((rows + 1) * (seg + 1) * 3);
  const index: number[] = [];
  for (let i = 0; i < rows; i++)
    for (let j = 0; j < seg; j++) {
      const a = i * (seg + 1) + j;
      index.push(a, a + seg + 1, a + 1, a + 1, a + seg + 1, a + seg + 2);
    }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.BufferAttribute(pos, 3));
  g.setIndex(index);
  const m = new THREE.Mesh(g, new THREE.MeshStandardMaterial({ color, roughness: 1, side: THREE.DoubleSide }));
  m.position.copy(at);
  m.receiveShadow = true;
  parent.add(m);
  let last = -1;
  return (level: number) => {
    if (Math.abs(level - last) < 1e-4) return;
    last = level;
    m.visible = level > 0.003;
    const y = low + (high - low) * level;
    const r = wall(y) - 0.012;
    const dish = Math.min((y - low) * 0.5, r * 0.34);
    for (let i = 0; i <= rows; i++) {
      // Half the rows go up the wall, the rest across the surface to the middle.
      const k = i / (rows / 2);
      const h = k <= 1 ? low + (y - low) * k : y - dish * Math.sin(((k - 1) * Math.PI) / 2) ** 1.5;
      const rr = k <= 1 ? wall(h) - 0.012 : r * (2 - k);
      for (let j = 0; j <= seg; j++) {
        const a = from + (length * j) / seg;
        pos.set([Math.sin(a) * rr, h, Math.cos(a) * rr], (i * (seg + 1) + j) * 3);
      }
    }
    g.getAttribute("position").needsUpdate = true;
    g.computeVertexNormals();
    g.computeBoundingSphere();
  };
}

/** A square-flanged butterfly valve in a pipe of radius `r` that hangs from `y`, with its air actuator. Returns the disc. */
function butterfly(still: THREE.Object3D, live: THREE.Object3D, moving: THREE.Object3D[], x: number, y: number, z: number, r: number, turnY: number, fine: boolean) {
  const g = node(still, x, y, z, { ry: turnY });
  turn(g, COAT.dark, [[r, -0.13], [r + 0.06, -0.13], [r + 0.06, -0.112], [r + 0.026, -0.108], [r + 0.026, -0.022], [r + 0.06, -0.018], [r + 0.06, 0], [r, 0]], 0, 0, 0, { seg: fine ? 28 : 10 });
  if (fine) for (const [h, s] of [[0, 1], [-0.13, -1]] as const) boltRing(g, v3(0, h, 0), v3(0, s, 0), r + 0.043, 8, 0.009);
  cyl(g, COAT.steel, 0.014, 0.16, r + 0.1, -0.065, 0, { axis: "x", seg: 10 });
  // Actuator: a cylinder that swings a crank on the disc's shaft.
  box(g, COAT.motor, 0.08, 0.1, 0.12, r + 0.17, -0.065, 0, { r: 0.012 });
  cyl(g, PLAIN.alu, 0.042, 0.3, r + 0.17, -0.065, -0.21, { axis: "z", seg: 18 });
  for (const e of [-0.06, -0.36]) box(g, COAT.dark, 0.1, 0.1, 0.018, r + 0.17, -0.065, e, { r: 0.006 });
  if (fine) tube(g, PLAIN.hose, [v3(r + 0.17, -0.015, -0.34), v3(r + 0.22, 0.09, -0.3), v3(r + 0.16, 0.24, -0.1), v3(r + 0.1, 0.34, 0.02)], 0.006, { radial: 6 });
  const disc = node(live, x, y - 0.065, z, { ry: turnY });
  const flap = node(disc);
  cyl(flap, COAT.worn, r - 0.004, 0.012, 0, 0, 0, { seg: 24 });
  cyl(flap, COAT.steel, 0.013, r * 2, 0, 0, 0, { axis: "x", seg: 10 });
  // The pointer outside turns with the disc.
  box(flap, COAT.safety, 0.012, 0.012, 0.11, r + 0.218, 0, 0, { r: 0.003 });
  moving.push(flap);
  return (open: number) => void (flap.rotation.x = open * 90 * DEG);
}

/** The filter on a silo's roof: a body of cartridges, the cover that holds its jet valves, and the air tank that feeds them. */
function filterHouse(g: THREE.Object3D, x: number, y: number, z: number, ry: number, fine: boolean) {
  const n = node(g, x, y, z, { ry });
  const r = 0.4;
  const seg = fine ? 32 : 12;
  turn(n, COAT.sheet, [[r + 0.05, 0], [r + 0.05, 0.02], [r, 0.022], [r, 0.4], [r + 0.012, 0.405], [r + 0.012, 0.435], [r, 0.44], [r, 0.84], [r + 0.045, 0.845], [r + 0.045, 0.875], [r + 0.02, 0.88], [r + 0.02, 1.02], [r - 0.06, 1.1], [0, 1.12]], 0, 0, 0, { seg });
  if (!fine) return;
  boltRing(n, v3(0, 0.02, 0), UP, r + 0.034, 16, 0.009);
  // Clips round the cover, its hinge and its gas strut.
  for (let i = 0; i < 6; i++) {
    const a = 0.5 + (i * TAU) / 6;
    const c = node(n, Math.sin(a) * (r + 0.05), 0.86, Math.cos(a) * (r + 0.05), { ry: a });
    box(c, COAT.steel, 0.03, 0.1, 0.012, 0, 0, 0, { r: 0.003 });
    cyl(c, COAT.steel, 0.008, 0.05, 0, 0.045, 0.012, { axis: "x", seg: 8 });
  }
  // Clean air leaves by a hooded slot.
  box(n, COAT.sheet, 0.42, 0.12, 0.16, 0, 0.66, r + 0.02, { rx: 0.35, r: 0.006 });
  box(n, PLAIN.ink, 0.36, 0.05, 0.02, 0, 0.6, r + 0.05, { r: 0 });
  // Air tank with five diaphragm valves, each with its solenoid, and a drain.
  cyl(n, COAT.dark, 0.075, 0.72, 0, 0.98, -r - 0.09, { axis: "x", seg: 20 });
  for (const s of [1, -1]) sphere(n, COAT.dark, 0.075, s * 0.36, 0.98, -r - 0.09, { seg: 14 });
  for (let i = 0; i < 5; i++) {
    const vx = -0.28 + i * 0.14;
    cyl(n, PLAIN.alu, 0.036, 0.04, vx, 1.07, -r - 0.09, { seg: 14 });
    cyl(n, PLAIN.alu, 0.042, 0.012, vx, 1.095, -r - 0.09, { seg: 14 });
    box(n, PLAIN.ink, 0.03, 0.05, 0.034, vx, 1.125, -r - 0.09, { r: 0.004 });
    bar(n, PLAIN.alu, v3(vx, 1.06, -r - 0.06), v3(vx * 0.9, 1.0, -r + 0.12), 0.016, 8);
  }
  bar(n, PLAIN.brass, v3(0, 0.905, -r - 0.09), v3(0, 0.86, -r - 0.09), 0.01, 8);
  for (const s of [1, -1]) strap(n, COAT.steel, v3(s * 0.25, 0.86, -r), v3(s * 0.25, 0.92, -r - 0.1), 0.04, 0.006, v3(1, 0, 0));
  // Valve timer box.
  box(n, PLAIN.white, 0.18, 0.24, 0.1, r * 0.72, 0.6, -r * 0.82, { ry: -0.72, r: 0.01 });
}

export interface SiloSpec {
  x: number;
  z: number;
  label: string;
  number: string;
  /** Directions round the silo, as the azimuth of what each looks at: 0 is +z and a quarter turn is +x. */
  screw: number;
  fillPipe: number;
  ladder?: number;
  bridge?: number;
  words: number;
  /** Cuts a window down the shell at the azimuth of its words. */
  open?: boolean;
  fine: boolean;
  seed: number;
  color: string;
}
export function* silo(still: THREE.Object3D, live: THREE.Object3D, moving: THREE.Object3D[], o: SiloSpec) {
  const { r, outlet, knee, top, neck } = PLANT.silo;
  const { fine } = o;
  const g = node(still, o.x, 0, o.z);
  const seg = fine ? 52 : 14;

  yield;
  /** Whether the shell is cut away at an azimuth, so that nothing can sit on it there. */
  const cut = (az: number) => !!o.open && Math.cos(az - o.words) > Math.cos(0.7);
  /* Shell. A cutaway leaves out a sector, whose edges are painted red. */
  const shell = (profile: [number, number][], mat: THREE.Material) => {
    if (!o.open) return turn(g, mat, profile, 0, 0, 0, { seg });
    const gap = 0.62;
    // A lathe starts at +z and turns towards +x, as an azimuth does.
    const lathe = new THREE.LatheGeometry(profile.map(([a, b]) => new THREE.Vector2(a, b)), seg, o.words + gap, TAU - 2 * gap);
    const m = new THREE.Mesh(lathe, mat);
    g.add(m);
    return m;
  };
  shell([[neck, outlet], [r, knee], [r, top]], COAT.vessel);
  if (o.open) {
    const back = new THREE.Mesh(new THREE.LatheGeometry([new THREE.Vector2(r - 0.01, top), new THREE.Vector2(r - 0.01, knee), new THREE.Vector2(neck - 0.005, outlet)], seg, o.words + 0.62, TAU - 1.24), COAT.vessel);
    g.add(back);
    for (const s of [1, -1]) {
      const d = compass(o.words + s * 0.62, 1);
      const side = v3(d.z, 0, -d.x);
      strap(g, PLAIN.red, d.clone().multiplyScalar(r - 0.03).setY(knee), d.clone().multiplyScalar(r - 0.03).setY(top), 0.07, 0.014, side);
      strap(g, PLAIN.red, d.clone().multiplyScalar(neck).setY(outlet), d.clone().multiplyScalar(r - 0.03).setY(knee), 0.07, 0.014, side);
    }
  }
  // Roof, a shallow cone with a rim.
  turn(g, COAT.vessel, [[r + 0.035, top - 0.05], [r + 0.035, top + 0.012], [r, top + 0.014], [0, top + 0.16]], 0, 0, 0, { seg });
  // Its underside, which keeps the sun out.
  if (o.open) turn(g, COAT.vessel, [[0, top + 0.145], [r - 0.012, top - 0.002]], 0, 0, 0, { seg });
  // Weld beads at the shell's plate seams, and the upright seam of each ring, staggered.
  if (fine) {
    const rings = 4;
    for (let i = 1; i < rings; i++) {
      const y = knee + ((top - knee) * i) / rings;
      if (!o.open) band(g, COAT.vessel, v3(0, y, 0), r - 0.002, 0.016, 0.005, 0, TAU, 52);
    }
    for (let i = 0; i < rings; i++) {
      if (cut(o.words - 1.5 + i * 0.55)) continue;
      const p = compass(o.words - 1.5 + i * 0.55, r + 0.002);
      strap(g, COAT.vessel, p.clone().setY(knee + ((top - knee) * i) / rings), p.clone().setY(knee + ((top - knee) * (i + 1)) / rings), 0.014, 0.004, compass(o.words - 1.5 + i * 0.55, 1));
    }
  }

  yield;
  /* Legs on a ring girder at the knee. */
  const frame = node(g, 0, 0, 0, { ry: o.screw });
  band(g, COAT.frame, v3(0, knee - 0.08, 0), r - 0.005, 0.24, 0.016, 0, TAU, seg);
  band(g, COAT.frame, v3(0, knee + 0.045, 0), r, 0.012, 0.09, 0, TAU, seg);
  const c = (r + 0.05) * Math.SQRT1_2;
  const post = tubing(0.2);
  const corners = [[c, c], [c, -c], [-c, -c], [-c, c]] as const;
  for (const [x, z] of corners) {
    member(frame, COAT.frame, post, v3(x, 0.185, z), v3(x, knee + 0.05, z));
    basePlate(frame, COAT.frame, x, z, 0.22);
    if (fine) for (const u of [v3(-Math.sign(x), 0, 0), v3(0, 0, -Math.sign(z))]) gusset(frame, COAT.frame, v3(x, knee - 0.18, z).addScaledVector(u, 0.1), u, v3(0, -1, 0), 0.3);
  }
  // Braces on the three sides the screw doesn't leave by; that one is a portal with knees.
  const L = angle(0.076, 1, 1);
  for (let i = 0; i < 4; i++) {
    const [a, b] = [corners[i]!, corners[(i + 1) % 4]!];
    const p = (q: readonly [number, number], y: number) => v3(q[0], y, q[1]);
    const face = v3(a[0] + b[0], 0, a[1] + b[1]).normalize();
    member(frame, COAT.frame, tubing(0.127), p(a, 3.15), p(b, 3.15));
    member(frame, COAT.frame, tubing(0.127), p(a, 5.95), p(b, 5.95));
    if (i === 3) continue;
    for (const [y0, y1] of [[0.4, 3.0], [3.3, 5.8]] as const) {
      member(frame, COAT.frame, L, p(a, y0), p(b, y1), face);
      member(frame, COAT.frame, L, p(b, y0), p(a, y1), face);
      if (fine) {
        const mid = p(a, y0).lerp(p(b, y1), 0.5);
        bolt(frame, mid.addScaledVector(face, 0.012), face, 0.014);
      }
    }
  }

  yield;
  /* Outlet: slide gate, butterfly valve, flexible joint into the screw. */
  turn(g, COAT.dark, [[neck, outlet - 0.06], [neck + 0.07, outlet - 0.06], [neck + 0.07, outlet - 0.04], [neck + 0.012, outlet - 0.036], [neck + 0.012, outlet + 0.02]], 0, 0, 0, { seg: fine ? 28 : 10 });
  if (fine) {
    boltRing(g, v3(0, outlet - 0.04, 0), UP, neck + 0.05, 8, 0.01);
    // Air pads on the cone that keep the cement running, and their ring main.
    for (let i = 0; i < 8; i++) {
      const a = (i * TAU) / 8 + 0.2;
      for (const t of [0.22, 0.5]) {
        const p = compass(a + t, neck + (r - neck) * t, outlet + (knee - outlet) * t);
        const out = compass(a + t, 0.86, -0.5).normalize();
        const pad = node(g, p.x, p.y, p.z);
        pad.quaternion.setFromUnitVectors(UP, out);
        cyl(pad, PLAIN.brass, 0.028, 0.05, 0, 0.02, 0, { seg: 10 });
        cyl(pad, PLAIN.hose, 0.009, 0.09, 0, 0.08, 0, { seg: 6 });
      }
    }
    for (const t of [0.22, 0.5]) {
      const [rr, y] = [neck + (r - neck) * t + 0.1, outlet + (knee - outlet) * t - 0.05];
      band(g, PLAIN.hose, v3(0, y, 0), rr, 0.02, 0.02, 0, TAU, 36);
    }
  }
  const valve = butterfly(still, live, moving, o.x, outlet - 0.06, o.z, neck, o.screw + Math.PI, fine);
  turn(g, COAT.rubber, [[neck + 0.004, outlet - 0.36], [neck + 0.03, outlet - 0.33], [neck + 0.012, outlet - 0.29], [neck + 0.03, outlet - 0.25], [neck + 0.004, outlet - 0.19]], 0, 0, 0, { seg: fine ? 24 : 8 });

  yield;
  /* Fill pipe: coupling at chest height, valve, long bend at the top. */
  {
    const a = o.fillPipe;
    const p = (rr: number, y: number) => compass(a, rr, y);
    const [R, rp] = [r + 0.16, 0.057];
    tube(g, COAT.galv, [p(R + 0.3, 1.12), p(R + 0.12, 1.12), p(R + 0.02, 1.2), p(R, 1.45), p(R, 3)], rp, { seg: fine ? 20 : 6, radial: fine ? 14 : 6 });
    bar(g, COAT.galv, p(R, 2.9), p(R, top - 0.2), rp, fine ? 14 : 6);
    tube(g, COAT.galv, [p(R, top - 0.3), p(R, top + 0.05), p(R - 0.08, top + 0.35), p(R - 0.35, top + 0.5), p(R - 0.7, top + 0.42), p(R - 0.86, top + 0.12)], rp, { seg: fine ? 24 : 8, radial: fine ? 14 : 6 });
    if (fine) {
      for (let y = 2.2; y < top; y += 1.9) {
        strap(g, COAT.steel, p(r * (y < knee ? 1 : 1) - 0.01, y), p(R + rp + 0.01, y), 0.06, 0.008, UP);
        band(g, COAT.steel, p(R, y), rp, 0.04, 0.006, 0, TAU, 14);
        for (const w of [4.5, 9, 13]) if (Math.abs(y - w) < 0.4) box(node(g, 0, 0, 0), COAT.galv, 0.17, 0.02, 0.17, p(R, y).x, y - 0.3, p(R, y).z, { r: 0.008 });
      }
      for (const y of [4.9, 9.2]) cyl(g, COAT.galv, rp + 0.035, 0.036, p(R, y).x, y, p(R, y).z, { seg: 18 });
      // Pinch valve, cam-lock coupling with its cap on a chain, and the switch box that must be unlocked to fill.
      const out = compass(a, 1);
      const q = new THREE.Quaternion().setFromUnitVectors(UP, out);
      const end = node(g, p(R + 0.3, 1.12).x, 1.12, p(R + 0.3, 1.12).z);
      end.quaternion.copy(q);
      cyl(end, COAT.motor, 0.085, 0.2, 0, -0.16, 0, { seg: 18 });
      for (const s of [-0.26, -0.06]) cyl(end, COAT.motor, 0.105, 0.02, 0, s, 0, { seg: 18 });
      cyl(end, PLAIN.alu, 0.066, 0.12, 0, 0.0, 0, { seg: 18 });
      cyl(end, PLAIN.alu, 0.076, 0.06, 0, 0.07, 0, { seg: 18 });
      for (const s of [1, -1]) box(end, PLAIN.alu, 0.016, 0.11, 0.03, s * 0.087, 0.04, 0, { rz: s * 0.15, r: 0.004 });
      const side = v3(out.z, 0, -out.x);
      box(g, PLAIN.white, 0.24, 0.3, 0.13, p(R + 0.05, 1.55).addScaledVector(side, 0.32).x, 1.5, p(R + 0.05, 1.55).addScaledVector(side, 0.32).z, { ry: a, r: 0.012 });
      const lampAt = p(R + 0.13, 1.7).addScaledVector(side, 0.32);
      cyl(g, PLAIN.red, 0.035, 0.05, lampAt.x, 1.68, lampAt.z, { seg: 14 });
      const plateAt = p(R + 0.09, 1.86);
      box(g, COAT.safety, 0.5, 0.16, 0.006, plateAt.x, 1.92, plateAt.z, { ry: a, r: 0 });
      words(g, PLAIN.ink, o.label, 0.085, plateAt.clone().setY(1.92).addScaledVector(out, 0.004), a);
      strap(g, COAT.steel, p(R, 1.92), p(R + 0.09, 1.92), 0.05, 0.006, UP);
    }
  }

  yield;
  /* Roof: filter, relief valve, manhole, level probes, rail. */
  const roof = top + 0.09;
  filterHouse(g, compass(o.fillPipe + 2.5, 0.75).x, roof, compass(o.fillPipe + 2.5, 0.75).z, o.fillPipe + 2.5, fine);
  {
    const p = compass(o.fillPipe + 0.9, 1.15, roof);
    turn(g, COAT.safety, [[0.17, -0.02], [0.17, 0.02], [0.14, 0.022], [0.14, 0.2], [0.21, 0.205], [0.21, 0.235], [0.05, 0.25], [0.05, 0.255]], p.x, p.y, p.z, { seg: fine ? 26 : 8 });
    if (fine)
      for (let i = 0; i < 3; i++) {
        const q = p.clone().add(compass((i * TAU) / 3, 0.175));
        cyl(g, COAT.steel, 0.008, 0.2, q.x, p.y + 0.3, q.z, { seg: 8 });
        for (let k = 0; k < 5; k++) band(g, COAT.steel, q.clone().setY(p.y + 0.25 + k * 0.022), 0.016, 0.009, 0.004, 0, TAU, 8);
        bolt(g, q.clone().setY(p.y + 0.37), UP, 0.012);
      }
    const h = compass(o.fillPipe - 1.2, 1.1, roof - 0.01);
    turn(g, COAT.vessel, [[0.3, -0.02], [0.3, 0.1], [0.34, 0.1], [0.34, 0.125], [0, 0.15]], h.x, h.y, h.z, { seg: fine ? 26 : 8 });
    if (fine) {
      boltRing(g, h.clone().setY(h.y + 0.125), UP, 0.318, 8, 0.012);
      bar(g, COAT.steel, h.clone().add(v3(-0.1, 0.2, 0)), h.clone().add(v3(0.1, 0.2, 0)), 0.009, 8);
      // Paddle level probes: one near the top, one at the cone.
      for (const [y, da] of [[top - 0.7, 0.45], [knee + 0.35, 0.6]] as const) {
        const a = o.fillPipe - da;
        const p2 = compass(a, r + 0.09, y);
        const n = node(g, p2.x, y, p2.z, { ry: a });
        cyl(n, COAT.dark, 0.05, 0.02, 0, 0, -0.075, { axis: "z", seg: 14 });
        cyl(n, COAT.steel, 0.022, 0.1, 0, 0, -0.04, { axis: "z", seg: 12 });
        cyl(n, COAT.motor, 0.062, 0.11, 0, 0, 0.05, { axis: "z", seg: 18 });
        cyl(n, COAT.motor, 0.068, 0.02, 0, 0, 0.11, { axis: "z", seg: 18 });
        if (y > knee + 1) bar(n, COAT.galv, v3(0.05, -0.05, 0.03), v3(0.05, knee + 0.1 - y, -0.06), 0.0105, 6);
      }
    }
  }
  // The rail opens at the ladder and at the bridge to the next silo.
  const gaps = [o.ladder, o.bridge].filter((v) => v !== undefined).sort((p, q) => p - q);
  gaps.forEach((from, i) => {
    const to = gaps[i + 1] ?? gaps[0]! + TAU;
    const n = Math.max(2, Math.round((to - from) / (fine ? 0.55 : 1.9)));
    const line = Array.from({ length: n + 1 }, (_, k) => compass(from + 0.24 + ((to - from - 0.48) * k) / n, r - 0.04, top + 0.02));
    rail(g, COAT.safety, line, { h: 1.067, r: 0.021, posts: 9, toe: fine ? COAT.safety : undefined });
  });

  yield;
  /* Ladders, with a rest landing at the knee. */
  if (o.ladder !== undefined) {
    const a = o.ladder;
    const off = r + 0.24;
    const [a1, a2] = [a - 0.2, a + 0.2];
    const land = knee + 0.12;
    const [l1, l2] = [compass(a1, off), compass(a2, off)];
    cageLadder(g, l1.x, l1.z, 0.05, land, a1, { standoff: 0.05 });
    // Struts back to the leg frame.
    const face = c / Math.max(Math.abs(Math.cos(a1 - o.screw)), Math.abs(Math.sin(a1 - o.screw)));
    for (const y of [3.15, 5.95])
      for (const s of [0.23, -0.23]) {
        const across = v3(Math.cos(a1), 0, -Math.sin(a1)).multiplyScalar(s);
        strap(g, COAT.safety, compass(a1, off, y).add(across), compass(a1, face, y).add(across.multiplyScalar(0.8)), 0.05, 0.03, UP);
      }
    cageLadder(g, l2.x, l2.z, land, top + 0.03, a2, { standoff: 0.22 });
    const lp = compass(a2 + 0.16, r + 0.55, land);
    const d = node(g, lp.x, land, lp.z, { ry: a2 + 0.16 });
    gratingDeck(d, COAT.galv, 1.25, 1.0, v3(0.1, 0, 0), 0, fine);
    for (const s of [-0.5, 0.7]) {
      member(d, COAT.frame, channel(0.1, 0.05, s > 0 ? -1 : 1), v3(s, -0.09, -0.52), v3(s, -0.09, 0.5));
      member(d, COAT.frame, angle(0.05), v3(s, -0.1, 0.42), v3(s, -0.85, -0.46), v3(1, 0, 0));
    }
    rail(d, COAT.safety, [v3(-0.5, 0, 0.48), v3(0.7, 0, 0.48), v3(0.7, 0, -0.4)], { h: 1.067, r: 0.021, posts: 1.3, toe: COAT.safety });
  }

  yield;
  /* Names, and what weather and spilled cement have done. */
  if (!o.open) {
    words(g, PLAIN.ink, o.label, 0.42, compass(o.words, r, 10.2), o.words, r);
    words(g, PLAIN.ink, o.number, 0.95, compass(o.words, r, 11.5), o.words, r);
  }
  if (fine) {
    let k = o.seed;
    const run = (kind: "rust" | "cement", az: number, y: number, w: number, h: number) => cut(az) || stain(g, kind, compass(az, r, y), compass(az, 1), w, h, k++, r);
    // Dust washed off the roof below the filter, the relief valve and the fill pipe.
    for (const [az, w, h] of [[o.fillPipe + 2.5, 1.3, 5.6], [o.fillPipe + 2.1, 0.9, 4.2], [o.fillPipe + 0.9, 1.0, 4.8], [o.fillPipe - 0.15, 0.8, 5.4], [o.fillPipe + 0.3, 0.9, 3.4], [o.words - 0.5, 0.8, 2.6], [o.words + 0.42, 0.7, 3.6], [o.words + 0.05, 0.9, 1.7]] as const) run("cement", az, top - 0.05, w, h);
    for (let i = 0; i < 15; i++) run("rust", o.words - 1.6 + i * 0.31, top - 0.05 - (i % 3) * 0.01, 0.16 + (i % 4) * 0.05, 0.5 + ((i * 7) % 5) * 0.22);
    for (let i = 0; i < 9; i++) run("rust", o.words - 1.4 + i * 0.37, knee + ((top - knee) * (1 + (i % 3))) / 4, 0.2, 0.5 + ((i * 5) % 4) * 0.2);
    for (let y = 2.2; y < top; y += 1.9) if (y > knee) run("rust", o.fillPipe, y, 0.14, 0.7);
  }

  yield;
  /* What is in it, seen through the cutaway. */
  const wall = (y: number) => (y > knee ? r : neck + ((r - neck) * (y - outlet)) / (knee - outlet));
  const level = o.open ? powder(live, v3(o.x, 0, o.z), wall, outlet, top - 0.5, o.color) : () => {};
  return { valve, level };
}

/**
 * An inclined screw conveyor from the silo's valve at `a` to its discharge over the scale at `b`: tube, gear motor at the
 * top, inlet box, spout. Cut open, it shows the flight, its shaft, the hanger bearings and the cement it is pushing.
 */
export function* screw(still: THREE.Object3D, live: THREE.Object3D, moving: THREE.Object3D[], a: V3, b: V3, o: { open?: boolean; fine: boolean; spout: number }) {
  const { tube: R, flight, shaft, pitch, hanger } = PLANT.screw;
  const axis = v3().subVectors(b, a);
  const len = axis.length();
  axis.normalize();
  // A frame with y up the screw and z as near to straight up as that leaves.
  const x = v3().crossVectors(axis, UP).normalize();
  const z = v3().crossVectors(x, axis);
  const basis = new THREE.Matrix4().makeBasis(x, axis, z).setPosition(a);
  const g = new THREE.Group();
  basis.decompose(g.position, g.quaternion, g.scale);
  still.add(g);
  const seg = o.fine ? 28 : 8;
  // `cut` is where the wall is taken away, from below the axis on one side round over the top.
  const wallOf = (y0: number, y1: number, cut: boolean) => {
    if (!cut) return void turn(g, COAT.vessel, [[R, y0], [R, y1]], 0, 0, 0, { seg });
    for (const [rr, flipped] of [[R, false], [R - 0.005, true]] as const) {
      const pts = [new THREE.Vector2(rr, y0), new THREE.Vector2(rr, y1)];
      g.add(new THREE.Mesh(new THREE.LatheGeometry(flipped ? pts.reverse() : pts, seg, Math.PI * 0.56, Math.PI * 1.02), COAT.vessel));
    }
    for (const t of [Math.PI * 0.56, Math.PI * 1.58]) strap(g, PLAIN.red, v3(Math.sin(t) * (R - 0.0025), y0, Math.cos(t) * (R - 0.0025)), v3(Math.sin(t) * (R - 0.0025), y1, Math.cos(t) * (R - 0.0025)), 0.007, 0.012, v3(Math.cos(t), 0, -Math.sin(t)));
  };
  const [c0, c1] = [1.3, len - 1.2];
  if (o.open) {
    wallOf(-0.35, c0, false);
    wallOf(c0, c1, true);
    wallOf(c1, len + 0.3, false);
  } else wallOf(-0.35, len + 0.3, false);
  // Flanges where lengths of tube meet, end plates, inlet box and spout.
  const flange = (y: number, full = true) => {
    if (o.open && full && y > c0 && y < c1) {
      band(g, COAT.vessel, v3(0, y, 0), R, 0.024, 0.045, -Math.PI * 1.08, -Math.PI * 0.06, seg);
      return;
    }
    turn(g, COAT.vessel, [[R, y - 0.014], [R + 0.045, y - 0.014], [R + 0.045, y + 0.014], [R, y + 0.014]], 0, 0, 0, { seg });
    if (o.fine) boltRing(g, v3(0, y + 0.014, 0), UP, R + 0.025, 8, 0.01);
  };
  for (let y = 2.95; y < len - 1; y += hanger) flange(y);
  turn(g, COAT.dark, [[R + 0.03, -0.35], [R + 0.03, -0.33], [R, -0.33]], 0, 0, 0, { seg });
  turn(g, COAT.dark, [[0, -0.36], [R + 0.03, -0.35]], 0, 0, 0, { seg });
  const inlet = node(still, a.x, a.y, a.z);
  turn(inlet, COAT.vessel, [[0.15, 0.02], [0.15, 0.27], [0.21, 0.27], [0.21, 0.288], [0.15, 0.288]], 0, 0, 0, { seg });
  const drop = node(still, b.x, b.y, b.z);
  turn(drop, COAT.vessel, [[0.1, -o.spout], [0.13, -0.05], [0.13, 0]], 0, 0, 0, { seg });
  // A sock joins the spout to the scale, so that the scale hangs free.
  turn(drop, COAT.rubber, [[0.118, -o.spout - 0.12], [0.132, -o.spout - 0.08], [0.12, -o.spout - 0.04], [0.132, -o.spout], [0.12, -o.spout + 0.05]], 0, 0, 0, { seg });
  // Gear motor at the top.
  turn(g, COAT.dark, [[R + 0.03, len + 0.3], [R + 0.03, len + 0.325], [0.1, len + 0.33], [0.1, len + 0.42], [0.12, len + 0.43], [0.12, len + 0.47], [0, len + 0.48]], 0, 0, 0, { seg });
  if (o.fine) {
    boltRing(g, v3(0, len + 0.325, 0), UP, R + 0.015, 8, 0.01);
    box(g, COAT.motor, 0.24, 0.22, 0.3, 0, len + 0.53, 0.02, { r: 0.03 });
    motor(node(g, 0, len + 0.64, 0.06, { rx: -Math.PI / 2 }), 0, 0, 0, { r: 0.105, len: 0.32, ry: Math.PI });
  } else cyl(g, COAT.motor, 0.12, 0.6, 0, len + 0.7, 0.03, { seg: 8 });

  yield;
  /* Inside. */
  const turning = new THREE.Group();
  g.updateMatrixWorld(true);
  g.matrix.compose(g.position, g.quaternion, g.scale);
  turning.position.copy(g.position);
  turning.quaternion.copy(g.quaternion);
  live.add(turning);
  const spin = node(turning);
  moving.push(spin);
  cyl(spin, COAT.steel, 0.03, 0.14, 0, len + 0.45, 0, { seg: 12 });
  if (o.open) {
    cyl(spin, COAT.steel, shaft, len + 0.55, 0, len / 2, 0, { seg: 16 });
    const gaps: number[] = [];
    for (let y = 2.95; y < len - 1; y += hanger) gaps.push(y);
    const starts = [-0.25, ...gaps.map((y) => y + 0.07)];
    const ends = [...gaps.map((y) => y - 0.07), len + 0.02];
    starts.forEach((y0, i) => spin.add(new THREE.Mesh(helicoid(shaft, flight, pitch, y0, ends[i]!), COAT.worn)));
    // Hangers: a bearing on a drop bolt from the top of the tube, between two lengths of flight.
    for (const y of gaps) {
      turn(g, COAT.dark, [[shaft + 0.002, y - 0.035], [shaft + 0.02, y - 0.035], [shaft + 0.02, y + 0.035], [shaft + 0.002, y + 0.035]], 0, 0, 0, { seg: 18 });
      box(g, COAT.dark, 0.014, 0.05, R - shaft - 0.01, -0.0, y, -(R + shaft + 0.005) / 2, { r: 0.002 });
      box(g, COAT.dark, 0.04, 0.05, 0.02, 0, y, -R + 0.012, { r: 0.002 });
    }
    // Cement lies in the lower part of the tube, higher against the side the flight climbs.
    const bed: number[] = [];
    const n = 12;
    const line = Array.from({ length: n + 1 }, (_, i) => {
      const u = (i / n) * 2 - 1;
      const xx = u * (R - 0.012) * 0.94;
      return [xx, -0.012 + 0.022 * u + 0.006 * Math.cos(u * 9)] as const;
    });
    for (let i = 0; i < n; i++) {
      const [p, q] = [line[i]!, line[i + 1]!];
      const at = (e: readonly [number, number], y: number) => [e[0], y, e[1]];
      bed.push(...at(p, c0 - 0.1), ...at(q, c0 - 0.1), ...at(q, c1 + 0.1), ...at(p, c0 - 0.1), ...at(q, c1 + 0.1), ...at(p, c1 + 0.1));
    }
    const bg = new THREE.BufferGeometry();
    bg.setAttribute("position", new THREE.Float32BufferAttribute(bed, 3));
    bg.computeVertexNormals();
    g.add(new THREE.Mesh(bg, CEMENT));
  }
  // Seen from the drive end a right-hand flight that turns clockwise carries its load towards the drive.
  return (angleOf: number) => void (spin.rotation.y = -angleOf);
}
const CEMENT = new THREE.MeshStandardMaterial({ color: "#a7a49c", roughness: 1, side: THREE.DoubleSide });

/** A right-hand helical flight about y from `y0` to `y1`: a ribbon square to the shaft, 5 mm thick at the root, 3 at the rim. */
function helicoid(inner: number, outer: number, pitch: number, y0: number, y1: number, per = 22): THREE.BufferGeometry {
  const n = Math.max(4, Math.round(((y1 - y0) / pitch) * per));
  const [pos, index]: [number[], number[]] = [[], []];
  for (let i = 0; i <= n; i++) {
    const y = y0 + ((y1 - y0) * i) / n;
    // Right-handed about y: climbing as z turns towards x.
    const a = (y / pitch) * TAU;
    const [s, c] = [Math.sin(a), Math.cos(a)];
    for (const [r, h] of [[inner, 0.0025], [outer, 0.0015], [outer, -0.0015], [inner, -0.0025]] as const) pos.push(s * r, y + h, c * r);
  }
  for (let i = 0; i < n; i++)
    for (const [p, q] of [[0, 1], [1, 2], [2, 3]] as const) {
      const [a, b, c, d] = [i * 4 + p, i * 4 + q, (i + 1) * 4 + q, (i + 1) * 4 + p];
      index.push(a, b, c, a, c, d);
    }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setIndex(index);
  const flat = g.toNonIndexed();
  flat.computeVertexNormals();
  // Smooth along the ribbon: each face takes the true normal of the helicoid.
  const [p, m] = [flat.getAttribute("position"), flat.getAttribute("normal")];
  for (let i = 0; i < p.count; i++) {
    const [x, z] = [p.getX(i), p.getZ(i)];
    const r = Math.hypot(x, z);
    if (Math.abs(m.getY(i)) < 0.5) {
      m.setXYZ(i, x / r, 0, z / r);
      continue;
    }
    const k = pitch / (TAU * r);
    const l = Math.hypot(1, k) * Math.sign(m.getY(i));
    m.setXYZ(i, (-k * (z / r)) / l, 1 / l, ((k * x) / r) / l);
  }
  return flat;
}

/** A shear-beam load cell in its mount, its top at `at`. The load comes down on it from a lug. */
export function loadCell(g: THREE.Object3D, at: V3, ry: number, fine = true) {
  const n = node(g, at.x, at.y, at.z, { ry });
  if (!fine) return;
  box(n, COAT.steel, 0.2, 0.014, 0.1, 0, -0.105, 0, { r: 0 });
  box(n, PLAIN.alu, 0.19, 0.045, 0.045, 0.0, -0.06, 0, { r: 0.004 });
  box(n, PLAIN.ink, 0.05, 0.03, 0.047, 0.01, -0.06, 0, { r: 0.002 });
  box(n, COAT.steel, 0.06, 0.018, 0.05, 0.065, -0.09, 0, { r: 0 });
  cyl(n, PLAIN.chrome, 0.013, 0.03, -0.07, -0.024, 0, { seg: 12 });
  box(n, COAT.steel, 0.12, 0.014, 0.1, -0.06, -0.006, 0, { r: 0 });
  for (const x of [0.05, 0.08]) bolt(n, v3(x, -0.037, 0), UP, 0.01);
  // Check rod, which holds the hopper if a cell fails, and the cell's cable.
  cyl(n, COAT.steel, 0.007, 0.15, -0.1, -0.05, 0.036, { seg: 8 });
  tube(n, PLAIN.hose, [v3(0.095, -0.06, 0), v3(0.15, -0.07, 0), v3(0.17, -0.12, 0.03), v3(0.16, -0.24, 0.05)], 0.0045, { radial: 5, seg: 10 });
}

/** The cement scale: a covered bowl on three load cells, a vibrator on its cone, and the valve and drop pipe into the boot. */
export function cementScale(still: THREE.Object3D, live: THREE.Object3D, moving: THREE.Object3D[], beamTop: number, o: { fine: boolean; open?: boolean }) {
  const { x, r, outlet, knee, top, neck } = PLANT.cement;
  const g = node(still, x, 0, 0);
  const seg = o.fine ? 44 : 14;
  if (o.open) {
    for (const [d, back] of [[0, false], [-0.008, true]] as const) {
      const pts = [[neck + d, outlet], [r + d, knee], [r + d, top]].map(([a, b]) => new THREE.Vector2(a, b));
      g.add(new THREE.Mesh(new THREE.LatheGeometry(back ? pts.reverse() : pts, seg, 1.75, TAU - 1.5), COAT.vessel));
    }
    for (const a of [1.75, 1.75 + TAU - 1.5]) {
      const d = compass(a, 1);
      const side = v3(d.z, 0, -d.x);
      strap(g, PLAIN.red, d.clone().multiplyScalar(r - 0.02).setY(knee), d.clone().multiplyScalar(r - 0.02).setY(top), 0.05, 0.012, side);
      strap(g, PLAIN.red, d.clone().multiplyScalar(neck).setY(outlet), d.clone().multiplyScalar(r - 0.02).setY(knee), 0.05, 0.012, side);
    }
  } else turn(g, COAT.vessel, [[neck, outlet], [r, knee], [r, top]], 0, 0, 0, { seg });
  turn(g, COAT.vessel, [[r + 0.05, top - 0.012], [r + 0.05, top + 0.012], [r, top + 0.014], [0, top + 0.03]], 0, 0, 0, { seg });
  // The underside of the lid keeps the sun out.
  if (o.open) turn(g, COAT.vessel, [[0, top + 0.02], [r - 0.01, top - 0.002]], 0, 0, 0, { seg });
  band(g, COAT.vessel, v3(0, knee + 0.03, 0), r, 0.1, 0.012, 0, TAU, seg);
  if (o.fine) boltRing(g, v3(0, top + 0.012, 0), UP, r + 0.028, 20, 0.011);
  for (let i = 0; i < 3; i++) {
    const a = Math.PI / 2 + (i * TAU) / 3;
    const p = compass(a, r + 0.15, 0);
    const n = node(g, p.x, 0, p.z, { ry: a });
    // Lug over the cell: two webs and a shelf.
    box(n, COAT.frame, 0.2, 0.016, 0.3, 0, beamTop + 0.13, 0, { r: 0 });
    for (const s of [1, -1]) gusset(n, COAT.frame, v3(s * 0.07, beamTop + 0.138, -0.15), UP, v3(0, 0, 1), 0.28, 0.012, 0);
    loadCell(n, v3(0.06, beamTop + 0.12, 0), 0, o.fine);
  }
  // Vibrator, and a breather sock on the lid.
  if (o.fine) {
    const t = 0.5;
    const p = compass(0.9, neck + (r - neck) * t + 0.03, outlet + (knee - outlet) * t);
    const n = node(g, p.x, p.y, p.z, { ry: 0.9 });
    box(n, COAT.steel, 0.24, 0.12, 0.02, 0, 0, 0, { rx: 0.6, r: 0.004 });
    cyl(n, COAT.motor, 0.065, 0.24, 0, -0.03, 0.09, { axis: "x", seg: 18 });
    turn(g, COAT.rubber, [[0.14, 0], [0.16, 0.06], [0.15, 0.4], [0.1, 0.46], [0, 0.47]], 0.25, top + 0.02, 0.55, { seg: 18 });
    band(g, COAT.steel, v3(0.25, top + 0.06, 0.55), 0.15, 0.02, 0.008, 0, TAU, 18);
  }
  turn(g, COAT.dark, [[neck, outlet - 0.02], [neck + 0.06, outlet - 0.02], [neck + 0.06, outlet], [neck + 0.01, outlet + 0.004]], 0, 0, 0, { seg: 24 });
  const valve = butterfly(still, live, moving, x, outlet - 0.02, 0, neck - 0.02, 0, o.fine);
  // Rubber sock, then the pipe that carries the cement down into the middle of the stone.
  turn(g, COAT.rubber, [[neck + 0.01, outlet - 0.42], [neck + 0.028, outlet - 0.36], [neck + 0.008, outlet - 0.3], [neck + 0.028, outlet - 0.24], [neck + 0.005, outlet - 0.15]], 0, 0, 0, { seg: 24 });
  turn(g, COAT.worn, [[0.13, 5.5], [0.135, 5.5], [0.145, outlet - 0.38]], 0, 0, 0, { seg: 24 });
  if (o.fine) {
    let k = 40;
    // The second and third would hang in the cut.
    for (let i = 0; i < 9; i++) if (!o.open || i < 1 || i > 2) stain(g, i % 3 ? "cement" : "rust", compass(i * 0.7, r, top - 0.01), compass(i * 0.7, 1), i % 3 ? 0.5 : 0.16, 0.5 + (i % 4) * 0.12, k++, r);
  }
  const wall = (y: number) => (y > knee ? r : neck + ((r - neck) * (y - outlet)) / (knee - outlet));
  const level = o.open ? powder(live, v3(x, 0, 0), wall, outlet, top - 0.12, "#a5a39b") : () => {};
  return { valve, level };
}

/** The dust collector: cartridges behind round doors, a hopper with a drum under it, an air tank with jet valves, a fan and stack. */
export function collector(still: THREE.Object3D, x: number, z: number, ry: number, fine: boolean) {
  const g = node(still, x, 0, z, { ry });
  const [w, d, y0, y1] = [2.05, 1.5, 3.05, 5.35];
  box(g, COAT.vessel, w, y1 - y0, d, 0, (y0 + y1) / 2, 0, { r: 0.012 });
  // Hopper.
  const [hy, hw] = [1.55, 0.16];
  const c = [[w / 2, d / 2], [-w / 2, d / 2], [-w / 2, -d / 2], [w / 2, -d / 2]] as const;
  const pos: number[] = [];
  for (let i = 0; i < 4; i++) {
    const [a, b] = [c[i]!, c[(i + 1) % 4]!];
    const low = (q: readonly [number, number]) => [Math.sign(q[0]) * hw, hy, Math.sign(q[1]) * hw];
    const [A, B, C, D] = [[a[0], y0, a[1]], [b[0], y0, b[1]], low(b), low(a)];
    pos.push(...A, ...C, ...B, ...A, ...D, ...C);
  }
  const hop = new THREE.BufferGeometry();
  hop.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  const outward = hop.clone();
  outward.computeVertexNormals();
  g.add(new THREE.Mesh(faceOut(outward, v3(0, y0, 0)), COAT.vessel));
  const post = tubing(0.127);
  for (const [px, pz] of c) {
    const [qx, qz] = [px - Math.sign(px) * 0.03, pz - Math.sign(pz) * 0.03];
    member(g, COAT.frame, post, v3(qx, 0.185, qz), v3(qx, y0 + 0.12, qz));
    basePlate(g, COAT.frame, qx, qz, 0.15);
  }
  const L = angle(0.064, 1, 1, 0.006);
  for (const s of [1, -1]) {
    member(g, COAT.frame, L, v3(-w / 2 + 0.05, 0.4, (s * d) / 2), v3(w / 2 - 0.05, y0 - 0.1, (s * d) / 2), v3(0, 0, s));
    if (s < 0) member(g, COAT.frame, L, v3(w / 2 - 0.05, 0.4, (s * d) / 2), v3(-w / 2 + 0.05, y0 - 0.1, (s * d) / 2), v3(0, 0, s));
    member(g, COAT.frame, L, v3((s * w) / 2, 0.4, -d / 2 + 0.05), v3((s * w) / 2, y0 - 0.1, d / 2 - 0.05), v3(s, 0, 0));
    member(g, COAT.frame, L, v3((s * w) / 2, 0.4, d / 2 - 0.05), v3((s * w) / 2, y0 - 0.1, -d / 2 + 0.05), v3(s, 0, 0));
  }
  // Rotary valve and a drum on a pallet.
  if (fine) {
    cyl(g, COAT.dark, 0.14, 0.3, 0, hy - 0.13, 0, { axis: "x", seg: 20 });
    box(g, COAT.dark, 0.34, 0.03, 0.34, 0, hy, 0, { r: 0.004 });
    motor(g, 0.2, hy - 0.13, 0, { ry: -Math.PI / 2, r: 0.07, len: 0.18 });
    turn(g, COAT.rubber, [[0.12, 1.02], [0.14, 1.1], [0.12, 1.2], [0.14, 1.28]], 0, 0, 0, { seg: 16 });
    turn(g, COAT.motor, [[0.27, 0.14], [0.285, 0.15], [0.28, 0.42], [0.292, 0.44], [0.28, 0.46], [0.28, 0.72], [0.292, 0.74], [0.28, 0.76], [0.285, 1.0], [0.27, 1.01], [0, 1.0]], 0, 0, 0, { seg: 28 });
    for (let i = 0; i < 5; i++) box(g, PALLET, 0.95, 0.02, 0.13, 0, 0.13, -0.42 + i * 0.21, { r: 0 });
    for (const px of [-0.42, 0, 0.42]) box(g, PALLET, 0.05, 0.1, 0.95, px, 0.07, 0, { r: 0 });
  }
  // Six cartridge doors on the front, in two rows, on a slope the way the cartridges hang.
  for (let i = 0; i < 6; i++) {
    const [px, py] = [-0.62 + (i % 3) * 0.62, y0 + 0.68 + Math.floor(i / 3) * 0.72];
    const n = node(g, px, py, d / 2, { rx: 0 });
    turn(n, COAT.vessel, [[0.27, 0], [0.27, 0.05], [0.285, 0.055], [0.285, 0.075], [0.25, 0.085], [0, 0.1]], 0, 0, 0, { axis: "z", seg: fine ? 28 : 8 });
    if (fine) {
      cyl(n, PLAIN.ink, 0.04, 0.03, 0, 0, 0.115, { axis: "z", seg: 8 });
      box(n, PLAIN.ink, 0.16, 0.022, 0.022, 0, 0, 0.12, { r: 0.006, rz: i * 0.7 });
    }
  }
  if (fine) {
    for (const y of [y0 + 0.3, y1 - 0.1]) for (const s of [1, -1]) box(g, COAT.vessel, 0.05, 0.05, d, (s * w) / 2, y, 0, { r: 0 });
    // Air tank and valves on the back.
    cyl(g, COAT.dark, 0.085, w * 0.9, 0, y1 - 0.42, -d / 2 - 0.16, { axis: "x", seg: 20 });
    for (let i = 0; i < 6; i++) {
      const px = -0.75 + i * 0.3;
      cyl(g, PLAIN.alu, 0.04, 0.06, px, y1 - 0.31, -d / 2 - 0.16, { seg: 14 });
      box(g, PLAIN.ink, 0.032, 0.05, 0.036, px, y1 - 0.26, -d / 2 - 0.16, { r: 0.004 });
      bar(g, COAT.galv, v3(px, y1 - 0.32, -d / 2 - 0.1), v3(px, y1 - 0.32, -d / 2 + 0.02), 0.02, 8);
    }
  }
  // Fan on the roof: scroll, motor, stack with a rain cap.
  const fx = 0.35;
  turn(g, COAT.motor, [[0, -0.17], [0.4, -0.17], [0.4, 0.17], [0, 0.17]], fx, y1 + 0.52, -0.1, { axis: "z", seg: fine ? 30 : 10 });
  box(g, COAT.motor, 0.34, 0.5, 0.33, fx + 0.24, y1 + 0.82, -0.1, { r: 0.004 });
  box(g, COAT.frame, 1.0, 0.1, 0.7, fx, y1 + 0.05, 0.02, { r: 0.006 });
  cyl(g, COAT.motor, 0.2, 0.2, fx, y1 + 0.52, 0.12, { axis: "z", seg: fine ? 22 : 8 });
  box(g, COAT.vessel, 0.44, 0.4, 0.2, fx, y1 + 0.2, -0.05, { r: 0.004 });
  if (fine) motor(g, fx, y1 + 0.52, -0.3, { r: 0.14, len: 0.36, ry: 0 });
  cyl(g, COAT.galv, 0.17, 0.95, fx + 0.24, y1 + 1.5, -0.1, { seg: fine ? 22 : 8 });
  if (fine) {
    turn(g, COAT.galv, [[0.3, 0], [0.29, 0.02], [0, 0.16]], fx + 0.24, y1 + 2.08, -0.1, { seg: 22 });
    for (let i = 0; i < 3; i++) {
      const q = compass((i * TAU) / 3, 0.18);
      strap(g, COAT.galv, v3(fx + 0.24 + q.x, y1 + 1.9, -0.1 + q.z), v3(fx + 0.24 + q.x, y1 + 2.1, -0.1 + q.z), 0.03, 0.004, q.clone().normalize());
    }
    for (let i = 0; i < 6; i++) stain(g, i % 2 ? "rust" : "cement", v3(-0.85 + i * 0.33, y1 - 0.02, d / 2 + 0.004), v3(0, 0, 1), i % 2 ? 0.16 : 0.4, 0.8 + (i % 3) * 0.4, i + 3);
    for (let i = 0; i < 5; i++) stain(g, i % 2 ? "cement" : "rust", v3(-w / 2 - 0.004, y1 - 0.02, -0.55 + i * 0.27), v3(-1, 0, 0), i % 2 ? 0.4 : 0.14, 0.9 + (i % 3) * 0.3, i + 11);
    for (let i = 0; i < 5; i++) stain(g, i % 2 ? "cement" : "rust", v3(w / 2 + 0.004, y1 - 0.02, -0.55 + i * 0.27), v3(1, 0, 0), i % 2 ? 0.4 : 0.14, 0.9 + (i % 3) * 0.3, i + 17);
  }
  /** Where the dirty duct comes in: the side of the box towards the lane. */
  g.updateMatrix();
  return v3(-w / 2, y0 + 0.5, -0.2).applyMatrix4(g.matrix);
}
const PALLET = new THREE.MeshStandardMaterial({ color: "#9a8465", roughness: 0.95 });

/** Turns every triangle to face away from `middle`. */
function faceOut(g: THREE.BufferGeometry, middle: V3) {
  const p = g.getAttribute("position") as THREE.BufferAttribute;
  const [a, b, c, n] = [v3(), v3(), v3(), v3()];
  for (let i = 0; i < p.count; i += 3) {
    a.fromBufferAttribute(p, i);
    b.fromBufferAttribute(p, i + 1);
    c.fromBufferAttribute(p, i + 2);
    n.crossVectors(b.clone().sub(a), c.clone().sub(a));
    if (n.dot(a.clone().add(b).add(c).divideScalar(3).sub(middle)) < 0) {
      p.setXYZ(i + 1, c.x, c.y, c.z);
      p.setXYZ(i + 2, b.x, b.y, b.z);
    }
  }
  g.computeVertexNormals();
  return g;
}
