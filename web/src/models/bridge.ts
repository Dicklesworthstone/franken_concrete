/**
 * The bridges of Pittsburgh, in metres. Every one of the map's 204 records is drawn as the kind of structure that the
 * National Bridge Inventory says it is, and the ones with a face of their own (the Three Sisters, Fort Pitt, West End,
 * Liberty, Sixteenth Street and so on) from their real spans, rises, panels and colours. A bridge is described once,
 * as planes of nodes and members in SI units; the drawing and the frame solver both read that.
 *
 * For the map: `cityBridges(records, land)` gives one merged geometry for all of them, `cityBridge` one alone.
 * For a close look: `makeBridge({ id })` stands one named bridge over still water, straight, with its members ready to
 * be coloured by their load and its nodes to be moved. `bridge-hero.ts` has Smithfield Street in every rivet.
 *
 * Sources: the National Bridge Inventory; the Historic American Engineering Record's papers on the Three Sisters
 * (PA-490), Liberty (PA-448) and Smithfield Street (PA-2); elevation drawings and span tables at pghbridges.com.
 * Member sizes are ordinary practice for the period, and `sized` sets them from the loads.
 */
import * as THREE from "three";
import type { Bridge } from "../records";
import { assemble, deepOf, drawArch, drawNamed, drawPlain, type Part, type Site } from "./bridge-city";
import { Fab, live, type LivePose, type Mirrored, river, steel, SWELL, type V, type XY } from "./bridge-mesh";
import type { Plane } from "./bridge-plane";
import { Solver, sized } from "./bridge-solve";
import { lengthOf } from "./bridge-spans";
import { type Named, NAMED, structureOf, UNRATED } from "./bridge-types";
import { slowly } from "./slowly";

export { arrays, type Member, type Plane, type PlaneArrays, type Support } from "./bridge-plane";
export { sized, Solver } from "./bridge-solve";
export { type Named, NAMED, structureOf, type Structure, UNRATED } from "./bridge-types";

/** Height of the rivers' normal pool above the map's floor, m: the USGS ground survey reads it at 216.3 m above the sea. */
export const POOL = 11.3;

export interface Land {
  /** Height of the ground above the map's floor, m, at a place in the map's metres (x east, y north). */
  ground(x: number, y: number): number;
  /** How much the map exaggerates height. Ground and roads are lifted by it; trusses and arches keep their shape. */
  lift?: number;
  /** How far above the ground the map draws its roads, m. */
  over?: number;
}

export interface CityBridge {
  /** x east, y up from the map's floor, z south, all in metres: scale it evenly to fit the map. */
  geometry: THREE.BufferGeometry;
  /** The road over the middle of the main span, where a pin belongs. */
  top: V;
  /** The road from one end to the other, for a truck to follow. */
  road: V[];
}

// ───────────────────────────── the line a bridge follows ─────────────────────────────

class Path {
  readonly long: number;
  /** Distance to each corner. */
  readonly bends: number[] = [0];

  constructor(readonly line: readonly XY[]) {
    for (let i = 1; i < line.length; i++) this.bends.push(this.bends[i - 1]! + Math.hypot(line[i]![0] - line[i - 1]![0], line[i]![1] - line[i - 1]![1]));
    this.long = this.bends.at(-1)!;
  }
  /** Runs straight on past either end. */
  private point(s: number): XY {
    let k = 1;
    while (k < this.line.length - 1 && this.bends[k]! < s) k++;
    const [a, b] = [this.line[k - 1]!, this.line[k]!];
    const t = (s - this.bends[k - 1]!) / (this.bends[k]! - this.bends[k - 1]!);
    return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
  }
  /** The place at `s` along, rounded at the corners, and which way the bridge heads there. */
  at(s: number): { p: XY; d: XY } {
    const r = Math.min(9, this.long / 6);
    const [a, b, c] = [this.point(s - r), this.point(s), this.point(s + r)];
    const l = Math.hypot(c[0] - a[0], c[1] - a[1]) || 1;
    return { p: [(a[0] + 2 * b[0] + c[0]) / 4, (a[1] + 2 * b[1] + c[1]) / 4], d: [(c[0] - a[0]) / l, (c[1] - a[1]) / l] };
  }
}

const lineOf = (b: Bridge): XY[] => {
  const own = NAMED[b.id]?.line;
  if (own) return own;
  const out: [number, number][] = [];
  let [x, y] = [0, 0];
  for (let i = 0; i < b.deck.length; i += 2) {
    [x, y] = [x + b.deck[i]!, y + b.deck[i + 1]!];
    // Two records of a lane each way come back along the same line; one pass is the bridge.
    const last = out.at(-1);
    if (last && Math.hypot(x - last[0], y - last[1]) < 0.5) continue;
    if (out.length > 1 && last) {
      const before = out.at(-2)!;
      const [ax, ay, bx, by] = [last[0] - before[0], last[1] - before[1], x - last[0], y - last[1]];
      if (ax * bx + ay * by < -0.9 * Math.hypot(ax, ay) * Math.hypot(bx, by)) break;
    }
    out.push([x, y]);
  }
  if (out.length < 2) return [[b.at[0] - b.long / 2, b.at[1]], [b.at[0] + b.long / 2, b.at[1]]];
  return out;
};

/** Spans for the trusses that are common enough to have no entry of their own. */
function common(b: Bridge, long: number): Named | null {
  const s = structureOf(b);
  const look = { mid: undefined, high: 0, camber: 0, reach: 0, wide: s.wide, pier: "shaft" as const };
  const half = s.wide / 2 - 0.4;
  if (s.style === "through") {
    const rest = Math.max(0, long - s.span) / 2;
    const n = Math.max(1, Math.round(s.approach / 2));
    const side = (): Named["spans"] => (rest > 5 ? [{ as: "girders", long: Array.from({ length: n }, () => rest / n), deep: Math.max(0.9, rest / n / 13) }] : []);
    return { ...look, planes: [-half, half], colour: "#59645f", spans: [...side(), { as: "through", long: s.span, panels: Math.round(s.span / 7.6), high: 8.4, end: 7.6 }, ...side()] };
  }
  if (s.style === "pony") {
    const each = long / s.main;
    return { ...look, planes: [-half, half], colour: "#5d6a63", spans: Array.from({ length: s.main }, () => ({ as: "through", long: each, panels: 6, high: 3.2, end: 3.2, web: "warren" })) };
  }
  if (s.style === "under") {
    const side = (long - s.span) / 2;
    return { ...look, planes: [-half * 0.7, half * 0.7], colour: "#d6cba4", spans: [{ as: "under", long: [side, s.span, side], panels: [4, 10, 4], deep: 5.6, at: [5.6, 7.4, 7.4, 5.6] }] };
  }
  return null;
}

// ───────────────────────────── how high the road runs ─────────────────────────────

function site(b: Bridge, n: Named | null, path: Path, land: Land): Site {
  const { long } = path;
  const lift = land.lift ?? 1;
  const over = land.over ?? 0;
  const ground = (x: number, z: number) => {
    const { p, d } = path.at(x);
    return land.ground(p[0] + d[1] * z, p[1] - d[0] * z);
  };
  const s = structureOf(b);
  const lying = s.style === "culvert" || s.style === "slab";
  const deep = n ? 0 : deepOf(s);
  const step = 5;
  const count = Math.max(4, Math.ceil(long / step));
  const at = Array.from({ length: count + 1 }, (_, k) => (long * k) / count);
  const low = at.map((x) => ground(x, 0));
  const [g0, g1] = [low[0]!, low.at(-1)!];
  let high: number[];
  let river: (x: number) => number | null = () => null;
  if (n && n.high) {
    const mid = n.mid!;
    const height = POOL + n.high;
    river = (x) => (Math.abs(x - mid) <= n.reach ? height - n.camber * ((x - mid) / n.reach) ** 2 : null);
    const bank = height - n.camber;
    high = at.map((x) => {
      const d = Math.abs(x - mid) - n.reach;
      if (d <= 0) return river(x)!;
      const run = x < mid ? mid - n.reach : long - mid - n.reach;
      const end = (x < mid ? g0 : g1) + 1.2;
      // Down to the street, or up to it, at no more than six in a hundred.
      return Math.max(bank - d * 0.06, Math.min(bank + d * 0.06, bank + ((end - bank) * d) / Math.max(1, run)));
    });
  } else {
    // High enough for what passes beneath, but never a step up at the ends of a long one.
    const clear = lying ? 0.4 : Math.min(7, s.clear || 5) + deep;
    const spans = s.main + s.approach;
    const rise = (x: number) => (spans < 5 || lying ? clear : Math.min(clear, 2.2 + deep * 0.5 + Math.min(x, long - x) * 0.055));
    const wet = /river/i.test(b.over) && long > 60;
    high = at.map((x, k) => Math.max(low[k]! + rise(x), g0 + ((g1 - g0) * k) / count + rise(x), wet ? POOL + 9 : 0));
    const grade = (0.065 * long) / count;
    for (let k = 1; k <= count; k++) high[k] = Math.max(high[k]!, high[k - 1]! - grade);
    for (let k = count - 1; k >= 0; k--) high[k] = Math.max(high[k]!, high[k + 1]! - grade);
    for (let pass = 0; pass < 6; pass++) high = high.map((h, k) => (k && k < count ? (high[k - 1]! + 2 * h + high[k + 1]!) / 4 : h));
  }
  const road = (x: number) => {
    const own = river(x);
    const q = Math.max(0, Math.min(count - 1e-6, (x / long) * count));
    const k = Math.floor(q);
    return (own ?? high[k]! + (high[k + 1]! - high[k]!) * (q - k)) * lift + over;
  };
  return {
    long,
    bends: path.bends.slice(1, -1).flatMap((x) => [x - 9, x, x + 9]),
    road,
    ground: (x, z) => ground(x, z) * lift,
    pool: POOL * lift,
    wet: n?.high ? [n.mid! - n.reach - 5, n.mid! + n.reach + 5] : [1, 0],
  };
}

// ───────────────────────────── on the map ─────────────────────────────

/** Bends a bridge drawn straight onto its line. */
function bend(g: THREE.BufferGeometry, path: Path) {
  const at = g.getAttribute("position").array as Float32Array;
  const turned = [g.getAttribute("normal"), g.getAttribute("swell")];
  const seen = new Map<number, ReturnType<Path["at"]>>();
  for (let i = 0; i < at.length / 3; i++) {
    const x = at[i * 3]!;
    let q = seen.get(x);
    if (!q) seen.set(x, (q = path.at(x)));
    const { p, d } = q;
    const z = at[i * 3 + 2]!;
    at[i * 3] = p[0] + d[1] * z;
    at[i * 3 + 2] = -(p[1] - d[0] * z);
    for (const a of turned) {
      const v = a!.array as Int8Array;
      const k = i * a!.itemSize;
      const [nx, nz] = [v[k]!, v[k + 2]!];
      v[k] = Math.round(d[0] * nx + d[1] * nz);
      v[k + 2] = Math.round(-d[1] * nx + d[0] * nz);
    }
  }
  g.computeBoundingSphere();
}

/** Triangles allowed: a named bridge spends what its members need, a long viaduct less, a ramp little. */
const budget = (b: Bridge) => (b.long > 250 ? 1500 : 300);

export function cityBridge(b: Bridge, land: Land): CityBridge {
  const path = new Path(lineOf(b));
  const n = NAMED[b.id] ?? common(b, path.long);
  const where = site(b, n, path, land);
  const f = new Fab(false, n ? 1 << 13 : 1 << 10);
  const s = structureOf(b);
  let main = path.long / 2;
  let [from, to] = [0, path.long];
  if (n) {
    const parts = assemble(n, where);
    drawNamed(f, n, where, parts, null);
    main = n.mid ?? main;
    [from, to] = [Math.min(0, parts[0]!.from), Math.max(path.long, parts.at(-1)!.to)];
  } else if (s.style === "arch") drawArch(f, s, where);
  else drawPlain(f, s, where, b.id, budget(b));
  const geometry = f.geometry();
  bend(geometry, path);
  const down = n?.decked ?? 0;
  const place = (x: number): V => {
    const { p } = path.at(x);
    return [p[0], where.road(x) - down, -p[1]];
  };
  const steps = Math.max(2, Math.round((to - from) / 12));
  return { geometry, top: place(main), road: Array.from({ length: steps + 1 }, (_, k) => place(from + ((to - from) * k) / steps)) };
}

export interface CityBridges {
  /** All of them, in the order of the records. One draw call, with any material that reads vertex colours. */
  geometry: THREE.BufferGeometry;
  /** First index and number of indices of each record, for `geometry.groups` or a hit test. */
  ranges: { start: number; count: number }[];
  /** The same bridges by squares of the map, each with bounds of its own, so that those out of view are not drawn. */
  squares(size: number): THREE.BufferGeometry[];
  tops: V[];
  roads: V[][];
  /**
   * Lets a material draw them on the map: slender members are never thinner than `pixels` on the screen, and `mark`
   * can tint any bridge. Keeps whatever the material's own `onBeforeCompile` does.
   */
  dress<M extends THREE.Material>(material: M, pixels?: number): M;
  /** Tints one bridge toward a colour (linear, 0..1), glowing by `glow`. Strength 0 gives its own paint back. */
  mark(record: number, colour: THREE.Color, strength: number, glow?: number): void;
  /** Call before drawing whenever the canvas changes size, with its height in device pixels. */
  resize(height: number): void;
}

/** The whole city's bridges in one geometry, built a few at a time. */
export const cityBridges = (records: readonly Bridge[], land: Land): Promise<CityBridges> => slowly(laying(records, land));

function* laying(records: readonly Bridge[], land: Land): Generator<void, CityBridges> {
  const all: CityBridge[] = [];
  for (const b of records) {
    all.push(cityBridge(b, land));
    yield;
  }
  const names = ["position", "normal", "color", "swell"] as const;
  const geometry = new THREE.BufferGeometry();
  const count = all.reduce((sum, c) => sum + c.geometry.getAttribute("position").count, 0);
  for (const name of names) {
    const first = all[0]!.geometry.getAttribute(name) as THREE.BufferAttribute;
    const into = new (first.array.constructor as new (n: number) => Float32Array)(count * first.itemSize);
    let at = 0;
    for (const c of all) {
      const from = c.geometry.getAttribute(name).array as Float32Array;
      into.set(from, at);
      at += from.length;
    }
    yield;
    geometry.setAttribute(name, new THREE.BufferAttribute(into, first.itemSize, first.normalized));
  }
  const owner = new Float32Array(count);
  const index = new Uint32Array(all.reduce((sum, c) => sum + c.geometry.index!.count, 0));
  const ranges: { start: number; count: number }[] = [];
  let [v, i] = [0, 0];
  for (const [k, c] of all.entries()) {
    const own = c.geometry.index!;
    const size = c.geometry.getAttribute("position").count;
    for (let q = 0; q < own.count; q++) index[i + q] = own.getX(q) + v;
    owner.fill(k, v, v + size);
    ranges.push({ start: i, count: own.count });
    v += size;
    i += own.count;
    c.geometry.dispose();
    if (k % 20 === 0) yield;
  }
  geometry.setAttribute("owner", new THREE.BufferAttribute(owner, 1));
  geometry.setIndex(new THREE.BufferAttribute(index, 1));
  geometry.computeBoundingSphere();

  const tints = new Float32Array(records.length * 8);
  const map = new THREE.DataTexture(tints, 2, records.length, THREE.RGBAFormat, THREE.FloatType);
  map.needsUpdate = true;
  const screen = { value: 1000 };
  return {
    geometry,
    ranges,
    squares(size) {
      const by = new Map<string, number[]>();
      all.forEach(({ top }, k) => {
        const id = [Math.floor(top[0] / size), Math.floor(top[2] / size)].join();
        by.set(id, [...(by.get(id) ?? []), k]);
      });
      const place = geometry.getAttribute("position");
      const p = new THREE.Vector3();
      return [...by.values()].map((some) => {
        const part = new THREE.BufferGeometry();
        for (const [name, a] of Object.entries(geometry.attributes)) part.setAttribute(name, a);
        const own = new Uint32Array(some.reduce((sum, k) => sum + ranges[k]!.count, 0));
        let at = 0;
        for (const k of some) {
          const { start, count } = ranges[k]!;
          own.set(index.subarray(start, start + count), at);
          at += count;
        }
        part.setIndex(new THREE.BufferAttribute(own, 1));
        const box = new THREE.Box3();
        for (const i of own) box.expandByPoint(p.fromBufferAttribute(place, i));
        part.boundingSphere = box.getBoundingSphere(new THREE.Sphere());
        // Slender members are drawn thicker from afar.
        part.boundingSphere.radius += 10;
        return part;
      });
    },
    tops: all.map((c) => c.top),
    roads: all.map((c) => c.road),
    dress(material, pixels = 0.9) {
      const before = material.onBeforeCompile;
      const key = material.customProgramCacheKey();
      material.customProgramCacheKey = () => `bridges:${key}`;
      material.onBeforeCompile = (s, r) => {
        before.call(material, s, r);
        Object.assign(s.uniforms, { cityTint: { value: map }, cityTall: screen, cityThin: { value: pixels } });
        s.vertexShader = s.vertexShader
          .replace("#include <common>", "#include <common>\nattribute vec4 swell;\nattribute float owner;\nuniform sampler2D cityTint;\nuniform float cityTall;\nuniform float cityThin;\nvarying vec4 vMark;\nvarying float vGlow;")
          .replace(
            "#include <begin_vertex>",
            `#include <begin_vertex>
vMark = texelFetch(cityTint, ivec2(0, int(owner + .5)), 0);
vGlow = texelFetch(cityTint, ivec2(1, int(owner + .5)), 0).r;
// Metres to a pixel at this distance.
float cityPixel = -(modelViewMatrix * vec4(transformed, 1.)).z * 2. / (projectionMatrix[1][1] * cityTall * length(modelViewMatrix[0].xyz));
transformed += swell.xyz * max(0., cityPixel * cityThin * .5 - swell.w * ${SWELL.toFixed(2)});`,
          );
        s.fragmentShader = s.fragmentShader
          .replace("#include <common>", "#include <common>\nvarying vec4 vMark;\nvarying float vGlow;")
          .replace("#include <color_fragment>", "#include <color_fragment>\ndiffuseColor.rgb = mix(diffuseColor.rgb, vMark.rgb, vMark.a);")
          .replace("#include <emissivemap_fragment>", "#include <emissivemap_fragment>\ntotalEmissiveRadiance += vMark.rgb * vGlow;");
      };
      return material;
    },
    mark(record, colour, strength, glow = 0) {
      tints.set([colour.r, colour.g, colour.b, strength, glow], record * 8);
      map.needsUpdate = true;
    },
    resize(height) {
      screen.value = height;
    },
  };
}

// ───────────────────────────── for the solver ─────────────────────────────

const LEVEL: Land = { ground: () => POOL - 4 };

/** A named bridge standing straight over still water, at its true height. */
function alone(id: string): { n: Named; where: Site; parts: Part[] } {
  const n = NAMED[id];
  if (!n) throw Error(`No bridge of its own for record ${id}`);
  const total = n.spans.reduce((sum, s) => sum + lengthOf(s), 0);
  const straight: Named = n.high ? { ...n, line: undefined, mid: n.into, into: n.into } : { ...n, line: undefined, mid: total / 2, into: total / 2, high: 26, reach: total / 2 };
  const path = new Path([
    [0, 0],
    [total, 0],
  ]);
  const record: Bridge = UNRATED.find((u) => u.id === id) ?? { id, name: "", over: "", built: 0, cars: 0, most: 0, daily: 0, posted: 0, long: total, at: [0, 0], deck: [] };
  const where = site(record, straight, path, LEVEL);
  // Level approaches, so that the whole bridge shows.
  const road = where.road;
  const ends: [number, number] = [straight.mid! - straight.reach, straight.mid! + straight.reach];
  where.road = (x) => road(Math.max(ends[0], Math.min(ends[1], x))) - Math.max(0, ends[0] - x, x - ends[1]) * 0.01;
  const parts = assemble(straight, where);
  const river = parts.filter((p) => p.span.as !== "girders" || p.span.haunch !== undefined);
  where.wet = river.length && n.high ? [river[0]!.from - 1, river.at(-1)!.to + 1] : [1, 0];
  // A river between banks, or for a bridge that has none under it, a dry valley.
  const [w0, w1] = where.wet;
  const wet = w1 > w0;
  where.ground = (x) => {
    if (wet) return POOL - 4 + Math.min(8, Math.max(0, w0 + 6 - x, x - w1 + 6) * 0.35);
    const t = Math.min(1, Math.abs((2 * x) / total - 1));
    return POOL + (where.road(x) - 1.6 - POOL) * t ** 2.2;
  };
  return { n: straight, where, parts };
}

/** What a lane of traffic is taken to weigh when members are sized, kg/m of bridge and metre of width. */
const TRAFFIC = 290;

export interface BridgePlanes {
  /** Name of each structure, and its planes from left to right. */
  parts: { as: string; from: number; to: number; planes: Plane[] }[];
  /** All the planes in order, as `makeBridge` numbers them. */
  planes: Plane[];
}

/** The planes of a named bridge, sized for their own weight and full traffic, for a solver to read with `arrays`. */
export function planesOf(id: string): BridgePlanes {
  const { n, parts } = alone(id);
  return { parts: fit(n, parts), planes: parts.flatMap((p) => p.built.map((b) => b.frame)) };
}
function fit(n: Named, parts: Part[]) {
  return parts.map((p) => {
    const planes = p.built.map((b) => b.frame);
    // Smithfield Street keeps the sizes on record.
    if (p.span.as !== "lens") {
      const stress = p.span.as === "arch" ? 6e6 : p.span.as === "sling" ? 180e6 : 110e6;
      const first = sized(planes[0]!, (TRAFFIC * n.wide) / planes.length, stress);
      for (const other of planes.slice(1)) first.members.forEach((m, e) => Object.assign(other.members[e]!, { area: m.area, inertia: m.inertia, mass: m.mass }));
    }
    return { as: p.span.as, from: p.from, to: p.to, planes };
  });
}

// ───────────────────────────── one of them, close to ─────────────────────────────

export interface Standing {
  group: THREE.Group;
  /** x from the left end of the spans, y from the map's floor. */
  parts: BridgePlanes["parts"];
  planes: Plane[];
  roadway: { from: number; to: number; height(x: number): number };
  /** `move` and `load` hold one array for each of `planes`. */
  set(pose: Partial<LivePose>): void;
  dispose(): void;
}

/** One of the named bridges with every member live. For the closest looks use `makeSmithfield` in `bridge-hero.ts`. */
export function makeBridge(o: { id: string; water?: boolean }): Standing {
  const { n, where, parts } = alone(o.id);
  const shown = fit(n, parts);
  const planes = shown.flatMap((p) => p.planes);
  const l = live(planes);
  const f = new Fab(true, 1 << 14);
  const hooks = { node: (p: number, i: number) => l.nodes[p]! + i, member: (p: number, e: number) => l.members[p]! + e };
  drawNamed(f, n, where, parts, hooks);
  // A double-decker is two records; standing alone it has both its roads.
  const under = Object.values(NAMED).find((m) => m.decked && m.line === NAMED[o.id]!.line);
  if (under) drawNamed(f, { ...n, decked: under.decked }, where, parts, hooks);
  const paint = steel(l);
  const group = new THREE.Group();
  const mesh = new THREE.Mesh(f.geometry(), paint);
  mesh.name = "bridge";
  mesh.castShadow = mesh.receiveShadow = true;
  mesh.customDepthMaterial = l.shadow;
  group.add(mesh);
  const w = n.wide / 2;
  const shade = `#${new THREE.Color(n.colour).lerp(new THREE.Color("#2b2620"), 0.62).getHexString()}`;
  // What the water mirrors: the deck in lengths that follow its rise, and the piers of the main spans.
  const steps = Array.from({ length: 6 }, (_, k): [number, number] => [(where.long * k) / 6, (where.long * (k + 1)) / 6]);
  const piers = [...new Set(parts.filter((p) => p.span.as !== "girders").flatMap((p) => p.built[0]!.seats.map((s) => s.join())))].map((s) => s.split(",").map(Number) as [number, number]);
  const water =
    o.water === false || where.wet[1] < where.wet[0]
      ? null
      : river([
          ...steps.map(([a, b]): Mirrored => ({ low: [a, Math.min(where.road(a), where.road(b)) - 2, -w], high: [b, Math.max(where.road(a), where.road(b)) + 0.4, w], colour: shade })),
          ...piers.slice(0, 8).map(([x, y]): Mirrored => ({ low: [x - 2, POOL - 1, n.planes[0]! - 2], high: [x + 2, y, n.planes.at(-1)! + 2], colour: "#7d776a" })),
        ]);
  if (water) {
    const plane = new THREE.Mesh(new THREE.PlaneGeometry(4000, 4000).rotateX(-Math.PI / 2).translate(where.long / 2, POOL, 0), water.material);
    plane.receiveShadow = true;
    plane.name = "river";
    group.add(plane);
  }
  const bank = new THREE.PlaneGeometry(where.long + 400, 700, 160, 1).rotateX(-Math.PI / 2).translate(where.long / 2, 0, 0);
  const p = bank.getAttribute("position");
  for (let i = 0; i < p.count; i++) p.setY(i, where.ground(Math.max(0, Math.min(where.long, p.getX(i))), 0));
  bank.computeVertexNormals();
  const grass = new THREE.Mesh(bank, new THREE.MeshStandardMaterial({ color: "#5f6242", roughness: 1 }));
  grass.receiveShadow = true;
  grass.name = "banks";
  if (o.water !== false) group.add(grass);
  return {
    group,
    parts: shown,
    planes,
    roadway: { from: 0, to: where.long, height: where.road },
    set: l.set,
    dispose() {
      group.traverse((c) => c instanceof THREE.Mesh && c.geometry.dispose());
      paint.dispose();
      grass.material.dispose();
      water?.material.dispose();
      l.dispose();
    },
  };
}

/** `option`: the id of a named record, then `loads` or `bend`. A 32-tonne truck crosses in twenty seconds. */
export function exhibit(option: string) {
  const words = option.split(/[ ,]+/).filter(Boolean);
  const id = words.find((w) => NAMED[w]) ?? "2382";
  const bridge = makeBridge({ id });
  const { from, to } = bridge.roadway;
  const solvers = bridge.parts.map((p) => new Solver(p.planes[0]!));
  const object = new THREE.Group();
  object.add(bridge.group);
  bridge.group.position.set(-(from + to) / 2, -POOL, 0);
  return {
    object,
    reach: (to - from) * 0.55,
    grounded: true,
    at(t: number) {
      const x = from + ((to - from) * t) / 20;
      const move: Float64Array[] = [];
      const load: Float64Array[] = [];
      bridge.parts.forEach((p, k) => {
        const s = solvers[k]!;
        const a = s.solve(s.live([-5.4, -2.2, 1.6, 3].map((d, i) => [x + d, i < 2 ? 5200 : 10800])));
        for (const plane of p.planes) {
          move.push(Float64Array.from(plane.nodes, (_, i) => a.move[i * 3 + 1]! / p.planes.length));
          load.push(Float64Array.from(plane.members, (m, e) => Math.max(-1, Math.min(1, a.force[e]! / p.planes.length / m.area / 8e6))));
        }
      });
      bridge.set({ move, load, scale: words.includes("bend") ? 300 : 1, show: words.includes("loads") ? 1 : 0 });
    },
  };
}
