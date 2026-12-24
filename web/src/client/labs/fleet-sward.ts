/**
 * The bunchgrass that stands on open ground round the truck, clump by clump. Every clump has its own place in the city and
 * is there again when a truck comes back. Its colour is the photograph's at that place. None grows on a street, a walk, a
 * lot, a yard or against a house, none on a lawn between houses, and it is short beside a road, where it gets mown. Which
 * grass it is and where each clump stands is ours: no survey says so.
 *
 * It counts in metres like the squares it stands on, east to +x and north to −z.
 */
import * as THREE from "three";
import { rng } from "../../models/maths";
import { M } from "./fleet-land";
import { NOISE, TONE } from "./fleet-walls";
import { clamp, mix, smooth } from "./stage";

/** What a square of the city knows about its own ground. */
export interface Soil {
  /** Height of the ground, m. */
  foot(x: number, y: number): number;
  /** How well grass does at a place: 0 where something stands or runs, 1 where nobody comes. */
  room(x: number, y: number): number;
  /** The ground's colour in the photograph, as the ground itself is drawn from it, and how green it is, 0 to 1, or -1 where it is as grey as a pavement. */
  dye(x: number, y: number, to: Float32Array): number;
}
/** The ground at a place in the city, and where its square begins. */
type SoilAt = (x: number, y: number) => readonly [soil: Soil, west: number, south: number] | undefined;

/** Reads the ground's colour from the photograph of a square, `side` metres long with `rim` more on every side of it. */
export const dyer = (photo: ImageData | undefined, side: number, rim: number): Soil["dye"] => (x, y, to) => {
  if (!photo) return 0;
  const scale = photo.width / (side + 2 * rim);
  const [u, v] = [(x + rim) * scale - 0.5, (side - y + rim) * scale - 0.5];
  const [i, j] = [clamp(Math.floor(u), 0, photo.width - 2), clamp(Math.floor(v), 0, photo.height - 2)];
  const [f, g] = [clamp(u - i), clamp(v - j)];
  // What the ground's shader does with it: `deepen`, and then only some of its own light and dark is left.
  const c = [0.915, 1, 0.985].map((less, k) => {
    const dot = (a: number, b: number) => (photo.data[((j + b) * photo.width + i + a) * 4 + k]! / 255) ** 2.2;
    return (mix(mix(dot(0, 0), dot(1, 0), f), mix(dot(0, 1), dot(1, 1), f), g) * less) ** 1.42 * 1.12;
  }) as [number, number, number];
  const grey = c[0] * 0.3 + c[1] * 0.6 + c[2] * 0.1;
  for (let k = 0; k < 3; k++) to[k] = Math.max(0, mix(grey, c[k]!, 1.18));
  const most = Math.max(to[0]!, to[1]!, to[2]!);
  if (most - Math.min(to[0]!, to[1]!, to[2]!) < 0.2 * most) return -1;
  const even = (0.15 / Math.max(0.004, to[0]! * 0.2126 + to[1]! * 0.7152 + to[2]! * 0.0722)) ** 0.68;
  for (let k = 0; k < 3; k++) to[k]! *= even;
  return smooth(clamp((to[1]! - to[0]! * 1.02 + 0.03) / 0.075));
};

/** Metres to a cell, cells across the patch, and clumps that a cell can have. */
const [CELL, ACROSS, MOST] = [10, 15, 200];
/** Cells that are planted in one go while the truck drives. */
const AT_ONCE = 6;
/** From here on clumps get smaller with the distance from the camera, and there the last one is gone, m. */
const [THIN, GONE] = [96, 134];
/** It can be this far from where its places are counted before they are counted anew, m. */
const REACH = 3000;

/** Blades of one clump that is a metre across and a metre high. */
function clump() {
  const r = rng(29);
  const [at, side, tone, index]: [number[], number[], number[], number[]] = [[], [], [], []];
  const blades = 11;
  for (let i = 0; i < blades; i++) {
    // The outer ones lean out farthest.
    const [turn, out] = [i * 2.399963 + r(), Math.sqrt((i + 0.4) / blades)];
    const [dx, dz] = [Math.cos(turn), Math.sin(turn)];
    const [tall, from, lean, light] = [mix(1, 0.62, out) * mix(0.8, 1.12, r()), 0.16 * out, mix(0.08, 0.40, out) * mix(0.8, 1.2, r()), mix(0.78, 1.2, r())];
    const first = at.length / 3;
    for (const [t, w] of [[0, 0.7], [0.5, 1], [1, 0]] as const)
      for (const q of w ? [-1, 1] : [0]) {
        const off = from + lean * t * t;
        at.push(dx * off, tall * t * (1 - 0.22 * t * out), dz * off);
        side.push(-dz * w * q, dx * w * q);
        tone.push(t, light);
      }
    index.push(first, first + 1, first + 3, first, first + 3, first + 2, first + 2, first + 3, first + 4);
  }
  return { at, side, tone, index };
}

const VERTEX = `
#include <common>
#ifndef DEPTH
#include <shadowmap_pars_vertex>
#include <fog_pars_vertex>
varying vec3 vTint;
#endif
attribute vec2 aSide, aTone; attribute vec4 aSpot, aDye;
/** x and y: which way the wind goes, z: seconds, w: how far the patch has come up. */
uniform vec4 uWind; uniform vec3 uEye; uniform float uDot;
void main() {
  float turn = aDye.w * 6.2832;
  mat2 round_ = mat2(cos(turn), sin(turn), -sin(turn), cos(turn));
  vec4 root = modelMatrix * vec4(aSpot.xyz, 1.0);
  float far_ = length(root.xyz - uEye) / ${M};
  float size = aSpot.w * uWind.w * smoothstep(${GONE.toFixed(1)}, ${THIN.toFixed(1)}, far_);
  vec3 p = position * vec3(1.15, 1.0, 1.15) * size;
  p.xz = round_ * p.xz;
  // A gust runs over the land, and a long blade bends farther than a short one.
  float gust = 0.5 + 0.5 * sin(uWind.z * 1.7 - dot(aSpot.xz, uWind.xy) * 0.16 + turn * 0.2) + 0.3 * sin(uWind.z * 4.3 + turn);
  p.xz += uWind.xy * gust * p.y * p.y * 0.55;
  // No blade is thinner than a dot of the picture, or it would flicker as the camera moves.
  p.xz += round_ * aSide * size * max(0.016, min(0.62 * uDot * far_ / max(size, 0.05), 0.07));
  p += aSpot.xyz;
  vec4 worldPosition = modelMatrix * vec4(p, 1.0);
  vec4 mvPosition = viewMatrix * worldPosition;
  gl_Position = projectionMatrix * mvPosition;
  #ifndef DEPTH
  // Dark at the root, and lit through at the tip.
  vTint = aDye.rgb * aTone.y * mix(0.40, 1.42, aTone.x);
  vec3 transformedNormal = normalMatrix * vec3(0.0, 1.0, 0.0);
  #include <shadowmap_vertex>
  #include <fog_vertex>
  #endif
}`;
const FRAGMENT = `
#include <common>
#include <packing>
#ifdef DEPTH
void main() { gl_FragColor = packDepthToRGBA(gl_FragCoord.z); }
#else
#include <lights_pars_begin>
#include <shadowmap_pars_fragment>
#include <shadowmask_pars_fragment>
#include <fog_pars_fragment>
uniform vec3 uSun, uBeam, uSky; uniform float uNight, uDim;
varying vec3 vTint;
${NOISE}
${TONE}
void main() {
  // It gets what the ground below it gets.
  float sun = max(uSun.y, 0.0) / max(uSun.y, 0.09);
  vec3 c = vTint * (uBeam * sun * getShadowMask() + shaded(1.0, 1.0)) * uDim + vTint * vec3(1.0, 0.55, 0.22) * 0.10 * uNight;
  gl_FragColor = vec4(c, 1.0);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
  #include <fog_fragment>
}
#endif`;

/** Smooth noise with bumps a metre apart, the same everywhere and always. */
const lattice = (i: number, j: number) => {
  let h = Math.imul(i, 374761393) + Math.imul(j, 668265263);
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
const noise = (x: number, y: number) => {
  const [i, j] = [Math.floor(x), Math.floor(y)];
  const [f, g] = [smooth(x - i), smooth(y - j)];
  return mix(mix(lattice(i, j), lattice(i + 1, j), f), mix(lattice(i, j + 1), lattice(i + 1, j + 1), f), g);
};

/** `paint` makes a material with the light, the shadows and the haze of the squares, from the shaders it is given. */
export function makeSward(paint: (own: Record<string, THREE.IUniform>, vertexShader: string, fragmentShader: string) => THREE.ShaderMaterial) {
  const made = clump();
  const g = new THREE.InstancedBufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(made.at, 3));
  g.setAttribute("aSide", new THREE.Float32BufferAttribute(made.side, 2));
  g.setAttribute("aTone", new THREE.Float32BufferAttribute(made.tone, 2));
  g.setIndex(made.index);
  const cells = ACROSS * ACROSS;
  /** Every cell's clumps, one cell after the other. Only those that the camera can see go to the graphics card. */
  const stood = [new Float32Array(cells * MOST * 4), new Float32Array(cells * MOST * 4)] as const;
  const shown = stood.map((a) => new THREE.InstancedBufferAttribute(new Float32Array(a.length), 4).setUsage(THREE.DynamicDrawUsage));
  g.setAttribute("aSpot", shown[0]!);
  g.setAttribute("aDye", shown[1]!);
  g.instanceCount = 0;
  const own = { uWind: { value: new THREE.Vector4(0.8, 0.6, 0, 0) }, uEye: { value: new THREE.Vector3() }, uDot: { value: 0.0007 } };
  const mesh = new THREE.Mesh(g, paint(own, VERTEX, FRAGMENT));
  mesh.material.side = THREE.DoubleSide;
  mesh.customDepthMaterial = new THREE.ShaderMaterial({ defines: { DEPTH: "" }, uniforms: own, vertexShader: VERTEX, fragmentShader: FRAGMENT, side: THREE.DoubleSide });
  mesh.name = "sward";
  mesh.frustumCulled = false;
  mesh.castShadow = mesh.receiveShadow = true;
  const view = new THREE.Vector4();
  mesh.onBeforeRender = (renderer, _, camera) => {
    // How many metres a dot covers for each metre it is away.
    own.uDot.value = 2 / (camera.projectionMatrix.elements[5]! * renderer.getCurrentViewport(view).w);
  };

  /** What stands in each part of `stood`: a cell's own two numbers, how high it lies and how many clumps it has. */
  const held: ([i: number, j: number, high: number, clumps: number] | undefined)[] = Array.from({ length: cells });
  const seen = new Uint8Array(cells);
  /** Where its places are counted from, m. */
  let base: [x: number, y: number] | undefined;
  const dye = new Float32Array(3);

  /** Puts a cell's clumps down, or none if its ground isn't up yet. */
  const plant = (i: number, j: number, slot: number, soilAt: SoilAt) => {
    const here = soilAt((i + 0.5) * CELL, (j + 0.5) * CELL);
    held[slot] = undefined;
    if (!here) return;
    const [soil, west, south] = here;
    const r = rng((Math.imul(i, 73856093) ^ Math.imul(j, 19349663)) >>> 0);
    let clumps = 0;
    for (let n = 0; n < MOST; n++) {
      const [x, y, chance, big, tone, light, turn] = [(i + r()) * CELL, (j + r()) * CELL, r(), r(), r(), mix(0.8, 1.25, r()), r()];
      // It stands in drifts, with thin places between them.
      const drift = noise(x * 0.055, y * 0.055) * 0.5 + noise(x * 0.19 + 40, y * 0.19) * 0.32 + noise(x * 0.8, y * 0.8 + 90) * 0.18;
      const want = smooth(clamp((drift - 0.3) / 0.32));
      if (chance > want) continue;
      const [u, v] = [x - west, y - south];
      const room = soil.room(u, v);
      if (room <= 0) continue;
      const lush = soil.dye(u, v, dye);
      if (lush < 0) continue;
      const size = mix(0.34, 1, big * big * 0.6 + want * 0.4) * mix(0.4, 1, room) * mix(1, 0.7, lush);
      const k = (slot * MOST + clumps++) * 4;
      stood[0].set([x - base![0], soil.foot(u, v) - 0.03, -(y - base![1]), size], k);
      // Straw over a green heart, and here and there one that is all straw.
      const straw = clamp(mix(0.75, 0.25, lush) + (tone - 0.5) * 0.9);
      const blade = [mix(0.12, 0.375, straw), mix(0.14, 0.295, straw), mix(0.052, 0.155, straw)] as const;
      stood[1].set([...blade.map((c, q) => (dye[q]! * 0.3 + 0.7 * c) * light), turn], k);
    }
    held[slot] = [i, j, soil.foot((i + 0.5) * CELL - west, (j + 0.5) * CELL - south), clumps];
  };

  const [frustum, sight, ball] = [new THREE.Frustum(), new THREE.Matrix4(), new THREE.Sphere(undefined, (CELL * 0.71 + 2) * M)];
  /** Hands over the clumps of the cells in sight, if those are others than before or `changed`. */
  const pack = (camera: THREE.Camera, changed: boolean) => {
    camera.updateMatrixWorld();
    mesh.updateWorldMatrix(true, false);
    frustum.setFromProjectionMatrix(sight.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse));
    held.forEach((is, slot) => {
      if (is) ball.center.set((is[0] + 0.5) * CELL - base![0], is[2], base![1] - (is[1] + 0.5) * CELL).applyMatrix4(mesh.matrixWorld);
      const now = is && frustum.intersectsSphere(ball) ? 1 : 0;
      changed ||= now !== seen[slot];
      seen[slot] = now;
    });
    if (!changed) return;
    let n = 0;
    held.forEach((is, slot) => {
      if (!is || !seen[slot]) return;
      const from = slot * MOST;
      shown.forEach((a, k) => a.array.set(stood[k]!.subarray(from * 4, (from + is[3]) * 4), n * 4));
      n += is[3];
    });
    g.instanceCount = n;
    if (!n) return;
    for (const a of shown) {
      a.addUpdateRange(0, n * 4);
      a.needsUpdate = true;
    }
  };

  return {
    mesh,
    /**
     * Brings the patch round a place, a few cells at a time. `up`: how far the ground there has come up, 0 to 1. The camera
     * counts in units of the map.
     */
    step(s: number, x: number, y: number, up: number, camera: THREE.Camera, soilAt: SoilAt) {
      own.uWind.value.z += s;
      own.uWind.value.w = up;
      const eye = own.uEye.value.copy(camera.position);
      mesh.visible = up > 0;
      if (!mesh.visible) return;
      if (!base || Math.hypot(x - base[0], y - base[1]) > REACH) {
        base = [Math.round(x / CELL) * CELL, Math.round(y / CELL) * CELL];
        mesh.position.set(base[0], 0, -base[1]);
        held.fill(undefined);
      }
      // More of it lies before the camera than behind the truck.
      const [ex, ey] = [x - eye.x / M, y + eye.z / M];
      const on = 18 / Math.max(1, Math.hypot(ex, ey));
      const [ci, cj, half] = [Math.floor((x + ex * on) / CELL), Math.floor((y + ey * on) / CELL), ACROSS >> 1];
      const due: [away: number, i: number, j: number, slot: number][] = [];
      for (let j = cj - half; j <= cj + half; j++) for (let i = ci - half; i <= ci + half; i++) {
        const slot = (((j % ACROSS) + ACROSS) % ACROSS) * ACROSS + (((i % ACROSS) + ACROSS) % ACROSS);
        const is = held[slot];
        if (is?.[0] === i && is[1] === j) continue;
        // Where no ground is up there is nothing to do but to take away what another place has left.
        if (is || soilAt((i + 0.5) * CELL, (j + 0.5) * CELL)) due.push([Math.hypot(i - ci, j - cj), i, j, slot]);
      }
      // The nearest first. In a picture that stands still everything comes at once.
      due.sort((a, b) => a[0] - b[0]);
      for (const [, i, j, slot] of s > 0 && s < 1 ? due.slice(0, AT_ONCE) : due) plant(i, j, slot, soilAt);
      pack(camera, due.length > 0);
    },
  };
}
