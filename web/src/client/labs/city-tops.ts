/**
 * What the larger buildings carry above the outlines that were measured: the ledge that ends an older wall, and on the
 * roofs the lift houses, the plant rooms and the fans and coolers. Which stands where is ours. Meters.
 */
import * as THREE from "three";
import { noiseTexture } from "../../models/kit";
import { rng } from "../../models/maths";
import { still } from "../../models/still";
import type { XY } from "./city-ground";
import { area, within } from "./city-parts";
import { clamp, mix } from "./stage";

type Point = readonly [x: number, y: number, z: number];

/** Gathers plain faces of one color each into a single shape. */
function faces() {
  const [at, up, color, index]: number[][] = [[], [], [], []];
  return {
    /** Its corners go against the clock as seen from in front. */
    add(c: THREE.Color, n: Point, ...corners: Point[]) {
      const k = at!.length / 3;
      for (const p of corners) {
        at!.push(...p);
        up!.push(...n);
        color!.push(c.r, c.g, c.b);
      }
      index!.push(k, k + 1, k + 2, k, k + 2, k + 3);
    },
    mesh(name: string, m: THREE.Material) {
      const g = new THREE.BufferGeometry();
      for (const [key, v] of [["position", at], ["normal", up], ["color", color]] as const) g.setAttribute(key, new THREE.Float32BufferAttribute(v!, 3));
      g.setIndex(index!);
      const mesh = new THREE.Mesh(still(g), m);
      mesh.name = name;
      mesh.receiveShadow = true;
      return mesh;
    },
  };
}

/** Stone and sheet metal, streaked by the rain. */
function weathered() {
  const m = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.82 });
  m.customProgramCacheKey = () => "city-tops";
  m.onBeforeCompile = (s) => {
    s.uniforms.uNoise = { value: noiseTexture() };
    s.vertexShader = s.vertexShader.replace("#include <common>", "#include <common>\nvarying vec2 vWeather;").replace("#include <begin_vertex>", "#include <begin_vertex>\nvWeather = vec2(position.x + position.z, position.y);");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", "#include <common>\nvarying vec2 vWeather;\nuniform sampler2D uNoise;")
      .replace("#include <color_fragment>", "#include <color_fragment>\ndiffuseColor.rgb *= (.8 + .4 * texture2D(uNoise, vWeather * vec2(.045, .02)).r) * (.88 + .24 * texture2D(uNoise, vWeather * vec2(.31, .03)).r);");
  };
  return m;
}

const TRIM = new THREE.Color("#b9ae98");
const METAL = ["#a9acad", "#8d9193", "#c4c5c1", "#6f7375"].map((v) => new THREE.Color(v));

export function tops() {
  const [ledges, gear, lay] = [faces(), faces(), rng(29)];
  const tone = new THREE.Color();
  return {
    /** Stands out over the street by 45 cm along the wall from `a` to `b`, `l` long. */
    ledge(a: XY, b: XY, l: number, top: number, c: THREE.Color) {
      const out = 0.45;
      const [ux, uy] = [((b[0] - a[0]) * out) / l, ((b[1] - a[1]) * out) / l];
      // Past the corners by as much, where the next one meets it.
      const [px, py, qx, qy] = [a[0] - ux, a[1] - uy, b[0] + ux, b[1] + uy];
      const [y0, y1] = [top - 0.55, top + 0.2];
      const front = (x: number, y: number, h: number): Point => [x + uy, h, ux - y];
      const back = (x: number, y: number, h: number): Point => [x - uy, h, -ux - y];
      tone.copy(c).lerp(TRIM, 0.5);
      ledges.add(tone, [uy / out, 0, ux / out], front(px, py, y0), front(qx, qy, y0), front(qx, qy, y1), front(px, py, y1));
      ledges.add(tone, [0, 1, 0], front(px, py, y1), front(qx, qy, y1), back(qx, qy, y1), back(px, py, y1));
      ledges.add(tone, [0, -1, 0], [px, y0, -py], [qx, y0, -qy], front(qx, qy, y0), front(px, py, y0));
    },
    /** Everything square with the longest wall. With `small`, the fans and coolers too. */
    roof(ring: readonly XY[], top: number, high: number, c: THREE.Color, small: boolean) {
      const wide = area(ring);
      let [ux, uy, long] = [1, 0, 0];
      ring.forEach((a, i) => {
        const b = ring[(i + 1) % ring.length]!;
        const l = Math.hypot(b[0] - a[0], b[1] - a[1]);
        if (l > long) [ux, uy, long] = [(b[0] - a[0]) / l, (b[1] - a[1]) / l, l];
      });
      const [xs, ys] = [ring.map((p) => p[0]), ring.map((p) => p[1])];
      const [x0, x1, y0, y1] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
      const put = (w: number, d: number, h: number, skin: THREE.Color, middle: boolean, tries: number) => {
        for (let i = 0; i < tries; i++) {
          const [x, y] = middle && !i ? [(x0 + x1) / 2, (y0 + y1) / 2] : [mix(x0, x1, lay()), mix(y0, y1, lay())];
          const corners = (more: number) =>
            ([[-1, -1], [1, -1], [1, 1], [-1, 1]] as const).map(([i, k]): XY => {
              const [e, f] = [i * (w / 2 + more), k * (d / 2 + more)];
              return [x + ux * e - uy * f, y + uy * e + ux * f];
            });
          // A way round it has to be left.
          if (!corners(1.2).every((p) => within(p, ring))) continue;
          const spots = corners(0);
          spots.forEach((p, k) => {
            const q = spots[(k + 1) % 4]!;
            const l = Math.hypot(q[0] - p[0], q[1] - p[1]);
            gear.add(skin, [(q[1] - p[1]) / l, 0, (q[0] - p[0]) / l], [p[0], top, -p[1]], [q[0], top, -q[1]], [q[0], top + h, -q[1]], [p[0], top + h, -p[1]]);
          });
          gear.add(skin, [0, 1, 0], ...spots.map((p): Point => [p[0], top + h, -p[1]]));
          return;
        }
      };
      const side = Math.sqrt(wide);
      if (high > 14 && wide > 220)
        put(clamp(side * mix(0.3, 0.5, lay()), 5, 24), clamp(side * mix(0.2, 0.35, lay()), 4, 15), high > 45 ? mix(4.5, 6.5, lay()) : mix(3, 4, lay()), tone.copy(c).multiplyScalar(0.8), true, 4);
      for (let i = small ? Math.min(7, Math.floor(wide / 260)) : 0; i > 0; i--)
        put(mix(2, 5.5, lay()), mix(1.6, 2.8, lay()), mix(1.2, 2.3, lay()), METAL[Math.floor(lay() * METAL.length)]!, false, 3);
    },
    /** The shadow a ledge leaves on its wall is painted there by `city-walls.ts`, and the river's ripples hide it. */
    meshes(): THREE.Mesh[] {
      const m = weathered();
      const stands = gear.mesh("roof gear", m);
      stands.castShadow = true;
      return [ledges.mesh("ledges", m), stands];
    },
  };
}
