/**
 * Pittsburgh's trees, as thick on the ground as the public canopy map has them. From afar they are lumps of leaves; round
 * the place a scene looks at they are trees of the species that grow on its hillsides.
 */
import * as THREE from "three";
import { noiseTexture } from "../../models/kit";
import { rng } from "../../models/maths";
import { slowly } from "../../models/slowly";
import { type Forest, type ForestOptions, makeForest, type Placement, prepareTrees, SPECIES, type Species } from "../../models/trees";
import { points } from "../../records";
import { squares } from "./city-blocks";
import type { Survey, XY } from "./city-ground";
import { clamp, mix } from "./stage";
import { paper } from "../../models/paper";

/** Leaves from a way off: lumps of light and shade. */
function leaves(): THREE.MeshStandardMaterial {
  const m = new THREE.MeshStandardMaterial({ color: "#fff", roughness: 0.95, metalness: 0, envMapIntensity: 0.7 });
  m.customProgramCacheKey = () => "city-leaves";
  m.onBeforeCompile = (s) => {
    s.uniforms.uNoise = { value: noiseTexture() };
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nvarying vec3 vMap;\nvarying float vUp;")
      .replace("#include <begin_vertex>", "#include <begin_vertex>\nvUp = position.y;\n#ifdef USE_INSTANCING\nvMap = (instanceMatrix * vec4(position, 1.)).xyz;\n#else\nvMap = position;\nvUp = .6;\n#endif");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", "#include <common>\nvarying vec3 vMap;\nvarying float vUp;\nuniform sampler2D uNoise;")
      .replace(
        "#include <color_fragment>",
        `#include <color_fragment>
float leaf = texture2D(uNoise, vMap.xz * .09 + vMap.y * .05).g * .55 + texture2D(uNoise, vMap.zy * .21 + vMap.x * .13).b * .45;
diffuseColor.rgb *= (.35 + 1.3 * leaf) * mix(.45, 1.05, smoothstep(-.1, .8, vUp));
#ifdef USE_INSTANCING
// A crown ends in sprays of leaves, not in an edge.
if (abs(dot(normalize(vNormal), normalize(vViewPosition))) < .62 * texture2D(uNoise, vMap.xy * .31 + vMap.z * .23).b - .08) discard;
#endif`,
      );
  };
  return m;
}

/**
 * A wood seen from above: crown beside crown, 6 to 11 m wide, each a dome with its own green, dark where they meet. The
 * shader finds the crown a point lies in, so that the wood needs no more triangles than its outline.
 */
function canopy(): THREE.MeshStandardMaterial {
  const m = new THREE.MeshStandardMaterial({ name: "canopy", color: "#fff", vertexColors: true, roughness: 0.95, metalness: 0, envMapIntensity: 0.7 });
  m.customProgramCacheKey = () => "city-canopy";
  m.onBeforeCompile = (s) => {
    s.uniforms.uNoise = { value: noiseTexture() };
    s.vertexShader = s.vertexShader.replace("#include <common>", "#include <common>\nvarying vec3 vMap;").replace("#include <begin_vertex>", "#include <begin_vertex>\nvMap = position;");
    s.fragmentShader = s.fragmentShader
      .replace(
        "#include <common>",
        `#include <common>
varying vec3 vMap;
uniform sampler2D uNoise;
vec3 dice3(vec2 p) { vec3 q = fract(vec3(p.xyx) * vec3(.1031, .1030, .0973)); q += dot(q, q.yxz + 33.33); return fract((q.xxy + q.yzz) * q.zyx); }
float tuftAt(vec2 p) { return texture2D(uNoise, p * .11).g * .4 + texture2D(uNoise, p.yx * .29).b * .35 + texture2D(uNoise, p * .83).g * .25; }
vec3 wCrown;`,
      )
      .replace(
        "#include <color_fragment>",
        `#include <color_fragment>
{
  // No crown has a straight edge: the limbs of one reach in between those of the next.
  vec2 bent = vMap.xz + (texture2D(uNoise, vMap.xz * .043).rg - .5) * 7. + (texture2D(uNoise, vMap.zx * .21).gb - .5) * 3.4;
  vec2 g = bent / 8.2, home = floor(g);
  float best = 9., next = 9.;
  vec2 off = vec2(0.);
  vec3 own = vec3(.5);
  for (int j = -1; j <= 1; j++) for (int i = -1; i <= 1; i++) {
    vec2 cell = home + vec2(i, j);
    vec3 k = dice3(cell);
    vec2 to = g - cell - .5 - (k.xy - .5) * .8;
    float d = length(to) / mix(.62, 1., k.z);
    if (d < best) { next = best; best = d; off = to; own = k; } else next = min(next, d);
  }
  // Crowns melt into one tone where a pixel holds more than one of them.
  float seen = 1. - smoothstep(.25, .9, length(fwidth(g)));
  float tuft = tuftAt(vMap.xz);
  // Sprays of leaves catch the light on one side, so a crown isn't smooth either.
  vec2 lean = vec2(tuft - tuftAt(vMap.xz + vec2(.45, 0.)), tuft - tuftAt(vMap.xz + vec2(0., .45)));
  float gap = smoothstep(-.12, .34, next - best + (tuft - .5) * .7);
  vec3 tone = mix(vec3(.82, .9, .74), vec3(1.34, 1.2, .92), own.y) * (.3 + 1.4 * tuft) * mix(.42, 1.06, gap) * mix(1.15, .8, best * best);
  if (own.z > .972) tone *= vec3(2.6, 1.25, .8);
  diffuseColor.rgb *= mix(vec3(.86, .87, .74), tone, seen);
  wCrown = (vec3(off.x, 0., off.y) * 1.3 - vec3(lean.x, 0., lean.y) * 4.) * seen;
}`,
      )
      .replace("#include <normal_fragment_begin>", "#include <normal_fragment_begin>\nnormal = normalize(normal + mat3(viewMatrix) * wCrown);");
  };
  return m;
}

interface Tree {
  x: number;
  y: number;
  /** Height, width of the crown, and how far it stands out of the wood round it. */
  high: number;
  wide: number;
  up: number;
}
/** Oak, maple and cherry in late summer, and a few that turn early. */
const GREENS = ["#46562a", "#4f5f2d", "#3f5129", "#59652f", "#384a27", "#5f6a33", "#4a5c30"];
const TURNED = ["#a08a35", "#a8702f"];
const KINDS: Species[] = ["redoak", "redmaple", "blackcherry", "whiteoak"];
const GROWN: ForestOptions = { small: true, lod: "far", variants: 1, smooth: true };
/** They are grown this far from a place that is looked at from nowhere in particular, m. */
const GROVE = 340;
/**
 * Round a view, whole woods are grown: full trees this near to the camera or its subject, m, then some with a quarter of
 * the leaves, and out to the last distance tufts with a tenth, that throw no shadows.
 */
const RINGS: Record<"phone" | "desk", [ForestOptions, number][]> = {
  phone: [
    [GROWN, 75],
    [{ ...GROWN, lod: "speck", shadows: false, share: 0.62 }, 230],
    [{ ...GROWN, lod: "mote", shadows: false, share: 0.62 }, 560],
  ],
  desk: [
    [GROWN, 130],
    [{ ...GROWN, lod: "speck" }, 330],
    [{ ...GROWN, lod: "mote", shadows: false, share: 0.62 }, 620],
  ],
};
/** The map is searched for trees in squares of this size, m. */
const CELL = 14;
/** How far the painted roof of a wood goes down where its trees are grown, m: under the ground wherever it was. */
const DEEP = 20;

function crown(detail: number): THREE.BufferGeometry {
  const g = new THREE.IcosahedronGeometry(0.5, detail);
  const p = g.getAttribute("position");
  const v = new THREE.Vector3();
  for (let i = 0; i < p.count; i++) {
    v.fromBufferAttribute(p, i);
    const k = 1 + 0.34 * Math.sin(v.x * 11.1 + v.y * 6.3 + 0.6) * Math.cos(v.z * 10.3 - v.y * 7.1);
    p.setXYZ(i, v.x * k, (v.y > 0 ? v.y * 0.95 : v.y * 0.75) * k + 0.4, v.z * k);
  }
  g.deleteAttribute("uv");
  // Round normals, not those of its flat faces.
  const n = g.getAttribute("normal");
  for (let i = 0; i < n.count; i++) {
    v.fromBufferAttribute(p, i).setY(v.y - 0.3).normalize();
    n.setXYZ(i, v.x, v.y, v.z);
  }
  return g;
}

export interface Trees {
  parts: THREE.Object3D[];
  /** Paints and grows the species. Wait for it once, before `near`. `visits`: whether views will be given to that. */
  ready(visits: boolean): Promise<void>;
  /**
   * Grows the trees round a place. Given a view of it, whole woods, but no tree in its way. What it returns makes them look
   * again as they do from afar.
   */
  near(x: number, y: number, reach: number, view?: View): Generator<void, () => void>;
  /** Takes away what stands in the way of a view. What it returns puts it back. */
  open(view: View): () => void;
}

/** A camera and what it looks at, on the map: x east, y up from its floor, z south. */
export interface View {
  eye: THREE.Vector3;
  at: THREE.Vector3;
}
/** Whether a tree hides the subject from the camera, or stands right in front of it. */
function inTheWay({ eye, at }: View, x: number, y: number, top: number, wide: number): boolean {
  const [dx, dz] = [at.x - eye.x, at.z - eye.z];
  const long = Math.hypot(dx, dz) || 1;
  const along = ((x - eye.x) * dx + (-y - eye.z) * dz) / long;
  if (along < -wide || along > long - 12) return false;
  const across = Math.abs((x - eye.x) * dz - (-y - eye.z) * dx) / long;
  // It may stand at the sides and reach into the lowest part of the picture.
  return across < wide / 2 + 4 + Math.max(0, along) * 0.17 && top > mix(eye.y, at.y, clamp(along / long)) - Math.max(5, along * 0.13);
}

/** Where a tree can stand: not on a street or a building, nor right under a bridge. */
function* clearings(s: Survey): Generator<void, (x: number, y: number) => boolean> {
  const { city } = s;
  const canvas = paper(2048, Math.round((2048 * city.tall) / city.wide));
  const { width, height } = canvas;
  const g = canvas.getContext("2d", { willReadFrequently: true })!;
  const k = width / city.wide;
  g.setTransform(k, 0, 0, -k, 0, height);
  g.strokeStyle = g.fillStyle = "#f00";
  const trace = (v: readonly XY[]) => v.forEach(([x, y], i) => (i ? g.lineTo(x, y) : g.moveTo(x, y)));
  const stroke = (v: readonly XY[], wide: number) => {
    g.lineWidth = wide;
    g.beginPath();
    trace(v);
    g.stroke();
  };
  let n = 0;
  for (const w of s.ways) {
    stroke(w.line, w.wide + 5);
    if (++n % 200 === 0) yield;
  }
  for (const b of city.bridges) stroke(points(b.deck), 26);
  yield;
  for (const t of city.towers) {
    g.beginPath();
    trace(points(t, 1));
    g.fill();
    if (++n % 300 === 0) yield;
  }
  for (const h of s.houses) {
    const [c, d] = [Math.cos(h.turn), Math.sin(h.turn)];
    g.setTransform(k * c, -k * d, -k * d, -k * c, h.x * k, height - h.y * k);
    g.fillRect(-h.w / 2, -h.d / 2, h.w, h.d);
    if (++n % 2000 === 0) yield;
  }
  yield;
  const px = g.getImageData(0, 0, width, height).data;
  const taken = new Uint8Array(width * height);
  for (let i = 0; i < taken.length; i++) taken[i] = px[i * 4 + 3]!;
  return (x, y) => !taken[clamp(Math.floor(height - y * k), 0, height - 1) * width + clamp(Math.floor(x * k), 0, width - 1)];
}

/** The woods themselves: one lumpy roof of leaves over the ground, that comes down to it at the edges. */
function* woods(s: Survey, step: number): Generator<void, THREE.BufferGeometry> {
  const { city } = s;
  const r = rng(31);
  const [nx, ny] = [Math.floor(city.wide / step), Math.floor(city.tall / step)];
  const [at, tint, index]: [number[], number[], number[]] = [[], [], []];
  const place = new Int32Array((nx + 1) * (ny + 1)).fill(-1);
  const c = new THREE.Color();
  const thick = (x: number, y: number) => clamp((s.cover(x, y) - 0.5) / 0.16);
  const corner = (i: number, j: number) => {
    const q = j * (nx + 1) + i;
    if (place[q]! >= 0) return place[q]!;
    const [x, y] = [(i + (r() - 0.5) * 0.85) * step, (j + (r() - 0.5) * 0.85) * step];
    const t = s.wet(x, y) ? 0 : thick(x, y);
    at.push(x, s.land(x, y) + (t ? t * (8 + r() * 4.5) : -1.5), -y);
    c.set(GREENS[Math.floor(r() * GREENS.length)]!).multiplyScalar(0.8 + r() * 0.3);
    tint.push(c.r, c.g, c.b);
    return (place[q] = at.length / 3 - 1);
  };
  for (let j = 0; j < ny; j++) {
    for (let i = 0; i < nx; i++) {
      if (thick((i + 0.5) * step, (j + 0.5) * step) < 0.25) continue;
      const [a, b, d, e] = [corner(i, j), corner(i + 1, j), corner(i, j + 1), corner(i + 1, j + 1)];
      if ((i + j) % 2) index.push(a, b, d, b, e, d);
      else index.push(a, b, e, a, e, d);
    }
    if (j % 12 === 0) yield;
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  g.setAttribute("color", new THREE.Float32BufferAttribute(tint, 3));
  g.setIndex(index);
  g.computeVertexNormals();
  return g;
}

export function* trees(s: Survey, light: boolean): Generator<void, Trees> {
  const { city } = s;
  const free = yield* clearings(s);
  yield;
  const r = rng(77);
  /** The tree in a square of the map, if there is one. */
  const seed = (r: () => number, cell: number, u: number, v: number): Tree | undefined => {
    const [x, y] = [u + (r() - 0.5) * cell, v + (r() - 0.5) * cell];
    const c = s.cover(x, y);
    // In the thick of a wood only the crowns that rise above the rest are drawn one by one.
    if (r() > (c > 0.62 ? 0.4 : c * 1.25) || s.wet(x, y) || !free(x, y)) return;
    const high = mix(8, 17, clamp(c * 0.8 + r() * 0.5));
    return { x, y, high, wide: high * mix(0.62, 0.95, r()), up: c > 0.62 ? 3.5 : 0 };
  };
  /** The tree that a square in the thick of a wood has for certain, if there is room. */
  const within = (r: () => number, i: number, j: number): Tree | undefined => {
    const [x, y] = [(i + r()) * CELL, (j + r()) * CELL];
    if (s.cover(x, y) < 0.56 || s.wet(x, y) || !free(x, y)) return;
    return { x, y, high: mix(9, 15, r()), wide: 0, up: 0 };
  };
  const all: Tree[] = [];
  // A phone's stand farther apart from afar, and are larger for it.
  const cell = light ? 31 : CELL;
  for (let v = cell / 2; v < city.tall; v += cell) {
    for (let u = cell / 2; u < city.wide; u += cell) {
      const t = seed(r, cell, u, v);
      if (t) all.push(light ? { ...t, high: t.high * 1.25, wide: t.wide * 1.25 * 1.5 } : t);
    }
    yield;
  }
  const [coarse, finer] = [crown(0), crown(1)];
  const crowns = yield* squares(s, all, 12, coarse, leaves(), (t, at, color) => {
    at.position.set(t.x, s.land(t.x, t.y) + t.up + t.high * 0.12, -t.y);
    at.rotation.set(0, r() * 6.28, 0);
    at.scale.set(t.wide, t.high, t.wide);
    const few = r() > 0.965;
    color.set(few ? TURNED[Math.floor(r() * 2)]! : GREENS[Math.floor(r() * GREENS.length)]!).multiplyScalar(0.8 + r() * 0.45);
  });
  const roof = new THREE.Mesh(yield* woods(s, light ? 48 : 20), canopy());
  const grove = new THREE.Group();
  for (const mesh of [...crowns.map((c) => c.mesh), roof]) {
    mesh.castShadow = !light;
    mesh.receiveShadow = true;
    mesh.name = "trees";
  }

  const kept = crowns.map(({ mesh }) => mesh.instanceMatrix.array.slice());
  /** How many of the places being looked at have a crown hidden, or a square of crowns finer. */
  const hidden = crowns.map(({ all: own }) => new Uint8Array(own.length));
  const close = new Uint8Array(crowns.length);
  const show = (c: number, i: number, by: 1 | -1) => {
    const { mesh } = crowns[c]!;
    const at = mesh.instanceMatrix.array;
    hidden[c]![i]! += by;
    if (hidden[c]![i]) at.fill(0, i * 16, i * 16 + 16);
    else for (let k = i * 16; k < i * 16 + 16; k++) at[k] = kept[c]![k]!;
    mesh.instanceMatrix.needsUpdate = true;
  };
  /** The crowns round a point that something is true of. */
  const which = (x: number, y: number, round: number, holds = (_: Tree) => true) => {
    const some: [c: number, i: number, tree: Tree][] = [];
    crowns.forEach(({ mesh, all: own }, c) => {
      const { center, radius } = mesh.boundingSphere!;
      if (Math.hypot(center.x - x, center.z + y) > round + radius) return;
      own.forEach((t, i) => Math.hypot(t.x - x, t.y - y) < round && holds(t) && some.push([c, i, t]));
    });
    return some;
  };
  // The same tree whenever a reader comes back.
  const placed = (t: Tree, kind: number, turn: number): Placement & { height: number; y: number } => {
    const species = KINDS[kind % KINDS.length]!;
    return { species, x: t.x, y: s.land(t.x, t.y), z: -t.y, yaw: (turn * 2.4) % 6.28, height: SPECIES[species].height * clamp(t.high / 14, 0.55, 1.1) };
  };
  const roofs = roof.geometry.getAttribute("position") as THREE.BufferAttribute;
  /** How many of the places being looked at have this corner of the woods' roof in the ground. */
  const sunk = new Uint8Array(roofs.count);
  /** Lowers the roof of leaves round a place where the woods are grown. */
  const sink = (x: number, y: number, round: number, by: 1 | -1) => {
    let [first, last] = [roofs.count, -1];
    for (let i = 0; i < sunk.length; i++) {
      if (Math.hypot(roofs.getX(i) - x, roofs.getZ(i) + y) > round) continue;
      const was = sunk[i]!;
      sunk[i] = was + by;
      if (!was === !sunk[i]) continue;
      roofs.setY(i, roofs.getY(i) - by * DEEP);
      first = Math.min(first, i);
      last = i;
    }
    if (last < first) return;
    roofs.addUpdateRange(first * 3, (last - first + 1) * 3);
    roofs.needsUpdate = true;
  };
  /** Every tree round a place, as thick as a computer has them from the start, and one in every square of a wood. */
  function* grown(x: number, y: number, round: number, from: readonly [c: number, i: number, tree: Tree][]): Generator<void, Placement[]> {
    const out: (Placement & { height: number; y: number })[] = [];
    const has = new Set<number>();
    const square = (i: number, j: number) => j * 4096 + i;
    // The trees that a computer showed as crowns stay where they were.
    if (!light) {
      for (const [c, i, t] of from) {
        out.push(placed(t, c * 7 + i * 5, i));
        has.add(square(Math.floor(t.x / CELL), Math.floor(t.y / CELL)));
      }
    }
    for (let j = Math.max(0, Math.floor((y - round) / CELL)); j <= Math.min(y + round, city.tall) / CELL; j++) {
      for (let i = Math.max(0, Math.floor((x - round) / CELL)); i <= Math.min(x + round, city.wide) / CELL; i++) {
        if (has.has(square(i, j))) continue;
        const own = rng(i * 7919 + j * 104_729);
        const t = (light && seed(own, CELL, (i + 0.5) * CELL, (j + 0.5) * CELL)) || within(own, i, j);
        if (t && Math.hypot(t.x - x, t.y - y) < round) out.push(placed(t, i * 7 + j * 5, i + j));
      }
      if (j % 12 === 0) yield;
    }
    return out;
  }
  /** Puts grown trees in the place of the crowns round a point. Call what it returns to take them out again. */
  function* plant(x: number, y: number, round: number, view?: View): Generator<void, () => void> {
    const some = which(x, y, round);
    const forests: Forest[] = [];
    if (view) {
      const { eye } = view;
      const rings = RINGS[light ? "phone" : "desk"];
      const lists = rings.map((): Placement[] => []);
      for (const p of yield* grown(x, y, round, some)) {
        const k = p.height! / SPECIES[p.species].height;
        if (inTheWay(view, p.x, -p.z, p.y! + p.height!, SPECIES[p.species].crown * 2 * k)) continue;
        const away = Math.min(Math.hypot(p.x - x, p.z + y), Math.hypot(p.x - eye.x, p.z - eye.z));
        const ring = rings.findIndex(([, far], i) => away < far || i === rings.length - 1);
        lists[ring]!.push({ ...p, dim: rings[ring]![0].share });
      }
      yield;
      for (const [i, [how]] of rings.entries()) {
        forests.push(makeForest(lists[i]!, how));
        yield;
      }
      sink(x, y, round, 1);
    } else forests.push(makeForest(some.map(([c, i, t]) => placed(t, c * 7 + i * 5, i)), GROWN));
    for (const [c, i] of some) show(c, i, 1);
    for (const f of forests) grove.add(f.group);
    return () => {
      if (view) sink(x, y, round, -1);
      for (const [c, i] of some) show(c, i, -1);
      for (const f of forests) {
        grove.remove(f.group);
        f.dispose();
      }
    };
  }
  return {
    parts: [...crowns.map((c) => c.mesh), roof, grove],
    async ready(visits) {
      if (light && !visits) return;
      await Promise.all((visits ? RINGS[light ? "phone" : "desk"].map(([how]) => how) : [GROWN]).map((how) => prepareTrees(KINDS, how)));
      // A few on the Point from the start, so that the graphics card knows them before a reader comes close.
      await slowly(plant(3010, 2790, 60));
    },
    open(view) {
      const { eye, at } = view;
      const blocks = (t: Tree) => inTheWay(view, t.x, t.y, s.land(t.x, t.y) + t.up + t.high, t.wide);
      const some = which((eye.x + at.x) / 2, -(eye.z + at.z) / 2, eye.distanceTo(at) / 2 + 20, blocks);
      for (const [c, i] of some) show(c, i, 1);
      return () => {
        for (const [c, i] of some) show(c, i, -1);
      };
    },
    *near(x, y, reach, view) {
      const grownTo = view ? RINGS[light ? "phone" : "desk"].at(-1)![1] : GROVE;
      // Behind the grown trees the crowns are rounder than those of the rest of the city.
      const rounder = view ? grownTo + 500 : reach + (light ? 60 : 390);
      const some = crowns.flatMap(({ mesh }, c) => {
        const { center } = mesh.boundingSphere!;
        return Math.hypot(center.x - x, center.z + y) < rounder ? [c] : [];
      });
      const each = (by: 1 | -1) => some.forEach((c) => (crowns[c]!.mesh.geometry = (close[c]! += by) ? finer : coarse));
      each(1);
      // On a phone only for a view that says where it is seen from.
      const fell = light && !view ? undefined : yield* plant(x, y, grownTo, view);
      return () => {
        each(-1);
        fell?.();
      };
    },
  };
}
