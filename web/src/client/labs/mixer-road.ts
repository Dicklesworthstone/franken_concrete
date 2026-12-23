/**
 * The road the truck drives: it stays at the origin and the country goes by. Everything repeats after some hundred metres,
 * so the road never ends, and what is moved back to the front is a copy of what stood there. The truck keeps to the right
 * of two lanes and faces +z, so the middle of the road lies on its left.
 */
import * as THREE from "three";
import { bakeFree, bar, box, cyl, mats, paint, rng, v3 } from "../../models/kit";
import { land, road } from "../../models/scenery";
import { makeForest, prepareTrees, SPECIES, type Placement } from "../../models/trees";
import { Noise3 } from "../../models/maths";
import type { Surface } from "../../machines/mixer";
import { WOODS, woodland } from "./mixer-yard";
import { breathe, mix } from "./stage";

/** The land and what stands on it repeat after this many metres, and the road's own grain after that many. */
const LAP = 4000 / 7;
const GRAIN = 1000 / 9;
/** How far there is road, ahead and behind. */
const REACH = 700;
const MIDDLE = 1.8;
const POLES = LAP / 12;

export interface Drive {
  group: THREE.Group;
  /** Shows the place that lies `went` metres along the road. */
  at(went: number): void;
  surface(kind: Surface): void;
  /** Lays a bump with its middle at `went`, on the scale of `at`. */
  bump(went: number, length: number, height: number): void;
}

export async function makeDrive(light: boolean): Promise<Drive> {
  const group = new THREE.Group();
  const [country, lane] = [new THREE.Group(), new THREE.Group()];
  group.add(country, lane);

  /* ---------- Land ---------- */
  // Rolling ground that comes round again after a lap: noise read along a circle.
  const noise = new Noise3(19);
  const round = (z: number, r: number) => [Math.cos((z / LAP) * Math.PI * 2) * r, Math.sin((z / LAP) * Math.PI * 2) * r] as const;
  const field = (x: number, z: number) => {
    const [a, b] = round(z, 1.1);
    return noise.fbm(x / 150 + a, 3, b, 3);
  };
  const height = (x: number, z: number) => {
    const off = Math.abs(x - MIDDLE);
    // A shoulder, a shallow ditch, then fields that rise and fall.
    const ditch = off < 5 ? 0 : off < 8 ? -0.5 * (1 - Math.cos(((off - 5) / 3) * Math.PI * 2)) * 0.5 : 0;
    const far = Math.min(1, Math.max(0, (off - 14) / 130));
    return -0.06 + ditch + far * far * (12 + 26 * field(x, z));
  };
  const across: number[] = [];
  for (let d = 0; d < 1100; d += d < 9 ? 1 : d < 30 ? 3 : d < 120 ? 12 : 60) across.push(d);
  const xs = [...across.slice(1).reverse().map((d) => MIDDLE - d), ...across.map((d) => MIDDLE + d)];
  const long = Math.round(LAP / 12);
  const rows = Math.ceil((2 * REACH + LAP) / (LAP / long));
  const at: number[] = [];
  const [uv, color, index]: number[][] = [[], [], []];
  const tones = ["#56683a", "#7c8348", "#6d7a3f"].map((c) => new THREE.Color(c));
  const c = new THREE.Color();
  for (let i = 0; i <= rows; i++) {
    if (i % 16 === 0) await breathe();
    for (const x of xs) {
      const z = -REACH + (i * LAP) / long;
      at.push(x, height(x, z), z);
      uv!.push(x * 0.5, z * 0.5);
      const [a, b] = round(z, 3);
      c.copy(tones[0]!).lerp(tones[1]!, Math.min(1, Math.max(0, noise.noise(x / 60 + a, 9, b) + 0.4))).lerp(tones[2]!, Math.abs(x - MIDDLE) < 9 ? 0.5 : 0);
      color!.push(c.r, c.g, c.b);
    }
  }
  for (let i = 0; i < rows; i++) for (let j = 0; j + 1 < xs.length; j++) {
    const p = i * xs.length + j;
    index!.push(p, p + xs.length, p + 1, p + 1, p + xs.length, p + xs.length + 1);
  }
  const ground = land({ kind: "grass", radius: 1 });
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  g.setAttribute("uv", new THREE.Float32BufferAttribute(uv!, 2));
  g.setAttribute("color", new THREE.Float32BufferAttribute(color!, 3));
  g.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(at.length), 3));
  g.setIndex(index!);
  g.computeVertexNormals();
  ground.geometry.dispose();
  ground.geometry = g;
  (ground.material as THREE.MeshStandardMaterial).normalScale.setScalar(0.3);
  country.add(ground);
  await breathe();

  /* ---------- What stands along it ---------- */
  const r = rng(23);
  const laps = (z: number) => {
    const all: number[] = [];
    for (let k = -2; k < 4; k++) if (z + k * LAP > -REACH && z + k * LAP < REACH + LAP) all.push(z + k * LAP);
    return all;
  };
  const once: Placement[] = [];
  const kinds = light ? 30 : 120;
  while (once.length < kinds) {
    const side = r() < 0.5 ? -1 : 1;
    const off = 15 + r() ** 1.6 * 150;
    const [x, z] = [MIDDLE + side * off, r() * LAP];
    const [a, b] = round(z, 1.6);
    // Clumps, with fields between them. The side of the camera and of the low sun stays open.
    if (side < 0 ? off < 105 : off < 60 && noise.noise(3 + a, 1, b) < 0.02) continue;
    const species = WOODS[Math.floor(r() * WOODS.length)]!;
    once.push({ species, x, z, y: height(x, z), height: SPECIES[species].height * mix(0.6, 1.05, r()), yaw: r() * 6.28 });
  }
  const { far, close } = woodland(light);
  // Close to the road there is a near row in more detail, further off a wood.
  const [row, wood] = [once.filter((t) => Math.abs(t.x) < 45), once.filter((t) => Math.abs(t.x) >= 45)];
  const distant = light ? ({ ...far, lod: "speck" } as const) : far;
  if (light) await prepareTrees(WOODS, distant);
  for (const [list, options, reach] of [[row, close, light ? 200 : 330], [wood, distant, REACH + LAP]] as const) {
    const placed = list.flatMap((t) => laps(t.z).filter((z) => z < reach + LAP && z > -reach).map((z) => ({ ...t, z })));
    if (placed.length) country.add(makeForest(placed, options).group);
    await breathe();
  }

  // Power line: poles of 11 m with a crossarm and a transformer here and there, wires that hang between them.
  const poles = new THREE.Group();
  const timber = paint("#6f5b45", { rough: 0.95, coat: 0 });
  const wires: number[] = [];
  const px = MIDDLE + 9.8;
  for (let i = 0; i * POLES < 2 * REACH + LAP; i++) {
    const z = -REACH + i * POLES;
    const y = height(px, z);
    cyl(poles, timber, 0.15, 10.6, px, y + 5.3, z, { seg: light ? 6 : 10 });
    box(poles, timber, 2.4, 0.11, 0.09, px, y + 10, z, { r: 0 });
    if (Math.round((z + REACH) / POLES) % 4 === 1) cyl(poles, mats.steel(), 0.24, 0.9, px + 0.42, y + 8.5, z, { seg: 14 });
    for (const [dx, up] of [[-1.1, 10.12], [0, 10.7], [1.1, 10.12], [0, 7.4]] as const) {
      cyl(poles, mats.steel(), 0.035, 0.14, px + dx, y + up, z, { seg: 6 });
      const next = height(px, z + POLES);
      for (let k = 0; k < 8; k++) for (const u of [k / 8, (k + 1) / 8]) wires.push(px + dx, mix(y, next, u) + up + 0.08 - 3.2 * u * (1 - u), z + u * POLES);
    }
  }
  await breathe();
  country.add(bakeFree(poles, { mudTop: 0.6, mudBottom: 0, mud: 0.3, dust: 0.3 }));
  const line = new THREE.LineSegments(new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(wires, 3)), new THREE.LineBasicMaterial({ color: "#23211f" }));
  country.add(line);
  // Fence of the field on the left: posts and three strands.
  await breathe();
  const fence = new THREE.Group();
  const fx = MIDDLE + 12.5;
  const step = LAP / 160;
  for (let z = -240; z < 260 + LAP; z += step) bar(fence, timber, v3(fx, height(fx, z) - 0.1, z), v3(fx, height(fx, z) + 1.25, z), 0.055, 5);
  const strands: number[] = [];
  for (let z = -240; z < 260 + LAP; z += step) for (const y of [0.45, 0.8, 1.15]) strands.push(fx, height(fx, z) + y, z, fx, height(fx, z + step) + y, z + step);
  await breathe();
  country.add(bakeFree(fence, { mudTop: 0.6, mudBottom: 0, mud: 0.5, dust: 0.3 }));
  country.add(new THREE.LineSegments(new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(strands, 3)), new THREE.LineBasicMaterial({ color: "#77736c" })));
  await breathe();

  /* ---------- Road ---------- */
  const straight: [number, number][] = [[MIDDLE, -REACH], [MIDDLE, REACH + GRAIN]];
  const paved = road(straight, { lanes: 2, width: 9, lift: 0 });
  lane.add(paved);
  await breathe();
  const dirt = road(straight, { lanes: 2, width: 9, lift: 0, marks: false });
  const loose = land({ kind: "gravel", radius: 1 });
  (loose.material as THREE.MeshStandardMaterial).normalScale.setScalar(1.1);
  dirt.traverse((o) => {
    if (o instanceof THREE.Mesh) o.material = loose.material;
  });
  dirt.visible = false;
  lane.add(dirt);
  await breathe();

  /* ---------- Bumps ---------- */
  const patch = new THREE.MeshStandardMaterial({ color: "#2f2f30", roughness: 0.85 });
  const white = new THREE.MeshStandardMaterial({ color: "#e6e2d6", roughness: 0.6 });
  const humps = Array.from({ length: 3 }, () => {
    const h = new THREE.Group();
    h.visible = false;
    group.add(h);
    return { h, at: 0 };
  });
  let turn = 0;
  const hump = (length: number, high: number) => {
    const [n, w] = [28, 3.5];
    const up = (z: number) => (high / 2) * (1 + Math.cos((2 * Math.PI * z) / length));
    const strip = (x0: number, x1: number, z0: number, z1: number, lift: number, skew: number) => {
      const p: number[] = [];
      const ix: number[] = [];
      for (let i = 0; i <= n; i++) for (const [x, k] of [[x0, 0], [x1, 1]] as const) {
        const z = z0 + ((z1 - z0) * i) / n + skew * k;
        p.push(x, (Math.abs(z) < length / 2 ? up(z) : 0) + lift, z);
      }
      for (let i = 0; i < n; i++) ix.push(2 * i, 2 * i + 2, 2 * i + 1, 2 * i + 1, 2 * i + 2, 2 * i + 3);
      const s = new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(p, 3)).setIndex(ix);
      s.computeVertexNormals();
      return s;
    };
    const list = [new THREE.Mesh(strip(-w / 2, w / 2, -length / 2, length / 2, 0.004, 0), patch)];
    // White arrows up the slope that the truck meets first, as on a street's speed hump.
    for (const x of [-1, 1]) for (const s of [-1, 1]) list.push(new THREE.Mesh(strip(Math.min(x, x + s * 0.55), Math.max(x, x + s * 0.55), -length / 2 + 0.15, -length / 2 + 0.55, 0.009, s * 0.7), white));
    for (const m of list) m.receiveShadow = true;
    return list;
  };

  return {
    group,
    at(went) {
      country.position.z = -(went % LAP);
      lane.position.z = -(went % GRAIN);
      for (const b of humps) {
        b.h.position.z = b.at - went;
        if (b.h.position.z < -REACH) b.h.visible = false;
      }
    },
    surface(kind) {
      paved.visible = kind !== "gravel";
      dirt.visible = kind === "gravel";
    },
    bump(went, length, high) {
      const b = humps[turn++ % humps.length]!;
      for (const m of [...b.h.children] as THREE.Mesh[]) {
        m.geometry.dispose();
        m.removeFromParent();
      }
      b.h.add(...hump(length, high));
      b.at = went;
      b.h.visible = true;
    },
  };
}
