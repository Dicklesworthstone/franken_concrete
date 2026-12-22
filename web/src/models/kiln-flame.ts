/**
 * The flame: a jet of burning coal dust, drawn as a glowing volume. It leaves the burner as a dark plume, lights within a
 * bore's length, spreads at the ten degrees or so of a free jet until it fills about half the kiln, and thins out at its end.
 * Its length, brightness and the distance its gas has travelled are inputs. Kiln frame, burning towards the feed end.
 */
import * as THREE from "three";
import { noiseTexture } from "./kit";
import { KILN } from "./kiln-dims";

const REACH = KILN.flame.r * 1.35;

export interface Flame {
  mesh: THREE.Mesh;
  set(o: { tip: number; length: number; strength: number; gas: number }): void;
}
export function makeFlame(light: boolean): Flame {
  const geometry = new THREE.CylinderGeometry(REACH, REACH * 0.62, 1, 24, 1).rotateZ(Math.PI / 2).translate(-0.5, 0, 0);
  const u = {
    uNoise: { value: noiseTexture() },
    uLength: { value: 1 },
    uStrength: { value: 1 },
    uGas: { value: 0 },
  };
  const material = new THREE.ShaderMaterial({
    name: "flame",
    uniforms: u,
    transparent: true,
    depthWrite: false,
    blending: THREE.CustomBlending,
    blendSrc: THREE.OneFactor,
    blendDst: THREE.OneMinusSrcAlphaFactor,
    vertexShader: `
uniform float uLength; varying vec3 vAt; varying vec3 vEye;
void main() {
  vAt = vec3(position.x * uLength, position.yz);
  vec3 e = (inverse(modelViewMatrix) * vec4(0.0, 0.0, 0.0, 1.0)).xyz;
  vEye = vec3(e.x * uLength, e.yz);
  gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
}`,
    fragmentShader: `
uniform sampler2D uNoise; uniform float uLength, uStrength, uGas; varying vec3 vAt; varying vec3 vEye;
const float RM = ${REACH.toFixed(3)};
void main() {
  // x runs from the tip (0) towards the feed end (-length).
  vec3 d = normalize(vAt - vEye);
  float a = dot(d.yz, d.yz), b = dot(vEye.yz, d.yz), c = dot(vEye.yz, vEye.yz) - RM * RM;
  float h = b * b - a * c;
  if (h < 0.0) discard;
  h = sqrt(h);
  float t0 = (-b - h) / max(a, 1e-6), t1 = (-b + h) / max(a, 1e-6);
  float xa = (-uLength - vEye.x) / d.x, xb = -vEye.x / d.x;
  t0 = max(max(t0, min(xa, xb)), 0.0); t1 = min(t1, max(xa, xb));
  if (t1 <= t0) discard;
  const int N = ${light ? 12 : 30};
  float dt = (t1 - t0) / float(N);
  float jig = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))));
  vec3 sum = vec3(0.0); float left = 1.0;
  for (int i = 0; i < N; i++) {
    vec3 p = vEye + d * (t0 + dt * (float(i) + jig));
    float u = clamp(-p.x / uLength, 0.0, 1.0), far = -p.x;
    // Eddies ride with the gas and grow as the jet widens.
    float run = far - uGas;
    vec4 n1 = texture2D(uNoise, vec2(run * 0.075, p.y * 0.21 + 0.13));
    vec4 n2 = texture2D(uNoise, vec2(run * 0.09 + 0.4, p.z * 0.24 - 0.2));
    vec4 n3 = texture2D(uNoise, vec2(run * 0.31, (p.y + p.z) * 0.6));
    float eddy = (n1.r + n2.g) - 1.0, curl = n3.b - 0.5;
    float lift = 0.3 * u * u;
    vec2 q = p.yz - vec2(lift + 0.16 * eddy * u, 0.18 * (n1.g - n2.r) * u);
    float wide = mix(0.2, ${KILN.flame.r.toFixed(2)}, 1.0 - exp(-far * 0.21)) * (1.0 - 0.55 * smoothstep(0.62, 1.0, u));
    float e = length(q) / wide + 0.62 * eddy * smoothstep(0.0, 0.25, u) + 0.4 * curl * smoothstep(0.02, 0.3, u);
    float body = exp(-e * e * 2.1);
    float lit = smoothstep(0.035, 0.16, u + 0.04 * eddy + 0.02 * e);
    float end = 1.0 - smoothstep(0.55, 1.0, u + 0.3 * eddy + 0.12 * curl);
    float dens = body * end * mix(1.5, 0.62, smoothstep(0.0, 0.6, u));
    float heat = lit * (0.35 + 0.65 * body) * (1.0 - 0.45 * u);
    vec3 col = mix(vec3(0.9, 0.17, 0.02), vec3(1.0, 0.62, 0.24), smoothstep(0.15, 0.85, heat)) * (0.25 + 7.0 * heat * heat);
    col = mix(vec3(0.05, 0.028, 0.016), col, lit);
    float k = 1.0 - exp(-dens * dt * 1.15);
    sum += left * k * col;
    left *= 1.0 - k;
  }
  gl_FragColor = vec4(sum * uStrength, (1.0 - left) * min(1.0, uStrength * 1.5));
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}`,
  });
  const mesh = new THREE.Mesh(geometry, material);
  mesh.name = "flame";
  mesh.renderOrder = 4;
  mesh.castShadow = mesh.receiveShadow = false;
  mesh.frustumCulled = false;
  return {
    mesh,
    set({ tip, length, strength, gas }) {
      mesh.visible = length > 0.3 && strength > 0.01;
      mesh.position.x = tip;
      mesh.scale.x = Math.max(0.01, length);
      u.uLength.value = length;
      u.uStrength.value = strength;
      u.uGas.value = gas;
    },
  };
}
