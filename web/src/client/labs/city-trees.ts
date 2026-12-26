/**
 * Pittsburgh's trees, as thick on the ground as the public canopy map has them. From afar they are lumps of leaves; round
 * the place a scene looks at they are trees of the species that grow on its hillsides.
 */
import * as THREE from "three";
import { noiseTexture } from "../../models/kit";
import { rng } from "../../models/maths";
import { makeForest, prepareTrees, SPECIES, type ForestOptions, type Species } from "../../models/trees";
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
vec3 wCrown;`,
      )
      .replace(
        "#include <color_fragment>",
        `#include <color_fragment>
{
  vec2 g = vMap.xz / 8.2, home = floor(g);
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
  float tuft = texture2D(uNoise, vMap.xz * .11).g * .6 + texture2D(uNoise, vMap.zx * .29).b * .4;
  float gap = smoothstep(.0, .3, next - best);
  vec3 tone = mix(vec3(.82, .9, .74), vec3(1.34, 1.2, .92), own.y) * (.62 + .76 * tuft) * mix(.38, 1.08, gap) * mix(1.15, .8, best * best);
  if (own.z > .972) tone *= vec3(2.6, 1.25, .8);
  diffuseColor.rgb *= mix(vec3(.86, .87, .74), tone, seen);
  wCrown = vec3(off.x, 0., off.y) * 1.5 * seen + vec3(tuft - .5, 0., .5 - tuft) * .5 * seen;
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
/** They are grown this far from the place looked at, m. */
const GROVE = 340;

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
  /** Paints and grows the species. Wait for it once, before `near`. */
  ready(): Promise<void>;
  /** Grows the trees round a place. What it returns makes them look again as they do from afar. */
  near(x: number, y: number, reach: number): () => void;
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
  return (x, y) => !px[(clamp(Math.floor(height - y * k), 0, height - 1) * width + clamp(Math.floor(x * k), 0, width - 1)) * 4 + 3];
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
  const all: Tree[] = [];
  const cell = light ? 31 : 14;
  for (let v = cell / 2; v < city.tall; v += cell) {
    for (let u = cell / 2; u < city.wide; u += cell) {
      const [x, y] = [u + (r() - 0.5) * cell, v + (r() - 0.5) * cell];
      const c = s.cover(x, y);
      // In the thick of a wood only the crowns that rise above the rest are drawn one by one.
      if (r() > (c > 0.62 ? 0.4 : c * 1.25) || s.wet(x, y) || !free(x, y)) continue;
      const high = mix(8, 17, clamp(c * 0.8 + r() * 0.5)) * (light ? 1.25 : 1);
      all.push({ x, y, high, wide: high * mix(0.62, 0.95, r()) * (light ? 1.5 : 1), up: c > 0.62 ? 3.5 : 0 });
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
  /** Puts grown trees in the place of the crowns round a point. Call what it returns to take them out again. */
  const plant = (x: number, y: number, round: number) => {
    const some: [c: number, i: number, tree: Tree][] = [];
    crowns.forEach(({ mesh, all: own }, c) => {
      const { center, radius } = mesh.boundingSphere!;
      if (Math.hypot(center.x - x, center.z + y) > round + radius) return;
      own.forEach((t, i) => Math.hypot(t.x - x, t.y - y) < round && some.push([c, i, t]));
    });
    const grown = makeForest(
      some.map(([c, i, t]) => {
        // The same tree whenever a reader comes back.
        const species = KINDS[(c * 7 + i * 5) % KINDS.length]!;
        return { species, x: t.x, y: s.land(t.x, t.y), z: -t.y, yaw: (i * 2.4) % 6.28, height: SPECIES[species].height * clamp(t.high / 14, 0.55, 1.1) };
      }),
      GROWN,
    );
    for (const [c, i] of some) show(c, i, 1);
    grove.add(grown.group);
    return () => {
      for (const [c, i] of some) show(c, i, -1);
      grove.remove(grown.group);
      grown.dispose();
    };
  };
  return {
    parts: [...crowns.map((c) => c.mesh), roof, grove],
    async ready() {
      if (light) return;
      await prepareTrees(KINDS, GROWN);
      // A few on the Point from the start, so that the graphics card knows them before a reader comes close.
      plant(3010, 2790, 60);
    },
    near(x, y, reach) {
      const some = crowns.flatMap(({ mesh }, c) => {
        const { center } = mesh.boundingSphere!;
        return Math.hypot(center.x - x, center.z + y) < reach + (light ? 60 : 390) ? [c] : [];
      });
      const each = (by: 1 | -1) => some.forEach((c) => (crowns[c]!.mesh.geometry = (close[c]! += by) ? finer : coarse));
      each(1);
      const fell = light ? undefined : plant(x, y, GROVE);
      return () => {
        each(-1);
        fell?.();
      };
    },
  };
}
