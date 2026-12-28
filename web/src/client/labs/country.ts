/**
 * The cement map. Each plant stands at its true place as a small kiln line, as large as the carbon dioxide it reported, and
 * the column over it shows what the engine proved about its clinker. Terminals, fly ash and the yards that mix concrete are
 * layers over that.
 */
import * as THREE from "three";
import { LineMaterial } from "three/examples/jsm/lines/LineMaterial.js";
import { LineSegments2 } from "three/examples/jsm/lines/LineSegments2.js";
import { LineSegmentsGeometry } from "three/examples/jsm/lines/LineSegmentsGeometry.js";
import { called } from "../../figures/country";
import { calm, site } from "../../names";
import { slowly } from "../../models/slowly";
import { points, records } from "../../records";
import type { Layout } from "../link";
import { makeGround } from "./country-land";
import { columns, crowd, depot, glows, heap, kilnLine, mixYards, onPhone, spread } from "./country-marks";
import { landscape } from "./photo";
import { clamp, type Lab, type Look, mix, type Pin, room, smooth, V, type Stage } from "./stage";

interface Scene {
  plant: number;
  look: "country" | "plant";
  terminals: boolean;
  ash: boolean;
  yards: boolean;
  plants: [low: number, high: number][];
  clash: number[];
}
/** A mark that has something to say when it is pressed. */
interface Mark {
  at: THREE.Vector3;
  html: string;
  cls: string;
  shown: () => boolean;
}
/**
 * How much of the map is seen: its middle stands in the middle of what the controls leave free, and as wide a piece of it
 * fills that at every size of the window. `5-country.css` puts the still picture where this puts the scene.
 */
export const framed = ({ width, height, covers }: Layout): [x: number, y: number, more: number] => {
  const left = Math.max(0, ...covers.map((c) => c.right));
  return [left / 2 / width, 0, (SEEN * height) / (width - left)];
};
const SEEN = 1.6;
/** Units of height to a thousand tonnes, over the whole country and beside one plant. */
const TALL = { country: 0.0165, plant: 0.0042 };
const esc = (s: string) => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;");

export default async function (stage: Stage, choose: (values: Record<string, unknown>) => void): Promise<Lab> {
  const c = await records.load("country");
  const r = room(stage, { fov: 28, sway: 2.4, rise: [18, 84], offset: (_, l) => framed(l), exposure: 1.2, zoom: [0.3, 1.25] });
  const light = r.detail === "light";
  const ground = await slowly(makeGround(c, ...(await landscape(light)), light));
  const lots = new THREE.LineSegments(new THREE.BufferGeometry().setAttribute("position", new THREE.BufferAttribute(ground.borders(), 3)), new THREE.LineBasicMaterial({ color: "#b9c6d6", transparent: true, opacity: 0.3 }));
  /** Round the district looked at. */
  const edge = new LineSegments2(new LineSegmentsGeometry(), new LineMaterial({ color: "#38e0c4", linewidth: 2.2, transparent: true, opacity: 0.95 }));
  edge.frustumCulled = false;
  r.scene.add(ground.group, lots, edge);

  /* ---------- Light for what stands on the ground ---------- */
  r.scene.add(new THREE.HemisphereLight("#8fa9da", "#3a2416", 1.7));
  const sun = new THREE.DirectionalLight("#ffc890", 2.6);
  sun.position.set(-84, 42, 34);
  r.scene.add(sun);

  /* ---------- Plants ---------- */
  const place = (x: number, z: number) => V(x, ground.at(x, z), z);
  const feet = c.plants.map((p) => place(ground.X(p[2]), ground.Z(p[3])));
  /** As wide as the root of its gas, so that the ground it covers goes with it. */
  const size = c.plants.map((p) => 0.5 + 1.25 * Math.sqrt(p[4] / 1e6));
  spread(feet, 4.6, place);
  onPhone(r.detail === "light");
  const { body, hot } = kilnLine();
  const lines = crowd(body, new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.7, metalness: 0.1, flatShading: true }), feet, size);
  const fires = crowd(hot, new THREE.MeshBasicMaterial({ vertexColors: true, color: new THREE.Color(2.6, 2.6, 2.6) }), feet, size);
  const proof = columns(feet.map((f, i) => V(f.x + 0.2, f.y, f.z - 2.1 * size[i]!)));
  const glow = glows(feet, size.map((s) => s * 5.5));
  r.scene.add(glow, lines.mesh, fires.mesh, proof.mesh);

  /* ---------- Other marks, once their records are here ---------- */
  const marks: Mark[] = [];
  let layers: { terminals: ReturnType<typeof crowd>; ash: ReturnType<typeof crowd>; yards: ReturnType<typeof mixYards> } | undefined;
  /** Pixels that a thing of one unit covers from one unit away. */
  const dots = { value: 1 };
  r.scene.onBeforeRender = (_gl, _scene, camera) => void (dots.value = (camera.projectionMatrix.elements[5]! * r.tall()) / 2);
  const mainland = (x: any) => x.latitude && !["AK", "HI", "PR"].includes(x.state);
  const load = async () => {
    const [depots, power, twin, mixers] = await Promise.all([records.load("terminals"), records.load("ash"), records.load("plants"), records.load("yards")]);
    const terminals: any[] = depots.terminals.filter(mainland);
    const spots = terminals.map((t) => ground.on(Number(t.longitude), Number(t.latitude)));
    terminals.forEach((t, i) =>
      marks.push({
        at: V(spots[i]!.x, spots[i]!.y + 2, spots[i]!.z),
        html: `<b>${esc(site(t.name, t.state))}</b><i>${[t.status === "closed" ? "closed" : "", t.last_reported ? `last reported ${t.last_reported.slice(0, 7)}` : ""].filter(Boolean).join(", ") || "terminal"}</i>`,
        cls: "side",
        shown: () => !!scene?.terminals,
      }),
    );
    const open = new THREE.Color("#7fd4ff");
    const shut = new THREE.Color("#59606b");
    const white = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.55, emissive: "#1d3a4c" });
    const heaps: any[] = power.plants.filter((p: any) => mainland(p) && p.total);
    const at = heaps.map((p) => ground.on(Number(p.longitude), Number(p.latitude)));
    const tons = (v: string) => Math.round(Number(v) * 1000).toLocaleString("en-US");
    heaps.forEach((p, i) =>
      marks.push({ at: V(at[i]!.x, at[i]!.y + 1.5, at[i]!.z), html: `<b>${esc(p.name)}, ${p.state}</b><i>${tons(p.total)} tons of fly ash${p.sold ? `, ${tons(p.sold)} sold` : ""}</i>`, cls: "side", shown: () => !!scene?.ash }),
    );
    layers = {
      terminals: crowd(depot(), white, spots, spots.map(() => 2.7), terminals.map((t) => (t.status === "closed" ? shut : open))),
      ash: crowd(heap(), new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 1, flatShading: true }), at, heaps.map((p) => 0.5 + 0.13 * Math.sqrt(Number(p.total))), heaps.map(() => new THREE.Color("#b9a2ff"))),
      yards: mixYards(points(mixers.at).map(([x, y]) => ground.on(x / 100, y / 100)), new THREE.Color("#c9ef6a"), dots),
    };
    // Cement plants that report no kiln.
    const mills: any[] = twin.plants.filter((p: any) => mainland(p) && p.kiln === "none reported" && p.shown_as === "cement plant");
    const yards = mills.map((p) => p.stands ?? p).map((p) => ground.on(Number(p.longitude), Number(p.latitude)));
    mills.forEach((p, i) => marks.push({ at: V(yards[i]!.x, yards[i]!.y + 2, yards[i]!.z), html: `<b>${esc(calm(p.name))}</b><i>${p.controller ? `${esc(p.controller)}, ` : ""}reports no kiln</i>`, cls: "side", shown: () => true }));
    const others = crowd(depot(), white, yards, yards.map(() => 2.7), yards.map(() => new THREE.Color("#ffe2a8")));
    others.grow(1);
    for (const layer of [layers.terminals, layers.ash]) layer.grow(0);
    await r.prepare(layers.yards.group);
    r.scene.add(layers.terminals.mesh, layers.ash.mesh, others.mesh, layers.yards.group);
  };

  /* ---------- Labels ---------- */
  let scene: Scene | undefined;
  /** A plant by its place in the record, or another mark after them. */
  let pointed = -1;
  const mt = (v: number) => (v / 1000).toFixed(2);
  let tall = TALL.country;
  const label = (k: number, cls = ""): Pin => {
    const p = c.plants[k]!;
    const [a, b] = scene!.plants[k]!;
    const clash = scene!.clash.includes(p[5]);
    const f = feet[k]!;
    const up = scene!.look === "plant" && k === scene!.plant ? 3.4 * size[k]! : proof.high[k]! * tall;
    return { at: V(f.x, f.y + up + 1, f.z - (up > 3.4 * size[k]! ? 2 * size[k]! : 0)), html: `<b>${esc(called(p))}</b><i>${clash ? "can’t add up" : `${mt(a)}–${mt(b)} Mt`}</i>`, cls: `${clash ? "no" : "go"} ${cls}` };
  };
  const pins = () => {
    if (!scene) return;
    const { clash, plant, look } = scene;
    const mine = c.plants[plant]![5];
    const list = clash.includes(mine) && look === "country" ? [] : [plant];
    // Its neighbours in the district, the largest first, where there is room for their names.
    if (!r.narrow() && !clash.includes(mine)) list.push(...c.plants.flatMap((p, k) => (p[5] === mine && k !== plant ? [k] : [])).slice(0, 2));
    if (pointed >= 0 && pointed < feet.length && !list.includes(pointed)) list.unshift(pointed);
    const mark = marks[pointed - feet.length];
    // Where the records clash, one label speaks for the district. It stands at its biggest plant.
    const first = (d: number) => feet[c.plants.findIndex((p) => p[5] === d)]!;
    r.pins([
      ...(mark?.shown() ? [{ at: mark.at, html: mark.html, cls: mark.cls }] : []),
      ...list.map((k) => label(k, k === pointed ? "at" : "")),
      ...(look === "country" ? clash.slice(0, 4).map((d): Pin => ({ at: V(first(d).x, first(d).y + 30, first(d).z), html: `<b>${c.districts[d]![0].replace(/,.*/, "")}</b><i>the records disagree</i>`, cls: "no" })) : []),
    ]);
  };

  /* ---------- Where to look from ---------- */
  const whole = (): Look => (r.narrow() ? { at: V(0, 0, 8), distance: 740, turn: 0, rise: 64 } : { at: V(0, 0, 4), distance: 620, turn: 0, rise: 50 });
  const view = (s: Scene): Look => {
    if (s.look === "country") return whole();
    const f = feet[s.plant]!;
    return { at: V(f.x, f.y + 5, f.z), distance: r.narrow() ? 64 : 60, turn: clamp(-f.x / 12, -16, 16), rise: 24 };
  };
  r.pick(
    () => [...feet.map((f, k) => V(f.x, f.y + size[k]!, f.z)), ...marks.map((m) => (m.shown() ? m.at : V(0, 0, 1e6)))],
    30,
    (k) => {
      pointed = k;
      if (k < feet.length) choose({ plant: called(c.plants[k]!), look: "plant" });
      else pins();
    },
    (k) => {
      pointed = k;
      pins();
    },
  );
  r.go(whole(), true);
  lines.grow(1);
  fires.grow(1);
  await r.start();

  /** How far each layer has come out. */
  const out = { terminals: 0, ash: 0, yards: 0 };
  let close = 0;
  /** The plant that the yards stand round. */
  let beside = -1;
  const bring = () => {
    const [far, near] = [close, scene?.look === "plant" ? 1 : 0];
    if (layers && near && scene!.plant !== beside) {
      beside = scene!.plant;
      const go = layers.yards.round(feet[beside]!);
      r.move("beside", 1900, (t) => go(smooth(t)));
    }
    if (layers && far !== near) r.move("close", 1900, (t) => layers!.yards.close((close = mix(far, near, smooth(t)))));
    for (const name of ["terminals", "ash", "yards"] as const) {
      const [from, to] = [out[name], scene?.[name] ? 1 : 0];
      if (!layers || from === to) continue;
      r.move(name, name === "yards" ? 1600 : 700, (t) => layers![name].grow((out[name] = mix(from, to, t))));
    }
  };
  void load().then(bring, (e) => console.warn("The map's other records did not load", e));

  return {
    update(next: Scene) {
      const was = scene;
      scene = next;
      const mine = c.plants[next.plant]![5];
      const from = [proof.low, proof.high, proof.lit, proof.bad].map((a) => a.slice());
      if (!was || c.plants[was.plant]![5] !== mine || was.clash.join() !== next.clash.join()) {
        ground.mark(mine, next.clash);
        edge.geometry.dispose();
        edge.geometry = new LineSegmentsGeometry().setPositions(ground.borders(mine));
        edge.material.color.set(next.clash.includes(mine) ? "#ff3d22" : "#38e0c4");
        r.move("mark", 700, ground.fade);
      }
      const [t0, t1] = [tall, TALL[next.look]];
      r.move("bounds", was ? 700 : 1500, (t) => {
        const k = 1 - (1 - t) ** 3;
        c.plants.forEach((p, i) => {
          proof.low[i] = mix(from[0]![i]!, next.plants[i]![0], k);
          proof.high[i] = mix(from[1]![i]!, next.plants[i]![1], k);
          proof.lit[i] = mix(from[2]![i]!, p[5] === mine ? 1 : 0, k);
          proof.bad[i] = mix(from[3]![i]!, next.clash.includes(p[5]) ? 1 : 0, k);
        });
        proof.scale((tall = mix(t0, t1, smooth(t))));
        proof.changed();
        if (t === 1) pins();
      });
      bring();
      if (was && (was.look !== next.look || (next.look === "plant" && was.plant !== next.plant))) r.go(view(next), false, 1900);
      if (!was && next.look === "plant") r.go(view(next), true);
      pins();
    },
  };
}
