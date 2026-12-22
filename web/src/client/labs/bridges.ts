/**
 * The middle of Pittsburgh at night, from the public record: the ground, three rivers, every road, 1,685 buildings and
 * 204 rated bridges. A bridge the engine turned down burns red under a beam as tall as the weight it is short by.
 */
import * as THREE from "three";
import { bytes, points, records, type Bridge } from "../../records";
import { beam, clamp, type Lab, melt, mix, type Look, type Pin, room, V } from "./stage";

/** Ten meters to a unit, with the hills half as tall again. */
const S = 0.1;
const LIFT = S * 1.5;
/** Buildings stand taller still, so a skyline reads from this far up. */
const TOWER = S * 2.3;
const [NEAR, FAR, WIDE] = [235, 330, 1.42];
const PASS = new THREE.Color(0x4fc3ff);
const FAIL = new THREE.Color(0xff3d22);

export default async function (stage: HTMLElement, choose: (values: Record<string, unknown>) => void): Promise<Lab> {
  const city = await records.load("pittsburgh");
  const r = room(stage, { fov: 30, sway: 4, rise: [14, 70], offset: (narrow) => (narrow ? [0, 0] : [0.03, 0]), exposure: 1.25 });
  const land = bytes(city.land);
  const [W, D] = [city.wide * S, city.tall * S];
  /** Meters east and north, to a place on the map. */
  const X = (x: number) => x * S - W / 2;
  const Z = (y: number) => D / 2 - y * S;
  const cell = (c: number, q: number) => land[clamp(q, 0, city.rows - 1) * city.cols + clamp(c, 0, city.cols - 1)]!;
  const ground = (x: number, y: number) => {
    const [c, q] = [(x / city.wide) * (city.cols - 1), (1 - y / city.tall) * (city.rows - 1)];
    const [c0, q0] = [Math.floor(c), Math.floor(q)];
    return mix(mix(cell(c0, q0), cell(c0 + 1, q0), c - c0), mix(cell(c0, q0 + 1), cell(c0 + 1, q0 + 1), c - c0), q - q0) * LIFT;
  };

  /* ---------- Ground ---------- */
  const hills = new THREE.PlaneGeometry(W, D, city.cols - 1, city.rows - 1).rotateX(-Math.PI / 2);
  const p = hills.getAttribute("position") as THREE.BufferAttribute;
  for (let i = 0; i < p.count; i++) p.setY(i, land[i]! * LIFT);
  hills.computeVertexNormals();
  r.scene.add(
    new THREE.Mesh(
      hills,
      melt(new THREE.MeshStandardMaterial({ color: 0x191d23, roughness: 0.96 }), NEAR, FAR, WIDE, (s) => {
        // A contour line for every ten meters of height.
        s.fragmentShader = s.fragmentShader.replace(
          "#include <color_fragment>",
          `#include <color_fragment>
float rise = vAt.y / ${(10 * LIFT).toFixed(2)};
float line = 1. - min(abs(fract(rise - .5) - .5) / fwidth(rise), 1.);
diffuseColor.rgb = mix(diffuseColor.rgb, vec3(.055, .12, .165), line * .7 * smoothstep(1.2, 2.2, rise));`,
        );
      }),
    ),
  );
  r.scene.add(new THREE.HemisphereLight(0xb9cbe0, 0x14161a, 0.8));
  const moon = new THREE.DirectionalLight(0xd5e2f5, 1.9);
  moon.position.set(-300, 260, -220);
  r.scene.add(moon);

  /* ---------- Rivers ---------- */
  const flatten = (rings: THREE.Vector2[][]) => {
    const at: number[] = [];
    for (const ring of rings) {
      const v = ring.map((q) => [q.x, q.y]);
      for (const f of THREE.ShapeUtils.triangulateShape(ring, [])) for (const i of f) at.push(v[i]![0]!, 0, v[i]![1]!);
    }
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
    g.computeVertexNormals();
    return g;
  };
  const water = new THREE.Mesh(
    flatten(city.water.map((w) => points(w).map(([x, y]) => new THREE.Vector2(X(x), Z(y))))),
    melt(new THREE.MeshBasicMaterial({ color: 0x0b3048, side: THREE.DoubleSide }), NEAR, FAR, WIDE, (s) => {
      s.uniforms.uTime = tide;
      // The ground is coarser than the riverbank, so the water is drawn as if a little nearer, which hides the steps.
      s.vertexShader = s.vertexShader.replace("#include <fog_vertex>", "#include <fog_vertex>\nvec4 nearer = projectionMatrix * (mvPosition - vec4(normalize(mvPosition.xyz) * 14., 0.));\ngl_Position.z = nearer.z / nearer.w * gl_Position.w;");
      s.fragmentShader = s.fragmentShader.replace("#include <common>", "#include <common>\nuniform float uTime;").replace(
        "#include <color_fragment>",
        `#include <color_fragment>
vec2 q = vAt.xz;
float swell = sin(q.x * .11 + q.y * .17 + uTime * .25) + sin(q.x * .23 - q.y * .09 - uTime * .2) + sin((q.x + q.y) * .05 + uTime * .1);
float glint = sin(q.x * .9 + swell * 2.2 + uTime * .5) * sin(q.y * 1.3 - swell * 1.7 - uTime * .4);
diffuseColor.rgb += vec3(.012, .05, .078) * (swell * .14 + .35) + vec3(.03, .08, .11) * smoothstep(.88, 1., glint);`,
      );
    }),
  );
  const tide = { value: 0 };
  water.position.y = 12.2 * LIFT;
  r.scene.add(water);

  /* ---------- Roads ---------- */
  const local: number[] = [];
  for (const line of city.roads[2]!) {
    const v = points(line);
    for (let i = 1; i < v.length; i++) for (const [x, y] of [v[i - 1]!, v[i]!]) local.push(X(x), ground(x, y) + 0.5, Z(y));
  }
  const streets = new THREE.BufferGeometry();
  streets.setAttribute("position", new THREE.Float32BufferAttribute(local, 3));
  r.scene.add(new THREE.LineSegments(streets, melt(new THREE.LineBasicMaterial({ color: 0x6f8199, transparent: true, opacity: 0.32 }), NEAR, FAR, WIDE)));

  type P3 = [x: number, y: number, z: number];
  /** Points no more than `step` meters apart, so a road follows the ground. */
  const fine = (v: [number, number][], step: number) => {
    const out: [number, number][] = [v[0]!];
    for (let i = 1; i < v.length; i++) {
      const [a, b] = [v[i - 1]!, v[i]!];
      const n = Math.max(1, Math.ceil(Math.hypot(b[0] - a[0], b[1] - a[1]) / step));
      for (let k = 1; k <= n; k++) out.push([mix(a[0], b[0], k / n), mix(a[1], b[1], k / n)]);
    }
    return out;
  };
  /** A strip of road along a line, as triangles. */
  const ribbon = (line: P3[], width: number, into: number[]) => {
    const side = line.map((q, i) => {
      const [a, b] = [line[Math.max(0, i - 1)]!, line[Math.min(line.length - 1, i + 1)]!];
      const [dx, dz] = [b[0] - a[0], b[2] - a[2]];
      const n = Math.hypot(dx, dz) || 1;
      return [q, (-dz / n) * (width / 2), (dx / n) * (width / 2)] as const;
    });
    for (let i = 1; i < side.length; i++) {
      const [[a, ax, az], [b, bx, bz]] = [side[i - 1]!, side[i]!];
      const [a0, a1, b0, b1] = [[a[0] + ax, a[1], a[2] + az], [a[0] - ax, a[1], a[2] - az], [b[0] + bx, b[1], b[2] + bz], [b[0] - bx, b[1], b[2] - bz]];
      into.push(...a0!, ...a1!, ...b0!, ...b0!, ...a1!, ...b1!);
    }
  };
  const mesh = (at: number[], m: THREE.Material) => {
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
    g.computeVertexNormals();
    return new THREE.Mesh(g, m);
  };
  const lanes: P3[][] = [];
  for (const [kind, width, color, opacity] of [[1, 1.7, 0xc98a3a, 0.5], [0, 2.8, 0xffb45c, 0.8]] as const) {
    const at: number[] = [];
    for (const line of city.roads[kind]!) {
      const v = fine(points(line), 45).map(([x, y]): P3 => [X(x), ground(x, y) + 0.8, Z(y)]);
      ribbon(v, width, at);
      if (v.length > 12) lanes.push(v);
    }
    r.scene.add(mesh(at, melt(new THREE.MeshBasicMaterial({ color, transparent: true, opacity, side: THREE.DoubleSide, depthWrite: false }), NEAR, FAR, WIDE)));
  }

  /* ---------- Buildings, with some of the lights on ---------- */
  const walls: number[] = [];
  const roofs: number[] = [];
  for (const tower of city.towers) {
    const v = points(tower, 1);
    const [x0, y0] = v[0]!;
    const low = ground(x0, y0) - 0.6;
    const high = low + 0.6 + tower[0]! * TOWER;
    const at = v.map(([x, y]) => new THREE.Vector2(X(x), Z(y)));
    for (let i = 0; i < at.length; i++) {
      const [a, b] = [at[i]!, at[(i + 1) % at.length]!];
      walls.push(a.x, low, a.y, b.x, low, b.y, b.x, high, b.y, a.x, low, a.y, b.x, high, b.y, a.x, high, a.y);
    }
    for (const f of THREE.ShapeUtils.triangulateShape(at, [])) for (const i of f) roofs.push(at[i]!.x, high, at[i]!.y);
  }
  const lights = (s: any) => {
    s.fragmentShader = s.fragmentShader.replace(
      "#include <emissivemap_fragment>",
      `#include <emissivemap_fragment>
vec3 face = normalize(cross(dFdx(vAt), dFdy(vAt)));
vec2 pane = vec2(dot(vAt.xz, normalize(vec2(-face.z, face.x) + 1e-5)) / .95, vAt.y / .95);
vec2 id = floor(pane);
float lit = step(.66, fract(sin(dot(id, vec2(12.9898, 78.233))) * 43758.5453));
vec2 edge = step(vec2(.18, .24), fract(pane)) * step(fract(pane), vec2(.82, .8));
// Far off, the panes blend into one warm wall instead of sparkling.
float close = clamp(1.5 - max(fwidth(pane.x), fwidth(pane.y)) * 1.6, 0., 1.);
totalEmissiveRadiance += vec3(1., .62, .26) * mix(.085, lit * edge.x * edge.y * .95, close) * step(abs(face.y), .5);`,
    );
  };
  r.scene.add(mesh(walls, melt(new THREE.MeshStandardMaterial({ color: 0x2b323c, roughness: 0.7, side: THREE.DoubleSide }), NEAR, FAR, WIDE, lights)));
  r.scene.add(mesh(roofs, melt(new THREE.MeshStandardMaterial({ color: 0x3f4854, roughness: 0.8, side: THREE.DoubleSide }), NEAR, FAR, WIDE)));

  /* ---------- Bridges ---------- */
  const deckAt: number[] = [];
  const owner: number[] = [];
  const tops: THREE.Vector3[] = [];
  const level = 12.2 * LIFT;
  city.bridges.forEach((b: Bridge, n) => {
    const line = fine(points(b.deck), 30);
    const [first, last] = [line[0]!, line.at(-1)!];
    const [h0, h1] = [ground(...first), ground(...last)];
    const long = b.long > 150;
    const v = line.map(([x, y], i): P3 => [X(x), Math.max(ground(x, y) + 1.1, mix(h0, h1, i / (line.length - 1)) + 1.1, long ? level + 2.4 : 0), Z(y)]);
    ribbon(v, long ? 3.6 : 3, deckAt);
    if (long) {
      // The long ones get an arch, as most of them have.
      const size = v.length;
      for (const side of [-1.5, 1.5]) {
        const arch = v.map((q, i): P3 => {
          const [a, c] = [v[Math.max(0, i - 1)]!, v[Math.min(size - 1, i + 1)]!];
          const m = Math.hypot(c[0] - a[0], c[2] - a[2]) || 1;
          return [q[0] - ((c[2] - a[2]) / m) * side, q[1] + Math.sin((i / (size - 1)) * Math.PI) * Math.min(7, b.long * 0.016), q[2] + ((c[0] - a[0]) / m) * side];
        });
        ribbon(arch, 0.7, deckAt);
        const top = arch.flatMap((q, i) => (i % 2 ? [q, [q[0], v[i]![1], q[2]] as P3] : []));
        for (let i = 1; i < top.length; i += 2) {
          const [a, c] = [top[i - 1]!, top[i]!];
          deckAt.push(a[0] - 0.12, a[1], a[2], a[0] + 0.12, a[1], a[2], c[0], c[1], c[2]);
        }
      }
    }
    while (owner.length < deckAt.length / 3) owner.push(n);
    const mid = v[Math.floor(v.length / 2)]!;
    tops.push(V(mid[0], mid[1], mid[2]));
  });
  const decks = new THREE.BufferGeometry();
  decks.setAttribute("position", new THREE.Float32BufferAttribute(deckAt, 3));
  const tint = new THREE.BufferAttribute(new Float32Array(deckAt.length), 3);
  decks.setAttribute("color", tint);
  r.scene.add(new THREE.Mesh(decks, melt(new THREE.MeshBasicMaterial({ vertexColors: true, side: THREE.DoubleSide, toneMapped: false }), NEAR, FAR, WIDE)));

  const n = city.bridges.length;
  const column = new THREE.CylinderGeometry(1, 1, 1, 10, 1, true).translate(0, 0.5, 0);
  const beams = new THREE.InstancedMesh(
    column,
    melt(new THREE.MeshBasicMaterial({ map: beam(), color: 0xff4a2a, transparent: true, opacity: 0.85, blending: THREE.AdditiveBlending, depthWrite: false, side: THREE.DoubleSide }), NEAR, FAR, WIDE),
    n,
  );
  beams.frustumCulled = false;
  r.scene.add(beams);

  const now = new Float32Array(n);
  const height = new Float32Array(n);
  const paint = () => {
    const c = new THREE.Color();
    for (let i = 0; i < owner.length; i++) {
      const k = owner[i]!;
      c.copy(PASS).lerp(FAIL, now[k]!);
      tint.setXYZ(i, c.r, c.g, c.b);
    }
    tint.needsUpdate = true;
    const m = new THREE.Matrix4();
    for (let k = 0; k < n; k++) {
      const t = tops[k]!;
      m.makeScale(0.75, Math.max(0.001, height[k]!), 0.75).setPosition(t.x, t.y, t.z);
      beams.setMatrixAt(k, m);
    }
    beams.instanceMatrix.needsUpdate = true;
  };

  /* ---------- Traffic ---------- */
  const COUNT = r.narrow() ? 90 : 220;
  const cars = new Float32Array(COUNT * 3);
  const shade = new Float32Array(COUNT * 3);
  const trips = Array.from({ length: COUNT }, (_, i) => {
    const lane = lanes[(i * 37) % lanes.length]!;
    const back = i % 2 === 1;
    shade.set(back ? [1, 0.16, 0.08] : [1, 0.93, 0.78], i * 3);
    return { lane, back, at: (i * 0.6180339) % 1, pace: 0.55 + ((i * 7) % 10) / 16 };
  });
  const traffic = new THREE.BufferGeometry();
  const where = new THREE.BufferAttribute(cars, 3);
  traffic.setAttribute("position", where);
  traffic.setAttribute("color", new THREE.BufferAttribute(shade, 3));
  const flow = new THREE.Points(traffic, melt(new THREE.PointsMaterial({ size: 1.7, vertexColors: true, transparent: true, opacity: 0.95, blending: THREE.AdditiveBlending, depthWrite: false }), NEAR, FAR, WIDE));
  flow.frustumCulled = false;
  r.scene.add(flow);
  const drive = (s: number) => {
    tide.value += s;
    trips.forEach((t, i) => {
      t.at = (t.at + (s * t.pace) / t.lane.length) % 1;
      const f = (t.back ? 1 - t.at : t.at) * (t.lane.length - 1);
      const [a, b] = [t.lane[Math.floor(f)]!, t.lane[Math.min(t.lane.length - 1, Math.floor(f) + 1)]!];
      const [dx, dz] = [b[0] - a[0], b[2] - a[2]];
      const m = Math.hypot(dx, dz) || 1;
      const off = t.back ? 0.6 : -0.6;
      where.setXYZ(i, mix(a[0], b[0], f % 1) - (dz / m) * off, mix(a[1], b[1], f % 1) + 0.6, mix(a[2], b[2], f % 1) + (dx / m) * off);
    });
    where.needsUpdate = true;
  };
  drive(0);
  r.always(drive);

  /* ---------- What the engine said ---------- */
  const index = new Map(city.bridges.map((b, i) => [b.id, i]));
  const home = (): Look => (r.narrow() ? { at: V(-28, 4, 12), distance: 560, turn: -52, rise: 38 } : { at: V(-6, 0, 12), distance: 440, turn: -54, rise: 25 });
  let scene: { at: string; over: Record<string, number> } = { at: "", over: {} };
  let hovered = -1;
  const label = (i: number, cls = ""): Pin => {
    const b = city.bridges[i]!;
    const over = scene.over[b.id];
    return { at: tops[i]!.clone().setY(tops[i]!.y + (over ? height[i]! * 0.55 : 3)), html: `<b>${b.name.replaceAll("&", "&amp;")}</b><i>${over ? `${over.toLocaleString("en-US")} lb over` : "clear"}</i>`, cls: `${over ? "no" : "go"} ${cls}` };
  };
  const pins = () => {
    const chosen = scene.at ? [index.get(scene.at)!] : [];
    if (hovered >= 0 && !chosen.includes(hovered)) chosen.push(hovered);
    if (!scene.at)
      for (const [id] of Object.entries(scene.over)
        .filter(([id]) => /[a-z]/.test(city.bridges[index.get(id)!]!.name) && !/^(Ramp|Route|I-)/.test(city.bridges[index.get(id)!]!.name))
        .sort((a, b) => city.bridges[index.get(b[0])!]!.long - city.bridges[index.get(a[0])!]!.long)
        .slice(0, r.narrow() ? 3 : 5)) {
        const i = index.get(id)!;
        if (!chosen.includes(i)) chosen.push(i);
      }
    r.pins(chosen.map((i) => label(i, scene.at === city.bridges[i]!.id || i === hovered ? "at" : "")));
  };
  r.pick(() => tops, 26, (i) => choose({ at: scene.at === city.bridges[i]!.id ? "" : city.bridges[i]!.id }), (i) => {
    hovered = i;
    pins();
  });
  r.go(home(), true);
  paint();
  await r.start();

  return {
    update(next) {
      const moved = next.at !== scene.at;
      scene = next;
      const from = [now.slice(), height.slice()];
      const to = city.bridges.map((b) => (scene.over[b.id] ? 1 : 0));
      const tall = city.bridges.map((b) => (scene.over[b.id] ? 6 + Math.min(46, scene.over[b.id]! / 900) : 0));
      r.move("verdicts", 520, (t) => {
        for (let k = 0; k < n; k++) {
          now[k] = mix(from[0]![k]!, to[k]!, t);
          height[k] = mix(from[1]![k]!, tall[k]!, 1 - (1 - t) ** 3);
        }
        paint();
        if (t === 1) pins();
      });
      if (moved) {
        const i = index.get(scene.at);
        r.go(i === undefined ? home() : { at: tops[i]!.clone(), distance: r.narrow() ? 190 : 170, turn: -38, rise: 24 });
      }
    },
  };
}
