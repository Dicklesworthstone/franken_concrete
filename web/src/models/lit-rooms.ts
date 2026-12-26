/**
 * Windows with rooms behind them. A pane is one flat face; its shader follows the line of sight on into a room of real
 * size, 4.6 m deep, and finds what it meets there: ceiling lights, the back wall and what hangs on it, screens on a desk,
 * now and then somebody at work, or a blind that is half down. Rooms shift behind their frames as the camera passes.
 * From so far that a pixel covers a hand's breadth, a window has the one color of its light. Metres.
 */
import * as THREE from "three";
import { v3, type V3 } from "./kit";

export interface Window {
  /** Its middle, on the face of the wall, and the way it faces. */
  at: V3;
  w: number;
  h: number;
  ry: number;
  /** Whether the light is on. A dark one shows the sky in its glass. */
  on: boolean;
}

const HEAD = "varying vec2 vPane;\nvarying vec2 vSize;\nvarying vec3 vEye;\nvarying vec2 vWho;";
const PLACE = `
vSize = vec2(length(instanceMatrix[0].xyz), length(instanceMatrix[1].xyz));
vPane = position.xy * vSize;
mat4 wM = modelMatrix * instanceMatrix;
vec3 wD = cameraPosition - wM[3].xyz;
vEye = vec3(dot(wD, normalize(wM[0].xyz)), dot(wD, normalize(wM[1].xyz)), dot(wD, normalize(wM[2].xyz)));
vWho = vec2(fract(sin(dot(wM[3].xyz, vec3(12.9898, 78.233, 37.719))) * 4375.8545), aOn);`;
const LOOK_IN = `
{
  vec3 from = vec3(vPane, 0.0);
  vec3 d = normalize(from - vEye);
  d = mix(d, vec3(1e-4), vec3(lessThan(abs(d), vec3(1e-4))));
  float px = length(fwidth(vPane));
  float who = vWho.x;
  // The room: 95 cm from the floor to the sill, 75 cm from the head to the ceiling.
  vec3 lo = vec3(-0.5 * vSize - vec2(0.9, 0.95), -4.6), hi = vec3(0.5 * vSize + vec2(0.9, 0.75), 0.0);
  vec3 wall = (mix(lo, hi, step(0.0, d)) - from) / d;
  float t = min(wall.x, min(wall.y, wall.z));
  vec3 q = from + d * t;
  bool top = wall.y <= t && d.y > 0.0, under = wall.y <= t && d.y < 0.0, back = wall.z <= t;
  float lamp = top ? step(abs(abs(q.z + 2.3) - 1.1), 0.16) * step(abs(q.x), hi.x - 0.35) : 0.0;
  vec3 c = top ? vec3(0.82, 0.8, 0.74) : under ? vec3(0.2, 0.17, 0.14) : vec3(0.72, 0.66, 0.55);
  if (back) {
    vec2 cell = vec2(q.x * 0.95 + who * 9.0, (q.y - lo.y) * 1.25);
    float h = wHash(floor(cell) + floor(who * 40.0));
    vec2 f = fract(cell);
    if (h > 0.5 && f.x > 0.08 && f.x < 0.92 && f.y > 0.1 && f.y < 0.86) c = h > 0.86 ? vec3(0.85, 0.87, 0.84) : h > 0.7 ? vec3(0.2, 0.26, 0.3) : vec3(0.42, 0.3, 0.2);
  }
  vec3 to = q - vec3(clamp(q.x, lo.x + 0.5, hi.x - 0.5), hi.y, q.z < -2.3 ? -3.4 : -1.2);
  float lit = 0.32 + 1.05 / (1.0 + 0.55 * dot(to, to));
  vec3 room = c * lit + lamp * 2.2;
  // Somebody at the desk, and the screens on it.
  float s = (-1.7 - from.z) / d.z;
  vec2 p = from.xy + d.xy * s;
  if (s < t && who > 0.45) {
    vec2 b = p - vec2((who - 0.7) * vSize.x, lo.y + 1.32);
    if (length(b * vec2(1.0, 0.8)) < 0.115 || (b.y < -0.13 && length((b - vec2(0.0, -0.42)) * vec2(1.0, 0.72)) < 0.24)) room = mix(vec3(0.16, 0.1, 0.07), vec3(0.2, 0.26, 0.36), step(b.y, -0.13)) * 1.1;
  }
  s = (-1.0 - from.z) / d.z;
  p = from.xy + d.xy * s;
  if (s < t) {
    float k = p.x * 1.35 + who * 5.0;
    float up = p.y - lo.y;
    if (up < 0.76 || (up < 1.22 && up > 0.84 && fract(k) > 0.1 && fract(k) < 0.88 && wHash(vec2(floor(k), who)) > 0.35)) room = vec3(0.05, 0.05, 0.055);
  }
  // A blind in the window, with the light of the room in its slats.
  float drop = fract(who * 7.31) > 0.58 ? vSize.y * (0.2 + 0.6 * fract(who * 31.7)) : 0.0;
  if (0.5 * vSize.y - vPane.y < drop) room = vec3(0.62, 0.56, 0.46) * mix(1.0, 0.72 + 0.4 * smoothstep(0.2, 0.7, fract(vPane.y / 0.05)), 1.0 - smoothstep(0.01, 0.03, px));
  vec3 seen = room * mix(diffuse, vec3(0.62), 0.16) * 1.5;
  seen = mix(seen, diffuse, smoothstep(0.05, 0.2, px)) * vWho.y;
  // The evening sky in the glass.
  float slant = 0.05 + 0.95 * pow(1.0 - abs(d.z), 5.0);
  vec3 sky = d.y < 0.0 ? vec3(0.1, 0.085, 0.075) : mix(vec3(0.62, 0.4, 0.27), vec3(0.3, 0.3, 0.38), smoothstep(0.0, 0.45, d.y));
  seen = seen * (1.0 - slant) + sky * (slant + mix(0.2, 0.06, vWho.y));
  // Its frame, and a post every 1.2 m.
  float posts = max(1.0, floor(vSize.x / 1.2 + 0.5));
  float gap = vSize.x / posts;
  float post = abs(mod(vPane.x + 0.5 * vSize.x + 0.5 * gap, gap) - 0.5 * gap);
  float edge = min(post, 0.5 * vSize.y - abs(vPane.y));
  seen = mix(vec3(0.03, 0.032, 0.035), seen, smoothstep(0.035 - 0.5 * px, 0.035 + 0.5 * px, edge));
  diffuseColor.rgb = seen;
}`;

/** All windows of a place in one mesh. `glow` is the color of a lighted one from afar. */
export function litRooms(windows: Window[], glow: THREE.ColorRepresentation, strength = 1): THREE.InstancedMesh {
  const face = new THREE.PlaneGeometry(1, 1);
  face.setAttribute("aOn", new THREE.InstancedBufferAttribute(new Float32Array(windows.map((w) => +w.on)), 1));
  const m = new THREE.MeshBasicMaterial({ name: "rooms", color: new THREE.Color(glow).multiplyScalar(strength) });
  m.onBeforeCompile = (s) => {
    s.vertexShader = s.vertexShader.replace("#include <common>", `#include <common>\nattribute float aOn;\n${HEAD}`).replace("#include <begin_vertex>", `#include <begin_vertex>${PLACE}`);
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", `#include <common>\n${HEAD}\nfloat wHash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }`)
      .replace("#include <color_fragment>", `#include <color_fragment>${LOOK_IN}`);
  };
  m.customProgramCacheKey = () => "rooms";
  const mesh = new THREE.InstancedMesh(face, m, windows.length);
  const at = new THREE.Matrix4();
  windows.forEach((w, i) => mesh.setMatrixAt(i, at.makeRotationY(w.ry).scale(v3(w.w, w.h, 1)).setPosition(w.at)));
  mesh.frustumCulled = false;
  return mesh;
}
