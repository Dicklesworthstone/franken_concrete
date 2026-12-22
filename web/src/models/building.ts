/**
 * A six-storey cast-in-place concrete frame going up: 24 by 18 m flat plates 220 mm thick on 500 mm columns at 7.5 m,
 * with a core wall one lift ahead. The top deck is formed, reinforced and being poured; the floor under it is full of
 * props, the next two are reshored, and those below are stripped.
 *
 * It is no real building. Its spans, slab depth and storey height are ordinary for flat plates (ACI 318 asks for about
 * span/33 without edge beams), and the forms keep the published sizes of PERI SKYDECK panels, beams and PEP Ergo props:
 * 1.50 by 0.75 m panels 120 mm deep, 2.25 m beams 240 mm deep, props at 2.30 by 1.50 m. Bars, chairs, starters, laps and
 * guard rails follow common practice.
 *
 * Metres and radians; y is up and 0 is the ground, the origin is the middle of the plan, x runs along the 24 m side, and
 * the core stands at the -z edge. The stair tower is on the +x side. The pour runs from -x to +x.
 */
import * as THREE from "three";
import { lenses, v3, type Lenses } from "./kit";
import { Cast } from "./building-cast";
import { platform, rails } from "./building-edge";
import { forms } from "./building-forms";
import { formFace, frame } from "./building-frame";
import { pour } from "./building-pour";
import { embeds, lamps, nets, stacks, stairTower, tools } from "./building-site";
import { hoseAt, standsAt, type Stand } from "./building-size";
import { Bars, cap, mats, starters } from "./building-steel";
import { repeat, weld } from "./crane-weld";

export { COLUMNS, DECK, FORM, FORMS, FRAME, POUR, STEEL, TOWER, WALK, depthAt, frontAt, hoseAt, runAt, standsAt, type Job, type Stand } from "./building-size";

export interface BuildingPose {
  /** Share of the top deck's concrete that is in place, 0 to 1. */
  poured: number;
}
export interface Building {
  group: THREE.Group;
  /** The lamps strung through the floors. */
  lights: Lenses;
  set(pose: Partial<BuildingPose>): void;
  /** Where the pump's end hose should hang now, in the building's frame. */
  hose(): THREE.Vector3;
  /** Where people can stand on and round the deck now. */
  stands(): Stand[];
}

export function makeBuilding({ detail = "full" }: { detail?: "full" | "light" } = {}): Building {
  const fine = detail === "full";
  const group = new THREE.Group();
  const lights = lenses();
  frame(group, fine);
  const face = new Cast();
  formFace(face, fine);
  face.mesh(group);
  forms(group, fine);
  platform(group, fine);
  rails(group, fine);
  mats(group, fine);
  const bars = new Bars();
  const ends = starters(bars, group, fine);
  bars.mesh(group);
  repeat(weld(cap(fine)), ends.map((p) => new THREE.Matrix4().setPosition(p)), group);
  stairTower(group, fine);
  nets(group, fine);
  lamps(group, lights, fine);
  let kit: { set(poured: number): void } | undefined;
  if (fine) {
    stacks(group);
    embeds(group);
    kit = tools(group);
  }
  const wet = pour(group, fine);
  const pose: BuildingPose = { poured: 0.45 };
  const set = (p: Partial<BuildingPose>) => {
    Object.assign(pose, p);
    wet.set(pose.poured);
    kit?.set(pose.poured);
  };
  set({});
  lights.set(true, 1.4);
  return { group, lights, set, hose: () => v3(...hoseAt(pose.poured).at), stands: () => standsAt(pose.poured) };
}

/** For src/studio.ts. `option` may hold `light`, `dark` (lamps off), `poured=`, and `pace=` to run the pour faster than life. */
export function exhibit(option: string) {
  const b = makeBuilding({ detail: option.includes("light") ? "light" : "full" });
  const from = Number(/poured=([\d.]+)/.exec(option)?.[1] ?? 0.45);
  if (option.includes("dark")) b.lights.set(false);
  // 86 cubic metres at 40 an hour.
  const pace = Number(/pace=([\d.]+)/.exec(option)?.[1] ?? 1) / (2.15 * 3600);
  b.set({ poured: from });
  return { object: b.group, reach: 22, at: (t: number) => b.set({ poured: Math.min(1, from + t * pace) }) };
}
