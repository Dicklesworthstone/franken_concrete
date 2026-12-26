/**
 * What it costs to bring a tonne of cement to every county (`twin route`): colour on the land, a line at every ten dollars,
 * and the barges and trains that make it cheaper, on the real rivers and tracks.
 *
 * The engine says which carrier takes a tonne from where to which terminal. The way between the two is the shortest one
 * over the same networks that the engine's kilometres were measured on (`data/make.py`).
 */
import * as THREE from "three";
import type { Country, Ways, Web } from "../../records";
import type { Dye, Ground } from "./country-land";
import { onMap, strips } from "./haul-lines";
import { network } from "./haul-ways";
import { smooth } from "./stage";

export interface Costs {
  /** Dollars a tonne to each county, in the record's order. None where no way was measured. */
  dollars: (number | null)[];
  /** The counties that a barge or a train is the cheapest way to, with the terminal where the truck takes over. */
  ways: [county: number, by: Carrier, from: string, to: string][];
  /** For a view of one county: the part of each way by barge or train, and where its truck sets out. The first is the best. */
  legs: [by: Carrier, from: string, to: string][];
  trucks: string[];
  /** The plant or port that is looked at alone, and the county. */
  from?: string;
  county?: number;
}
export type Carrier = "barge" | "rail";

/** Colours for up to $10, 20, 30, 40, 50 and beyond, the same as in the panel, and one for $100. */
const BANDS = ["#38e0c4", "#8fd98a", "#ffd45e", "#ff9a4a", "#ff5f3c", "#c23a5e", "#5c2466"];
/** How long a change takes to reach the far end of the country, as a share of the whole change, in units of 10 km. */
const WAVE = 1 / 420;

/** The colour on the land. It is there before the ground, whose shader it joins. */
export function dyeing() {
  const uniforms = {
    uPrice: { value: new THREE.DataTexture(new Uint16Array(4), 1, 1, THREE.RGBAFormat, THREE.HalfFloatType) as THREE.Texture },
    uPriceSize: { value: new THREE.Vector2(1, 1) },
    uPriced: { value: 0 },
    uPriceTurn: { value: 1 },
    uPriceWave: { value: 0 },
    uPriceFrom: { value: new THREE.Vector2() },
    uBands: { value: BANDS.map((hex) => new THREE.Color(hex)) },
  };
  const dye: Dye = {
    uniforms,
    head: `
uniform sampler2D uPrice; uniform vec2 uPriceSize, uPriceFrom; uniform float uPriced, uPriceTurn, uPriceWave; uniform vec3 uBands[${BANDS.length}];
/** Cost before and now, and how far each is known, read smoothly between the cells (a cubic B-spline in four reads). */
vec4 priceAt(vec2 uv) {
  vec2 p = uv * uPriceSize - 0.5, i = floor(p), f = p - i;
  vec2 a = (1.0 - f) * (1.0 - f) * (1.0 - f) / 6.0, b = (4.0 - 6.0 * f * f + 3.0 * f * f * f) / 6.0, d = f * f * f / 6.0, c = 1.0 - a - b - d;
  vec2 lo = a + b, hi = c + d, u = (i - 0.5 + b / lo) / uPriceSize, v = (i + 1.5 + d / hi) / uPriceSize;
  return (texture2D(uPrice, u) * lo.x + texture2D(uPrice, vec2(v.x, u.y)) * hi.x) * lo.y + (texture2D(uPrice, vec2(u.x, v.y)) * lo.x + texture2D(uPrice, v) * hi.x) * hi.y;
}
vec3 band(float cost) {
  float x = cost < 55.0 ? clamp(cost / 10.0 - 0.5, 0.0, 5.0) : min(5.0 + (cost - 55.0) / 45.0, 5.999);
  return mix(uBands[int(x)], uBands[int(x) + 1], fract(x));
}`,
    body: `
  // Threads of light need a darker ground, and a price the same colour over forest and desert.
  float grey = 0.14 * dot(lit, vec3(0.3, 0.6, 0.1)) / max(dot(tint, vec3(0.3, 0.6, 0.1)), 0.004);
  lit *= mix(0.62, 1.0, uPriced);
  if (uPriced > 0.0) {
    vec4 p = priceAt(vUv);
    float k = smoothstep(0.0, 1.0, clamp(uPriceTurn * (1.0 + uPriceWave) - min(distance(vAt.xz, uPriceFrom) * ${WAVE.toFixed(5)}, 1.0) * uPriceWave, 0.0, 1.0));
    float cost = mix(p.r, p.g, k), known = clamp(mix(p.b, p.a, k), 0.0, 1.0);
    vec3 dyed = band(cost) * (0.05 + 2.1 * grey);
    float at = cost / 10.0, line = 1.0 - smoothstep(0.3, 1.0, abs(fract(at - 0.5) - 0.5) / max(fwidth(at), 1e-4));
    dyed = mix(dyed, vec3(1.0, 0.96, 0.88) * (0.2 + 1.4 * grey), 0.42 * line);
    lit = mix(lit, mix(lit * 0.5, dyed, known), uPriced * home);
  }`,
  };
  return { dye, uniforms };
}

export interface CostView {
  group: THREE.Group;
  /** How much of it is seen, and how far the last change has come, 0 to 1. */
  show(k: number): void;
  turn(t: number): void;
  /** Where a plant, port or terminal is on the map. */
  place(id: string): THREE.Vector3 | undefined;
  send(costs: Costs): void;
}

export function* layCosts(
  paint: ReturnType<typeof dyeing>,
  c: Country,
  ground: Ground,
  net: Ways,
  spots: THREE.Vector3[],
  kt: number[],
  clock: THREE.IUniform<number>,
  dots: THREE.IUniform<number>,
  light: boolean,
): Generator<void, CostView> {
  const { uniforms } = paint;
  const [wide, tall] = [c.east - c.west, c.north - c.south];

  /* ---------- The counties about each cell of the map ---------- */
  const cols = light ? 288 : 512;
  const rows = Math.round((cols * tall) / wide);
  const [left, top] = [ground.X(c.west), ground.Z(c.north)];
  const [stepX, stepZ] = [(ground.X(c.east) - left) / cols, (ground.Z(c.south) - top) / rows];
  /** Counties by squares of 80 km. */
  const SIDE = 8;
  const squares = new Map<number, number[]>();
  const square = (x: number, z: number) => Math.floor(x / SIDE + 512) * 1024 + Math.floor(z / SIDE + 512);
  spots.forEach((p, j) => {
    const key = square(p.x, p.z);
    squares.set(key, [...(squares.get(key) ?? []), j]);
  });
  const NEAR = 9;
  const [cells, near, share]: [number[], number[], number[]] = [[], [], []];
  const found: [far: number, county: number][] = [];
  for (let r = 0; r < rows; r++) {
    for (let q = 0; q < cols; q++) {
      const [x, z] = [left + (q + 0.5) * stepX, top + (r + 0.5) * stepZ];
      found.length = 0;
      // One ring of squares after the other, until no nearer county can be in the next.
      for (let ring = 0; ring < 6; ring++) {
        for (let i = -ring; i <= ring; i++)
          for (let k = -ring; k <= ring; k += Math.abs(i) === ring ? 1 : 2 * ring || 1)
            for (const j of squares.get(square(x + i * SIDE, z + k * SIDE)) ?? []) found.push([Math.hypot(spots[j]!.x - x, spots[j]!.z - z), j]);
        // Nothing within 160 km: the sea, or another country.
        if (ring === 1 && !found.length) break;
        if (found.length >= NEAR && found.sort((a, b) => a[0] - b[0])[NEAR - 1]![0] <= ring * SIDE) break;
      }
      if (found.length < NEAR || found[0]![0] > 14) continue;
      // The nearest county counts most, and one at the edge of the circle nothing, so that nothing jumps.
      const edge = found[NEAR - 1]![0];
      const weights = found.slice(0, NEAR).map(([far]) => (1 - far / edge) ** 2 / ((far / edge) ** 2 + 0.06));
      const all = weights.reduce((a, b) => a + b);
      cells.push(r * cols + q);
      for (let i = 0; i < NEAR; i++) {
        near.push(found[i]![1]);
        share.push(weights[i]! / all);
      }
    }
    if (r % 6 === 5) yield;
  }
  const [spot, part] = [Uint16Array.from(near), Float32Array.from(share)];
  const half = THREE.DataUtils.toHalfFloat;
  const values = new Uint16Array(cols * rows * 4);
  const texture = new THREE.DataTexture(values, cols, rows, THREE.RGBAFormat, THREE.HalfFloatType);
  texture.magFilter = texture.minFilter = THREE.LinearFilter;
  uniforms.uPrice.value = texture;
  uniforms.uPriceSize.value.set(cols, rows);
  /** What the last answer said, by cell: dollars, and how far they are known. */
  let [cost, known] = [new Float32Array(cells.length), new Float32Array(cells.length)];
  /** The same as it shows, in the middle of a change. */
  const [costWas, knownWas] = [new Float32Array(cells.length), new Float32Array(cells.length)];
  const colour = (dollars: (number | null)[], from: THREE.Vector3 | undefined, first: boolean) => {
    const { uPriceTurn, uPriceWave, uPriceFrom } = uniforms;
    const [t, wave, at] = [uPriceTurn.value, uPriceWave.value, uPriceFrom.value];
    const [next, sure] = [new Float32Array(cells.length), new Float32Array(cells.length)];
    for (let i = 0; i < cells.length; i++) {
      let [sum, all] = [0, 0];
      for (let k = i * NEAR; k < (i + 1) * NEAR; k++) {
        const d = dollars[spot[k]!];
        if (d == null) continue;
        sum += d * part[k]!;
        all += part[k]!;
      }
      next[i] = all ? sum / all : cost[i]!;
      sure[i] = all;
      const [q, r] = [cells[i]! % cols, Math.floor(cells[i]! / cols)];
      const far = Math.min(Math.hypot(left + (q + 0.5) * stepX - at.x, top + (r + 0.5) * stepZ - at.y) * WAVE, 1);
      const k = first ? 1 : smooth(Math.max(0, Math.min(1, t * (1 + wave) - far * wave)));
      costWas[i] = first ? next[i]! : costWas[i]! + (cost[i]! - costWas[i]!) * k;
      knownWas[i] = first ? sure[i]! : knownWas[i]! + (known[i]! - knownWas[i]!) * k;
      values.set([half(costWas[i]!), half(next[i]!), half(knownWas[i]!), half(sure[i]!)], cells[i]! * 4);
    }
    [cost, known] = [next, sure];
    texture.needsUpdate = true;
    uPriceWave.value = from ? 1.4 : 0;
    if (from) at.set(from.x, from.z);
  };
  yield;

  /* ---------- Rivers and tracks ---------- */
  const number = new Map(net.ids.map((id, i) => [id, i]));
  const at = net.ids.map((_, i) => {
    const [x, z] = [ground.X(net.at[i * 2]!), ground.Z(net.at[i * 2 + 1]!)];
    return new THREE.Vector3(x, ground.at(x, z), z);
  });
  const webs: Record<Carrier, Web> = { barge: net.rivers, rail: net.tracks };
  const drawn: { by: Carrier; line: number }[] = [];
  const lines = (["barge", "rail"] as const).flatMap((by) =>
    webs[by].lines.flatMap((own, line) => {
      // One that is a single point at this scale has nothing to draw. Its neighbours meet there.
      if (own.length < 7) return [];
      drawn.push({ by, line });
      return [onMap(ground, own, 3)];
    }),
  );
  yield;
  const bed = yield* strips(ground, lines);
  const flow = new THREE.Float32BufferAttribute(new Float32Array(bed.owner.length * 3), 3);
  const body = new THREE.BufferGeometry();
  body.setAttribute("position", new THREE.Float32BufferAttribute(bed.at, 3));
  body.setAttribute("aAside", new THREE.Float32BufferAttribute(bed.aside, 3));
  body.setAttribute("aRail", new THREE.Float32BufferAttribute(bed.owner.map((i) => (drawn[i]!.by === "rail" ? 1 : 0)), 1));
  body.setAttribute("aFlow", flow);
  body.setIndex(bed.index);
  const shown = { value: 0 };
  const shared = { uShown: shown, uTurn: uniforms.uPriceTurn, uClock: clock, uDots: dots };
  const over = { transparent: true, depthWrite: false, side: THREE.DoubleSide };
  const ribbons = new THREE.Mesh(
    body,
    new THREE.ShaderMaterial({
      name: "freight ways",
      ...over,
      uniforms: shared,
      vertexShader: `
uniform float uTurn, uDots; attribute vec3 aAside, aFlow; attribute float aRail;
varying float vAcross, vGone, vRail, vSeen;
void main() {
  // aFlow: how much went here before and goes here now, 0 to 1, and how far the start of the way is, in units.
  float load = mix(aFlow.x, aFlow.y, smoothstep(0.0, 1.0, uTurn));
  if (load <= 0.0) { gl_Position = vec4(0.0, 0.0, 2.0, 1.0); return; }
  vec4 eye = viewMatrix * vec4(position, 1.0);
  float pixel = -eye.z / uDots;
  vAcross = aAside.z; vGone = aFlow.z; vRail = aRail; vSeen = smoothstep(0.0, 0.02, load);
  gl_Position = projectionMatrix * viewMatrix * vec4(position + vec3(aAside.x, 0.0, aAside.y) * aAside.z * max(0.35 + 1.3 * load, (1.8 + 1.4 * load) * pixel), 1.0);
}`,
      fragmentShader: `
uniform float uShown, uClock; varying float vAcross, vGone, vRail, vSeen;
void main() {
  float a = 1.0 - abs(vAcross), core = smoothstep(0.3, 0.52, a);
  // Tows of barges, and longer trains that go faster.
  float s = vRail > 0.5 ? fract(vGone / 12.0 - uClock * 40.0) : fract(vGone / 9.0 - uClock * 18.0);
  float run = vRail > 0.5 ? smoothstep(0.38, 0.44, s) * smoothstep(1.0, 0.97, s) : smoothstep(0.66, 0.72, s) * smoothstep(1.0, 0.95, s);
  vec3 tint = vRail > 0.5 ? mix(vec3(0.24, 0.14, 0.48), vec3(0.93, 0.86, 1.0), run) : mix(vec3(0.02, 0.16, 0.42), vec3(0.75, 0.96, 1.0), run);
  gl_FragColor = vec4(mix(vec3(0.004, 0.008, 0.018), tint, core), smoothstep(0.0, 0.24, a) * mix(0.72, 0.96, core) * vSeen * uShown);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}`,
    }),
  );
  yield;

  /* ---------- Where the truck takes over ---------- */
  const stops = new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(at.flatMap((p) => [p.x, p.y + 0.5, p.z]), 3));
  const loads = new THREE.Float32BufferAttribute(new Float32Array(at.length * 2), 2);
  stops.setAttribute("aLoad", loads);
  const rings = new THREE.Points(
    stops,
    new THREE.ShaderMaterial({
      name: "freight terminals",
      ...over,
      uniforms: shared,
      vertexShader: `
uniform float uTurn, uDots; attribute vec2 aLoad; varying float vSeen;
void main() {
  float load = mix(aLoad.x, aLoad.y, smoothstep(0.0, 1.0, uTurn));
  vec4 eye = viewMatrix * vec4(position, 1.0);
  vSeen = smoothstep(0.0, 0.03, load);
  gl_Position = load > 0.0 ? projectionMatrix * eye : vec4(0.0, 0.0, 2.0, 1.0);
  gl_PointSize = clamp((2.4 + 2.6 * load) * uDots / -eye.z, 7.0 + 6.0 * load, 34.0);
}`,
      fragmentShader: `
uniform float uShown; varying float vSeen;
void main() {
  float d = length(gl_PointCoord - 0.5) * 2.0;
  float ring = smoothstep(0.42, 0.52, d) * smoothstep(0.86, 0.76, d);
  gl_FragColor = vec4(mix(vec3(0.004, 0.008, 0.018), vec3(0.9, 0.97, 1.0), ring), smoothstep(1.0, 0.88, d) * (0.55 + 0.45 * ring) * vSeen * uShown);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}`,
    }),
  );

  /* ---------- Trucks to one county ---------- */
  const [MOST, PARTS] = [6, 28];
  const arc = new THREE.InstancedBufferGeometry();
  arc.setAttribute("position", new THREE.Float32BufferAttribute(Array.from({ length: PARTS + 1 }, (_, i) => [i / PARTS, -1, 0, i / PARTS, 1, 0]).flat(), 3));
  arc.setIndex(Array.from({ length: PARTS }, (_, i) => [0, 1, 2, 2, 1, 3].map((k) => i * 2 + k)).flat());
  const [starts, goals] = [0, 1].map(() => new THREE.InstancedBufferAttribute(new Float32Array(MOST * 3), 3)) as [THREE.InstancedBufferAttribute, THREE.InstancedBufferAttribute];
  arc.setAttribute("aFrom", starts);
  arc.setAttribute("aTo", goals);
  arc.instanceCount = 0;
  const screen = new THREE.Vector2(1, 1);
  const trucks = new THREE.Mesh(
    arc,
    new THREE.ShaderMaterial({
      name: "freight trucks",
      ...over,
      depthTest: false,
      uniforms: { ...shared, uScreen: { value: screen } },
      vertexShader: `
uniform vec2 uScreen; uniform float uTurn; attribute vec3 aFrom, aTo; varying float vAcross, vGone, vAlong;
vec4 spot(float s) {
  vec3 p = mix(aFrom, aTo, s);
  p.y += 0.4 + 4.0 * s * (1.0 - s) * (0.3 + 0.16 * distance(aFrom.xz, aTo.xz));
  return projectionMatrix * viewMatrix * vec4(p, 1.0);
}
void main() {
  float s = position.x * smoothstep(0.25, 1.0, uTurn);
  vec4 a = spot(s), b = spot(s + 0.01);
  vec2 d = (b.xy / b.w - a.xy / a.w) * uScreen;
  d /= max(length(d), 1e-5);
  vAcross = position.y; vAlong = s; vGone = s * distance(aFrom.xz, aTo.xz);
  a.xy += vec2(-d.y, d.x) * position.y * 5.0 / uScreen * a.w;
  gl_Position = a;
}`,
      fragmentShader: `
uniform float uShown, uClock; varying float vAcross, vGone, vAlong;
void main() {
  float a = 1.0 - abs(vAcross), core = smoothstep(0.35, 0.6, a), s = fract(vGone / 2.6 - uClock * 90.0);
  vec3 tint = mix(vec3(0.5, 0.16, 0.01), vec3(1.0, 0.86, 0.5), smoothstep(0.5, 0.6, s) * smoothstep(1.0, 0.9, s));
  gl_FragColor = vec4(mix(vec3(0.004, 0.008, 0.018), tint, core), smoothstep(0.0, 0.25, a) * mix(0.6, 1.0, core) * uShown);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}`,
    }),
  );
  // Half the picture's size, in points of the canvas's own.
  trucks.onBeforeRender = (gl) => void gl.getDrawingBufferSize(screen).multiplyScalar(0.5);

  const group = new THREE.Group();
  for (const [k, o] of [ribbons, rings, trucks].entries()) {
    o.frustumCulled = false;
    o.renderOrder = 6 + k;
    group.add(o);
  }

  /* ---------- The shortest ways ---------- */
  const nets = { barge: network(net.rivers), rail: network(net.tracks) };
  /** By carrier and line, the place in the drawing. */
  const place = new Map(drawn.map(({ by, line }, i) => [`${by} ${line}`, i]));

  const settle = (a: THREE.BufferAttribute, now: (i: number) => number, first: boolean) => {
    const k = first ? 1 : smooth(uniforms.uPriceTurn.value);
    for (let i = 0; i < a.count; i++) a.setXY(i, a.getX(i) + (a.getY(i) - a.getX(i)) * k, now(i));
    a.needsUpdate = true;
  };
  let first = true;
  return {
    group,
    show(k) {
      uniforms.uPriced.value = shown.value = k;
      group.visible = k > 0;
    },
    turn: (t) => void (uniforms.uPriceTurn.value = t),
    place: (id) => at[number.get(id) ?? -1],
    send(costs) {
      const [from, county] = [costs.from === undefined ? undefined : at[number.get(costs.from)!], costs.county === undefined ? undefined : spots[costs.county]];
      // What goes by each barge or train: the cement of the counties behind it. For one county the best way is the widest.
      const legs = new Map<string, { by: Carrier; from: number; to: number; load: number }>();
      const add = (by: Carrier, a: string, b: string, load: number) => {
        const key = `${by} ${a} ${b}`;
        const leg = legs.get(key) ?? { by, from: number.get(a)!, to: number.get(b)!, load: 0 };
        leg.load += load;
        legs.set(key, leg);
      };
      if (county) costs.legs.forEach(([by, a, b], i) => add(by, a, b, i ? 0.25 : 1));
      else for (const [j, by, a, b] of costs.ways) add(by, a, b, kt[j]!);
      const load = new Float32Array(drawn.length);
      const ends = new Float32Array(drawn.length * 2);
      const heavy = new Float32Array(drawn.length);
      const halts = new Float32Array(at.length);
      for (const leg of legs.values()) {
        halts[leg.to]! += leg.load;
        nets[leg.by].walk(leg.from, leg.to, (line, from, to) => {
          const d = place.get(`${leg.by} ${line}`);
          if (d === undefined) return;
          load[d]! += leg.load;
          // Where several share a line, the marks on it run as the heaviest does.
          if (leg.load <= heavy[d]!) return;
          heavy[d] = leg.load;
          ends.set([from / 10, to / 10], d * 2);
        });
      }
      const [most, full] = [Math.max(1e-6, ...load), Math.max(1e-6, ...halts)];
      settle(flow, (i) => Math.sqrt(load[bed.owner[i]!]! / most), first);
      for (let i = 0; i < bed.owner.length; i++) {
        const d = bed.owner[i]!;
        if (load[d]) flow.setZ(i, ends[d * 2]! + (ends[d * 2 + 1]! - ends[d * 2]!) * bed.along[i]!);
      }
      settle(loads, (i) => Math.sqrt(halts[i]! / full), first);
      colour(costs.dollars, county ?? from, first);
      const set = county ? costs.trucks.slice(0, MOST) : [];
      set.forEach((id, i) => {
        starts.set(at[number.get(id)!]!.toArray(), i * 3);
        goals.set(county!.toArray(), i * 3);
      });
      starts.needsUpdate = goals.needsUpdate = true;
      arc.instanceCount = set.length;
      trucks.visible = set.length > 0;
      first = false;
    },
  };
}
