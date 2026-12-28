/**
 * A bridge column hardening between the two halves of Interstate 35 in Austin, sawn off where its thermometers sit, with
 * FrankenSim's solution of the cross-section on every cut. The scene has a clock of its own, which runs from the pour until
 * after the forms are off. Metres: +z bears 241.2° and +x 151.2°, and y = 0 is the top of the column's footing.
 */
import * as THREE from "three";
import { columnInSteps, Inside, PLATFORM } from "../../models/bridge-column";
import { fair } from "../../models/fair-sky";
import { sunAt, type Weather } from "../../models/light";
import { slowly } from "../../models/slowly";
import { makeStanding } from "../../models/standing";
import type { State } from "../../machines/column";
import { records } from "../../records";
import { HALF, HIGH, hourly } from "../../scenarios/column";
import { BEARING, place } from "./column-place";
import { breathe, clamp, mix, room, V, type Lab, type Look, type Pin, type Stage } from "./stage";

/** Three in the afternoon on the day after the pour, when the sun stands over the interstate. The light stays there. */
const { elevation, azimuth } = sunAt(new Date("2010-12-21T21:00:00Z"), 30.2164, -97.7513);
const LIGHT: Weather = { elevation, azimuth: azimuth - BEARING, turbidity: 3, rayleigh: 1.5, mie: 0.004, mieG: 0.8, sun: 4.3, sunColor: "#ffe2bb", sky: 0.7, exposure: 0.56, dome: 0.9 };
/** Hours of its life in a second of ours, and seconds that the end stands before it starts again. */
const [PACE, REST] = [4.5, 2.6];

export default async function (stage: Stage, choose: (values: Record<string, unknown>) => void, tell: (now: unknown) => void): Promise<Lab> {
  const r = room(stage, { fov: 30, sway: 2, rise: [-4, 72], depth: 12000, weather: LIGHT, zoom: [0.35, 1.7], offset: (narrow) => (narrow ? [0, 0.02] : [0, 0]) });
  const air = r.air!;
  const light = r.detail === "light";
  // The shadows go along with the traffic. On a phone the cars throw none, and keep the shade under them.
  air.sun.shadow.autoUpdate = !light && !r.still;
  const [rec, spread, wide] = await Promise.all([records.load("column"), records.load("interchange"), records.load("round-austin")]);
  const last = rec.hours.at(-1)!;

  /* ---------- The place ---------- */
  const around = await place({ rec: spread, wide, light, sky: new THREE.Color("#9db8d6"), renderer: r.renderer, draft: r.draft, slowly, eyes: [[104, 65], [84, 34]] });
  r.scene.add(around.group);
  r.regained(() => around.again());
  const sky = fair(r.scene, air, 5200, { seed: 11, cover: 0.42 });
  await breathe();

  /* ---------- The column ---------- */
  const inside = new Inside(rec);
  await slowly(inside.read());
  const column = await slowly(columnInSteps(inside, rec, r.detail));
  r.scene.add(column.group);
  await breathe();
  const crew = new THREE.Group();
  for (const [who, x, z, yaw, vest] of [[4, PLATFORM.x, 0.5, -1.4, "#d8e24a"], [2, -0.9, PLATFORM.z, 3.0, "#f0752e"]] as const) {
    const p = makeStanding({ who, pose: { look: [0.3, -0.3], bend: 0.15 }, vest, helmet: who === 4 ? "#f2f2ee" : "#f4d13c", detail: "light" }).group;
    p.position.set(x, PLATFORM.y, z);
    p.rotation.y = yaw;
    crew.add(p);
  }
  r.scene.add(crew);
  await breathe();

  /* ---------- The clock ---------- */
  let state: State | undefined;
  let [hour, playing, rested, told] = [0, false, 0, -1];
  let formed: boolean | undefined;
  const degrees = (tenths: number) => `${Math.round(tenths / 10)} °F`;
  const find = (name: string, corner: string) => rec.probes.find((p) => p.name === name && p.corner === corner)!;
  const [core, edge, near] = [find("C", "centre"), find("D1", "south"), find("F6", "south")];
  const spots = [core, near, edge].map((p) => column.probe(p.at, p.corner, p.name));
  const pins = () => {
    if (!state) return;
    const out: Pin[] = [];
    if (state.view === "cut") {
      const say = (p: typeof core) => (state!.tint === "heat" ? degrees(hourly(p.seen, hour)) : "");
      if (state.tint === "heat")
        out.push(
          { at: spots[0]!.clone().add(V(0, 0.03, 0)), html: `<b>Middle</b><i>${say(core)}</i>`, cls: "warm" },
          { at: spots[2]!.clone().add(V(0, 0.03, 0)), html: `<b>Corner</b><i>${say(edge)}</i>`, cls: "cool" },
        );
    } else if (state.view === "whole") out.push({ at: V(0, HIGH.cut, HALF.z + 0.3), html: "<b>Thermometers</b><i>75 ft up</i>", cls: "" });
    else out.push({ at: V(0, HIGH.cut, HALF.z + 0.3), html: "<b>The column</b>", cls: "" });
    r.pins(out);
  };
  const show = () => {
    inside.at(hour);
    const on = hour < rec.stripped_h;
    if (formed !== on || !state) {
      formed = on;
      dress();
    }
    pins();
  };
  const dress = () => {
    if (!state) return;
    const { view } = state;
    column.set({ whole: view !== "cut", forms: view !== "today" && hour < rec.stripped_h });
    // Finished, it is drawn as one of the interchange's columns.
    column.group.visible = view !== "today";
    crew.visible = view === "whole" && hour < rec.stripped_h;
    around.later(view === "today");
    air.sun.shadow.needsUpdate = true;
  };
  r.always((s) => {
    sky.drift(s);
    around.drive(s, r.camera.position);
    if (!state || !playing) return;
    if (hour < last) hour = Math.min(last, hour + s * PACE);
    else if ((rested += s) > REST) [hour, rested] = [0, 0];
    show();
    const whole = Math.floor(hour);
    // Half an hour past tells it from one that the reader set.
    if (whole !== told) choose({ hour: (told = whole) + 0.5 });
  });

  /* ---------- Where to look from ---------- */
  const look = (s: State): Look => {
    const n = r.narrow();
    if (s.view === "whole") return { at: V(0, n ? 17 : 17.5, 0), distance: n ? 92 : 78, turn: 68, rise: 9 };
    if (s.view === "today") return { at: V(0, 22, 0), distance: n ? 150 : 128, turn: 58, rise: 17 };
    return { at: V(0, HIGH.cut + (n ? 0.5 : 0.85), 0), distance: n ? 12.4 : 10.4, turn: 48, rise: 14.5 };
  };
  /** Half the square that shadows are drawn in, and the height that they are worked out for. */
  const SHADE = { cut: [HIGH.cut - 2, 5.5, 4], whole: [12, 60, 34], today: [8, 135, 45] } as const;
  const from = [...SHADE.cut] as number[];
  const square = [...SHADE.cut] as number[];
  let cast = false;
  r.always(() => {
    if (cast || !state) return;
    const k = r.gliding();
    SHADE[state.view].forEach((v, i) => (square[i] = mix(from[i]!, v, k)));
    air.shadowAt(0, square[0]!, 0, square[1]!, square[2]!, 0.08);
    air.sun.shadow.needsUpdate = true;
    cast = k === 1;
  });
  air.shadowAt(0, SHADE.cut[0], 0, SHADE.cut[1], SHADE.cut[2], 0.08);

  return {
    update(next: State) {
      const was = state;
      state = next;
      inside.strong.value = next.tint === "strength" ? 1 : 0;
      if (!was || (Number.isInteger(next.hour) && next.hour !== was.hour)) [hour, rested] = [next.hour, 0];
      hour = clamp(hour, 0, last);
      playing = next.play && next.view !== "today" && !r.still;
      if (!was || was.view !== next.view) {
        for (let i = 0; i < 3; i++) from[i] = square[i]!;
        if (!was) SHADE[next.view].forEach((v, i) => (from[i] = square[i] = v));
        cast = false;
        dress();
        r.go(look(next), !was, 2300);
      }
      show();
      r.poke();
      if (!was) void r.start().then(() => tell({ on: true }));
    },
  };
}
