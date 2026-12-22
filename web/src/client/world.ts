/**
 * The plant, three jobs and four mixer trucks before sunrise, under work lamps. The page's opening scene and the
 * rendered pictures share it. Nothing here is choreographed: every truck stands where the engine's own event times put
 * it, so a load the engine holds never leaves the yard.
 */
import * as THREE from "three";
import { RoundedBoxGeometry } from "three/examples/jsm/geometries/RoundedBoxGeometry.js";
import { mergeGeometries } from "three/examples/jsm/utils/BufferGeometryUtils.js";
import { loads, OUTAGE_AT, type Site, type Trip } from "../scenarios/day";
import { place, toPad, toSite, type P } from "./yard";

export const INK = 0x07080a;
export const PAINT = 0xffd21f;
export const HOLD = 0xff4a2e;
export const V = (x: number, y: number, z: number) => new THREE.Vector3(x, y, z);
const clamp = (v: number, lo = 0, hi = 1) => Math.min(hi, Math.max(lo, v));

/* ---------- Materials ---------- */
export type Mat = "concrete" | "pale" | "white" | "road" | "dark" | "paint" | "steel" | "lamp" | "window" | "red" | "rubber";
export function materials(): Record<Mat, THREE.MeshStandardMaterial> {
  const m = (color: number, roughness: number, more: THREE.MeshStandardMaterialParameters = {}) => new THREE.MeshStandardMaterial({ color, roughness, metalness: 0, ...more });
  const glow = (color: number, emissiveIntensity: number) => m(0x000000, 1, { emissive: color, emissiveIntensity });
  return {
    concrete: m(0x8f9296, 0.9),
    pale: m(0xb4b8bc, 0.82),
    white: m(0xe6e9ec, 0.42),
    road: m(0x24272c, 0.62),
    dark: m(0x121417, 0.6),
    rubber: m(0x0b0c0e, 0.85),
    paint: m(PAINT, 0.45, { emissive: PAINT, emissiveIntensity: 0.12 }),
    steel: m(0x8e979f, 0.42, { metalness: 0.35 }),
    lamp: glow(0xfff0c8, 3.2),
    window: glow(0xffb84d, 1.5),
    red: glow(0xff2a1a, 2.4),
  };
}

/** Collects parts by material and merges each into one mesh. */
export class Kit {
  readonly parts = new Map<Mat, THREE.BufferGeometry[]>();
  constructor(readonly mats: Record<Mat, THREE.Material>) {}
  add(mat: Mat, g: THREE.BufferGeometry, x = 0, y = 0, z = 0, rx = 0, ry = 0, rz = 0) {
    const plain = g.index ? g.toNonIndexed() : g;
    for (const name of Object.keys(plain.attributes)) if (!["position", "normal", "uv"].includes(name)) plain.deleteAttribute(name);
    plain.applyMatrix4(new THREE.Matrix4().compose(V(x, y, z), new THREE.Quaternion().setFromEuler(new THREE.Euler(rx, ry, rz)), V(1, 1, 1)));
    this.parts.set(mat, [...(this.parts.get(mat) ?? []), plain]);
    return this;
  }
  box(mat: Mat, w: number, h: number, d: number, x: number, y: number, z: number, r = 0.08, ry = 0, rz = 0) {
    return this.add(mat, r ? new RoundedBoxGeometry(w, h, d, 2, Math.min(r, w / 2.1, h / 2.1, d / 2.1)) : new THREE.BoxGeometry(w, h, d), x, y, z, 0, ry, rz);
  }
  tube(mat: Mat, a: THREE.Vector3, b: THREE.Vector3, r: number, sides = 10) {
    const q = new THREE.Quaternion().setFromUnitVectors(V(0, 1, 0), b.clone().sub(a).normalize());
    const e = new THREE.Euler().setFromQuaternion(q);
    const m = a.clone().add(b).multiplyScalar(0.5);
    return this.add(mat, new THREE.CylinderGeometry(r, r, a.distanceTo(b), sides), m.x, m.y, m.z, e.x, e.y, e.z);
  }
  mesh(shadow = true) {
    const group = new THREE.Group();
    for (const [mat, list] of this.parts) {
      const mesh = new THREE.Mesh(mergeGeometries(list), this.mats[mat]);
      mesh.castShadow = shadow && !["road", "lamp", "window", "red"].includes(mat);
      mesh.receiveShadow = !["lamp", "window", "red"].includes(mat);
      group.add(mesh);
    }
    return group;
  }
}

/* ---------- Light ---------- */
const paintOn = (w: number, h: number, draw: (g: CanvasRenderingContext2D) => void) => {
  const c = document.createElement("canvas");
  c.width = w;
  c.height = h;
  draw(c.getContext("2d")!);
  const t = new THREE.CanvasTexture(c);
  t.colorSpace = THREE.SRGBColorSpace;
  return t;
};
let spark: THREE.Texture | undefined;
/** A soft halo that always faces the camera. */
export function halo(color: number, size: number, opacity = 1) {
  spark ??= paintOn(128, 128, (g) => {
    const r = g.createRadialGradient(64, 64, 0, 64, 64, 64);
    r.addColorStop(0, "rgba(255,255,255,1)");
    r.addColorStop(0.12, "rgba(255,255,255,.55)");
    r.addColorStop(0.4, "rgba(255,255,255,.12)");
    r.addColorStop(1, "rgba(255,255,255,0)");
    g.fillStyle = r;
    g.fillRect(0, 0, 128, 128);
  });
  const s = new THREE.Sprite(new THREE.SpriteMaterial({ map: spark, color, opacity, transparent: true, blending: THREE.AdditiveBlending, depthWrite: false, fog: false }));
  s.scale.setScalar(size);
  return s;
}
/** Light lying on the ground: a pool under a lamp or the throw of a pair of headlights. */
function pool(color: number, w: number, d: number, opacity: number, beam = false) {
  const map = paintOn(128, 128, (g) => {
    const r = beam ? g.createRadialGradient(0, 64, 2, 20, 64, 108) : g.createRadialGradient(64, 64, 0, 64, 64, 64);
    r.addColorStop(0, "rgba(255,255,255,.95)");
    r.addColorStop(0.35, "rgba(255,255,255,.38)");
    r.addColorStop(1, "rgba(255,255,255,0)");
    g.fillStyle = r;
    if (beam) {
      g.beginPath();
      g.moveTo(0, 52);
      g.lineTo(128, 0);
      g.lineTo(128, 128);
      g.lineTo(0, 76);
      g.filter = "blur(5px)";
      g.fill();
    } else g.fillRect(0, 0, 128, 128);
  });
  const m = new THREE.Mesh(new THREE.PlaneGeometry(w, d), new THREE.MeshBasicMaterial({ map, color, opacity, transparent: true, blending: THREE.AdditiveBlending, depthWrite: false }));
  m.rotation.x = -Math.PI / 2;
  return m;
}

/** Tarmac and hardstand: speckle, tyre marks, saw-cut joints and a few wet patches. */
function yardTexture() {
  const t = paintOn(2048, 2048, (g) => {
    g.fillStyle = "#1b1e22";
    g.fillRect(0, 0, 2048, 2048);
    let seed = 7;
    const rand = () => ((seed = (seed * 16807) % 2147483647) - 1) / 2147483646;
    for (let i = 0; i < 420; i++) {
      const [x, y, r] = [rand() * 2048, rand() * 2048, 40 + rand() * 190];
      const c = g.createRadialGradient(x, y, 0, x, y, r);
      const tone = rand() > 0.5 ? "120,132,150" : "0,0,0";
      c.addColorStop(0, `rgba(${tone},.10)`);
      c.addColorStop(1, `rgba(${tone},0)`);
      g.fillStyle = c;
      g.fillRect(x - r, y - r, r * 2, r * 2);
    }
    for (let i = 0; i < 26000; i++) {
      g.fillStyle = rand() > 0.5 ? `rgba(200,208,220,${rand() * 0.09})` : `rgba(0,0,0,${rand() * 0.22})`;
      g.fillRect(rand() * 2048, rand() * 2048, 1 + rand() * 2, 1 + rand() * 2);
    }
    g.strokeStyle = "rgba(0,0,0,.42)";
    g.lineWidth = 2.5;
    for (let k = 0; k <= 2048; k += 128) {
      g.strokeRect(k, -4, 0, 2056);
      g.strokeRect(-4, k, 2056, 0);
    }
  });
  t.anisotropy = 8;
  return t;
}

/** A flat ribbon along part of a route. `u` runs in metres, for dashes. */
function ribbon(curve: THREE.CatmullRomCurve3, from: number, to: number, width: number, y: number) {
  const steps = 140;
  const long = curve.getLength();
  const [position, normal, uv]: [number[], number[], number[]] = [[], [], []];
  const edge = (i: number) => {
    const u = from + ((to - from) * i) / steps;
    const p = curve.getPointAt(u);
    const t = curve.getTangentAt(u);
    const side = V(-t.z, 0, t.x).multiplyScalar(width / 2);
    return [p.clone().add(side), p.clone().sub(side), u * long] as const;
  };
  for (let i = 0; i < steps; i++) {
    const [a, b, s] = edge(i);
    const [c, d, e] = edge(i + 1);
    for (const [q, at, across] of [[a, s, 0], [c, e, 0], [b, s, 1], [c, e, 0], [d, e, 1], [b, s, 1]] as const) {
      position.push(q.x, y, q.z);
      normal.push(0, 1, 0);
      uv.push(at, across);
    }
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(position, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(normal, 3));
  g.setAttribute("uv", new THREE.Float32BufferAttribute(uv, 2));
  return g;
}

/* ---------- A mixer truck ---------- */
export interface Mixer {
  group: THREE.Group;
  /** Turns the drum to an angle and colours it for what is inside. */
  drum(angle: number, state: "live" | "held" | "empty"): void;
  lights: THREE.Object3D[];
}
export function mixers(mats: Record<Mat, THREE.MeshStandardMaterial>) {
  const b = new Kit(mats);
  // Frame, fenders and the hi-vis stripe along the side.
  b.box("dark", 9.4, 0.34, 1.1, -0.35, 1.2, 0, 0.04).box("steel", 0.24, 0.3, 2.3, 4.95, 0.86, 0, 0.05);
  for (const z of [-1.06, 1.06]) {
    b.box("paint", 5, 0.12, 0.08, -1.7, 1.42, z, 0).box("dark", 3.9, 0.1, 0.62, -2.15, 1.38, z, 0.03).box("dark", 1.5, 0.12, 0.62, 3.5, 1.36, z, 0.04);
    b.box("steel", 1.05, 0.6, 0.5, 1.35, 1.0, z, 0.12);
  }
  // Cab.
  b.box("white", 2.05, 1.5, 2.42, 3.75, 2.0, 0, 0.18).box("white", 1.72, 1.15, 2.3, 3.58, 3.02, 0, 0.26).box("dark", 0.1, 0.86, 1.98, 4.44, 3.04, 0, 0.03, 0, 0.14);
  b.box("dark", 0.95, 0.72, 2.36, 3.62, 3.08, 0, 0.04).box("dark", 0.08, 0.62, 1.5, 4.8, 1.86, 0, 0).box("paint", 2.08, 0.16, 2.46, 3.75, 1.62, 0, 0.02).box("steel", 0.5, 0.08, 2.1, 4.45, 3.62, 0, 0.02);
  for (const z of [-1.4, 1.4]) b.box("dark", 0.12, 0.62, 0.22, 4.2, 2.95, z, 0.04);
  for (const z of [-0.86, 0.86]) b.box("lamp", 0.08, 0.2, 0.36, 4.86, 1.42, z, 0.03);
  for (const z of [-0.8, 0, 0.8]) b.box("lamp", 0.1, 0.07, 0.16, 3.7, 3.64, z, 0);
  // Stack, water tank, ladder, pedestals, hopper and chute.
  b.tube("steel", V(2.5, 1.5, -1), V(2.5, 4.1, -1), 0.1, 10).add("steel", new THREE.CylinderGeometry(0.46, 0.46, 1.9, 20), 2.28, 2.05, 0.1, Math.PI / 2);
  b.box("concrete", 0.42, 2.0, 1.5, 1.72, 2.2, 0, 0.08).box("steel", 0.3, 2.8, 0.24, -3.75, 2.6, 0.78, 0.03).box("steel", 0.3, 2.8, 0.24, -3.75, 2.6, -0.78, 0.03).box("steel", 0.26, 0.24, 1.8, -3.75, 3.9, 0, 0.03);
  b.add("white", new THREE.CylinderGeometry(0.98, 0.42, 1.05, 20, 1, true), -4.35, 4.85, 0).box("steel", 2.5, 0.12, 0.62, -5.15, 2.75, 0, 0.03, 0, 0.66).box("steel", 0.9, 0.1, 0.66, -4.62, 3.72, 0, 0.03, 0, 1.1);
  for (const z of [0.98, 1.28]) b.tube("steel", V(-4.15, 1.4, z), V(-4.15, 4.6, z), 0.035, 6);
  for (let i = 0; i < 7; i++) b.tube("steel", V(-4.15, 1.7 + i * 0.44, 0.98), V(-4.15, 1.7 + i * 0.44, 1.28), 0.03, 5);
  for (const z of [-0.92, 0.92]) b.box("red", 0.06, 0.16, 0.3, -5.08, 1.24, z, 0);
  for (const x of [3.5, -0.75, -2.1, -3.45])
    for (const z of [-1.06, 1.06]) {
      b.add("rubber", new THREE.CylinderGeometry(0.62, 0.62, 0.5, 26), x, 0.62, z, Math.PI / 2);
      b.add("steel", new THREE.CylinderGeometry(0.33, 0.28, 0.54, 16), x, 0.62, z, Math.PI / 2);
    }
  const stripes = paintOn(256, 256, (g) => {
    g.fillStyle = "#fff";
    g.fillRect(0, 0, 256, 256);
    g.strokeStyle = "rgba(20,20,22,.78)";
    g.lineWidth = 26;
    for (const x of [-256, 0, 256]) {
      g.beginPath();
      g.moveTo(x, 256);
      g.lineTo(x + 256, 0);
      g.stroke();
    }
  });
  stripes.wrapS = stripes.wrapT = THREE.RepeatWrapping;
  stripes.repeat.set(1, 2);
  const outline = [new THREE.Vector2(0, 0), ...new THREE.SplineCurve([[0.75, 0], [1.18, 0.5], [1.5, 1.35], [1.58, 2.1], [1.52, 2.9], [1.2, 4.1], [0.8, 5.2], [0.76, 5.6]].map(([r, y]) => new THREE.Vector2(r, y))).getPoints(26)];
  const shape = new THREE.LatheGeometry(outline, 48);
  const colours = { live: new THREE.Color(PAINT), held: new THREE.Color(HOLD), empty: new THREE.Color(0xc9ced3) };
  return (): Mixer => {
    const group = new THREE.Group();
    group.add(b.mesh());
    const skin = new THREE.MeshStandardMaterial({ map: stripes, emissiveMap: stripes, roughness: 0.42 });
    const drum = new THREE.Mesh(shape, skin);
    drum.castShadow = true;
    const tilt = new THREE.Group();
    tilt.position.set(1.85, 2.4, 0);
    tilt.rotation.z = Math.PI / 2 - 0.23;
    tilt.add(drum);
    group.add(tilt);
    const beam = pool(0xffe9b8, 15, 9, 0.5, true);
    beam.position.set(12.2, 0.09, 0);
    const lights: THREE.Object3D[] = [beam];
    for (const z of [-0.86, 0.86]) {
      const l = halo(0xffeabf, 2.6, 0.9);
      l.position.set(5.05, 1.42, z);
      lights.push(l);
    }
    const tail = halo(0xff3020, 1.8, 0.8);
    tail.position.set(-5.3, 1.24, 0);
    lights.push(tail);
    const inner = halo(PAINT, 13, 0.24);
    inner.position.set(-0.8, 3.2, 0);
    group.add(...lights, inner);
    group.scale.setScalar(1.12);
    return {
      group,
      lights,
      drum(angle, state) {
        drum.rotation.y = angle;
        skin.color.copy(colours[state]);
        skin.emissive.copy(colours[state]);
        skin.emissiveIntensity = state === "empty" ? 0 : state === "live" ? 0.34 : 0.6;
        inner.visible = state !== "empty";
        inner.material.color.copy(colours[state]);
      },
    };
  };
}

/* ---------- The whole place ---------- */
export interface Unit {
  at: THREE.Vector3;
  state: "live" | "held" | "empty";
  note?: string;
  yards: number;
  /** Minutes since the water met the cement, while there is concrete aboard. */
  age: number | null;
}
export interface Pour {
  at: THREE.Vector3;
  placed: number;
  ordered: number;
}
export interface World {
  scene: THREE.Scene;
  load(trips: Trip[], outage?: number): void;
  /** Moves everything to a minute, and says what is where. */
  to(minute: number): { units: Unit[]; pours: Record<Site, Pour>; down: boolean };
  plant: THREE.Vector3;
}
export const siteNames: Record<Site, string> = { tower: "Tower deck", footing: "Footing", slab: "Warehouse slab" };

export async function world(breathe: () => Promise<void> = async () => {}): Promise<World> {
  const scene = new THREE.Scene();
  scene.background = new THREE.Color(INK);
  const mats = materials();
  const lampAt = (x: number, y: number, z: number, tx: number, tz: number, power: number, color = 0xffdda0, angle = 0.95) => {
    const s = new THREE.SpotLight(color, power, 90, angle, 0.85, 1.7);
    s.position.set(x, y, z);
    s.target.position.set(tx, 0, tz);
    scene.add(s, s.target);
  };
  scene.add(new THREE.HemisphereLight(0x9db4da, 0x14161a, 1.15));
  // The moon side casts the shadows; the first light comes from behind the tower.
  const moon = new THREE.DirectionalLight(0xc4d6ff, 1.5);
  moon.position.set(-46, 70, 46);
  moon.castShadow = true;
  moon.shadow.mapSize.set(2048, 2048);
  Object.assign(moon.shadow.camera, { left: -62, right: 62, top: 44, bottom: -44, near: 10, far: 180 });
  moon.shadow.bias = -0.0004;
  moon.shadow.normalBias = 0.06;
  moon.shadow.radius = 5;
  const dawn = new THREE.DirectionalLight(0xff9352, 1.7);
  dawn.position.set(70, 26, -60);
  scene.add(moon, dawn);
  lampAt(-14, 19, 14, -25, 4, 1500);
  lampAt(4, 24, -2, 22, -10, 1500);
  lampAt(20, 16, 26, 32, 14, 1200);

  /* ---------- The ground ---------- */
  const ground = new THREE.Mesh(new THREE.PlaneGeometry(260, 260), new THREE.MeshStandardMaterial({ map: yardTexture(), roughness: 0.72 }));
  ground.rotation.x = -Math.PI / 2;
  ground.position.y = -0.02;
  ground.receiveShadow = true;
  scene.add(ground);
  await breathe();

  const sites: Site[] = ["tower", "footing", "slab"];
  const roads = new Kit(mats);
  for (const s of sites) roads.add("road", ribbon(toSite(0, s).curve, 0.03, 1, 4.4, 0.04));
  for (const i of [1, 2, 3]) roads.add("road", ribbon(toSite(i, "tower").curve, 0, 0.2, 4.4, 0.04));
  for (const i of [0, 1]) roads.add("road", ribbon(toPad(3, i).curve, 0.2, 1, 4.4, 0.04));
  roads.add("road", new THREE.BoxGeometry(27, 0.04, 13), -26, 0.02, 10.5);
  scene.add(roads.mesh(false));
  // The routes, drawn over the road the way a dispatcher's screen would.
  const dash = paintOn(64, 8, (g) => {
    g.fillStyle = "#fff";
    g.fillRect(0, 0, 34, 8);
  });
  dash.wrapS = THREE.RepeatWrapping;
  dash.repeat.set(1 / 3, 1);
  const routeLine = new THREE.MeshBasicMaterial({ map: dash, color: PAINT, transparent: true, opacity: 0.62, depthWrite: false });
  for (const s of sites) {
    const m = new THREE.Mesh(ribbon(toSite(0, s).curve, 0.12, 0.99, 0.2, 0.09), routeLine);
    scene.add(m);
  }
  await breathe();

  /* ---------- The plant ---------- */
  const plant = new Kit(mats);
  for (const [x, z, h] of [[-36, -15.5, 14], [-29.5, -15.5, 14], [-23, -15.5, 11]] as const) {
    plant.add("pale", new THREE.CylinderGeometry(2.7, 2.7, h, 48), x, 5 + h / 2, z);
    plant.add("pale", new THREE.CylinderGeometry(0.5, 2.7, 1.1, 48), x, 5.55 + h, z);
    plant.add("concrete", new THREE.CylinderGeometry(2.7, 0.55, 3.6, 40), x, 3.2, z);
    plant.add("paint", new THREE.CylinderGeometry(2.74, 2.74, 0.8, 48), x, 3.5 + h, z);
    for (const k of [0.3, 0.55, 0.8]) plant.add("steel", new THREE.TorusGeometry(2.72, 0.05, 6, 48), x, 5 + h * k, z, Math.PI / 2);
    for (const [dx, dz] of [[2, 2], [-2, 2], [2, -2], [-2, -2]] as const) plant.box("steel", 0.35, 5.6, 0.35, x + dx, 2.8, z + dz, 0);
    plant.tube("steel", V(x + 1.2, 5.4 + h, z), V(-25, 14.8, -6.6), 0.17);
    plant.add("red", new THREE.SphereGeometry(0.16, 10, 8), x, 6.4 + h, z);
    const beacon = halo(0xff2f1c, 3.4, 0.9);
    beacon.position.set(x, 6.4 + h, z);
    scene.add(beacon);
  }
  // The batch tower stands over the lane; trucks load under its hopper.
  for (const [dx, dz] of [[-2.9, -2.7], [2.9, -2.7], [-2.9, 2.7], [2.9, 2.7]] as const) plant.box("steel", 0.5, 8.5, 0.5, -25 + dx, 4.25, -5 + dz, 0.05);
  plant.tube("steel", V(-27.9, 0.4, -2.3), V(-22.1, 8, -2.3), 0.1).tube("steel", V(-22.1, 0.4, -2.3), V(-27.9, 8, -2.3), 0.1);
  plant.box("pale", 7.2, 5.4, 6.4, -25, 11, -5, 0.15).box("steel", 7.8, 0.3, 7.1, -25, 8.3, -5, 0.05).box("steel", 7.5, 0.35, 6.8, -25, 13.8, -5, 0.05).box("paint", 7.24, 0.5, 6.44, -25, 9.0, -5, 0.05);
  plant.add("steel", new THREE.CylinderGeometry(2.2, 0.75, 2.6, 4, 1), -25, 6.9, -5, 0, Math.PI / 4);
  for (let i = 0; i < 4; i++) plant.box("window", 1.05, 1.5, 0.08, -27.2 + i * 1.5, 11.6, -1.78, 0);
  for (let i = 0; i < 3; i++) plant.box("window", 0.08, 1.4, 1.1, -21.38, 11.6, -6.8 + i * 1.7, 0);
  plant.box("lamp", 3.4, 0.14, 0.3, -25, 8.02, -2.2, 0);
  // Aggregate walks up a covered conveyor from three bins of stone and sand.
  plant.tube("steel", V(-47, 1.8, -7), V(-28.2, 13, -5.2), 0.85, 6);
  for (const t of [0.3, 0.6, 0.85]) plant.box("steel", 0.35, 1.8 + 11 * t, 0.35, -47 + 18.8 * t, (1.8 + 11 * t) / 2, -7 + 1.8 * t, 0);
  for (let i = 0; i < 3; i++) {
    const z = -14 + i * 6;
    plant.box("concrete", 6, 2.6, 0.5, -48, 1.3, z - 3, 0.05).box("concrete", 0.5, 2.6, 6, -51, 1.3, z, 0.05);
    const heap = new THREE.ConeGeometry(2.6, 2.5 - i * 0.3, 28, 5);
    const at = heap.getAttribute("position");
    for (let k = 0; k < at.count; k++) at.setXYZ(k, at.getX(k) * (1 + 0.08 * Math.sin(k * 7.1)), at.getY(k) + 0.08 * Math.sin(k * 3.3), at.getZ(k) * (1 + 0.08 * Math.cos(k * 5.7)));
    heap.computeVertexNormals();
    plant.add(i === 1 ? "concrete" : "pale", heap, -47.8, 1.2 - i * 0.15, z);
  }
  plant.box("concrete", 1, 2.6, 0.5, -50.5, 1.3, 1, 0.05).box("pale", 5.5, 3, 4, -44, 1.5, 13, 0.1).box("steel", 6, 0.3, 4.6, -44, 3.1, 13, 0.05).box("window", 3.4, 1.1, 0.08, -44, 1.9, 15.02, 0);
  scene.add(plant.mesh());
  await breathe();

  /* ---------- Lamps on poles ---------- */
  const lamps = new Kit(mats);
  const mast = (x: number, z: number, h: number, tx: number, tz: number, reach: number) => {
    lamps.tube("steel", V(x, 0, z), V(x, h, z), 0.16, 8).box("lamp", 1.5, 0.22, 0.7, x, h, z, 0.05);
    const h1 = halo(0xffdf9e, 9, 0.85);
    h1.position.set(x, h - 0.1, z);
    const p = pool(0xffd48a, reach, reach * 0.8, 0.26);
    p.position.set(tx, 0.07, tz);
    scene.add(h1, p);
  };
  mast(-39, 19.5, 11, -30, 11, 34);
  mast(-10, 2.4, 11, -12, 7, 26);
  mast(4, -17, 13, 13, -7, 28);
  mast(20, 23, 11, 31, 15, 34);
  mast(-2, 21, 9, 5, 16, 22);
  scene.add(lamps.mesh(false));

  /* ---------- The jobs ---------- */
  const jobs = new Kit(mats);
  const STOREY = 3.7;
  const T = { x: 24, z: -14, w: 17, d: 11.5, floors: 5 };
  for (let f = 0; f <= T.floors; f++) {
    jobs.box("pale", T.w, 0.55, T.d, T.x, f * STOREY + 0.28, T.z, 0.06);
    if (f === T.floors) break;
    for (let i = 0; i < 5; i++) for (const z of [-4.9, 0, 4.9]) jobs.box("concrete", 0.6, STOREY, 0.6, T.x - 7.6 + i * 3.8, f * STOREY + STOREY / 2 + 0.3, T.z + z, 0);
    // Festoon lights strung under each floor.
    for (let i = 0; i < 4; i++) if ((i + f * 3) % 3) jobs.box("window", 1.1, 0.09, 0.16, T.x - 5.7 + i * 3.8, (f + 1) * STOREY - 0.1, T.z + 4.4, 0);
  }
  jobs.box("concrete", 4.4, T.floors * STOREY + 4.5, 4.4, T.x + 3.8, (T.floors * STOREY + 4.5) / 2, T.z - 1, 0.05);
  const top = T.floors * STOREY + 0.56;
  for (let i = 0; i < 5; i++) for (const z of [-4.9, 4.9]) for (const k of [-0.15, 0.15]) jobs.tube("steel", V(T.x - 7.6 + i * 3.8 + k, top, T.z + z), V(T.x - 7.6 + i * 3.8 + k, top + 1.9, T.z + z), 0.06, 5);
  for (const [w, d, x, z] of [[T.w, 0.22, 0, T.d / 2], [T.w, 0.22, 0, -T.d / 2], [0.22, T.d, T.w / 2, 0], [0.22, T.d, -T.w / 2, 0]] as const) jobs.box("steel", w, 0.95, d, T.x + x, top + 0.3, T.z + z, 0);
  // A tower crane behind the deck.
  const C = { x: 35.5, z: -19, h: 37 };
  for (const [dx, dz] of [[-0.6, -0.6], [0.6, -0.6], [-0.6, 0.6], [0.6, 0.6]] as const) jobs.tube("steel", V(C.x + dx, 0, C.z + dz), V(C.x + dx, C.h, C.z + dz), 0.1, 6);
  for (let y = 0; y < C.h - 1; y += 2.4) {
    const s = (y / 2.4) % 2 ? 1 : -1;
    jobs.tube("steel", V(C.x - 0.6 * s, y, C.z + 0.6), V(C.x + 0.6 * s, y + 2.4, C.z + 0.6), 0.05, 5).tube("steel", V(C.x - 0.6, y, C.z - 0.6 * s), V(C.x - 0.6, y + 2.4, C.z + 0.6 * s), 0.05, 5);
  }
  jobs.box("white", 1.7, 1.7, 1.7, C.x, C.h + 0.4, C.z, 0.15).tube("paint", V(C.x + 9, C.h + 1.3, C.z - 3), V(C.x - 29, C.h + 1.3, C.z + 9.6), 0.22, 6).tube("steel", V(C.x, C.h + 1, C.z), V(C.x, C.h + 6, C.z), 0.14, 6);
  jobs.tube("steel", V(C.x, C.h + 6, C.z), V(C.x - 19, C.h + 1.4, C.z + 6.3), 0.05, 5).tube("steel", V(C.x, C.h + 6, C.z), V(C.x + 8, C.h + 1.4, C.z - 2.7), 0.05, 5).box("concrete", 2.2, 2, 1.6, C.x + 8.2, C.h + 0.4, C.z - 2.7, 0.08);
  jobs.tube("steel", V(C.x - 19, C.h + 1.2, C.z + 6.3), V(C.x - 19, top + 6, C.z + 6.3), 0.03, 4);
  for (const p of [V(C.x, C.h + 6.2, C.z), V(C.x - 29, C.h + 1.6, C.z + 9.6)]) {
    jobs.add("red", new THREE.SphereGeometry(0.2, 10, 8), p.x, p.y, p.z);
    const h = halo(0xff2f1c, 4.4, 0.95);
    h.position.copy(p);
    scene.add(h);
  }
  // The pump beside the tower, with its boom folded up and over to the deck.
  jobs.box("white", 7, 1.2, 2.4, 12, 1.5, -9.5, 0.15).box("white", 1.8, 2.2, 2.3, 8.3, 1.7, -9.5, 0.2).box("dark", 0.1, 0.8, 1.9, 7.38, 2.2, -9.5, 0);
  for (const x of [8.6, 11.8, 13.2, 14.6]) for (const z of [-10.5, -8.5]) jobs.add("rubber", new THREE.CylinderGeometry(0.6, 0.6, 0.5, 18), x, 0.6, z, Math.PI / 2);
  const boom = [V(13, 2.2, -9.5), V(10.5, 17, -10.5), V(14, 28, -12.2), V(20.5, 26, -13.6), V(21.5, top + 1.4, -14)];
  boom.slice(1).forEach((p, i) => jobs.tube("paint", boom[i]!, p, 0.42 - i * 0.08, 10).add("steel", new THREE.SphereGeometry(0.5 - i * 0.08, 14, 10), p.x, p.y, p.z));
  // The footing: strip forms and starter bars.
  const F: P = [6.5, 16];
  for (const [w, d, x, z] of [[11, 0.3, 0, -2], [11, 0.3, 0, 2], [0.3, 4, -5.5, 0], [0.3, 4, 5.5, 0]] as const) jobs.box("pale", w, 1.5, d, F[0] + x, 0.75, F[1] + z, 0);
  for (let i = 0; i < 6; i++) for (const z of [-0.9, 0.9]) jobs.tube("steel", V(F[0] - 4.4 + i * 1.76, 0, F[1] + z), V(F[0] - 4.4 + i * 1.76, 3, F[1] + z), 0.07, 5);
  // The warehouse: a slab bay under four portal frames.
  const S = { x: 34, z: 15, w: 19, d: 11 };
  for (const [w, d, x, z] of [[S.w, 0.3, 0, S.d / 2], [S.w, 0.3, 0, -S.d / 2], [0.3, S.d, S.w / 2, 0], [0.3, S.d, -S.w / 2, 0]] as const) jobs.box("pale", w, 0.8, d, S.x + x, 0.4, S.z + z, 0);
  for (let i = 0; i < 4; i++) {
    const x = S.x - S.w / 2 + 0.8 + i * ((S.w - 1.6) / 3);
    jobs.box("steel", 0.45, 6.6, 0.45, x, 3.3, S.z - S.d / 2 - 0.5, 0).box("steel", 0.45, 6.6, 0.45, x, 3.3, S.z + S.d / 2 + 0.5, 0);
    jobs.tube("steel", V(x, 6.5, S.z - S.d / 2 - 0.5), V(x, 8.2, S.z), 0.24, 6).tube("steel", V(x, 6.5, S.z + S.d / 2 + 0.5), V(x, 8.2, S.z), 0.24, 6);
    jobs.box("window", 1.4, 0.1, 0.18, x + (i < 3 ? 2.9 : -2.9), 6.7, S.z - S.d / 2 - 0.4, 0);
  }
  for (const z of [-S.d / 2 - 0.5, 0, S.d / 2 + 0.5]) jobs.tube("steel", V(S.x - S.w / 2 + 0.8, z ? 6.5 : 8.2, S.z + z), V(S.x + S.w / 2 - 0.8, z ? 6.5 : 8.2, S.z + z), 0.16, 6);
  for (let i = 1; i < 12; i++) jobs.tube("steel", V(S.x - S.w / 2 + i * 1.58, 0.25, S.z - S.d / 2), V(S.x - S.w / 2 + i * 1.58, 0.25, S.z + S.d / 2), 0.04, 4);
  for (let i = 1; i < 7; i++) jobs.tube("steel", V(S.x - S.w / 2, 0.3, S.z - S.d / 2 + i * 1.57), V(S.x + S.w / 2, 0.3, S.z - S.d / 2 + i * 1.57), 0.04, 4);
  scene.add(jobs.mesh());
  await breathe();

  /** Fresh concrete: it spreads along the deck and the slab, and rises in the footing. */
  const fresh = new THREE.MeshStandardMaterial({ color: PAINT, roughness: 0.32, emissive: PAINT, emissiveIntensity: 0.38 });
  const slab = (w: number, h: number, d: number) => {
    const g = new THREE.BoxGeometry(w, h, d);
    g.translate(w / 2, h / 2, 0);
    const m = new THREE.Mesh(g, fresh);
    m.receiveShadow = true;
    scene.add(m);
    return m;
  };
  const deck = slab(T.w - 0.4, 0.5, T.d - 0.4);
  deck.position.set(T.x - T.w / 2 + 0.2, top - 0.05, T.z);
  const strip = slab(10.7, 1.35, 3.7);
  strip.position.set(F[0] - 5.35, 0, F[1]);
  const floor = slab(S.w - 0.4, 0.62, S.d - 0.4);
  floor.position.set(S.x - S.w / 2 + 0.2, 0, S.z);
  const spread = (m: THREE.Mesh, x: number, y: number) => {
    m.visible = x > 0.001 && y > 0.001;
    m.scale.set(Math.max(0.001, x), Math.max(0.001, y), 1);
  };
  const fill: Record<Site, (f: number) => void> = { tower: (f) => spread(deck, f, 1), footing: (f) => spread(strip, 1, f), slab: (f) => spread(floor, f, 1) };

  const make = mixers(mats);
  const fleet = [0, 1, 2, 3].map(() => {
    const m = make();
    scene.add(m.group);
    return m;
  });

  /* ---------- Where everything is at a minute ---------- */
  let trips: Trip[] = [];
  let stop: [number, number] | null = null;
  const ordered = Object.fromEntries(sites.map((s) => [s, loads.filter((l) => l.pour === s).reduce((n, l) => n + l.yards, 0)])) as Record<Site, number>;
  const above: Record<Site, THREE.Vector3> = { tower: V(T.x - 3, top + 3.4, T.z), footing: V(F[0] + 3, 3.8, F[1]), slab: V(S.x, 9.6, S.z) };
  return {
    scene,
    plant: V(-25, 15.2, -5),
    load(next, outage = 0) {
      trips = next;
      stop = outage ? [OUTAGE_AT, OUTAGE_AT + outage] : null;
    },
    to(t) {
      routeLine.map!.offset.x = -t * 0.35;
      const units = fleet.map((m, i): Unit => {
        const at = place(trips, i, t);
        const state = at.drum === "live" ? "live" : at.drum === "held" ? "held" : "empty";
        m.group.position.set(at.x, 0.05, at.z);
        m.group.rotation.y = at.heading;
        m.drum(t * 2.4 * at.spin, state);
        const trip = trips.filter((x) => x.truck === `T${i + 1}` && x.actual.batch != null && x.actual.batch <= t).at(-1);
        return { at: V(at.x, 6.4, at.z), state, note: at.note, yards: trip?.yards ?? 0, age: state === "empty" || !trip ? null : t - trip.actual.batch! };
      });
      const pours = {} as Record<Site, Pour>;
      for (const s of sites) {
        const placed = trips.filter((x) => x.pour === s && x.actual.discharge != null).reduce((n, x) => n + x.yards * clamp((t - x.actual.discharge!) / (x.actual.finish! - x.actual.discharge!)), 0);
        fill[s](placed / ordered[s]);
        pours[s] = { at: above[s], placed, ordered: ordered[s] };
      }
      return { units, pours, down: !!stop && t >= stop[0] && t < stop[1] };
    },
  };
}
