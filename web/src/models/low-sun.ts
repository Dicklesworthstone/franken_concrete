/**
 * How high the shadow of the country reaches while the sun stands low. Hills and woods on the side of the sun take its
 * light from all that lies behind them, far beyond what a shadow picture covers. One sweep away from the sun finds the
 * height for every place, and a material asks it at each corner of its triangles.
 */
import * as THREE from "three";

export interface LowSun {
  /** Up to what height the sun is taken away at a place, m. */
  shade(x: number, z: number): number;
  /** Keeps the sun off whatever lies in that shade. */
  cast<T extends THREE.Object3D>(things: T): T;
}

/**
 * `top` is the height of the ground with what grows on it, m. The country is a square of `2 * reach` round the middle.
 * Built a few rows at a time: wait between them, and the page goes on breathing.
 */
export function* lowSunInSteps(sunward: THREE.Vector3, top: (x: number, z: number) => number, reach: number, cell: number): Generator<void, LowSun> {
  const flat = Math.hypot(sunward.x, sunward.z);
  // Along the rows of the grid it goes toward the sun.
  const [ax, az] = [sunward.x / flat, sunward.z / flat];
  const fall = (cell * sunward.y) / flat;
  const n = Math.ceil((2 * reach) / cell);
  const at = (i: number) => (i + 0.5) * cell - reach;
  const line = new Float32Array(n * n);
  for (let k = 0; k < n; k++) {
    if (k % 6 === 5) yield;
    let high = -100;
    for (let i = n - 1; i >= 0; i--) {
      line[k * n + i] = high;
      high = Math.max(high, top(at(i) * ax - at(k) * az, at(i) * az + at(k) * ax)) - fall;
    }
  }
  const picture = new THREE.DataTexture(Uint16Array.from(line, (v) => THREE.DataUtils.toHalfFloat(v)), n, n, THREE.RedFormat, THREE.HalfFloatType);
  picture.magFilter = picture.minFilter = THREE.LinearFilter;
  picture.needsUpdate = true;
  const uniforms = { uShade: { value: picture }, uSunward: { value: new THREE.Vector4(ax, az, 1 / (n * cell), 0.5) } };

  const made = new Map<THREE.Material, THREE.Material>();
  const sun = "getDirectionalLightInfo( directionalLight, directLight );";
  const lights = THREE.ShaderChunk.lights_fragment_begin;
  const [facing, mirrored] = ["vec3 worldNormal = inverseTransformDirection( normal, viewMatrix );", "reflectVec = inverseTransformDirection( reflectVec, viewMatrix );"];
  let sky = THREE.ShaderChunk.envmap_physical_pars_fragment;
  if (!lights.includes(sun) || !sky.includes(facing) || !sky.includes(mirrored)) throw Error("three.js lights its materials in another way now");
  // What takes the sun takes the bright sky round it too, and a neighbor just as tall takes most of that. The light of
  // the sky on the other sides stays.
  const besides = (v: string) => `${v}.xz -= uSunward.xy * max(dot(${v}.xz, uSunward.xy), 0.0) * (1.0 - 0.3 * vSunny);`;
  sky = sky.replace(facing, `${facing}\n${besides("worldNormal")}`).replace(mirrored, `${mirrored}\n${besides("reflectVec")}`);
  const under = (old: THREE.Material): THREE.Material => {
    let m = made.get(old);
    if (m) return m;
    const [compile, key, own] = [old.onBeforeCompile, old.customProgramCacheKey(), old.userData];
    // A copy of a material writes out what hangs on it as text, whole pictures too. Both can share that.
    old.userData = {};
    m = old.clone();
    m.userData = old.userData = own;
    m.onBeforeCompile = (s, r) => {
      compile.call(old, s, r);
      Object.assign(s.uniforms, uniforms);
      s.vertexShader = s.vertexShader.replace("#include <common>", "#include <common>\nuniform sampler2D uShade;\nuniform vec4 uSunward;\nvarying float vSunny;").replace(
        "#include <project_vertex>",
        `#include <project_vertex>
  vec4 sunAt = vec4(transformed, 1.0);
#ifdef USE_INSTANCING
  sunAt = instanceMatrix * sunAt;
#endif
  sunAt = modelMatrix * sunAt;
  vec2 sunOn = vec2(dot(sunAt.xz, uSunward.xy), dot(sunAt.xz, vec2(-uSunward.y, uSunward.x)));
  // The sun is half a degree wide, and a wood's edge is ragged.
  vSunny = smoothstep(-1.5, 2.0, sunAt.y - texture2D(uShade, sunOn * uSunward.z + uSunward.w).r);`,
      );
      s.fragmentShader = s.fragmentShader
        .replace("#include <common>", "#include <common>\nuniform vec4 uSunward;\nvarying float vSunny;")
        .replace("#include <envmap_physical_pars_fragment>", sky)
        .replace("#include <lights_fragment_begin>", lights)
        .replaceAll(sun, `${sun}\ndirectLight.color *= vSunny;`);
    };
    m.customProgramCacheKey = () => `low sun ${key}`;
    made.set(old, m);
    return m;
  };
  return {
    shade(x, z) {
      const [i, k] = [x * ax + z * az, z * ax - x * az].map((v) => Math.min(n - 1, Math.max(0, Math.floor((v + reach) / cell)))) as [number, number];
      return line[k * n + i]!;
    },
    cast(things) {
      things.traverse((o) => {
        if (o instanceof THREE.Mesh) o.material = Array.isArray(o.material) ? o.material.map(under) : under(o.material as THREE.Material);
      });
      return things;
    },
  };
}
