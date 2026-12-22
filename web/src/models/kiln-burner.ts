/**
 * The burner: a multi-channel pipe in a castable jacket, on a trolley that runs back along rails to draw it out of the kiln.
 * From the outside in: axial air jets, coal, swirl air, and a middle plate with the oil and gas lances. The primary-air fan
 * rides on the trolley. x = 0 is the tip and the burner lies towards +x. Kiln frame.
 */
import * as THREE from "three";
import { mats, node, v3 } from "./kit";
import { hot, type Heat } from "./kiln-heat";
import { KILN } from "./kiln-dims";
import { RAIL_Y } from "./kiln-support";
import { TAU, add, bar, bolt, box, cyl, forged, frame, hbeam, hoop, machine, motor, railing, revolve, settle, spoke, turn, volute } from "./kiln-parts";

const B = KILN.burner;
/** Length of the castable jacket. */
const JACKET = 7.9;
const [FRONT, REAR] = [8.55, 12.3];
/** The coal pipe's flange, in the trolley's frame, and the fixed pipe it is hosed to, in the kiln's. */
const COAL_IN = v3(9.55, 1.25, 0.62);
const COAL_FROM = v3(B.tip + 12.6, 2.6, 2.1);

export interface Burner {
  group: THREE.Group;
  /** Rails, stops and the fixed coal pipe, not yet settled. */
  still: THREE.Group;
  /** The coal hose between the two, redrawn as the burner moves. */
  hose: THREE.Mesh;
  /** Draws the burner back by this many metres. */
  draw(back: number): void;
}
export function makeBurner(heat: Heat, o: { open: boolean; light: boolean }): Burner {
  const g = new THREE.Group();
  const seg = o.light ? 14 : 44;
  /** Share of the sky's light that reaches the tip. */
  const inside = o.open ? "0.34" : "0.04";
  const jacket = hot(new THREE.MeshStandardMaterial({ roughness: 0.92 }), heat, {
    key: `jacket${o.open ? " open" : ""}`,
    still: true,
    body: `
float n1 = texture2D(uNoise, vec2(vL.x * 0.4, vL.y + vL.z)).r, n2 = texture2D(uNoise, vec2(vL.x * 1.9, vL.y * 2.1 - vL.z * 1.7)).b;
float hotEnd = 1.0 - smoothstep(0.2, 3.2, vL.x);
diffuseColor.rgb = mix(vec3(0.5, 0.45, 0.37), vec3(0.2, 0.15, 0.11), clamp(hotEnd * 0.7 + (n1 - 0.5) * 0.9, 0.0, 1.0)) * (0.8 + 0.35 * n2);
float cell = fract(vL.x / 1.2); high = -0.006 * (1.0 - smoothstep(0.004, 0.012, min(cell, 1.0 - cell) * 1.2)) * step(0.5, vL.x) + 0.0025 * n2;
warm = mix(260.0, 880.0, hotEnd * hotEnd) + 60.0 * (n1 - 0.5); rough = 0.93; metal = 0.0;
// The jacket is drawn from its own tip; the root of the flame tells where that stands in the kiln.
shade = mix(${inside}, 1.0, smoothstep(${(KILN.length - 0.5).toFixed(1)}, ${(KILN.length + 0.9).toFixed(1)}, vL.x + uFlame.x));`,
  });
  // Jacket with its rounded nose; beyond it the bare outer pipe.
  add(g, jacket, revolve([[0.35, -0.005], [B.r - 0.05, 0.0], [B.r - 0.012, 0.018], [B.r, 0.06], ...(o.light ? [] : Array.from({ length: 12 }, (_, i): [number, number] => [B.r, 0.06 + ((JACKET - 0.1) * (i + 1)) / 13])), [B.r, JACKET], [B.steelR, JACKET + 0.02]], seg)).userData.wear = { dust: 0.2 };

  const tip = hot(new THREE.MeshStandardMaterial({ roughness: 0.5, metalness: 0.7 }), heat, {
    key: `burner tip${o.open ? " open" : ""}`,
    still: true,
    body: `diffuseColor.rgb = vec3(0.16, 0.13, 0.11); warm = 800.0; rough = 0.55; metal = 0.6; shade = ${inside};`,
  });
  const dark = mats.black();
  if (!o.light) {
    // Rings between the channels, seen end on.
    for (const [r0, r1, x] of [[0.335, 0.352, -0.03], [0.262, 0.285, -0.02], [0.205, 0.218, -0.012], [0.15, 0.163, -0.012]] as const) add(g, tip, revolve([[r0, 0.4], [r0, x], [r1, x], [r1, 0.4]].map(([r, x1]) => [r!, x1!] as [number, number]).reverse(), 44));
    add(g, tip, revolve([[0.335, 0.03], [0.285, 0.03]].reverse() as [number, number][], 44));
    for (let i = 0; i < 24; i++) {
      const s = spoke(g, (i * TAU) / 24, 0.005, 0.31);
      cyl(s, tip, 0.019, 0.07, 0, 0, 0, { axis: "x", seg: 10, open: true });
      cyl(s, dark, 0.0135, 0.004, -0.034, 0, 0, { axis: "x", seg: 10 });
    }
    // Swirl vanes in the next channel but one.
    for (let i = 0; i < 20; i++) {
      const s = spoke(g, (i * TAU) / 20, 0.05, 0.184);
      box(s, tip, 0.12, 0.042, 0.006, 0, 0, 0, { r: 0, ry: 0.6 });
    }
    add(g, tip, revolve([[0.15, 0.02], [0, 0.02]].reverse() as [number, number][], 32));
    for (const [y, z, r] of [[0.055, 0.03, 0.028], [-0.02, -0.06, 0.034], [-0.05, 0.05, 0.02], [0.02, -0.0, 0.016]] as const) {
      hoop(node(g, 0, y, z), tip, r * 0.7, r, -0.03, 0.05, 14);
      cyl(g, dark, r * 0.7, 0.004, 0.012, y, z, { axis: "x", seg: 12 });
    }
  }

  // Channels stepping down towards the back, each with its flange.
  const steps: [number, number, number][] = [[B.steelR, JACKET, 9.0], [0.285, 9.0, 10.15], [0.215, 10.15, 11.0], [0.16, 11.0, 11.6]];
  for (const [r, a, b] of steps) {
    turn(g, machine, [[r, a], [r, b - 0.05], [r + 0.07, b - 0.05], [r + 0.07, b], [r * 0.6, b]], 0, 0, 0, { axis: "x", seg });
    if (o.light) continue;
    hoop(g, machine, r, r + 0.07, b, b + 0.035, 36);
    for (let i = 0; i < 12; i++) bolt(spoke(g, (i * TAU) / 12, b + 0.035, r + 0.042), 0, 0, 0, "x", 0.014);
  }
  // Coal enters from above through a long bend lined against wear.
  const pipe = (points: THREE.Vector3[], r: number, mat: THREE.Material) => add(g, mat, new THREE.TubeGeometry(new THREE.CatmullRomCurve3(points, false, "centripetal"), o.light ? 6 : 26, r, o.light ? 7 : 18));
  pipe([COAL_IN, v3(9.6, 0.85, 0.5), v3(9.45, 0.45, 0.3), v3(9.1, 0.18, 0.12)], 0.105, machine);
  // Two air mains from the fan, each with a butterfly valve.
  pipe([v3(11.2, -0.55, -0.35), v3(10.4, -0.5, -0.62), v3(8.75, -0.42, -0.66), v3(8.45, -0.2, -0.42), v3(8.4, 0, -0.1)], 0.14, machine);
  pipe([v3(11.0, -0.45, -0.35), v3(10.9, -0.2, -0.55), v3(10.65, -0.05, -0.42), v3(10.55, 0, -0.1)], 0.09, machine);
  // Oil and gas lances out of the back, with their hoses.
  for (const [y, z] of [[0.055, 0.03], [-0.02, -0.06], [-0.05, 0.05]] as const) {
    cyl(g, forged, 0.022, 1.5, 12.3, y, z, { axis: "x", seg: 10 });
    if (!o.light) {
      box(g, mats.red(), 0.08, 0.09, 0.06, 12.75, y + 0.05, z, { r: 0.01 });
      pipe([v3(13.05, y, z), v3(13.3, y - 0.1, z * 3), v3(13.2, -0.7, z * 6), v3(12.6, -1.25, 0.5 + z)], 0.018, mats.hose());
    }
  }

  /* ---------- Trolley ---------- */
  const railZ = 0.75;
  const deckY = RAIL_Y + 0.42;
  for (const s of [-1, 1]) {
    hbeam(g, frame, v3(FRONT - 0.7, deckY, s * 0.55), v3(REAR + 0.6, deckY, s * 0.55), 0.24, 0.14);
    for (const x of [FRONT - 0.3, REAR + 0.2]) {
      turn(g, forged, [[0.05, -0.05], [0.2, -0.05], [0.2, -0.03], [0.17, -0.025], [0.17, 0.05], [0.05, 0.05]], x, RAIL_Y + 0.17, s * railZ, { axis: "z", seg: o.light ? 10 : 24, ry: s > 0 ? 0 : Math.PI });
      cyl(g, forged, 0.045, 0.4, x, RAIL_Y + 0.17, s * (railZ - 0.12), { axis: "z", seg: 10 });
      if (!o.light) box(g, frame, 0.24, 0.24, 0.1, x, RAIL_Y + 0.24, s * (railZ - 0.18), { r: 0.01 });
    }
  }
  for (const x of [FRONT - 0.6, FRONT + 0.25, REAR - 1.3, REAR + 0.5]) hbeam(g, frame, v3(x, deckY, -0.55), v3(x, deckY, 0.55), 0.2, 0.12);
  // Two saddles on screw jacks, which aim the burner.
  for (const [x, r] of [[FRONT, B.steelR], [REAR - 0.95, 0.165]] as const) {
    box(g, frame, 0.22, 0.05, 1.2, x, deckY + 0.14, 0, { r: 0.006 });
    for (const s of [-1, 1]) {
      const h = -r * 0.6 - (deckY + 0.16);
      cyl(g, frame, 0.075, h * 0.55, x, deckY + 0.16 + h * 0.275, s * 0.42, { seg: 14 });
      cyl(g, forged, 0.036, h * 0.7, x, deckY + 0.16 + h * 0.65, s * 0.42, { seg: 12 });
      if (o.light) continue;
      const wheel = add(g, railing, new THREE.TorusGeometry(0.12, 0.012, 6, 22).rotateX(Math.PI / 2));
      wheel.position.set(x, deckY + 0.16 + h * 0.62, s * 0.42);
      for (let k = 0; k < 3; k++) bar(g, railing, v3(x, deckY + 0.16 + h * 0.62, s * 0.42), v3(x + 0.12 * Math.cos((k * TAU) / 3), deckY + 0.16 + h * 0.62, s * 0.42 + 0.12 * Math.sin((k * TAU) / 3)), 0.008, 4);
    }
    box(g, frame, 0.18, 0.09, 1.02, x, -r - 0.05, 0, { r: 0.01 });
    add(g, frame, revolve([[r + 0.004, x - 0.09], [r + 0.03, x - 0.09], [r + 0.03, x + 0.09], [r + 0.004, x + 0.09], [r + 0.004, x - 0.09]], 40, 100 * (Math.PI / 180), 160 * (Math.PI / 180)));
  }
  // Primary-air fan at the back.
  const fan = node(g, 11.75, deckY + 0.6, -0.55, { ry: Math.PI });
  volute(fan, machine, 0, 0, 0, 0.34, 0.24, -Math.PI / 2, o.light ? 12 : 26);
  motor(g, machine, REAR + 0.32, deckY + 0.6, -0.55, 0.75, 0.2, -1, o.light ? 0 : 18);
  box(g, frame, 1.5, 0.06, 0.62, 12.15, deckY + 0.34, -0.55, { r: 0.008 });
  for (const x of [11.5, 12.8]) box(g, frame, 0.06, 0.2, 0.5, x, deckY + 0.22, -0.55, { r: 0.004 });
  if (!o.light) {
    // Pressure gauges on a small panel.
    box(g, frame, 0.03, 0.32, 0.55, 10.9, 0.62, 0.45, { r: 0.006 });
    bar(g, frame, v3(10.9, 0.3, 0.45), v3(10.9, -0.95, 0.5), 0.02, 6);
    for (const z of [0.3, 0.45, 0.6]) {
      cyl(g, mats.galv(), 0.055, 0.03, 10.93, 0.65, z, { axis: "x", seg: 20 });
      cyl(g, mats.white(), 0.048, 0.003, 10.947, 0.65, z, { axis: "x", seg: 20 });
      box(g, mats.black(), 0.002, 0.036, 0.004, 10.95, 0.662, z, { r: 0, rx: z * 4 });
    }
  }
  const group = new THREE.Group();
  group.add(settle(g, { mud: 0, dust: 0.4 }));

  /* ---------- What stays on the floor ---------- */
  const f = new THREE.Group();
  const [a, b] = [B.tip + FRONT - 1.0, B.tip + REAR + 9.5];
  for (const s of [-1, 1]) {
    box(f, forged, b - a, 0.075, 0.05, (a + b) / 2, RAIL_Y - 0.0375, s * 0.75, { r: 0.006 });
    box(f, forged, b - a, 0.02, 0.12, (a + b) / 2, RAIL_Y - 0.085, s * 0.75, { r: 0 });
    for (const x of [a, b]) box(f, railing, 0.12, 0.3, 0.12, x, RAIL_Y + 0.12, s * 0.75, { r: 0.01 });
  }
  bar(f, machine, COAL_FROM, COAL_FROM.clone().add(v3(4.5, 0, 0)), 0.105, o.light ? 8 : 18);
  bar(f, machine, COAL_FROM.clone().add(v3(4.5, 0.1, 0)), COAL_FROM.clone().add(v3(4.5, -4.3, 0)), 0.105, o.light ? 8 : 18);
  const hose = new THREE.Mesh(new THREE.BufferGeometry(), mats.hose());
  hose.castShadow = true;

  let drawn = NaN;
  return {
    group,
    still: f,
    hose,
    draw(back) {
      group.position.x = B.tip + back;
      if (back === drawn) return;
      drawn = back;
      const end = COAL_IN.clone().add(v3(B.tip + back, 0, 0));
      const gap = COAL_FROM.x - end.x;
      const sag = Math.max(0.2, 2.4 - Math.abs(gap) * 0.7);
      const curve = new THREE.CatmullRomCurve3([end, end.clone().add(v3(0.02, 0.35, 0.05)), end.clone().lerp(COAL_FROM, 0.5).add(v3(0, sag * 0.6, 0.2)), COAL_FROM.clone().add(v3(-0.45, 0, 0)), COAL_FROM], false, "centripetal");
      hose.geometry.dispose();
      hose.geometry = new THREE.TubeGeometry(curve, o.light ? 12 : 60, 0.115, o.light ? 7 : 16);
    },
  };
}
