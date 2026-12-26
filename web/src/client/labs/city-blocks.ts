/**
 * The buildings of Pittsburgh: the larger ones from their outlines and measured roofs, and the houses. In the map's
 * meters, like the ground.
 */
import * as THREE from "three";
import { noiseTexture } from "../../models/kit";
import { rng } from "../../models/maths";
import { still } from "../../models/still";
import type { House, Survey } from "./city-ground";
import { parts, type Building } from "./city-parts";
import { tops } from "./city-tops";
import { DICE, fronts, KINDS, type Kind, type Lamps } from "./city-walls";
import { MIRRORED } from "./city-water";

/**
 * The walls and the roof of a house. Its windows are worked out from the place on the wall: meters along it, meters up, a
 * number of its own, and its height. Far off, panes and wall go over into their mean.
 */
function walls(lamps: Lamps) {
  const m = new THREE.MeshStandardMaterial({ roughness: 0.88, metalness: 0 });
  m.customProgramCacheKey = () => "city-walls";
  m.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, { uLit: lamps, uNoise: { value: noiseTexture() } });
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nvarying vec4 vWall;\nvarying float vRoof;")
      .replace(
        "#include <begin_vertex>",
        `#include <begin_vertex>
vec3 size = vec3(length(instanceMatrix[0].xyz), length(instanceMatrix[1].xyz), length(instanceMatrix[2].xyz));
vWall = vec4(abs(normal.x) > .5 ? position.z * size.z : position.x * size.x, position.y * size.y, fract(instanceMatrix[3].x * .137 + instanceMatrix[3].z * .311) * 97., size.y);
vRoof = step(.2, normal.y);`,
      );
    s.fragmentShader = s.fragmentShader
      .replace(
        "#include <common>",
        `#include <common>
varying vec4 vWall;
varying float vRoof;
uniform float uLit;
uniform sampler2D uNoise;
${DICE}
float paneOf, onOf;
vec3 lampOf;`,
      )
      .replace(
        "#include <color_fragment>",
        `#include <color_fragment>
{
  float seed = floor(vWall.z);
  // A window every nine feet.
  vec2 bay = vec2(2.7, 2.75);
  vec2 q = vWall.xy / bay + vec2(.5, -.12);
  vec2 blur = fwidth(q), f = fract(q), id = floor(q);
  vec2 lo = vec2(.3, .26), hi = vec2(.7, .76);
  vec2 edge = smoothstep(lo - blur, lo + blur, f) * (1. - smoothstep(hi - blur, hi + blur, f));
  float far = smoothstep(.35, 1.1, max(blur.x, blur.y));
  paneOf = mix(edge.x * edge.y, (hi.x - lo.x) * (hi.y - lo.y), far) * (1. - vRoof) * step(0., vWall.y);
  // A mullion, and rooms of which some are brighter than others and all are brightest under the ceiling.
  float room = mix((.35 + .65 * dice(vec3(id.yx, seed + 3.))) * (.45 + .75 * f.y) * smoothstep(.02, .05, abs(f.x - .5) + blur.x), .62, far);
  float lit = uLit * mix(1., 1.5, dice(vec3(seed, id.y, 3.)));
  onOf = mix(step(1. - lit, dice(vec3(id, seed))), lit, far);
  lampOf = vec3(1., .66, .34) * room * 1.7;
  float worn = texture2D(uNoise, vWall.xy * vec2(.045, .02) + seed * .13).r;
  diffuseColor.rgb *= .8 + .4 * worn;
  float r = dice(vec3(seed, 9., 4.));
  vec3 shingle = r < .45 ? vec3(.105, .1, .1) : r < .75 ? vec3(.17, .145, .125) : r < .9 ? vec3(.2, .12, .1) : vec3(.27, .27, .27);
  diffuseColor.rgb = mix(diffuseColor.rgb, shingle * (.8 + .4 * worn), vRoof);
  diffuseColor.rgb = mix(diffuseColor.rgb, vec3(.035, .042, .05), paneOf);
}`,
      )
      .replace("#include <roughnessmap_fragment>", "#include <roughnessmap_fragment>\nroughnessFactor = mix(roughnessFactor, .16, paneOf);")
      .replace("#include <emissivemap_fragment>", "#include <emissivemap_fragment>\ntotalEmissiveRadiance += lampOf * paneOf * onOf;");
  };
  return m;
}

/** Red and buff brick, limestone, concrete, and the darker skins of the tall ones. */
const LOW = ["#8a4f3d", "#7b4636", "#96624a", "#a88b6a", "#b39c7c", "#a59f92", "#8d8a84", "#c0b7a4", "#6f5a4c"];
const HIGH = ["#a69c8a", "#b9ae98", "#8c8880", "#5a6068", "#434a52", "#7c6f62", "#9aa0a3", "#6b4a3c"];
/** The skins of towers that people know by sight, by a place inside each, and how their fronts are built. */
const KNOWN: [x: number, y: number, skin: string, kind: Kind][] = [
  [4260, 2927, "#4a3228", "piers"], // U.S. Steel Tower, in weathering steel
  [4162, 2736, "#8f9599", "piers"], // BNY Mellon Center
  [3512, 2806, "#7d8b94", "curtain"], // PPG Place, all mirror glass
  [3462, 3000, "#a98f85", "holes"], // Fifth Avenue Place, in pink granite
  [4223, 3064, "#b3a78f", "piers"], // Gulf Tower
  [4171, 2999, "#b8ab8e", "piers"], // Koppers Building
  [3924, 2615, "#b9b7b0", "curtain"], // Oxford Centre
  [7779, 3259, "#b7ab92", "piers"], // Cathedral of Learning, in Indiana limestone
];
/** How the others are built: shares of holes, piers and ribbons, the rest being curtain walls, up to a height in meters. */
const BUILT: [high: number, holes: number, piers: number, ribbons: number][] = [
  [26, 0.74, 0.12, 0.12],
  [60, 0.4, 0.3, 0.17],
  [Infinity, 0.12, 0.42, 0.16],
];

export function* towers(s: Survey, lamps: Lamps, light: boolean): Generator<void, THREE.Mesh[]> {
  const [at, up, color, wall, ends, index]: number[][] = [[], [], [], [], [], []];
  const [r, chance] = [rng(41), rng(67)];
  /** Its number with its kind in front, the colors of its walls and its roof, and its kind. One building keeps to one of each. */
  const skins = new Map<Building, [seed: number, wall: THREE.Color, roof: THREE.Color, kind: Kind]>();
  const skin = (b: Building) => {
    const had = skins.get(b);
    if (had) return had;
    const own = KNOWN.find(([x, y]) => Math.hypot(x - b.x, y - b.y) < 45);
    const from = b.high > 34 ? HIGH : LOW;
    const [, holes, piers, ribbons] = BUILT.find(([high]) => b.high < high)!;
    const draw = chance();
    const kind = own?.[3] ?? (draw < holes ? "holes" : draw < holes + piers ? "piers" : draw < holes + piers + ribbons ? "ribbons" : "curtain");
    const made: [number, THREE.Color, THREE.Color, Kind] = [
      1000 * KINDS[kind] + Math.floor(r() * 900) + 1,
      new THREE.Color(own?.[2] ?? from[Math.floor(r() * from.length)]!).multiplyScalar(own ? 1 : 0.86 + r() * 0.28),
      new THREE.Color(["#8b8a86", "#6e6c69", "#a7a49b", "#55534f"][Math.floor(r() * 4)]!),
      kind,
    ];
    skins.set(b, made);
    return made;
  };

  const above = tops();
  let n = 0;
  for (const { ring, high, building, walls: seen } of yield* parts(s.city.towers, s.land)) {
    // One with no wall of its own left stands whole within a taller one.
    if (!seen.length) continue;
    const { low, base } = building;
    const top = base + high;
    const [seed, c, roof, kind] = skin(building);
    for (const { a, b, from } of seen) {
      const l = Math.hypot(b[0] - a[0], b[1] - a[1]);
      const k = at!.length / 3;
      const [nx, nz] = [(b[1] - a[1]) / l, (b[0] - a[0]) / l];
      // A building counts the windows of all its walls from its middle. Short walls make a round one, and count along it.
      const long = l > 7;
      const start = long ? ((a[0] - building.x) * (b[0] - a[0]) + (a[1] - building.y) * (b[1] - a[1])) / l : from;
      for (const [p, u] of [[a, start], [b, start + l]] as const)
        for (const y of [low, top]) {
          at!.push(p[0], y, -p[1]);
          up!.push(nx, 0, nz);
          color!.push(c.r, c.g, c.b);
          wall!.push(u, y - base, seed + 0.5, building.high);
          ends!.push(long ? start : -1e4, long ? start + l : 1e4, high);
        }
      index!.push(k, k + 2, k + 1, k + 1, k + 2, k + 3);
      if (!light && l > 3 && high > 9 && (kind === "holes" || kind === "piers")) above.ledge(a, b, l, top, c);
    }
    above.roof(ring, top, high, c, !light);
    const k = at!.length / 3;
    for (const [x, y] of ring) {
      at!.push(x, top, -y);
      up!.push(0, 1, 0);
      color!.push(roof.r, roof.g, roof.b);
      wall!.push(x, y, seed + 0.5, building.high);
      ends!.push(0, 0, 0);
    }
    for (const f of THREE.ShapeUtils.triangulateShape(ring.map(([x, y]) => new THREE.Vector2(x, y)), [])) index!.push(...f.map((i) => k + i));
    if (++n % 25 === 0) yield;
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(at!, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(up!, 3));
  g.setAttribute("color", new THREE.Float32BufferAttribute(color!, 3));
  g.setAttribute("wall", new THREE.Float32BufferAttribute(wall!, 4));
  g.setAttribute("ends", new THREE.Float32BufferAttribute(ends!, 3));
  g.setIndex(index!);
  const mesh = new THREE.Mesh(still(g), fronts(lamps, light));
  mesh.castShadow = mesh.receiveShadow = true;
  mesh.name = "towers";
  mesh.layers.enable(MIRRORED);
  return [mesh, ...above.meshes()];
}

/** A house one unit long, wide and high, its ridge along x and its foot sunk for ground that slopes. */
function gable(): THREE.BufferGeometry {
  const eave = 0.64;
  const g = new THREE.BufferGeometry();
  const at: number[] = [];
  const quad = (a: number[], b: number[], c: number[], d: number[]) => at.push(...a, ...b, ...c, ...a, ...c, ...d);
  const [w, d, o] = [0.5, 0.5, 0.54];
  quad([-w, -0.5, d], [w, -0.5, d], [w, eave, d], [-w, eave, d]);
  quad([w, -0.5, -d], [-w, -0.5, -d], [-w, eave, -d], [w, eave, -d]);
  quad([w, -0.5, d], [w, -0.5, -d], [w, eave, -d], [w, eave, d]);
  quad([-w, -0.5, -d], [-w, -0.5, d], [-w, eave, d], [-w, eave, -d]);
  at.push(w, eave, d, w, eave, -d, w, 1, 0, -w, eave, -d, -w, eave, d, -w, 1, 0);
  const lip = eave - (0.04 * (1 - eave)) / d;
  quad([-o, lip, o], [o, lip, o], [o, 1, 0], [-o, 1, 0]);
  quad([o, lip, -o], [-o, lip, -o], [-o, 1, 0], [o, 1, 0]);
  g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  g.computeVertexNormals();
  return g;
}
const block = () => {
  const g = new THREE.BoxGeometry(1, 1.5, 1).translate(0, 0.25, 0).toNonIndexed();
  g.deleteAttribute("uv");
  return g;
};

const BRICK = ["#8b4c3a", "#7d4334", "#94573f", "#9c6d51", "#a98660", "#b9a98c", "#c9c2b2", "#d6d3c8", "#8f9498", "#6e7f86", "#a7a08c"];

/** Groups instances by squares of the map, so that those out of view are not drawn. Gives each mesh with what is in it. */
export function* squares<T extends { x: number; y: number }>(
  s: Survey,
  all: T[],
  across: number,
  shape: THREE.BufferGeometry,
  m: THREE.Material,
  put: (o: T, at: THREE.Object3D, color: THREE.Color) => void,
): Generator<void, { mesh: THREE.InstancedMesh; all: T[] }[]> {
  const by = new Map<number, T[]>();
  const size = s.city.wide / across;
  for (const o of all) {
    const k = Math.floor(o.y / size) * across + Math.floor(o.x / size);
    const some = by.get(k);
    if (some) some.push(o);
    else by.set(k, [o]);
  }
  yield;
  const [at, color] = [new THREE.Object3D(), new THREE.Color()];
  const out: { mesh: THREE.InstancedMesh; all: T[] }[] = [];
  for (const some of by.values()) {
    const mesh = new THREE.InstancedMesh(shape, m, some.length);
    for (let i = 0; i < some.length; i++) {
      put(some[i]!, at, color);
      at.updateMatrix();
      mesh.setMatrixAt(i, at.matrix);
      mesh.setColorAt(i, color);
      if (i % 300 === 299) yield;
    }
    mesh.computeBoundingSphere();
    mesh.receiveShadow = true;
    out.push({ mesh, all: some });
    yield;
  }
  return out;
}

export function* houses(s: Survey, lamps: Lamps, light: boolean): Generator<void, THREE.InstancedMesh[]> {
  const m = walls(lamps);
  const r = rng(8);
  const flat = (h: House) => h.high > 11 || Math.min(h.w, h.d) > 15;
  const put = (h: House, at: THREE.Object3D, color: THREE.Color) => {
    const [long, turn] = h.w >= h.d ? [h.w, h.turn] : [h.d, h.turn + Math.PI / 2];
    at.position.set(h.x, s.land(h.x, h.y), -h.y);
    at.rotation.set(0, turn, 0);
    // The record gives the eaves of most; the ridge stands higher.
    at.scale.set(long, flat(h) ? h.high : h.high * 1.22, Math.min(h.w, h.d));
    color.set(BRICK[Math.floor(r() ** 1.35 * BRICK.length)]!).multiplyScalar(0.82 + r() * 0.3);
  };
  const some = light ? s.houses.filter((h) => h.w * h.d > 105) : s.houses;
  const out = [...(yield* squares(s, some.filter((h) => !flat(h)), 5, gable(), m, put)), ...(yield* squares(s, some.filter(flat), 3, block(), m, put))].map((q) => q.mesh);
  for (const mesh of out) {
    mesh.castShadow = !light;
    mesh.name = "houses";
  }
  return out;
}
