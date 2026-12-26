/**
 * The sky of a fair day: pale at the horizon, deep blue overhead, and the small white heaps of cloud that a warm morning
 * brings, all with their flat undersides at one height. They stand on circles round the viewer from 4 to 50 km off, so the
 * far ones lie low, small and dim behind the near ones, and the sun that lights the scene lights them: white by day, gold
 * when it stands low, rose as it rises. The haze over the land takes the color of the horizon behind it.
 */
import * as THREE from "three";
import type { Outdoors } from "./light";

/** The horizon toward the sun and away from it, as it is shown on the screen, by day, with a low sun, and at sunrise. */
const DAY = [new THREE.Vector3(0.87, 0.89, 0.88), new THREE.Vector3(0.74, 0.82, 0.88)] as const;
const LOW = [new THREE.Vector3(0.95, 0.83, 0.66), new THREE.Vector3(0.79, 0.77, 0.78)] as const;
const DAWN = [new THREE.Vector3(0.95, 0.66, 0.43), new THREE.Vector3(0.67, 0.58, 0.6)] as const;

/** `away` is where most of a thing is lost in the haze, m. `cover` is how much of the sky the clouds take, 0 to 1, and `seed` deals them out anew. */
export function fair(scene: THREE.Scene, air: Outdoors, away: number, { cover = 0.5, seed = 0 } = {}) {
  air.sky.visible = false;
  const time = { value: 0 };
  /** 1 for a sun that stands 10° high or less, 0 from 28° on. */
  const low = { value: 0 };
  /** 1 for a sun on the horizon, 0 from 9° on. */
  const dawn = { value: 0 };
  const dim = { value: 1 };
  const [near, far] = [new THREE.Vector3(), new THREE.Vector3()];
  const m = new THREE.ShaderMaterial({
    name: "fair sky",
    side: THREE.BackSide,
    depthWrite: false,
    fog: false,
    uniforms: { uSun: { value: air.sunward }, uNear: { value: near }, uFar: { value: far }, uTime: time, uLow: low, uDawn: dawn, uDim: dim, uCover: { value: cover }, uSeed: { value: seed * 37.7 } },
    vertexShader: "varying vec3 vDir;\nvoid main() {\n  vDir = position;\n  gl_Position = (projectionMatrix * vec4(mat3(viewMatrix) * position, 1.)).xyww;\n}",
    fragmentShader: `uniform vec3 uSun, uNear, uFar;
uniform float uTime, uLow, uDawn, uDim, uCover, uSeed;
varying vec3 vDir;
float dice(vec3 p) { p = fract(p * vec3(.1031, .1030, .0973)); p += dot(p, p.yxz + 33.33); return fract((p.x + p.y) * p.z); }
float soft(vec3 p) {
  vec3 i = floor(p), f = fract(p);
  f = f * f * (3. - 2. * f);
  vec2 o = vec2(0, 1);
  return mix(
    mix(mix(dice(i), dice(i + o.yxx), f.x), mix(dice(i + o.xyx), dice(i + o.yyx), f.x), f.y),
    mix(mix(dice(i + o.xxy), dice(i + o.yxy), f.x), mix(dice(i + o.xyy), dice(i + o.yyy), f.x), f.y), f.z);
}
// Round heaps with creases between them, on every scale.
float heaps(vec3 p) { float a = .5, s = 0.; for (int i = 0; i < 5; i++) { s += a * abs(2. * soft(p) - 1.); p = p * 2.07 + 11.3; a *= .52; } return s; }
void main() {
  vec3 d = normalize(vDir);
  float flat_ = length(d.xz) + 1e-5, up = max(d.y, 0.);
  vec2 way = d.xz / flat_;
  float toward = smoothstep(-.6, 1., dot(way, normalize(uSun.xz + 1e-5)));
  vec3 edge = mix(uFar, uNear, toward);
  vec3 c = mix(edge, mix(mix(vec3(.55, .71, .86), vec3(.68, .79, .88), toward), mix(mix(vec3(.60, .68, .80), vec3(.86, .80, .72), toward), mix(vec3(.55, .54, .64), vec3(.84, .64, .54), toward), uDawn), uLow), smoothstep(0., .17, up));
  c = mix(c, mix(mix(vec3(.30, .50, .77), vec3(.33, .47, .68), uLow), vec3(.27, .35, .52), uDawn), smoothstep(.1, .6 - .2 * uDawn, up));
  c += mix(vec3(.20, .17, .11), vec3(.26, .17, .06), uLow) * pow(max(dot(d, uSun), 0.), 12.);
  // From the nearest circle to the farthest, each hidden by what stands before it.
  float left = 1., slope = d.y / flat_;
  vec3 seen = vec3(0.);
  for (int k = 0; k < 10; k++) {
    float R = 4000. * pow(1.32, float(k));
    // How high the view passes there, over ground that falls away with the earth's curve.
    float y = R * slope + R * R * 7.85e-8;
    if (y < 1020. || y > 2300. || left < .02) continue;
    vec3 p = vec3(way.x * R + uTime * 6., y, way.y * R);
    vec3 q = vec3(p.x, 0., p.z) / 2300. + uSeed + float(k) * 7.1;
    // Its outline bulges and draws in with height. One outline all the way up would end in walls.
    q.xz += (soft(vec3(p.x, y * 1.5, p.z) / 560. + uSeed) - .5) * vec2(.46, .38);
    float grown = soft(q) * .7 + soft(q * 2.3 + 4.) * .3 - (1. - .62 * uCover) * .72;
    if (grown < -.25) continue;
    vec3 s = p / 640. + uSeed;
    float tall = (y - 1100.) / 1000.;
    float puff = heaps(s);
    // The higher, the narrower: a heap ends in a dome.
    float body = grown * 2.6 - tall * .95 - 1.5 * pow(max(tall - .25, 0.), 2.) + (puff - .33) * mix(1.15, .7, clamp(tall, 0., 1.));
    float there = smoothstep(0., .13, body) * smoothstep(1055., 1125., y + 70. * (puff - .33));
    if (there <= 0.) continue;
    // Bright where the heap falls away toward the sun, and grey beneath.
    float lit = clamp(.76 + (puff - heaps(s + uSun * .24)) * 1.9, 0., 1.) * mix(.45, 1., smoothstep(-.02, .42, tall));
    vec3 sunny = mix(mix(vec3(.985, .985, .975), vec3(1., .985, .95), toward), mix(vec3(.99, .88, .76), vec3(1., .90, .70), toward), uLow);
    sunny = mix(sunny, mix(vec3(.93, .66, .58), vec3(1., .74, .50), toward), uDawn);
    vec3 cloud = mix(mix(mix(vec3(.60, .67, .75), vec3(.58, .58, .67), uLow), vec3(.45, .43, .54), uDawn), sunny, lit);
    cloud = mix(cloud, edge, .92 * (1. - exp(-R / 42000.)));
    there *= mix(1., .8, smoothstep(9000., 45000., R));
    seen += left * there * cloud;
    left *= 1. - there;
  }
  gl_FragColor = vec4((c * left + seen) * uDim, 1.);
#ifndef TONE_MAPPING
  // Drawn into a picture that is brought to the screen later with everything else.
  gl_FragColor.rgb = pow(gl_FragColor.rgb, vec3(2.2)) * 1.6;
#endif
}`,
  });
  const mesh = new THREE.Mesh(new THREE.SphereGeometry(10, 32, 24), m);
  mesh.frustumCulled = false;
  // After everything solid, so that it costs nothing where something stands before it.
  mesh.renderOrder = 10;
  const fog = new THREE.FogExp2("#fff", 1.5 / away);
  const [ahead, tint] = [new THREE.Vector3(), new THREE.Vector3()];
  const follow = (camera: THREE.Camera) => {
    camera.getWorldDirection(ahead);
    const { x, y, z } = air.sunward;
    const high = (Math.asin(y) * 180) / Math.PI;
    low.value = 1 - THREE.MathUtils.smoothstep(high, 10, 28);
    dawn.value = 1 - THREE.MathUtils.smoothstep(high, 0, 9);
    near.lerpVectors(DAY[0], LOW[0], low.value).lerp(DAWN[0], dawn.value);
    far.lerpVectors(DAY[1], LOW[1], low.value).lerp(DAWN[1], dawn.value);
    const t = THREE.MathUtils.smoothstep((ahead.x * x + ahead.z * z) / (Math.hypot(ahead.x, ahead.z) * Math.hypot(x, z) + 1e-6), -0.6, 1);
    tint.lerpVectors(far, near, t).multiplyScalar(dim.value);
    fog.color.setRGB(tint.x, tint.y, tint.z, THREE.SRGBColorSpace);
  };
  scene.onBeforeRender = (_, __, camera) => follow(camera);
  scene.fog = fog;
  scene.add(mesh);
  return {
    mesh,
    drift: (seconds: number) => void (time.value += seconds),
    /** Draws it darker than it shines, for a page that has words over it. */
    dim: (share: number) => void (dim.value = share),
  };
}
