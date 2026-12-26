/**
 * The least haul of the country's cement (`twin haul`), on the relief of the cement map. Every county has a line to the
 * plant or port that supplies it, and lights fly along the lines, one for every thousand tonnes. All fly at one speed, so
 * the lights in the air at any moment are the haul: when a district closes and cement comes from farther off, there are
 * more of them.
 *
 * Who supplies a county follows from what the engine prints (`haul-plan.ts`).
 *
 * Two other things to see here: what a tonne costs to bring to each county (`haul-cost.ts`), and what the railroads'
 * waybills say went from region to region (`haul-rails.ts`).
 */
import * as THREE from "three";
import type { FreightScene } from "../../freight";
import { calm, originName, port as portName, stateName } from "../../names";
import { slowly } from "../../models/slowly";
import { records } from "../../records";
import { makeGround } from "./country-land";
import { columns, crowd, glows, harbour, kilnLine, onPhone, spread } from "./country-marks";
import { type CostView, dyeing, layCosts } from "./haul-cost";
import { deal, lotsOf, nearest, sitesOf, supply } from "./haul-plan";
import { layRails, type Moves, type Rails } from "./haul-rails";
import { photo } from "./photo";
import { clamp, type Lab, type Look, mix, type Pin, room, smooth, V, type Stage } from "./stage";

interface Scene {
  /** The origin that ships nothing, or `all` when everything is open. */
  without: string;
  look: "country" | "close" | "cost" | "rail";
  /** Kilometres that one more tonne would save, and thousands of tonnes shipped, by origin. */
  origins: Record<string, [value: number, kt: number]>;
  /** What each port lands with everything open, thousands of tonnes. */
  usual: Record<string, number>;
  /** The states whose cement now comes farthest beyond the usual: code, name, kilometres more. */
  hits: [code: string, name: string, km: number][];
  /** What went by rail in the year that is shown, and the cities that sent or took the most: code, name, thousands of tonnes. */
  cost?: FreightScene;
  rail?: { year: number; moves: Moves; most: [code: string, name: string, kt: number, sent: boolean][] };
}

/** Tonnes to a light, seconds for all of them to leave, and map units a second (10 km each). */
const [LOAD, CYCLE, SPEED] = [1000, 36, 14];
/** Units of height to a thousand tonnes landed at a port. */
const TALL = 0.0085;
/** Texels to a row of the plan's texture. */
const WIDE = 128;
const WARM = ["#ffb24a", "#ff7d4f", "#ffe08a", "#ff8fa3", "#e8b06a"];
const COLD = ["#4fc3ff", "#46e6d0", "#8aa4ff"];
const esc = (s: string) => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;");

/** Longitude and latitude, in degrees, of a point given in metres from the earth's centre (WGS 84). */
const globe = ([x, y, z]: number[]): [number, number] => {
  const deg = 180 / Math.PI;
  return [Math.atan2(y!, x!) * deg, Math.atan2(z!, Math.hypot(x!, y!) * (1 - 0.00669437999014)) * deg];
};

/** Where every lot of cement comes from, for the graphics card: five blocks of rows, a texel to a lot in each. */
const PLAN = (rows: number) => `
uniform highp sampler2D uPlan; uniform float uTurn, uAway;
vec4 entry(int i, int block) { return texelFetch(uPlan, ivec2(i % ${WIDE}, i / ${WIDE} + block * ${rows}), 0); }
/** The way of a lot: from the supplier it had to the one it has, those near the change first. */
void way(float index, out vec3 a, out vec3 b, out vec3 tint, out float glow, out float kt) {
  int i = int(index + 0.5);
  vec4 to = entry(i, 0), was = entry(i, 1), now = entry(i, 2), before = entry(i, 3), after = entry(i, 4);
  float k = smoothstep(0.0, 1.0, clamp(uTurn * 1.7 - before.w * 0.7, 0.0, 1.0));
  a = mix(was.xyz, now.xyz, k); b = to.xyz; kt = to.w; glow = mix(was.w, now.w, k); tint = mix(before.rgb, after.rgb, k);
}
vec3 along(vec3 a, vec3 b, float s) { vec3 p = mix(a, b, s); p.y += 4.0 * s * (1.0 - s) * (0.5 + 0.12 * distance(a.xz, b.xz)); return p; }
`;

export default async function (stage: Stage, choose: (values: Record<string, unknown>) => void): Promise<Lab> {
  const [c, haul] = await Promise.all([records.load("country"), records.load("haul")]);
  const r = room(stage, { fov: 28, sway: 2.4, rise: [18, 84], offset: (narrow) => (narrow ? [0, 0.02] : [0.004, 0.03]), exposure: 1.2, zoom: [0.25, 1.25] });
  const paint = dyeing();
  const light = r.detail === "light";
  const ground = await slowly(makeGround(c, await photo(light ? "country-small" : "country"), light, paint.dye));
  onPhone(r.detail === "light");
  const states = new THREE.LineSegments(new THREE.BufferGeometry().setAttribute("position", new THREE.BufferAttribute(ground.borders(), 3)), new THREE.LineBasicMaterial({ color: "#b9c6d6", transparent: true, opacity: 0.3 }));
  r.scene.add(ground.group, states, new THREE.HemisphereLight("#8fa9da", "#3a2416", 1.7));
  const sun = new THREE.DirectionalLight("#ffc890", 2.6);
  sun.position.set(-84, 42, 34);
  r.scene.add(sun);

  /* ---------- Where cement starts and where it goes ---------- */
  const origins: { name: string; port: boolean; tint: THREE.Color }[] = haul.origins.map((o: any, i: number) => {
    const port = o.kind === "port";
    return { name: o.name, port, tint: new THREE.Color(port ? COLD[i % COLD.length] : WARM[i % WARM.length]) };
  });
  const at = new Map(origins.map((o, i) => [o.name, i]));
  const sites = sitesOf(haul);
  const feet = sites.map((s) => ground.on(...globe(s.at)));
  spread(feet, 5, (x, z) => V(x, ground.at(x, z), z));
  const counties: { state: string; kt: number }[] = haul.places.map((p: any[]) => ({ state: p[0], kt: Number(p[2]) / 1000 }));
  const n = counties.length;
  const spots: THREE.Vector3[] = haul.places.map((p: any[]) => ground.on(...globe(p.slice(3))));
  const near = await slowly(nearest(haul, sites));
  const takes: number[] = haul.places.map((p: any[]) => Number(p[2]));
  const lots = lotsOf(takes);
  const m = lots.county.length;

  /* ---------- The plan, as the graphics card reads it ---------- */
  const rows = Math.ceil(m / WIDE);
  const block = WIDE * rows * 4;
  const cells = new Float32Array(block * 5);
  const plan = new THREE.DataTexture(cells, WIDE, rows * 5, THREE.RGBAFormat, THREE.FloatType);
  lots.county.forEach((j, l) => cells.set([spots[j]!.x, spots[j]!.y + 0.2, spots[j]!.z, counties[j]!.kt], l * 4));
  const shared = { uPlan: { value: plan }, uTurn: { value: 1 }, uAway: { value: 0 } };
  /** Pixels that a unit of height takes one unit from the camera. */
  const dots = { value: 1 };
  r.scene.onBeforeRender = (_gl, _scene, camera) => void (dots.value = (camera.projectionMatrix.elements[5]! * r.tall()) / 2);
  /** Gives every lot its supplier. What flies now starts from where it has got to. */
  const send = (s: Scene, first: boolean) => {
    const t = shared.uTurn.value;
    const open = origins.map((o) => (o.name === s.without ? undefined : s.origins[o.name]));
    const legs = supply(near, open.map((o) => o?.[0]), open.map((o) => o && o[1] * 1000), takes);
    const by = deal(legs, lots);
    // Lots that share a line share its light, which goes by all that the line carries.
    const share = new Uint16Array(m);
    for (let l = 0, end = 0; l < m; l = end) {
      while (end < m && lots.county[end] === lots.county[l] && by[end] === by[l]) end++;
      share.fill(end - l, l, end);
    }
    for (let l = 0; l < m; l++) {
      const j = lots.county[l]!;
      const [was, now, before, after] = [1, 2, 3, 4].map((b) => block * b + l * 4) as [number, number, number, number];
      const k = first ? 1 : smooth(clamp(t * 1.7 - cells[before + 3]! * 0.7));
      for (let q = 0; q < 4; q++) cells[was + q] = mix(cells[was + q]!, cells[now + q]!, k);
      for (let q = 0; q < 3; q++) {
        cells[before + q] = mix(cells[before + q]!, cells[after + q]!, k);
      }
      const f = feet[near.site[by[l]! * n + j]!]!;
      const { tint } = origins[by[l]!]!;
      const kt = (share[l]! * lots.tons[l]!) / 1000;
      cells.set([f.x, f.y + 1.2, f.z, (0.05 + 0.3 * Math.min(1, Math.sqrt(kt) / 18)) / share[l]!], now);
      cells.set([tint.r, tint.g, tint.b, 0], after);
      if (first) {
        cells.copyWithin(was, now, now + 4);
        cells.copyWithin(before, after, after + 4);
      }
    }
  };
  /** The change spreads out from one place: each county's turn comes later the farther off it is. */
  const spreadFrom = (centre: THREE.Vector3) => {
    let far = 1;
    for (const p of spots) far = Math.max(far, p.distanceTo(centre));
    lots.county.forEach((j, l) => (cells[block * 3 + l * 4 + 3] = spots[j]!.distanceTo(centre) / far));
  };

  /* ---------- Lines, lights, and the glow of what each county takes ---------- */
  const sheer = { transparent: true, depthWrite: false, blending: THREE.AdditiveBlending };
  const steps = r.detail === "light" ? 10 : 18;
  const thread = new THREE.InstancedBufferGeometry();
  thread.setAttribute("position", new THREE.Float32BufferAttribute(Array.from({ length: steps + 1 }, (_, i) => [i / steps, 0, 0]).flat(), 3));
  thread.setAttribute("aLot", new THREE.InstancedBufferAttribute(Float32Array.from({ length: m }, (_, l) => l), 1));
  thread.instanceCount = m;
  const lines = new THREE.Line(
    thread,
    new THREE.ShaderMaterial({
      name: "haul lines",
      ...sheer,
      uniforms: shared,
      vertexShader: `${PLAN(rows)}
attribute float aLot; varying vec3 vTint; varying float vLight;
void main() {
  vec3 a, b; float glow, kt; way(aLot, a, b, vTint, glow, kt);
  float s = position.x;
  vLight = glow * mix(1.0, 0.45, s) * (1.0 - uAway);
  gl_Position = projectionMatrix * viewMatrix * vec4(along(a, b, s), 1.0);
}`,
      fragmentShader: "varying vec3 vTint; varying float vLight; void main() { gl_FragColor = vec4(vTint * vLight, 1.0);\n#include <tonemapping_fragment>\n#include <colorspace_fragment>\n}",
    }),
  );
  // Whole lights to every lot, and what is left over goes on to the next, so that they add up to the country's cement.
  const flights: number[] = [];
  let over = 0;
  lots.tons.forEach((t, l) => {
    over += t / LOAD;
    for (let k = 0; over >= 1; over--, k++) flights.push(l, (flights.length * 0.2060113296) % 1, ((k * 0.618034) % 1) - 0.5);
  });
  const clock = { value: 0.37 };
  const swarm = new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(flights, 3));
  const lights = new THREE.Points(
    swarm,
    new THREE.ShaderMaterial({
      name: "haul lights",
      ...sheer,
      uniforms: { ...shared, uClock: clock, uDots: dots },
      vertexShader: `${PLAN(rows)}
uniform float uClock, uDots; varying vec3 vTint; varying float vLight;
void main() {
  // x: the lot, y: when in the cycle it leaves, z: which side of the line it keeps to.
  vec3 a, b; float glow, kt; way(position.x, a, b, vTint, glow, kt);
  float len = max(distance(a.xz, b.xz), 0.05);
  float s = fract(uClock - position.y) * ${(CYCLE * SPEED).toFixed(1)} / len;
  if (s > 1.0) { gl_Position = vec4(0.0, 0.0, 2.0, 1.0); gl_PointSize = 1.0; vLight = 0.0; return; }
  vec3 p = along(a, b, s);
  vec2 d = (b.xz - a.xz) / len;
  p.xz += vec2(-d.y, d.x) * position.z * min(1.2, 0.05 * len) * 4.0 * s * (1.0 - s);
  vec4 eye = viewMatrix * vec4(p, 1.0);
  gl_Position = projectionMatrix * eye;
  float size = uDots * 1.15 / -eye.z;
  gl_PointSize = clamp(size, 2.6, 10.0);
  vLight = smoothstep(0.0, 0.04, s) * smoothstep(1.0, 0.96, s) * min(1.0, size / 2.4) * (1.0 - uAway);
}`,
      fragmentShader: "varying vec3 vTint; varying float vLight; void main() { float d = length(gl_PointCoord - 0.5) * 2.0; float a = max(0.0, 1.0 - d); gl_FragColor = vec4((vTint * a * 1.7 + vec3(1.0) * a * a * a * a * 0.9) * vLight, 1.0);\n#include <tonemapping_fragment>\n#include <colorspace_fragment>\n}",
    }),
  );
  const pool = new THREE.InstancedBufferGeometry();
  const disc = new THREE.PlaneGeometry(2, 2).rotateX(-Math.PI / 2);
  pool.setAttribute("position", disc.getAttribute("position"));
  pool.setIndex(disc.index);
  // A pool to a county, in the tint of its first lot.
  pool.setAttribute("aLot", new THREE.InstancedBufferAttribute(Float32Array.from(lots.start.subarray(0, n)), 1));
  pool.instanceCount = n;
  const towns = new THREE.Mesh(
    pool,
    new THREE.ShaderMaterial({
      name: "haul towns",
      ...sheer,
      depthTest: false,
      uniforms: shared,
      vertexShader: `${PLAN(rows)}
attribute float aLot; varying vec3 vTint; varying vec2 vAt; varying float vLight;
void main() {
  vec3 a, b; float glow, kt; way(aLot, a, b, vTint, glow, kt);
  vAt = position.xz; vLight = clamp(0.35 + kt / 260.0, 0.0, 1.0) * (1.0 - uAway);
  float wide = 0.7 + 0.17 * sqrt(kt);
  gl_Position = projectionMatrix * viewMatrix * vec4(b.x + position.x * wide, b.y, b.z + position.z * wide, 1.0);
}`,
      fragmentShader: "varying vec3 vTint; varying vec2 vAt; varying float vLight; void main() { float d = length(vAt); float a = max(0.0, 1.0 - d); gl_FragColor = vec4(vTint * (0.5 * a * a + 0.9 * exp(-d * d * 26.0)) * vLight, 1.0); }",
    }),
  );
  for (const [k, o] of [towns, lines, lights].entries()) {
    o.frustumCulled = false;
    o.renderOrder = 2 + k;
  }

  /* ---------- Plants and ports ---------- */
  const [plants, ports] = [false, true].map((port) => sites.flatMap((s, k) => (origins[s.of]!.port === port ? [k] : []))) as [number[], number[]];
  const portFeet = ports.map((k) => feet[k]!);
  const shipped = (i: number) => haul.origins[i].tons / 1000;
  const metal = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.7, metalness: 0.1, flatShading: true });
  const embers = () => new THREE.MeshBasicMaterial({ vertexColors: true, color: new THREE.Color(2.6, 2.6, 2.6) });
  const kiln = kilnLine();
  const dock = harbour();
  const white = new THREE.Color("#ffffff");
  const dark = new THREE.Color("#262a31");
  const kilns = crowd(kiln.body, metal, plants.map((k) => feet[k]!), plants.map(() => 1.7), plants.map(() => white));
  const quays = crowd(dock.body, metal, portFeet, ports.map((k) => 1.5 + 0.55 * Math.sqrt(shipped(sites[k]!.of) / 1000)), ports.map(() => white));
  const fires = crowd(kiln.hot, embers(), plants.map((k) => feet[k]!), plants.map(() => 1.7), plants.map(() => white));
  const lamps = crowd(dock.hot, embers(), portFeet, ports.map((k) => 1.5 + 0.55 * Math.sqrt(shipped(sites[k]!.of) / 1000)), ports.map(() => white));
  const glow = glows(plants.map((k) => feet[k]!), plants.map(() => 6.5));
  // One column for a district of two ports, over its first.
  const landing = ports.filter((k, q) => q === 0 || sites[ports[q - 1]!]!.of !== sites[k]!.of);
  const landed = columns(landing.map((k) => V(feet[k]!.x + 0.4, feet[k]!.y, feet[k]!.z - 3)), new THREE.Color(0.12, 0.62, 1.15));
  landed.scale(TALL);
  r.scene.add(glow, towns, lines, lights, kilns.mesh, fires.mesh, quays.mesh, lamps.mesh, landed.mesh);
  /** How far each site has gone dark. */
  const gone = new Float32Array(sites.length);
  const tone = new THREE.Color();
  const black = new THREE.Color(0, 0, 0);
  const dim = () => {
    for (const [list, bodies, hot] of [[plants, kilns, fires], [ports, quays, lamps]] as const) {
      list.forEach((k, q) => {
        bodies.mesh.setColorAt(q, tone.lerpColors(white, dark, gone[k]!));
        hot.mesh.setColorAt(q, tone.lerpColors(white, black, gone[k]!));
        if (list === plants) glow.setColorAt(q, tone);
      });
      bodies.mesh.instanceColor!.needsUpdate = hot.mesh.instanceColor!.needsUpdate = true;
    }
    glow.instanceColor!.needsUpdate = true;
  };

  /* ---------- Labels ---------- */
  let scene: Scene | undefined;
  let pointed = -1;
  let rails: Rails | undefined;
  let costs: CostView | undefined;
  /** The county under the pointer, while costs are shown. */
  let hovered = -1;
  const middle = (of: number) => {
    const mine = feet.filter((_, k) => sites[k]!.of === of);
    return mine.reduce((sum, f) => sum.add(f), V(0, 0, 0)).divideScalar(mine.length);
  };
  const centre = (code: string) => {
    const sum = V(0, 0, 0);
    let all = 0;
    counties.forEach((p, j) => p.state === code && (sum.addScaledVector(spots[j]!, p.kt), (all += p.kt)));
    return sum.divideScalar(all || 1);
  };
  const mt = (kt: number) => `${(kt / 1000).toFixed(kt < 995 ? 2 : 1)} Mt`;
  const pins = () => {
    if (!scene) return;
    const { without, hits } = scene;
    const list: Pin[] = [];
    if (scene.look === "rail") {
      for (const [code, name, kt, sent] of rails ? scene.rail!.most.slice(0, r.narrow() ? 3 : 5) : []) {
        const p = rails!.city(code)!;
        list.push({ at: V(p.x, p.y + 3, p.z), html: `<b>${esc(name)}</b><i>${mt(kt)} ${sent ? "sent" : "arrived"}</i>` });
      }
      return void r.pins(list);
    }
    if (scene.look === "cost") {
      if (!costs || !scene.cost) return void r.pins(list);
      const { names, county, dollars } = scene.cost;
      const pin = (p: THREE.Vector3, high: number, [name, said]: [string, string], cls?: string) =>
        list.push({ at: V(p.x, p.y + high, p.z), html: `<b>${esc(name)}</b>${said ? `<i>${esc(said)}</i>` : ""}`, ...(cls ? { cls } : {}) });
      const site = pointed < 0 || !costs.place(idOf(pointed)) ? undefined : sites[pointed]!;
      if (site) pin(feet[pointed]!, 5, [origins[site.of]!.port ? portName(site.name, site.name.slice(-2)) : calm(site.name), idOf(pointed) === scene.cost.from ? "press for every plant and port" : "press to start here"], "at");
      else if (hovered >= 0 && hovered !== county) pin(spots[hovered]!, 1, [`${haul.places[hovered][1]}, ${haul.places[hovered][0]}`, dollars[hovered] == null ? "no way measured" : `$${dollars[hovered]!.toFixed(2)}, press for its ways`], "at");
      if (county !== undefined && names.county) pin(spots[county]!, 1, names.county, "go");
      if (names.from) pin(costs.place(scene.cost.from ?? scene.cost.trucks[0]!) ?? spots[0]!, 5, names.from);
      if (names.stop) pin(costs.place(names.stop[0])!, 2, [names.stop[1], names.stop[2]]);
      for (const [id, name, said] of (names.first ?? []).slice(0, r.narrow() ? 2 : 4)) pin(costs.place(id)!, 5, [name, said]);
      return void r.pins(list);
    }
    if (pointed >= 0) {
      const s = sites[pointed]!;
      const { name, port } = origins[s.of]!;
      const f = feet[pointed]!;
      const what = name === without ? "press to open again" : port ? `${mt(scene.origins[name]![1])}, press to close` : `press to close ${originName(name)}`;
      list.push({ at: V(f.x, f.y + 5, f.z), html: `<b>${esc(port ? originName(name) : calm(s.name))}</b><i>${esc(what)}</i>`, cls: "at" });
    }
    if (without === "all") {
      const big = origins.map((o, i) => ({ o, i, kt: scene!.origins[o.name]![1] })).sort((a, b) => b.kt - a.kt);
      for (const { o, i, kt } of [...big.filter((b) => !b.o.port).slice(0, r.narrow() ? 2 : 4), ...big.filter((b) => b.o.port).slice(0, 1)]) {
        const m = middle(i);
        list.push({ at: V(m.x, m.y + (o.port ? kt * TALL : 4) + 1, m.z), html: `<b>${esc(originName(o.name))}</b><i>${mt(kt)}</i>` });
      }
    } else {
      const m = middle(at.get(without)!);
      const own = hits.find(([, name]) => name === originName(without));
      list.push({ at: V(m.x, m.y + 6, m.z), html: `<b>${esc(originName(without))}</b><i>closed${own ? `, ${own[2]} km farther` : ""}</i>`, cls: "no" });
      for (const [code, name, km] of hits.filter((h) => h !== own).slice(0, r.narrow() ? 2 : 3)) {
        const p = centre(code);
        list.push({ at: V(p.x, p.y + 3, p.z), html: `<b>${esc(name)}</b><i>${km} km farther</i>` });
      }
    }
    r.pins(list);
  };

  /* ---------- Where to look from ---------- */
  const view = (s: Scene): Look => {
    if (s.look === "cost" && costs && s.cost?.county !== undefined) {
      // The county with all that leads to it in sight.
      const { county, from, trucks, legs } = s.cost;
      const ends = [spots[county]!, ...[from, ...trucks, ...legs.map((l) => l[1])].slice(0, 6).flatMap((id) => (id && costs!.place(id)) || [])];
      const box = new THREE.Box3().setFromPoints(ends);
      const at = box.getCenter(V(0, 0, 0));
      const size = Math.max(box.max.x - box.min.x, 1.6 * (box.max.z - box.min.z));
      return { at, distance: clamp(size * (r.narrow() ? 4.4 : 2.7) + 70, r.narrow() ? 200 : 150, r.narrow() ? 740 : 565), turn: clamp(-at.x / 14, -14, 14), rise: r.narrow() ? 60 : 46 };
    }
    const m = middle(at.get(s.without) ?? at.get("Missouri")!);
    if (s.look !== "close") {
      const whole = r.narrow() ? { at: V(12, 0, 2), distance: 740, turn: 0, rise: 66 } : { at: V(0, 0, 4), distance: 565, turn: 0, rise: 50 };
      return s.without === "all" || s.look === "rail" || s.look === "cost" ? whole : { ...whole, at: whole.at.lerp(V(m.x, 0, m.z), 0.62), distance: whole.distance * 0.86 };
    }
    return { at: V(m.x, m.y + 4, m.z), distance: r.narrow() ? 210 : 165, turn: clamp(-m.x / 14, -14, 14), rise: 34 };
  };
  /** A plant's or port's id in `twin route`. The few ports that hardly any cement lands at are none of its places. */
  const idOf = (k: number) => (origins[sites[k]!.of]!.port ? `port:${sites[k]!.name}` : sites[k]!.id);
  const seats = feet.map((f) => V(f.x, f.y + 1.5, f.z));
  /** A plant or port goes before the county that it stands in. */
  let took = false;
  r.pick(
    () => (scene?.look === "rail" ? [] : seats),
    26,
    (k) => {
      const { name } = origins[sites[k]!.of]!;
      if (scene?.look !== "cost") return choose({ without: scene?.without === name ? "all" : name });
      if (!costs?.place(idOf(k))) return;
      took = true;
      queueMicrotask(() => (took = false));
      choose({ from: scene.cost?.from === idOf(k) ? "any" : idOf(k) });
    },
    (k) => {
      pointed = k;
      pins();
    },
  );
  r.pick(
    () => (scene?.look === "cost" && costs ? spots : []),
    40,
    (j) => {
      const [state, county] = haul.places[j];
      if (!took) choose(scene!.cost!.county === j ? { to: "all" } : { called: `${county}, ${stateName(state)}`, to: scene!.cost!.codes[j] });
    },
    (j) => {
      hovered = j;
      if (scene?.look === "cost") pins();
    },
  );
  r.go(view({ look: "country", without: "all" } as Scene), true);
  for (const layer of [kilns, fires, quays, lamps]) layer.grow(1);
  dim();
  r.always((s) => void (clock.value = (clock.value + s / CYCLE) % 1));
  await r.start();

  /* ---------- What went by rail and what a way costs, each laid when it is first asked for ---------- */
  const once = (lay: () => Promise<void>) => {
    let laid: Promise<void> | undefined;
    return () =>
      (laid ??= lay().catch((e) => {
        laid = undefined;
        throw e;
      }));
  };
  const joins = async (group: THREE.Group) => {
    group.visible = false;
    await r.prepare(group);
    r.scene.add(group);
  };
  const withRails = once(async () => {
    const made = await slowly(layRails(ground, await records.load("rails"), clock, CYCLE, SPEED, dots));
    await joins(made.group);
    rails = made;
  });
  const withCosts = once(async () => {
    const made = await slowly(layCosts(paint, c, ground, await records.load("ways"), spots, counties.map((p) => p.kt), clock, dots, r.detail === "light"));
    await joins(made.group);
    costs = made;
  });
  let year = -1;
  let priced: FreightScene | undefined;
  /** What the camera last turned to while costs were shown. */
  let aimed = "";
  /** How much of each view shows, and which one is on its way. */
  const parts = { plan: 1, rail: 0, cost: 0 };
  let on: keyof typeof parts = "plan";
  /** From one view to another, once what it shows is there. */
  const swap = async () => {
    if (scene?.look === "rail") await withRails();
    if (scene?.look === "cost") await withCosts();
    const own: typeof on = scene?.look === "rail" ? "rail" : scene?.look === "cost" ? "cost" : "plan";
    if (own === "rail" && scene!.rail && scene!.rail.year !== year) {
      rails!.send(scene!.rail.moves);
      year = scene!.rail.year;
      rails!.turn.value = 0;
      r.move("year", 1100, (t) => void (rails!.turn.value = smooth(t)));
    }
    if (own === "cost" && scene!.cost && scene!.cost !== priced) {
      const { from, county } = scene!.cost;
      const moved = !!priced && (from !== priced.from || county !== priced.county);
      costs!.send(scene!.cost);
      priced = scene!.cost;
      costs!.turn(0);
      r.move("price", moved ? 1500 : 500, (t) => costs!.turn(t));
    }
    if (own === on) return;
    on = own;
    const from = { ...parts };
    r.move("part", 1200, (t) => {
      for (const k of ["plan", "rail", "cost"] as const) parts[k] = mix(from[k], own === k ? 1 : 0, smooth(t));
      shared.uAway.value = 1 - parts.plan;
      if (rails) [rails.shown.value, rails.group.visible] = [parts.rail, parts.rail > 0];
      costs?.show(parts.cost);
      for (const o of [towns, lines, lights, landed.mesh]) o.visible = parts.plan > 0;
      landed.scale(TALL * parts.plan);
    });
  };

  return {
    update(next: Scene) {
      const was = scene;
      scene = next;
      if (next.look === "rail" || next.look === "cost" || on !== "plan")
        void swap().then(() => {
          pins();
          // Where a county's ways lead is known once they are laid.
          const aim = `${next.look} ${next.cost?.county ?? ""} ${next.cost?.county === undefined ? "" : next.cost.from ?? "any"}`;
          if (scene === next && next.look === "cost" && aim !== aimed) r.go(view(next), false, 1700);
          aimed = aim;
        }, console.error);
      if (!was || was.without !== next.without) {
        send(next, !was);
        // The one that has just closed, or the one that opens again.
        const changed = at.get(next.without) ?? at.get(was?.without ?? "");
        spreadFrom(changed === undefined ? V(0, 0, 0) : middle(changed));
        plan.needsUpdate = true;
        const from = { gone: gone.slice(), low: landed.low.slice(), high: landed.high.slice(), lit: landed.lit.slice() };
        shared.uTurn.value = 0;
        r.move("plan", was ? 2600 : 1, (t) => {
          shared.uTurn.value = t;
          const k = 1 - (1 - t) ** 3;
          sites.forEach((s, i) => (gone[i] = mix(from.gone[i]!, origins[s.of]!.name === next.without ? 1 : 0, clamp(t * 3))));
          dim();
          landing.forEach((site, q) => {
            const { name } = origins[sites[site]!.of]!;
            const now = next.origins[name]?.[1] ?? 0;
            landed.high[q] = mix(from.high[q]!, now, k);
            landed.low[q] = mix(from.low[q]!, Math.min(now, next.usual[name] ?? 0), k);
            landed.lit[q] = mix(from.lit[q]!, 1, k);
          });
          landed.changed();
        });
      }
      if (!was) r.go(view(next), true);
      else if (was.look !== next.look || was.without !== next.without) r.go(view(next), false, 2100);
      pins();
    },
  };
}
