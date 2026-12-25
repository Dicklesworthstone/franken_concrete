/**
 * Outdoor light for every scene: a sky from the Preetham atmospheric-scattering model, the same sky as the image that
 * lights and reflects in the metal, and a sun with soft shadows. One rig, so a machine looks the same wherever it stands.
 */
import * as THREE from "three";
import { Sky } from "three/examples/jsm/objects/Sky.js";

export interface Weather {
  /** Degrees above the horizon. */
  elevation: number;
  /** Degrees clockwise from north (−z) as seen from above. */
  azimuth: number;
  /** Haze in the air: 2 is a clear day, 10 is thick haze. */
  turbidity: number;
  /** Strength of the blue scattering. */
  rayleigh: number;
  /** Strength and direction of the glow round the sun. */
  mie: number;
  mieG: number;
  /** The sun's light, and how much of the sky's light reaches a surface. */
  sun: number;
  sunColor: string;
  sky: number;
  /** Tone-mapping exposure. */
  exposure: number;
  /** How bright the sky itself is drawn, from 0 to 1, without changing the light it casts. */
  dome: number;
}

/** The hour before sunset: long shadows, warm key light, blue fill. */
export const GOLDEN: Weather = {
  elevation: 13,
  azimuth: 222,
  turbidity: 5,
  rayleigh: 1.6,
  mie: 0.006,
  mieG: 0.82,
  sun: 4.6,
  sunColor: "#ffc98f",
  sky: 0.62,
  exposure: 0.62,
  dome: 1,
};
/** Mid-morning under a clear sky: every part can be read. */
export const CLEAR: Weather = {
  elevation: 42,
  azimuth: 148,
  turbidity: 3,
  rayleigh: 1.1,
  mie: 0.004,
  mieG: 0.8,
  sun: 4.2,
  sunColor: "#fff1dc",
  sky: 0.7,
  exposure: 0.55,
  dome: 1,
};
/** Rain cloud: flat grey light and no hard shadows. */
export const OVERCAST: Weather = {
  elevation: 38,
  azimuth: 200,
  turbidity: 18,
  rayleigh: 0.35,
  mie: 0.02,
  mieG: 0.45,
  sun: 0.55,
  sunColor: "#dfe7ee",
  sky: 0.95,
  exposure: 0.42,
  dome: 0.8,
};

const DEG = Math.PI / 180;
/**
 * Where the sun stands, in degrees above the horizon and clockwise from north, by the equations of the NOAA solar
 * calculator (https://gml.noaa.gov/grad/solcalc/calcdetails.html), with the bending of its light in the air.
 */
export function sunAt(when: Date, latitude: number, longitude: number): Pick<Weather, "elevation" | "azimuth"> {
  const { sin, cos, tan, asin, acos } = Math;
  const days = when.getTime() / 86_400_000 + 2_440_587.5 - 2_451_545;
  const t = days / 36525;
  const mean = (280.46646 + t * (36000.76983 + t * 0.0003032)) * DEG;
  const orbit = (357.52911 + t * (35999.05029 - 0.0001537 * t)) * DEG;
  const centre = sin(orbit) * (1.914602 - t * (0.004817 + 0.000014 * t)) + sin(2 * orbit) * (0.019993 - 0.000101 * t) + sin(3 * orbit) * 0.000289;
  const node = (125.04 - 1934.136 * t) * DEG;
  const seen = mean + (centre - 0.00569 - 0.00478 * sin(node)) * DEG;
  const tilt = (23.439291 - t * 0.0130042 + 0.00256 * cos(node)) * DEG;
  const decline = asin(sin(tilt) * sin(seen));
  const flat = 0.016708634 - t * (0.000042037 + 0.0000001267 * t);
  const y = tan(tilt / 2) ** 2;
  // Minutes by which a sundial is ahead of the clock.
  const ahead = (4 / DEG) * (y * sin(2 * mean) - 2 * flat * sin(orbit) + 4 * flat * y * sin(orbit) * cos(2 * mean) - 0.5 * y * y * sin(4 * mean) - 1.25 * flat * flat * sin(2 * orbit));
  const clock = ((days + 0.5) % 1) * 1440;
  const hour = ((clock + ahead + 4 * longitude) / 4 - 180) * DEG;
  const lat = latitude * DEG;
  const up = asin(sin(lat) * sin(decline) + cos(lat) * cos(decline) * cos(hour));
  const round = acos(Math.min(1, Math.max(-1, (sin(lat) * sin(up) - sin(decline)) / (cos(lat) * cos(up))))) / DEG;
  const e = up / DEG;
  const bent = e > 5 ? 58.1 / tan(up) - 0.07 / tan(up) ** 3 : e > -0.575 ? 1735 + e * (-518.2 + e * (103.4 + e * (-12.79 + e * 0.711))) : -20.774 / tan(up);
  return { elevation: e + bent / 3600, azimuth: (sin(hour) > 0 ? round + 180 : 540 - round) % 360 };
}
/** A clear morning from sunrise on: the light goes from red to white, and gains strength as the sun climbs out of the haze. */
export function morningLight({ elevation, azimuth }: Pick<Weather, "elevation" | "azimuth">): Weather {
  const share = (from: number, over: number) => Math.min(1, Math.max(0, (elevation - from) / over));
  const [low, high] = [share(0, 9), share(6, 22)];
  const go = (a: number, b: number, c: number) => a + (b - a) * low + (c - b) * high;
  const color = new THREE.Color("#ff8f4f").lerp(new THREE.Color("#ffc58a"), low).lerp(new THREE.Color("#fff0da"), high);
  return {
    elevation: Math.max(0.4, elevation),
    azimuth,
    turbidity: go(6, 5, 3.4),
    rayleigh: go(2.6, 1.8, 1.2),
    mie: go(0.008, 0.006, 0.004),
    mieG: 0.82,
    sun: go(1.5, 4.4, 4.3),
    sunColor: `#${color.getHexString()}`,
    sky: go(0.85, 0.62, 0.68),
    // The eye opens for the first minutes.
    exposure: go(0.86, 0.64, 0.56) + 0.36 * (1 - share(0, 3)),
    dome: go(0.62, 0.6, 0.55),
  };
}

export interface Outdoors {
  /** Unit vector towards the sun. */
  readonly sunward: THREE.Vector3;
  readonly sun: THREE.DirectionalLight;
  readonly sky: Sky;
  /** Of the weather now, for a renderer that several scenes share. */
  readonly exposure: number;
  /**
   * Shadows cover a square of this half-width round a point. Given how high the tallest thing there stands over it, `high`,
   * the map is cut to that, and the shadow of a wheel starts where the wheel does even at sunrise. Where ground outside
   * the square is in view, `rim` is the share of its width over which the shadows fade out towards either side.
   */
  shadowAt(x: number, y: number, z: number, half: number, high?: number, rim?: number): void;
  /** With `glow` false only the sun moves. Working out the light of the whole sky again takes some milliseconds. */
  set(weather: Weather, glow?: boolean): void;
  dispose(): void;
}

/* A shadow stops dead at the edge of its map. An intensity over 1, which means nothing to three.js, says how softly. */
{
  const [chunk, end] = [THREE.ShaderChunk.shadowmap_pars_fragment, "return mix( 1.0, shadow, shadowIntensity );"];
  // The first of its two lookups is the sun's; the second, after `cubeToUV`, is for lamps.
  if (!(chunk.indexOf(end) > 0 && chunk.indexOf(end) < chunk.indexOf("cubeToUV"))) throw Error("three.js looks its shadows up in another way now");
  THREE.ShaderChunk.shadowmap_pars_fragment = chunk.replace(
    end,
    `float held = shadowIntensity > 1.0 ? smoothstep( 0.0, shadowIntensity - 1.0, 0.5 - abs( shadowCoord.x - 0.5 ) ) : shadowIntensity;
		return mix( 1.0, shadow, held );`,
  );
}

export function outdoors(renderer: THREE.WebGLRenderer, scene: THREE.Scene, weather: Weather, shadowMap = 2048): Outdoors {
  renderer.toneMapping = THREE.ACESFilmicToneMapping;
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = THREE.PCFSoftShadowMap;
  let exposure = weather.exposure;

  const sky = new Sky();
  sky.scale.setScalar(9000);
  sky.frustumCulled = false;
  const u = (sky.material as THREE.ShaderMaterial).uniforms as Record<string, THREE.IUniform>;
  // The model's horizon is bright enough to wash out a dark page, so the drawn dome can be dimmed on its own.
  u.dome = { value: 1 };
  const m = sky.material as THREE.ShaderMaterial;
  m.fragmentShader = m.fragmentShader
    .replace("void main() {", "uniform float dome;\nvoid main() {")
    .replace("gl_FragColor = vec4( retColor, 1.0 );", "gl_FragColor = vec4( retColor * dome, 1.0 );");
  scene.add(sky);

  const sun = new THREE.DirectionalLight("#fff", 1);
  sun.castShadow = true;
  sun.shadow.mapSize.set(shadowMap, shadowMap);
  sun.shadow.bias = -0.0003;
  sun.shadow.normalBias = 0.035;
  sun.shadow.radius = 2.5;
  scene.add(sun, sun.target);

  const sunward = new THREE.Vector3(0, 1, 0);
  const centre = new THREE.Vector3();
  const [across, along] = [new THREE.Vector3(), new THREE.Vector3()];
  let [half, high] = [30, 0];
  let env: THREE.WebGLRenderTarget | undefined;

  const place = () => {
    const c = sun.shadow.camera;
    c.left = c.bottom = -half;
    c.right = c.top = half;
    sun.shadow.normalBias = 0.035;
    if (high) {
      const flat = half * Math.SQRT2 * sunward.y;
      const up = Math.sqrt(1 - sunward.y ** 2);
      c.bottom = -flat - 1.5 * up;
      c.top = flat + high * up;
      sun.shadow.normalBias = 0.003 + (2 * (c.top - c.bottom)) / shadowMap;
    }
    c.near = 1;
    c.far = half * 8 + 60;
    c.updateProjectionMatrix();
    // Moved by whole dots of the shadow map only, or every edge would crawl.
    across.set(sunward.z, 0, -sunward.x).normalize();
    along.crossVectors(sunward, across);
    const snap = (axis: THREE.Vector3, size: number) => {
      const at = sun.target.position.dot(axis);
      const dot = size / shadowMap;
      sun.target.position.addScaledVector(axis, Math.round(at / dot) * dot - at);
    };
    sun.target.position.copy(centre);
    snap(across, c.right - c.left);
    snap(along, c.top - c.bottom);
    sun.position.copy(sun.target.position).addScaledVector(sunward, half * 4 + 30);
    sun.target.updateMatrixWorld();
  };
  const pmrem = new THREE.PMREMGenerator(renderer);
  /** The reflections come from the sky above and earth below, at the light's own brightness. */
  const shine = () => {
    const was = u.dome!.value;
    u.dome!.value = 1;
    const studio = new THREE.Scene();
    const dome = sky.clone();
    // A scene drawn as a block on the page hides its sky, and is lit by it all the same.
    dome.visible = true;
    dome.scale.setScalar(900);
    const earth = new THREE.Mesh(new THREE.CircleGeometry(880, 40).rotateX(-Math.PI / 2), new THREE.MeshBasicMaterial({ color: "#6b5a45" }));
    earth.position.y = -2;
    earth.material.color.multiplyScalar(0.35 + 0.65 * sunward.y);
    studio.add(dome, earth);
    const old = env;
    env = pmrem.fromScene(studio, 0, 0.5, 2000);
    old?.dispose();
    earth.geometry.dispose();
    earth.material.dispose();
    scene.environment = env.texture;
    u.dome!.value = was;
  };
  /** They are gone when the browser has taken the graphics card away, and a scene may have put its own in their place. */
  const regained = () => {
    if (scene.environment === env?.texture) shine();
  };
  renderer.domElement.addEventListener("webglcontextrestored", regained);
  const set = (w: Weather, glow = true) => {
    const el = THREE.MathUtils.degToRad(w.elevation);
    const az = THREE.MathUtils.degToRad(w.azimuth);
    sunward.set(Math.sin(az) * Math.cos(el), Math.sin(el), -Math.cos(az) * Math.cos(el));
    u.turbidity!.value = w.turbidity;
    u.rayleigh!.value = w.rayleigh;
    u.mieCoefficient!.value = w.mie;
    u.mieDirectionalG!.value = w.mieG;
    (u.sunPosition!.value as THREE.Vector3).copy(sunward);
    renderer.toneMappingExposure = exposure = w.exposure;
    sun.color.set(w.sunColor);
    sun.intensity = w.sun;
    scene.environmentIntensity = w.sky;
    u.dome!.value = w.dome;
    place();
    if (glow) shine();
  };
  set(weather);

  return {
    sunward,
    sun,
    sky,
    get exposure() {
      return exposure;
    },
    shadowAt(x, y, z, h, tall = 0, rim = 0) {
      centre.set(x, y, z);
      sun.shadow.intensity = 1 + rim;
      [half, high] = [h, tall];
      place();
    },
    set,
    dispose() {
      renderer.domElement.removeEventListener("webglcontextrestored", regained);
      env?.dispose();
      pmrem.dispose();
      sky.geometry.dispose();
      m.dispose();
    },
  };
}
