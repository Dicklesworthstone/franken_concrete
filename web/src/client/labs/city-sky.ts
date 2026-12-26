/**
 * The sky over the city in the hour before sunset: gold toward the sun, rose along the rest of the horizon, blue above,
 * and bands of high cloud lit from the side. The haze over the land takes the color of the horizon behind it.
 */
import * as THREE from "three";
import { MIRRORED } from "./city-water";
import type { Room } from "./stage";

/** What the horizon looks like toward the sun and away from it, as it is shown on the screen. */
const [GOLD, ROSE] = [new THREE.Vector3(0.97, 0.76, 0.5), new THREE.Vector3(0.81, 0.7, 0.64)];

/** `away` is where most of a thing is lost in the haze, m. */
export function evening(r: Room, away: number) {
  const { sunward, sky } = r.air!;
  sky.visible = false;
  const sun = new THREE.Vector2(sunward.x, sunward.z).normalize();
  const time = { value: 0 };
  const m = new THREE.ShaderMaterial({
    side: THREE.BackSide,
    depthWrite: false,
    depthTest: false,
    fog: false,
    uniforms: { uSun: { value: sun }, uGold: { value: GOLD }, uRose: { value: ROSE }, uTime: time },
    vertexShader: "varying vec3 vDir;\nvoid main() {\n  vDir = position;\n  gl_Position = (projectionMatrix * vec4(mat3(viewMatrix) * position, 1.)).xyww;\n}",
    fragmentShader: `uniform vec2 uSun;
uniform vec3 uGold, uRose;
uniform float uTime;
varying vec3 vDir;
float dice(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float soft(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f); return mix(mix(dice(i), dice(i + vec2(1, 0)), f.x), mix(dice(i + vec2(0, 1)), dice(i + vec2(1, 1)), f.x), f.y); }
float layers(vec2 p) { float a = .5, s = 0.; for (int i = 0; i < 6; i++) { s += a * soft(p); p = mat2(1.6, 1.2, -1.2, 1.6) * p; a *= .5; } return s; }
void main() {
  vec3 d = normalize(vDir);
  float toward = smoothstep(-.4, 1., dot(normalize(d.xz + 1e-5), uSun));
  float up = max(d.y, 0.);
  vec3 c = mix(uRose, uGold, toward);
  c = mix(c, mix(vec3(.63, .67, .77), vec3(.9, .78, .66), toward), smoothstep(.0, .1, up));
  c = mix(c, vec3(.28, .43, .63), smoothstep(.05, .45, up));
  // Cloud 8 km up. It crosses the sky at some 25 m/s.
  vec2 p = d.xz / (up + .09) + vec2(uTime * .003, 0.);
  float bank = layers(p * vec2(.42, .95) + 2.2 * layers(p * .3));
  float body = smoothstep(.5, .76, bank) * smoothstep(.02, .1, up);
  // Toward the horizon the same cloud is seen from its edge: long thin bars, one behind the other.
  vec2 way = normalize(d.xz + 1e-5);
  vec2 e = vec2(way.x * 5. + way.y * 3.1, up * 95. + way.y * 6. - way.x * 2.);
  float bar = layers(vec2(e.x + uTime * .0006, e.y + .9 * layers(e * vec2(.8, .25))));
  float low = smoothstep(.43, .6, bar) * smoothstep(.006, .025, up) * (1. - smoothstep(.09, .16, up));
  vec3 lit = mix(vec3(.95, .74, .64), vec3(1., .86, .6), toward);
  vec3 under = mix(vec3(.55, .5, .57), vec3(.78, .56, .48), toward);
  c = mix(c, mix(under, lit, smoothstep(.45, .8, bank + .18 * layers(p * 3.1))), body * .72);
  c = mix(c, mix(under * .94, lit * 1.04, smoothstep(.46, .66, bar)), low * .7);
#ifndef TONE_MAPPING
  // For the rivers' picture of it, which is brought to the screen later with everything else.
  c = pow(c, vec3(2.2)) * 1.9;
#endif
  gl_FragColor = vec4(c, 1.);
}`,
  });
  const mesh = new THREE.Mesh(new THREE.SphereGeometry(10, 32, 24), m);
  mesh.frustumCulled = false;
  mesh.renderOrder = -10;
  mesh.layers.enable(MIRRORED);
  const fog = new THREE.FogExp2("#fff", 1.5 / away);
  const [ahead, tint] = [new THREE.Vector3(), new THREE.Vector3()];
  mesh.onBeforeRender = (_, __, camera) => {
    camera.getWorldDirection(ahead);
    const t = THREE.MathUtils.smoothstep((ahead.x * sun.x + ahead.z * sun.y) / Math.hypot(ahead.x, ahead.z), -0.4, 1);
    tint.lerpVectors(ROSE, GOLD, t);
    fog.color.setRGB(tint.x, tint.y, tint.z, THREE.SRGBColorSpace);
  };
  r.scene.fog = fog;
  r.scene.add(mesh);
  return { drift: (seconds: number) => void (time.value += seconds) };
}
