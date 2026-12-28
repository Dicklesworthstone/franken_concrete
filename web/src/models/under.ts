/**
 * The dark ground under a machine. The shadow map tells where the sun doesn't reach, but the light from the sky came through
 * a truck as if it weren't there, and the truck seemed to float. How much of the sky it hides was counted once, from every
 * triangle it has (art/under.ts), and goes with it wherever it stands.
 */
import * as THREE from "three";
import { MADE } from "./under-made";

const LETTERS = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
/** A share between 0 and 1 as one letter, and back. */
export const letter = (share: number) => LETTERS[Math.round(Math.min(1, Math.max(0, share)) * 63)]!;
export const shareOf = (one: string) => LETTERS.indexOf(one) / 63;
/** The same for a whole picture, from 0 to 255 a dot. The plant's has 92,000. */
function dotsOf(letters: string) {
  const value = new Uint8Array(128);
  for (let i = 0; i < 64; i++) value[LETTERS.charCodeAt(i)] = Math.round((i * 255) / 63);
  const all = new Uint8Array(letters.length);
  for (let i = 0; i < all.length; i++) all[i] = value[letters.charCodeAt(i)]!;
  return all;
}

/** A machine gives some of the light it takes from the ground back, for its own sides are lit too. */
const LOST = 0.85;
/** What the sky gives open ground on a clear day, in the measure of the scenes' suns. Where the sun doesn't reach it is all there is. */
const SKY = 0.93;

/** Such a picture: its corner and the size of a dot, m, how many there are, and what each says. */
export interface Under {
  x: number;
  z: number;
  step: number;
  across: number;
  along: number;
  dots: string;
}
const made = new Map<Under, THREE.Mesh>();
/** The dark ground under a machine, to be added to its group. The ground lies at y = 0 there. */
export const shadeUnder = (name: keyof typeof MADE) => shadeOf(MADE[name], name);
export function shadeOf(under: Under, name: string): THREE.Mesh {
  const had = made.get(under);
  if (had) return had.clone();
  const { x, z, step, across, along, dots } = under;
  const map = new THREE.DataTexture(dotsOf(dots), across, along, THREE.RedFormat, THREE.UnsignedByteType);
  map.unpackAlignment = 1;
  map.minFilter = map.magFilter = THREE.LinearFilter;
  map.needsUpdate = true;
  const [w, d] = [across * step, along * step];
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute([x, 0, z, x, 0, z + d, x + w, 0, z + d, x + w, 0, z], 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute([0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0], 3));
  g.setAttribute("uv", new THREE.Float32BufferAttribute([0, 0, 0, 1, 1, 1, 1, 0], 2));
  g.setIndex([0, 1, 2, 0, 2, 3]);
  const m = new THREE.ShadowMaterial({ name: `under ${name}`, color: "#000", fog: false, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -4, polygonOffsetUnits: -8 });
  // Under this name the stage finds the picture and sends it to the graphics card ahead of the first frame.
  Object.assign(m, { under: map });
  m.onBeforeCompile = (s) => {
    s.uniforms.uUnder = { value: map };
    s.vertexShader = s.vertexShader.replace("void main() {", "varying vec2 vSpot;\nvarying vec3 vUp;\nvoid main() {\n  vSpot = uv;\n  vUp = normalize(normalMatrix * vec3(0.0, 1.0, 0.0));");
    s.fragmentShader = s.fragmentShader
      .replace("void main() {", "uniform sampler2D uUnder;\nvarying vec2 vSpot;\nvarying vec3 vUp;\nvoid main() {\n  float taken = texture2D(uUnder, vSpot).r;\n  if (taken < 0.004) discard;")
      // Blended after the picture has its final tones, so the share is turned into one of those.
      .replace(
        "gl_FragColor = vec4( color, opacity * ( 1.0 - getShadowMask() ) );",
        `float sun = 0.0;
  #if NUM_DIR_LIGHTS > 0 && !defined(SUNLESS)
  sun = dot(directionalLights[0].color, vec3(0.333)) * max(dot(directionalLights[0].direction, vUp), 0.0) * getShadowMask();
  #endif
  gl_FragColor = vec4(0.0, 0.0, 0.0, 1.0 - pow(1.0 - ${LOST} * taken * ${SKY} / (${SKY} + sun), 0.4545));`,
      );
  };
  m.customProgramCacheKey = () => "under";
  const mesh = new THREE.Mesh(g, m);
  mesh.name = "shade under it";
  mesh.position.y = 0.006;
  mesh.receiveShadow = true;
  mesh.userData.noShadow = true;
  // Before everything else that is see-through.
  mesh.renderOrder = -1;
  made.set(under, mesh);
  return mesh.clone();
}
/** One shade for each of `count` machines of a kind, in a single draw call. */
export function shadesOf(one: THREE.Mesh, count: number): THREE.InstancedMesh {
  const all = new THREE.InstancedMesh(one.geometry, one.material, count);
  all.name = one.name;
  all.position.copy(one.position);
  all.renderOrder = one.renderOrder;
  all.receiveShadow = all.userData.noShadow = true;
  return all;
}
