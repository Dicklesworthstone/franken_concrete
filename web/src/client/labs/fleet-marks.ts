/**
 * What stands and moves on the map of San Antonio: the batch plants on their yards, the mixers, the slabs they pour, the
 * trail behind each truck and the light it throws. Each kind is a few instanced draws, however many there are.
 */
import * as THREE from "three";
import { mergeGeometries } from "three/examples/jsm/utils/BufferGeometryUtils.js";
import { CHUTE, DRUM, MIXER, onAxis, radiusAt } from "../../models/mixer-size";
import { clamp } from "./stage";

const paint = (g: THREE.BufferGeometry, color: string) => {
  const c = new THREE.Color(color);
  const flat = g.index ? g.toNonIndexed() : g;
  flat.deleteAttribute("uv");
  flat.setAttribute("color", new THREE.Float32BufferAttribute(Array.from({ length: flat.attributes.position!.count }, () => [c.r, c.g, c.b]).flat(), 3));
  return flat;
};
const box = (w: number, h: number, d: number, x: number, y: number, z: number, color: string) => paint(new THREE.BoxGeometry(w, h, d).translate(x, y, z), color);

/**
 * The mixer of `models/mixer.ts` for where it is a few millimetres long on the screen: the same wheelbase, frame, cab and
 * four-coned drum with its two spiral bands, from the same table of sizes. Metres, facing +z.
 */
export function smallMixer(): THREE.BufferGeometry {
  const [white, amber, frame, rubber, glass] = ["#ebe9e1", "#f0ae14", "#3c4146", "#15171a", "#1c2a33"];
  const parts: THREE.BufferGeometry[] = [];
  const { steerZ, driveZ, pusherZ, steerX, driveX, frameTop, frameEnd, frameX, cabZ } = MIXER;
  parts.push(box(frameX * 2, 0.27, 3.9 - frameEnd, 0, frameTop - 0.135, (3.9 + frameEnd) / 2, frame));
  // Cab with its glass, bonnet, bumper and the tanks along the frame.
  parts.push(box(2.1, 1.28, 1.5, 0, 1.55, cabZ + 0.75, white), box(1.98, 0.72, 1.42, 0, 2.5, cabZ + 0.72, glass), box(2.06, 0.1, 1.5, 0, 2.9, cabZ + 0.75, white));
  parts.push(box(1.5, 0.85, 1.3, 0, 1.5, cabZ + 2.1, white), box(2.3, 0.4, 0.3, 0, 0.7, cabZ + 2.9, frame), box(1.3, 0.62, 0.06, 0, 1.45, cabZ + 2.78, frame));
  for (const s of [-1, 1]) {
    parts.push(box(0.42, 0.12, 1.25, s * steerX, 1.13, steerZ, white), box(0.5, 0.52, 1.1, s * 0.86, 0.78, 0.35, "#a9adb0"), box(0.6, 0.06, 2.5, s * driveX, 1.13, (driveZ[0] + driveZ[1]) / 2, frame));
    const wheel = (x: number, y: number, z: number, wide: number) => parts.push(paint(new THREE.CylinderGeometry(0.52, 0.52, wide, 12).rotateZ(Math.PI / 2).translate(s * x, y, z), rubber), paint(new THREE.CylinderGeometry(0.27, 0.27, wide + 0.02, 8).rotateZ(Math.PI / 2).translate(s * x, y, z), "#b9bdbf"));
    wheel(steerX, 0.52, steerZ, 0.31);
    wheel(1, 0.52 + MIXER.pusherLift, pusherZ, 0.29);
    for (const z of driveZ) wheel(driveX, 0.52, z, 0.62);
  }
  // The drum: rings along its axis, with the bands wound twice round.
  const [rows, around] = [12, 16];
  const [sin, cos] = [Math.sin(DRUM.tilt), Math.cos(DRUM.tilt)];
  const at = (i: number, j: number) => {
    const s = (DRUM.length * i) / rows;
    const [y, z] = onAxis(s);
    const [r, t] = [radiusAt(s), (j / around) * Math.PI * 2];
    return [r * Math.cos(t), y + r * Math.sin(t) * cos, z + r * Math.sin(t) * sin];
  };
  const colors = [white, amber].map((c) => new THREE.Color(c)) as [THREE.Color, THREE.Color];
  const [pos, col]: [number[], number[]] = [[], []];
  for (let i = 0; i < rows; i++)
    for (let j = 0; j < around; j++) {
      const c = colors[(j + i) % 8 < 2 ? 1 : 0];
      const [a, b, d, e] = [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)];
      pos.push(...[a, d, b, a, e, d].flat());
      for (let k = 0; k < 6; k++) col.push(c.r, c.g, c.b);
    }
  for (const [i, turn] of [[0, 1], [rows, -1]] as const) {
    const [y, z] = onAxis((DRUM.length * i) / rows);
    const c = new THREE.Color(i ? "#4b4842" : white);
    for (let j = 0; j < around; j++) {
      const [a, b] = turn > 0 ? [at(i, j), at(i, j + 1)] : [at(i, j + 1), at(i, j)];
      pos.push(0, y, z, ...a, ...b);
      for (let k = 0; k < 3; k++) col.push(c.r, c.g, c.b);
    }
  }
  const drum = new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(pos, 3)).setAttribute("color", new THREE.Float32BufferAttribute(col, 3));
  drum.computeVertexNormals();
  parts.push(drum);
  // The stand it runs on, the hopper over its mouth, and the chute.
  const [y1, z1] = onAxis(DRUM.ring.at);
  for (const s of [-1, 1]) parts.push(box(0.14, y1 - frameTop - 0.4, 0.5, s * 0.55, (y1 - 0.4 + frameTop) / 2, z1 - 0.2, frame));
  const [y2, z2] = onAxis(DRUM.length);
  parts.push(box(1.1, 0.75, 0.6, 0, y2 + 0.42, z2 - 0.1, amber), box(0.9, y2 - 1.2, 0.16, 0, (y2 + 1.2) / 2, z2 - 0.45, frame));
  parts.push(paint(new THREE.BoxGeometry(0.62, 0.16, CHUTE.main).rotateX(0.32).translate(0, 1.42, CHUTE.post[1] - 0.35), amber));
  return mergeGeometries(parts);
}

/** Copies of one shape that are put down again for every picture. */
export function herd(shape: THREE.BufferGeometry, material: THREE.Material, most: number, tinted = false) {
  const mesh = new THREE.InstancedMesh(shape, material, most);
  mesh.instanceMatrix.setUsage(THREE.DynamicDrawUsage);
  mesh.frustumCulled = false;
  mesh.count = 0;
  if (tinted) mesh.setColorAt(0, new THREE.Color(1, 1, 1));
  let n = 0;
  return {
    mesh,
    put(m: THREE.Matrix4, color?: THREE.Color) {
      mesh.setMatrixAt(n, m);
      if (color) mesh.setColorAt(n, color);
      n++;
    },
    shown() {
      mesh.count = n;
      mesh.instanceMatrix.needsUpdate = true;
      if (mesh.instanceColor) mesh.instanceColor.needsUpdate = true;
      n = 0;
    },
  };
}

/** Copies of a whole model that doesn't move within itself, one draw for each of its meshes. */
export function stamps(model: THREE.Object3D, count: number) {
  model.updateMatrixWorld(true);
  const group = new THREE.Group();
  const parts: { to: THREE.InstancedMesh; own: THREE.Matrix4[] }[] = [];
  model.traverseVisible((o) => {
    if (!(o instanceof THREE.Mesh)) return;
    const own: THREE.Matrix4[] = [];
    for (let k = 0; k < (o instanceof THREE.InstancedMesh ? o.count : 1); k++) {
      const m = new THREE.Matrix4();
      if (o instanceof THREE.InstancedMesh) o.getMatrixAt(k, m);
      own.push(m.premultiply(o.matrixWorld));
    }
    if (!own.length) return;
    const to = new THREE.InstancedMesh(o.geometry, o.material, own.length * count);
    to.frustumCulled = false;
    group.add(to);
    parts.push({ to, own });
  });
  const m = new THREE.Matrix4();
  return {
    group,
    set(i: number, place: THREE.Matrix4) {
      for (const { to, own } of parts) {
        own.forEach((o, k) => to.setMatrixAt(i * own.length + k, m.multiplyMatrices(place, o)));
        to.instanceMatrix.needsUpdate = true;
      }
    },
  };
}

/** The yard of a plant, metres from its chute: where its concrete ends, and its lines for parked trucks. */
export const YARD = { west: -52, east: 64, south: -46, north: 38, bays: 8, bay: 4.7, first: 24, rows: [-24, -10, 4] } as const;
export function yard(): THREE.BufferGeometry {
  const { west, east, south, north } = YARD;
  const parts = [box(east - west, 24, north - south, (east + west) / 2, -12.02, (north + south) / 2, "#8d8a83")];
  for (const z of YARD.rows) for (let i = 0; i <= YARD.bays; i++) parts.push(box(0.22, 0.03, 10.5, YARD.first + (i - 0.5) * YARD.bay, 0.01, z, "#cfc9b4"));
  // The lane under the chute, worn pale by every truck.
  parts.push(box(4.4, 0.02, north - south - 6, 0, 0.005, (north + south) / 2, "#a19d94"));
  return mergeGeometries(parts);
}

/** The blend of what lies on the ground, counts as solid, and yet ends softly. What is under it has to be drawn before. */
export const OVER = { transparent: false, blending: THREE.CustomBlending, blendSrc: THREE.SrcAlphaFactor, blendDst: THREE.OneMinusSrcAlphaFactor, blendSrcAlpha: THREE.ZeroFactor, blendDstAlpha: THREE.OneFactor } as const;

/**
 * What a yard is paved with: panels of concrete cast one beside the other, worn by tyres and white with cement dust round
 * the plant. `uTrue` is 1 where it lies at its true size: there its edge is ragged, and gravel runs out over it.
 */
export function paving() {
  const uTrue = { value: 0 };
  /** `raise` of the land that it lies in. */
  const uRaise = { value: 1 };
  // Its ragged edge goes over into the ground, so it must be drawn after that.
  const material = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.95, ...OVER });
  const f = (v: number) => v.toFixed(1);
  material.onBeforeCompile = (shader) => {
    Object.assign(shader.uniforms, { uTrue, uRaise });
    shader.vertexShader = shader.vertexShader.replace("#include <common>", "#include <common>\nattribute vec3 aCut; varying vec3 vOwn, vCut;").replace("#include <begin_vertex>", "#include <begin_vertex>\nvOwn = position; vCut = aCut;");
    shader.fragmentShader = shader.fragmentShader
      .replace("#include <common>", `#include <common>
uniform float uTrue, uRaise; varying vec3 vOwn, vCut; float wet;
float yh(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float yn(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f); return mix(mix(yh(i), yh(i + vec2(1.0, 0.0)), f.x), mix(yh(i + vec2(0.0, 1.0)), yh(i + 1.0), f.x), f.y); }`)
      .replace("#include <color_fragment>", `#include <color_fragment>
  {
    vec2 p = vOwn.xz;
    float px = max(length(dFdx(p)), length(dFdy(p)));
    // The slabs, six metres to a side, each from a load of its own, with sawn joints between them.
    vec2 slab = floor(p / 6.1), in_ = abs(fract(p / 6.1) - 0.5) * 6.1;
    float joint = clamp(smoothstep(px + 0.05, 0.0, 3.05 - max(in_.x, in_.y)) * 0.08 / max(px, 0.05), 0.0, 0.42);
    float wear = yn(p * 0.09 + 3.0) * 0.5 + yn(p * 0.31) * 0.3 + yn(p * 1.3) * 0.2;
    float fine = smoothstep(0.5, 0.08, px);
    vec3 c = diffuseColor.rgb * (0.80 + 0.16 * yh(slab + 7.0)) * (0.72 + 0.56 * wear);
    c *= 1.0 - 0.10 * fine * (yn(p * 5.3) + yn(p * 17.0) - 1.0);
    // Rubber: two tracks down the lane, and the arcs from it to the bays.
    float lane = smoothstep(0.55, 0.1, abs(abs(p.x) - 1.0)) + 0.6 * smoothstep(3.4, 1.2, abs(p.x));
    float bend = length(p - vec2(20.0, 12.0)), arc = smoothstep(0.7, 0.15, abs(abs(bend - 19.0) - 1.0)) * step(p.x, 20.0) * step(12.0, p.y);
    float run = smoothstep(3.6, 0.8, abs(p.y + 17.0 - 0.6 * sin(p.x * 0.2))) * step(4.0, p.x) + smoothstep(3.6, 0.8, abs(p.y + 3.0)) * step(4.0, p.x);
    float rubber = clamp(lane + arc + 0.55 * run, 0.0, 1.0) * (0.55 + 0.6 * yn(p * vec2(0.8, 0.22)));
    c *= 1.0 - 0.30 * rubber;
    // Oil under every parked truck.
    vec2 bay = vec2(fract((p.x - ${f(YARD.first - YARD.bay / 2)}) / ${f(YARD.bay)}) - 0.5, 0.0) * ${f(YARD.bay)};
    for (int i = 0; i < 3; i++) {
      float z = i == 0 ? ${f(YARD.rows[0])} : i == 1 ? ${f(YARD.rows[1])} : ${f(YARD.rows[2])};
      float d = length(vec2(bay.x, (p.y - z + 1.5) * 0.45)) + 0.9 * yn(p * 1.7);
      c *= 1.0 - 0.34 * smoothstep(1.4, 0.5, d) * step(${f(YARD.first - YARD.bay / 2)}, p.x) * step(p.x, ${f(YARD.first + (YARD.bays - 0.5) * YARD.bay)});
    }
    // Cement dust round the silos, and the wash water running off towards the rack.
    float dust = smoothstep(26.0, 4.0, length((p - vec2(-6.0, 0.0)) * vec2(0.8, 1.0)) + 9.0 * yn(p * 0.2));
    c = mix(c, vec3(0.44, 0.43, 0.40), 0.55 * dust * (1.0 - 0.6 * rubber));
    wet = smoothstep(0.50, 0.62, yn(p * vec2(0.34, 0.16) + 11.0) * 0.7 + yn(p * 0.9) * 0.3) * smoothstep(17.0, 5.0, length(p - vec2(3.0, 25.0)));
    c *= 1.0 - 0.5 * wet;
    c *= 1.0 - joint;
    // Its edge crumbles into gravel.
    float edge = min(min(p.x - ${f(YARD.west)}, ${f(YARD.east)} - p.x), min(p.y - ${f(YARD.south)}, ${f(YARD.north)} - p.y));
    // A road that passes takes a corner of it.
    if (vCut.z > 0.0) edge = min(edge, vCut.z - dot(p, vCut.xy));
    float left = edge - (yn(p * 0.35) * 2.6 + yn(p * 1.9) * 0.9) * uTrue;
    // Gravel lies over it there, thinner and thinner, so that nobody could say where it ends.
    if (uTrue > 0.0) diffuseColor.a = mix(1.0, smoothstep(0.0, 1.0, (left + 1.5 * (yn(p * 2.3) - 0.5)) / 3.4), uTrue);
    if (diffuseColor.a < 0.004) discard;
    c = mix(c, vec3(0.42, 0.38, 0.31) * (0.75 + 0.5 * yn(p * 4.0)), uTrue * smoothstep(5.2, 0.6, left + 1.8 * yn(p * 0.8)) * 0.85);
    diffuseColor.rgb = c;
  }`)
      // Damp concrete keeps its grain: it has a dull sheen in patches, and never is a mirror.
      .replace("#include <roughnessmap_fragment>", "#include <roughnessmap_fragment>\n  roughnessFactor = mix(roughnessFactor, 0.46 + 0.22 * yn(vOwn.xz * 1.7 + 5.0), wet);")
      .replace("#include <lights_fragment_end>", "#include <lights_fragment_end>\n  reflectedLight.directDiffuse *= 0.8 * uRaise;");
  };
  return { material, uTrue, uRaise };
}
/** An open square of side 2 with a band `wide` broad, flat on the ground. */
export function frame(wide: number): THREE.BufferGeometry {
  const s = new THREE.Shape([[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([x, y]) => new THREE.Vector2(x, y)));
  const k = 1 - wide;
  s.holes.push(new THREE.Path([[-k, -k], [-k, k], [k, k], [k, -k]].map(([x, y]) => new THREE.Vector2(x, y))));
  return new THREE.ShapeGeometry(s).rotateX(-Math.PI / 2);
}

/* ---------- Light ---------- */
// It is added to what is there, but counts as solid, so that it is drawn before the trucks and not over them.
/** What is loaded glows amber, and what is empty blue. */
export const [FULL, EMPTY] = [new THREE.Color("#ffb347"), new THREE.Color("#4fc0ff")];

/** Pools of light on the ground: round ones under a lamp, and long ones ahead of a truck. */
export function pools(most: number) {
  const plane = new THREE.PlaneGeometry(2, 2).rotateX(-Math.PI / 2);
  const shape = new THREE.InstancedBufferGeometry();
  shape.setAttribute("position", plane.getAttribute("position"));
  shape.setIndex(plane.index);
  // Middle and heading, then the size along and across, whether it is long and how much it climbs, then the light.
  const own = (["aPlace", "aSize", "aLight"] as const).map((name, i) => {
    const a = new THREE.InstancedBufferAttribute(new Float32Array(most * [4, 4, 3][i]!), [4, 4, 3][i]!).setUsage(THREE.DynamicDrawUsage);
    shape.setAttribute(name, a);
    return a;
  });
  const [place, size, light] = own as [THREE.InstancedBufferAttribute, THREE.InstancedBufferAttribute, THREE.InstancedBufferAttribute];
  const mesh = new THREE.Mesh(
    shape,
    new THREE.ShaderMaterial({
      name: "town pools",
      depthWrite: false,
      blending: THREE.AdditiveBlending,
      vertexShader: `
attribute vec4 aPlace, aSize; attribute vec3 aLight; varying vec2 vAt; varying float vLong; varying vec3 vLight;
void main() {
  // aPlace: x, y, z and the turn about the vertical. aSize: half its width, half its length, 1 for a beam, and how much the ground climbs along it.
  vAt = position.xz; vLong = aSize.z; vLight = aLight;
  float s = sin(aPlace.w), c = cos(aPlace.w);
  vec2 p = position.xz * aSize.xy;
  vec4 at = vec4(aPlace.x + p.x * c + p.y * s, aPlace.y + p.y * aSize.w, aPlace.z - p.x * s + p.y * c, 1.0);
  gl_Position = projectionMatrix * modelViewMatrix * at;
  // Over the map it must clear the hills, and on a street it must stay under the cars.
  gl_Position.z -= (aSize.x < 0.07 ? 0.00025 : 0.0010) * gl_Position.w;
}`,
      fragmentShader: `
varying vec2 vAt; varying float vLong; varying vec3 vLight;
void main() {
  float d = length(vAt), round = max(0.0, 1.0 - d); round = 0.35 * round * round + exp(-d * d * 9.0) * 0.65 * step(d, 1.0);
  float ahead = vAt.y * 0.5 + 0.5, spread = 0.18 + 0.72 * ahead;
  float beam = smoothstep(spread, spread * 0.2, abs(vAt.x)) * smoothstep(0.0, 0.10, ahead) * pow(1.0 - ahead, 1.4) * 1.8;
  gl_FragColor = vec4(vLight * mix(round, beam, vLong), 1.0);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}`,
    }),
  );
  mesh.frustumCulled = false;
  mesh.renderOrder = 7;
  let n = 0;
  return {
    mesh,
    put(x: number, y: number, z: number, turn: number, wide: number, long: number, beam: boolean, color: THREE.Color, strength: number, climb = 0) {
      if (n >= most || strength < 0.004) return;
      place.setXYZW(n, x, y, z, turn);
      size.setXYZW(n, wide, long, beam ? 1 : 0, climb);
      light.setXYZ(n, color.r * strength, color.g * strength, color.b * strength);
      n++;
    },
    shown() {
      shape.instanceCount = n;
      for (const a of own) a.needsUpdate = true;
      n = 0;
    },
  };
}

/** The trail behind each truck: a ribbon through the places where it has just been, that runs out to nothing. */
export function trails(most: number, steps: number) {
  const pos = new Float32Array(most * steps * 2 * 3);
  const col = new Float32Array(most * steps * 2 * 4);
  const faces: number[] = [];
  for (let i = 0; i < most; i++) for (let k = 1; k < steps; k++) {
    const a = (i * steps + k - 1) * 2;
    faces.push(a, a + 1, a + 2, a + 2, a + 1, a + 3);
  }
  const shape = new THREE.BufferGeometry();
  const [at, tint] = [new THREE.BufferAttribute(pos, 3).setUsage(THREE.DynamicDrawUsage), new THREE.BufferAttribute(col, 4).setUsage(THREE.DynamicDrawUsage)];
  shape.setAttribute("position", at);
  shape.setAttribute("color", tint);
  shape.setIndex(new THREE.Uint32BufferAttribute(faces, 1));
  const mesh = new THREE.Mesh(
    shape,
    new THREE.ShaderMaterial({
      name: "town trails",
      depthWrite: false,
      side: THREE.DoubleSide,
      blending: THREE.AdditiveBlending,
      vertexShader: "attribute vec4 color; varying vec4 vColor; void main() { vColor = color; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); gl_Position.z -= 0.0012 * gl_Position.w; }",
      fragmentShader: "varying vec4 vColor; void main() { gl_FragColor = vec4(vColor.rgb * vColor.a, 1.0);\n#include <tonemapping_fragment>\n#include <colorspace_fragment>\n}",
    }),
  );
  mesh.frustumCulled = false;
  mesh.renderOrder = 4;
  let n = 0;
  return {
    mesh,
    steps,
    /** `line` holds x, y, z of each step from the truck backwards. */
    put(line: Float32Array, wide: number, color: THREE.Color, strength: number) {
      if (n >= most) return;
      for (let k = 0; k < steps; k++) {
        const [a, b] = [Math.max(0, k - 1) * 3, Math.min(steps - 1, k + 1) * 3];
        const [dx, dz] = [line[b]! - line[a]!, line[b + 2]! - line[a + 2]!];
        const d = Math.hypot(dx, dz) || 1;
        const share = 1 - k / (steps - 1);
        const w = wide * (0.25 + 0.75 * share);
        const i = (n * steps + k) * 2;
        for (const s of [0, 1]) {
          const side = s ? w : -w;
          pos[(i + s) * 3] = line[k * 3]! - (dz / d) * side;
          pos[(i + s) * 3 + 1] = line[k * 3 + 1]!;
          pos[(i + s) * 3 + 2] = line[k * 3 + 2]! + (dx / d) * side;
          col[(i + s) * 4] = color.r;
          col[(i + s) * 4 + 1] = color.g;
          col[(i + s) * 4 + 2] = color.b;
          col[(i + s) * 4 + 3] = strength * share * share;
        }
      }
      n++;
    },
    shown() {
      shape.setDrawRange(0, n * (steps - 1) * 6);
      at.needsUpdate = tint.needsUpdate = true;
      n = 0;
    },
  };
}

/** A line laid over the road, for the way that one truck takes: bright ahead of it, faint behind. */
export function route(most: number) {
  const pos = new Float32Array(most * 2 * 3);
  const side = new Float32Array(most * 2 * 4);
  const shape = new THREE.BufferGeometry();
  const [at, own] = [new THREE.BufferAttribute(pos, 3), new THREE.BufferAttribute(side, 4)];
  shape.setAttribute("position", at);
  shape.setAttribute("aSide", own);
  const faces: number[] = [];
  for (let k = 1; k < most; k++) faces.push(k * 2 - 2, k * 2 - 1, k * 2, k * 2, k * 2 - 1, k * 2 + 1);
  shape.setIndex(new THREE.Uint32BufferAttribute(faces, 1));
  shape.setDrawRange(0, 0);
  const uniforms = { uWide: { value: 0.1 }, uDone: { value: 0 }, uTint: { value: new THREE.Color() }, uShow: { value: 0 } };
  const mesh = new THREE.Mesh(
    shape,
    new THREE.ShaderMaterial({
      name: "town route",
      depthWrite: false,
      side: THREE.DoubleSide,
      blending: THREE.AdditiveBlending,
      uniforms,
      vertexShader: "attribute vec4 aSide; uniform float uWide; varying float vAcross, vShare; void main() { vAcross = aSide.z; vShare = aSide.w; vec3 p = position + vec3(aSide.x, 0.0, aSide.y) * uWide; gl_Position = projectionMatrix * modelViewMatrix * vec4(p, 1.0); gl_Position.z -= 0.0009 * gl_Position.w; }",
      fragmentShader: "uniform float uDone, uShow; uniform vec3 uTint; varying float vAcross, vShare; void main() { float x = abs(vAcross); float a = (1.0 - smoothstep(0.45, 1.0, x)) * mix(0.10, 0.55, step(uDone, vShare)); gl_FragColor = vec4(uTint * a * uShow, 1.0);\n#include <tonemapping_fragment>\n#include <colorspace_fragment>\n}",
    }),
  );
  mesh.frustumCulled = false;
  mesh.renderOrder = 3;
  return {
    mesh,
    uniforms,
    /** `share` is how much of the drive's time has gone by at each bend. */
    lay(line: { x: number; y: number; z: number; share: number }[]) {
      const n = Math.min(most, line.length);
      for (let k = 0; k < n; k++) {
        const [a, b, p] = [line[Math.max(0, k - 1)]!, line[Math.min(n - 1, k + 1)]!, line[k]!];
        const [dx, dz] = [b.x - a.x, b.z - a.z];
        const d = Math.hypot(dx, dz) || 1;
        for (const s of [0, 1]) {
          const turn = s ? 1 : -1;
          pos.set([p.x, p.y, p.z], (k * 2 + s) * 3);
          side.set([(-dz / d) * turn, (dx / d) * turn, turn, p.share], (k * 2 + s) * 4);
        }
      }
      shape.setDrawRange(0, Math.max(0, n - 1) * 6);
      at.needsUpdate = own.needsUpdate = true;
    },
  };
}

/** Half cubic yards to the sides of a slab of house-foundation thickness, m. */
export function slabOf(volume: number): [wide: number, long: number] {
  // 150 mm, drawn a quarter longer than wide, and no smaller than can be seen.
  const area = (volume * 0.5 * 0.7646) / 0.15;
  const wide = clamp(Math.sqrt(area / 1.25), 9, 40);
  return [wide, wide * 1.25];
}
