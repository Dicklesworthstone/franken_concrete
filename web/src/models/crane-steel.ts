/**
 * Steelwork the crane and the building share: rolled sections cut to length between two points, pins and bolts, gratings,
 * wire rope that runs over sheaves, and the geometry of a rope that is tangent to them.
 *
 * Metres and radians. y is up.
 */
import * as THREE from "three";
import { grime, node, v3, type V3 } from "./kit";

export type XY = [x: number, y: number];
export const TAU = Math.PI * 2;
export const deg = Math.PI / 180;
export const sides = [1, -1] as const;

/* ---------- Rolled sections ---------- */

/** An equal angle, its heel at the origin and its legs along +x and +y. */
export const angle = (leg: number, t: number): XY[] => [[0, 0], [leg, 0], [leg, t], [t, t], [t, leg], [0, leg]];
/** An I section on its middle, web along y. */
export const wide = (h: number, b: number, tf: number, tw: number): XY[] => {
  const [H, B, W] = [h / 2, b / 2, tw / 2];
  return [[-B, -H], [B, -H], [B, -H + tf], [W, -H + tf], [W, H - tf], [B, H - tf], [B, H], [-B, H], [-B, H - tf], [-W, H - tf], [-W, -H + tf], [-B, -H + tf]];
};
/** A channel, its web on the y axis and its flanges towards +x. */
export const channel = (h: number, b: number, t: number): XY[] => {
  const H = h / 2;
  return [[0, -H], [b, -H], [b, -H + t], [t, -H + t], [t, H - t], [b, H - t], [b, H], [0, H]];
};
/** A hollow or solid rectangle, seen from outside. */
export const rect = (w: number, h: number): XY[] => [[-w / 2, -h / 2], [w / 2, -h / 2], [w / 2, h / 2], [-w / 2, h / 2]];

/**
 * A length of a section from `a` to `b`. The section's y runs along `up` as nearly as the member lets it, and its x
 * along up × direction. Flat faces and closed ends.
 */
export function member(parent: THREE.Object3D, mat: THREE.Material, section: XY[], a: V3, b: V3, up: V3 = v3(0, 1, 0), caps = true): THREE.Mesh {
  const z = b.clone().sub(a).normalize();
  const x = v3().crossVectors(up, z);
  if (x.lengthSq() < 1e-6) x.crossVectors(v3(1, 0, 0), z);
  x.normalize();
  const y = v3().crossVectors(z, x);
  let area = 0;
  section.forEach(([p, q], i) => {
    const [r, s] = section[(i + 1) % section.length]!;
    area += p * s - r * q;
  });
  const line = area < 0 ? [...section].reverse() : section;
  const at = (o: V3, [u, w]: XY) => [o.x + x.x * u + y.x * w, o.y + x.y * u + y.y * w, o.z + x.z * u + y.z * w];
  const pos: number[] = [];
  for (let i = 0; i < line.length; i++) {
    const [p, q] = [line[i]!, line[(i + 1) % line.length]!];
    const [A, B, C, D] = [at(a, p), at(a, q), at(b, q), at(b, p)];
    pos.push(...A, ...B, ...C, ...A, ...C, ...D);
  }
  if (caps)
    for (const [i, j, k] of THREE.ShapeUtils.triangulateShape(line.map(([u, w]) => new THREE.Vector2(u, w)), []) as [number, number, number][]) {
      pos.push(...at(b, line[i]!), ...at(b, line[j]!), ...at(b, line[k]!));
      pos.push(...at(a, line[i]!), ...at(a, line[k]!), ...at(a, line[j]!));
    }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.computeVertexNormals();
  const m = new THREE.Mesh(g, mat);
  parent.add(m);
  return m;
}

/** A plain block with sharp edges, twelve triangles. */
export function slab(parent: THREE.Object3D, mat: THREE.Material, w: number, h: number, d: number, x: number, y: number, z: number, ry = 0, rx = 0, rz = 0): THREE.Mesh {
  const m = new THREE.Mesh(new THREE.BoxGeometry(w, h, d), mat);
  m.position.set(x, y, z);
  m.rotation.set(rx, ry, rz);
  parent.add(m);
  return m;
}

/** A flat plate from an outline, `t` thick. `u` and `w` are the directions its outline is drawn in, from `at`. */
export function flat(parent: THREE.Object3D, mat: THREE.Material, outline: XY[], t: number, at: V3, u: V3, w: V3, holes: XY[][] = []): THREE.Mesh {
  const shape = new THREE.Shape(outline.map(([p, q]) => new THREE.Vector2(p, q)));
  for (const h of holes) shape.holes.push(new THREE.Path(h.map(([p, q]) => new THREE.Vector2(p, q))));
  const g = new THREE.ExtrudeGeometry(shape, { depth: t, bevelEnabled: false });
  g.translate(0, 0, -t / 2);
  const n = v3().crossVectors(u, w).normalize();
  g.applyMatrix4(new THREE.Matrix4().makeBasis(u.clone().normalize(), w.clone().normalize(), n).setPosition(at));
  const m = new THREE.Mesh(g, mat);
  parent.add(m);
  return m;
}

/** A pin or bolt through `at` along `axis`: a shank with a wider head at one end and a nut or collar at the other. */
export function bolt(parent: THREE.Object3D, mat: THREE.Material, at: V3, axis: V3, len: number, r: number, seg = 6): void {
  const n = node(parent, at.x, at.y, at.z);
  n.quaternion.setFromUnitVectors(v3(0, 1, 0), axis.clone().normalize());
  const add = (g: THREE.BufferGeometry, y: number) => {
    const m = new THREE.Mesh(g, mat);
    m.position.y = y;
    n.add(m);
  };
  add(new THREE.CylinderGeometry(r, r, len, seg + 2, 1, false), 0);
  add(new THREE.CylinderGeometry(r * 1.7, r * 1.7, r * 1.1, seg), len / 2 - r);
  add(new THREE.CylinderGeometry(r * 1.6, r * 1.6, r * 1.1, seg), -len / 2 + r);
}

/** Open bar grating lying flat, `w` across x and `d` along z, its top at `y`. */
export function bars(parent: THREE.Object3D, mat: THREE.Material, w: number, d: number, x: number, y: number, z: number, along: "x" | "z" = "z", pitch = 0.04, cross = 0.1) {
  const n = node(parent, x, y, z, { ry: along === "x" ? Math.PI / 2 : 0 });
  const [a, b] = along === "x" ? [d, w] : [w, d];
  const [k, m] = [Math.max(1, Math.round(a / pitch)), Math.max(1, Math.round(b / cross))];
  for (let i = 0; i <= k; i++) slab(n, mat, 0.004, 0.028, b, -a / 2 + (i * a) / k, -0.014, 0);
  for (let i = 0; i <= m; i++) slab(n, mat, a, i % m ? 0.006 : 0.028, 0.006, 0, i % m ? -0.003 : -0.014, -b / 2 + (i * b) / m);
}

/* ---------- Wire rope ---------- */

let laid: THREE.DataTexture | undefined;
/** Six strands in a right-hand lay: one lay length along v and once round along u, as a normal map. */
function layMap(): THREE.DataTexture {
  if (laid) return laid;
  const [w, h] = [48, 48];
  const px = new Uint8Array(w * h * 4);
  const height = (u: number, v: number) => {
    const s = (((u + v) * 6) % 1 + 1) % 1;
    const strand = Math.sqrt(Math.max(0, 1 - (2 * s - 1) ** 2));
    const wire = Math.abs(Math.sin((u * 6 - v * 10) * Math.PI * 3));
    return strand + 0.12 * wire;
  };
  for (let j = 0; j < h; j++)
    for (let i = 0; i < w; i++) {
      const e = 1 / w;
      const [u, v] = [i / w, j / h];
      const n = v3((height(u - e, v) - height(u + e, v)) * 1.6, (height(u, v - e) - height(u, v + e)) * 0.9, 1).normalize();
      px.set([n.x * 127 + 128, n.y * 127 + 128, n.z * 127 + 128, 255], (j * w + i) * 4);
    }
  laid = new THREE.DataTexture(px, w, h);
  laid.wrapS = laid.wrapT = THREE.RepeatWrapping;
  laid.magFilter = THREE.LinearFilter;
  laid.minFilter = THREE.LinearMipmapLinearFilter;
  laid.generateMipmaps = true;
  laid.anisotropy = 8;
  laid.needsUpdate = true;
  return laid;
}
let wire: THREE.MeshStandardMaterial | undefined;
/** Greased galvanised rope. Its uv runs once round and once for each lay. */
export const ropeMat = () => (wire ??= new THREE.MeshStandardMaterial({ name: "rope", color: "#6d6b64", metalness: 0.75, roughness: 0.5, normalMap: layMap(), normalScale: new THREE.Vector2(1.4, 1.4) }));

/**
 * A rope drawn along a changing path. The path is given again for every pose; its uv is measured from the rope's own
 * material, so the strands travel with it.
 */
export class Rope {
  readonly mesh: THREE.Mesh;
  private readonly pos: Float32Array;
  private readonly nrm: Float32Array;
  private readonly uv: Float32Array;
  private readonly g = new THREE.BufferGeometry();
  constructor(parent: THREE.Object3D, readonly r: number, private readonly max: number, private readonly round = 7) {
    const n = max * (round + 1);
    [this.pos, this.nrm, this.uv] = [new Float32Array(n * 3), new Float32Array(n * 3), new Float32Array(n * 2)];
    this.g.setAttribute("position", new THREE.BufferAttribute(this.pos, 3).setUsage(THREE.DynamicDrawUsage));
    this.g.setAttribute("normal", new THREE.BufferAttribute(this.nrm, 3).setUsage(THREE.DynamicDrawUsage));
    this.g.setAttribute("uv", new THREE.BufferAttribute(this.uv, 2).setUsage(THREE.DynamicDrawUsage));
    const index: number[] = [];
    for (let i = 0; i < max - 1; i++)
      for (let k = 0; k < round; k++) {
        const a = i * (round + 1) + k;
        index.push(a, a + 1, a + round + 1, a + 1, a + round + 2, a + round + 1);
      }
    this.g.setIndex(index);
    this.mesh = new THREE.Mesh(this.g, ropeMat());
    this.mesh.castShadow = true;
    this.mesh.frustumCulled = false;
    parent.add(this.mesh);
  }
  /** Lays the rope along `path`. `from` is how far into the rope the path begins. */
  lay(path: V3[], from = 0): number {
    const n = Math.min(path.length, this.max);
    const [t, x, y, last] = [v3(), v3(), v3(), v3(0, 0, 1)];
    let s = from;
    for (let i = 0; i < n; i++) {
      const p = path[i]!;
      t.subVectors(path[Math.min(n - 1, i + 1)]!, path[Math.max(0, i - 1)]!).normalize();
      // The frame is carried along, so the rope does not twist where the path turns.
      x.copy(last).addScaledVector(t, -last.dot(t));
      if (x.lengthSq() < 1e-4) x.set(1, 0, 0).addScaledVector(t, -t.x);
      x.normalize();
      last.copy(x);
      y.crossVectors(t, x);
      if (i) s += p.distanceTo(path[i - 1]!);
      for (let k = 0; k <= this.round; k++) {
        const a = (k / this.round) * TAU;
        const [c, d] = [Math.cos(a), Math.sin(a)];
        const o = i * (this.round + 1) + k;
        const [nx, ny, nz] = [x.x * c + y.x * d, x.y * c + y.y * d, x.z * c + y.z * d];
        this.nrm.set([nx, ny, nz], o * 3);
        this.pos.set([p.x + nx * this.r, p.y + ny * this.r, p.z + nz * this.r], o * 3);
        this.uv.set([k / this.round, s / (this.r * 13)], o * 2);
      }
    }
    this.g.setDrawRange(0, Math.max(0, n - 1) * this.round * 6);
    for (const name of ["position", "normal", "uv"]) this.g.getAttribute(name).needsUpdate = true;
    return s - from;
  }
}

/** A sheave seen from its side: (a, b) are along and up. `turn` is 1 when its top runs towards +a. */
export interface Wheel {
  a: number;
  b: number;
  r: number;
  turn: 1 | -1;
}
export interface Leg {
  /** Where the rope leaves one wheel and meets the next, and the angle it runs at. */
  from: XY;
  to: XY;
  angle: number;
  length: number;
}
/** The straight rope from one wheel to the next, touching both. A wheel of radius 0 is a rope end. */
export function between(p: Wheel, q: Wheel): Leg {
  const [da, db] = [q.a - p.a, q.b - p.b];
  const d = Math.hypot(da, db);
  const k = q.turn * q.r - p.turn * p.r;
  const angle = Math.atan2(db, da) + Math.asin(Math.min(1, Math.max(-1, k / d)));
  const [na, nb] = [-Math.sin(angle), Math.cos(angle)];
  return {
    from: [p.a + p.turn * p.r * na, p.b + p.turn * p.r * nb],
    to: [q.a + q.turn * q.r * na, q.b + q.turn * q.r * nb],
    angle,
    length: Math.sqrt(Math.max(0, d * d - k * k)),
  };
}
/** The angle of rope that lies on a wheel between two legs. */
export function wrap(w: Wheel, into: number, out: number): number {
  const by = w.turn > 0 ? into - out : out - into;
  return ((by % TAU) + TAU) % TAU;
}
/** Points along the rope on a wheel, from one leg to the next, without its two ends. */
export function round(w: Wheel, into: number, out: number, step = 0.3): XY[] {
  const by = wrap(w, into, out);
  const n = Math.max(2, Math.ceil(by / step));
  return Array.from({ length: n - 1 }, (_, i): XY => {
    const a = into - (w.turn * by * (i + 1)) / n;
    return [w.a - w.turn * w.r * Math.sin(a), w.b + w.turn * w.r * Math.cos(a)];
  });
}

/* ---------- Drums ---------- */

export interface DrumSpec {
  /** Radius to the middle of the rope in the first layer. */
  r: number;
  rope: number;
  /** Distance from one turn to the next, and turns in a full layer. */
  pitch: number;
  turns: number;
}
/** Radius of the rope at turn `n`, stepping up as it climbs onto the layer below at each flange. */
export function drumRadius(d: DrumSpec, n: number): number {
  const layer = Math.floor(n / d.turns);
  const into = n - layer * d.turns;
  const climb = Math.min(1, into / 0.5);
  return d.r + d.rope * 0.866 * (layer ? layer - 1 + climb : 0);
}
/** Where turn `n` lies along the drum, from its middle. */
export function drumPlace(d: DrumSpec, n: number): number {
  const layer = Math.floor(n / d.turns);
  const f = (n - layer * d.turns) / d.turns;
  const half = ((d.turns - 1) * d.pitch) / 2;
  return (layer % 2 ? 1 - 2 * f : 2 * f - 1) * half;
}
/** Rope held on the first `n` turns. */
export function drumRope(d: DrumSpec, n: number): number {
  const layer = Math.floor(n / d.turns);
  let sum = 0;
  for (let k = 0; k < layer; k++) sum += d.turns * (d.r + d.rope * 0.866 * k);
  sum += (n - layer * d.turns) * (d.r + d.rope * 0.866 * layer);
  return sum * TAU;
}
/** Turns that hold `length` of rope. */
export function drumTurns(d: DrumSpec, length: number): number {
  let [n, left] = [0, length];
  for (let k = 0; ; k++) {
    const each = TAU * (d.r + d.rope * 0.866 * k);
    if (left <= each * d.turns) return n + left / each;
    left -= each * d.turns;
    n += d.turns;
  }
}
/**
 * The rope wound on a drum about the x axis, turn after turn and layer on layer. Turn `n` begins at the angle `start`
 * plus n turns, measured from +y towards +z. Its index runs along the rope, so a draw range shows any stretch of it.
 */
export function wound(d: DrumSpec, turns: number, start: number, steps = 18, round = 4): { geometry: THREE.BufferGeometry; perTurn: number } {
  const [pos, nrm, uv, index]: [number[], number[], number[], number[]] = [[], [], [], []];
  const n = Math.ceil(turns * steps);
  for (let i = 0; i <= n; i++) {
    const t = i / steps;
    const a = start + t * TAU;
    const [c, s] = [Math.cos(a), Math.sin(a)];
    const [R, x] = [drumRadius(d, t), drumPlace(d, t)];
    for (let k = 0; k <= round; k++) {
      // Only the outer side shows between the turns.
      const f = (k / round - 0.5) * 200 * deg;
      const [o, e] = [Math.cos(f), Math.sin(f)];
      const rr = R + (o * d.rope) / 2;
      pos.push(x + (e * d.rope) / 2, rr * c, rr * s);
      nrm.push(e, o * c, o * s);
      uv.push(k / round / 2, (t * TAU * R) / (d.rope * 6.5));
    }
    if (!i) continue;
    for (let k = 0; k < round; k++) {
      const p = (i - 1) * (round + 1) + k;
      index.push(p, p + round + 1, p + 1, p + 1, p + round + 1, p + round + 2);
    }
  }
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  geometry.setAttribute("normal", new THREE.Float32BufferAttribute(nrm, 3));
  geometry.setAttribute("uv", new THREE.Float32BufferAttribute(uv, 2));
  geometry.setIndex(index);
  return { geometry, perTurn: steps * round * 6 };
}

/* ---------- Colours ---------- */

/** Bare steel that has been out in the rain: rebar, pins and chains. */
export const rusty = (colour: string, metalness = 0.45, roughness = 0.72) =>
  grime(new THREE.MeshStandardMaterial({ color: colour, metalness, roughness }), { mudAmount: 0.4, dustAmount: 0.5, variation: 1, scale: 0.9 });
