/**
 * The crew of a deck pour, each with the tool of their job: the hose, a come-along, a vibrator, a straightedge for two, a
 * bull float, tie-wire pliers, a radio for the crane and the remote of the pump. They walk when their place has moved on.
 *
 * Tool sizes are ordinary catalogue ones: a 19 in come-along on a 5 ft handle, a 12 ft straightedge, a 48 in bull float on
 * 16 ft of handle, a 1 1/2 in vibrator head. Strokes and steps are movements of people, not computed physics.
 * Metres and seconds, in the building's frame.
 */
import * as THREE from "three";
import type { Job, Stand } from "./building-size";
import { HIGH, alu, timber } from "./building-forms";
import { slab } from "./crane-steel";
import { weld } from "./crane-weld";
import { fuse } from "./fuse";
import { bar, box, cyl, mats, paint, tube, v3, type V3 } from "./kit";
import { HOSE, POSES, SLAB, STRIDE, makeStanding, screeding, walking, type Hand, type Standing, type StandingPose } from "./standing";

type Three = readonly [number, number, number];
const TAU = Math.PI * 2;
const line = (a: Three, b: Three, t: number): Three => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];

/* ---------- Poses with a tool ---------- */

/** A hand laid over a handle that runs from low in front to high behind. */
const over = (at: Three, side: 1 | -1, grip = 0.9): Hand => ({ at, fingers: [-side, -0.05, 0.15], palm: [0, -0.7, -0.7], grip, out: 0.45 });
/** The come-along: its blade on the forms, and the end of its handle. */
const RAKE: [Three, Three] = [[0.03, 0.04, 1.3], [-0.1, 1.22, 0.16]];
function raking(pull: number, lift: number): StandingPose {
  const move = ([x, y, z]: Three): Three => [x, y + lift * 0.12, z - pull * 0.42];
  const [a, b] = [move(RAKE[0]), move(RAKE[1])];
  return {
    ...POSES.ease, hips: [0, 0.86, -0.12 - pull * 0.14], turn: 0.18, lean: 0.36 - pull * 0.16, bend: 0.3 - pull * 0.08, twist: 0.1, look: [0.3, 0],
    hands: [over(line(a, b, 0.66), 1), over(line(a, b, 0.92), -1)],
    feet: [{ at: [0.15, 0, 0.2], yaw: 0.14, pitch: 0 }, { at: [-0.15, 0, -0.32], yaw: -0.4, pitch: 0.12 }],
  };
}
/** The bull float's handle passes at this person's right hand. `out` pushes it away, 0 to 1. */
const FLOAT_X = -0.2;
function floating(out: number): StandingPose {
  const z = out * 0.34;
  return {
    ...POSES.ease, hips: [0, 0.9, -0.04 + out * 0.08], turn: -0.25, lean: 0.06 + out * 0.12, bend: 0.1 + out * 0.08, twist: -0.1, look: [0.22, 0.15],
    hands: [{ ...over([FLOAT_X + 0.03, 1.0, 0.38 + z], 1), palm: [0, -1, -0.1] }, { ...over([FLOAT_X - 0.02, 1.03, 0.08 + z], -1), palm: [0, -1, -0.1], out: 0.7 }],
    feet: [{ at: [0.13, 0, 0.2], yaw: 0.1, pitch: 0 }, { at: [-0.14, 0, -0.22], yaw: -0.45, pitch: 0.06 }],
  };
}
const VIBRATING: StandingPose = {
  ...POSES.hose, hips: [0, 0.87, -0.1], lean: 0.16, bend: 0.2, look: [0.45, 0],
  hands: [{ ...POSES.hose.hands[0], at: [0.06, 1.02, 0.4] }, { ...POSES.hose.hands[1], at: [-0.05, 0.82, 0.42] }],
};
const TYING: StandingPose = {
  ...POSES.screed, hips: [0, 0.7, -0.3], lean: 1.15, bend: 0.6, look: [-0.35, 0],
  hands: [{ at: [0.09, 0.1, 0.4], fingers: [-0.4, -0.8, 0.4], palm: [-0.6, -0.2, -0.7], grip: 0.7, out: 0.3 }, { at: [-0.05, 0.13, 0.36], fingers: [0.3, -0.9, 0.3], palm: [0.9, -0.1, -0.3], grip: 0.95, out: 0.3 }],
};
/** One arm up for the crane, and the radio at the mouth. */
const CALLING: StandingPose = {
  ...POSES.ease, look: [-0.4, 0.2], twist: 0.1,
  hands: [{ at: [0.3, 1.93, 0.12], fingers: [0.05, 1, 0.05], palm: [0, 0, 1], grip: 0.15, out: 0.4 }, { at: [-0.075, 1.5, 0.2], fingers: [0.35, 1, 0], palm: [0.4, 0, -1], grip: 0.8, out: 0.35 }],
};

/* ---------- Tools ---------- */

const EDGE = { long: 3.66, apart: 1.2 } as const;
const POLE = 4.7;
function toolOf(job: Job, fine: boolean): THREE.Group | undefined {
  const g = new THREE.Group();
  const [bright, black, seg] = [alu(), mats.black(), fine ? 10 : 4];
  if (job === "rake") {
    const [a, b] = RAKE.map((p) => v3(...p)) as [V3, V3];
    bar(g, timber(), a, b.clone().lerp(a, -0.08), 0.016, seg);
    const blade = slab(g, bright, 0.48, 0.1, 0.004, a.x, a.y + 0.04, a.z, 0, -0.35);
    blade.updateMatrix();
  } else if (job === "strike") {
    slab(g, bright, EDGE.long, 0.1, 0.05, -EDGE.apart, SLAB + 0.05, 0.34);
    if (fine) slab(g, bright, EDGE.long, 0.006, 0.1, -EDGE.apart, SLAB + 0.003, 0.33);
  } else if (job === "float") {
    // From the platform the blade lies 0.425 m above the soles.
    const [end, far] = [v3(FLOAT_X, 1.06, -0.25), v3(FLOAT_X, 0.49, POLE)];
    bar(g, bright, end, far, 0.022, seg);
    box(g, bright, 1.22, 0.02, 0.2, FLOAT_X, 0.437, POLE, { r: fine ? 0.008 : 0 });
    slab(g, bright, 0.3, 0.05, 0.06, FLOAT_X, 0.465, POLE);
  } else if (job === "vibrate") {
    // The head stands in the concrete, and the shaft hangs over the hands and runs back to a motor on the bars.
    const shaft = [v3(0.02, 0.34, 0.66), v3(0.015, 0.72, 0.5), v3(0.01, 1.02, 0.4), v3(-0.05, 1.12, 0.28), v3(-0.3, 0.95, 0.12), v3(-0.44, 0.45, -0.15), v3(-0.5, 0.06, -0.7), v3(-0.35, 0.04, -1.3), v3(-0.1, 0.17, -1.75)];
    tube(g, black, shaft, 0.016, { radial: fine ? 7 : 3, seg: fine ? 60 : 16 });
    bar(g, bright, v3(0.03, -0.06, 0.75), v3(0.02, 0.36, 0.655), 0.021, seg);
    const red = paint("#b3261b", { rough: 0.5 });
    box(g, red, 0.2, 0.2, 0.34, 0, 0.17, -1.95, { r: fine ? 0.03 : 0 });
    box(g, black, 0.24, 0.03, 0.42, 0, 0.03, -1.95, { r: 0 });
    if (fine) for (const s of [-1, 1]) tube(g, black, [v3(s * 0.09, 0.05, -2.12), v3(s * 0.09, 0.36, -2.07), v3(s * 0.09, 0.36, -1.83), v3(s * 0.09, 0.05, -1.78)], 0.011, { radial: 6, seg: 20 });
  } else if (job === "tie") {
    if (!fine) return;
    const red = mats.red();
    for (const s of [-1, 1]) bar(g, red, v3(-0.05 + s * 0.022, 0.2, 0.34), v3(-0.05, 0.08, 0.375), 0.006, 6);
    bar(g, black, v3(-0.05, 0.085, 0.373), v3(-0.05, 0.045, 0.385), 0.009, 6);
    // Ties hang in a roll at the belt.
    cyl(g, mats.dark(), 0.06, 0.05, 0.2, 0.86, -0.32, { axis: "x", seg: 14 });
  } else if (job === "signal") {
    if (!fine) return;
    box(g, black, 0.055, 0.12, 0.034, -0.055, 1.54, 0.16, { r: 0.006 });
    bar(g, black, v3(-0.075, 1.6, 0.16), v3(-0.075, 1.75, 0.16), 0.005, 6);
  } else return;
  return weld(g, HIGH);
}

/* ---------- The crew ---------- */

interface Look {
  vest: string;
  helmet: string;
  shirt: string;
  trousers: string;
  skin: string;
  hair: string;
  woman?: boolean;
  beard?: number;
}
const YELLOW = "#d9ee2c";
const ORANGE = "#f2561d";
const LOOKS: Record<Job, Look> = {
  hose: { vest: YELLOW, helmet: "#f3f1ea", shirt: "#4a5560", trousers: "#3b4452", skin: "#a8714c", hair: "#1d1612", beard: 0.6 },
  rake: { vest: ORANGE, helmet: "#e8b21d", shirt: "#6b2f2a", trousers: "#51483a", skin: "#8a5a3c", hair: "#17110e", beard: 0.2 },
  vibrate: { vest: YELLOW, helmet: "#2f6fb0", shirt: "#2f3a33", trousers: "#38424f", skin: "#c98f6b", hair: "#5a3d25", beard: 0.9 },
  strike: { vest: YELLOW, helmet: "#e8b21d", shirt: "#5b6168", trousers: "#434b57", skin: "#6f4630", hair: "#120d0b", beard: 0.45 },
  float: { vest: ORANGE, helmet: "#f3f1ea", shirt: "#3c4a5c", trousers: "#5a5242", skin: "#b57d58", hair: "#2a1c14", woman: true },
  tie: { vest: ORANGE, helmet: "#7a4a2c", shirt: "#37404a", trousers: "#3a4048", skin: "#9a6544", hair: "#1a1310", beard: 0.7 },
  signal: { vest: ORANGE, helmet: "#e2571c", shirt: "#465062", trousers: "#494237", skin: "#d2a07c", hair: "#7b5a3a", woman: true },
  watch: { vest: YELLOW, helmet: "#f3f1ea", shirt: "#2e3b4b", trousers: "#2f3743", skin: "#7d5038", hair: "#6f6b66", beard: 0.5 },
};
const SECOND: Partial<Look> = { vest: ORANGE, helmet: "#f3f1ea", shirt: "#3f4a3d", skin: "#c08a64", hair: "#3a271a" };

/** What the job looks like `t` seconds in. */
function working(job: Job, t: number): StandingPose {
  const wave = (seconds: number) => 0.5 - 0.5 * Math.cos((t / seconds) * TAU);
  switch (job) {
    case "hose":
      return POSES.hose;
    case "rake": {
      // Draws the concrete in, lifts the blade and reaches out again.
      const u = (t / 2.6) % 1;
      return raking(u < 0.55 ? 0.5 - 0.5 * Math.cos((u / 0.55) * Math.PI) : 0.5 + 0.5 * Math.cos(((u - 0.55) / 0.45) * Math.PI), u < 0.55 ? 0 : Math.sin(((u - 0.55) / 0.45) * Math.PI));
    }
    case "vibrate":
      return VIBRATING;
    case "strike": {
      const u = (t / 6) % 1;
      return screeding(Math.sin((t / 1.1) * TAU) * (u < 0.8 ? 1 : 0), u < 0.8 ? u / 0.8 : (1 - u) / 0.2);
    }
    case "float":
      return floating(wave(4.2));
    case "tie":
      return TYING;
    case "signal":
      return CALLING;
    case "watch":
      return POSES.remote;
  }
}
const MOVING = new Set<Job>(["rake", "strike", "float"]);
/** How far the tool has moved with the hands, in its holder's frame. */
function carried(job: Job, pose: StandingPose, tool: THREE.Object3D) {
  const h = pose.hands[1].at;
  if (job === "rake") {
    const rest = line(RAKE[0], RAKE[1], 0.92);
    tool.position.set(0, h[1] - rest[1], h[2] - rest[2]);
  } else if (job === "strike") tool.position.set(h[0] + 0.27, 0, h[2] - 0.34);
  else if (job === "float") tool.position.set(0, 0, h[2] - 0.08);
}

export interface Crew {
  group: THREE.Group;
  /** Sends everyone to their places, on foot, or at once with `jump`. Who has no place is out of sight. */
  set(stands: readonly Stand[], jump?: boolean): void;
  /** Goes on working and walking for `dt` seconds. */
  step(dt: number): void;
  /** Where the hose passes through its holder's hands, if someone holds it. */
  hands(): V3 | undefined;
}

/** The crew with everyone who works at `stands` in place, one person to a step. */
export function* crewInSteps({ detail = "full" }: { detail?: "full" | "light" } = {}, stands: Stand[] = []): Generator<void, Crew> {
  const fine = detail === "full";
  const group = new THREE.Group();
  interface Person {
    job: Job;
    body: Standing;
    tool?: THREE.Object3D;
    /** Where they are and face, and where they should be. */
    at: V3;
    face: number;
    to?: Stand;
    walked: number;
    /** Everyone is at their own point of the work. */
    t: number;
    /** Seconds that have gone by since this one last moved. */
    due: number;
    /** Merged into one mesh, in a pose that no longer changes. */
    fixed: boolean;
  }
  const people: Person[] = [];
  const hire = (job: Job, second: boolean): Person => {
    const look = second ? { ...LOOKS[job], ...SECOND } : LOOKS[job];
    const pose = working(job, 0.7);
    const wet = job === "hose" || job === "rake" || job === "vibrate" || job === "strike";
    const body = makeStanding({ ...look, pose, rubberBoots: wet, detail, ...(job === "watch" ? { tool: "remote" as const } : {}) });
    const tool = second ? undefined : toolOf(job, fine);
    if (tool) {
      carried(job, pose, tool);
      body.group.add(tool);
    }
    if (!fine) fuse(body.group, new Set(), 0.012, { dust: 0 });
    group.add(body.group);
    const p: Person = { job, body, tool, at: v3(), face: 0, walked: 0, t: people.length * 1.37 + 0.7, due: 0, fixed: !fine };
    people.push(p);
    return p;
  };
  const place = (p: Person) => {
    p.body.group.position.copy(p.at);
    p.body.group.rotation.y = p.face;
  };
  const near = (a: number, b: number) => a - b - TAU * Math.round((a - b) / TAU);

  const crew: Crew = {
    group,
    set(stands, jump) {
      const left = new Set(people);
      for (const [i, s] of stands.entries()) {
        const second = s.job === "strike" && stands[i - 1]?.job === "strike";
        const p = people.find((q) => q.job === s.job && left.has(q) && (q.job !== "strike" || !q.tool === second)) ?? hire(s.job, second);
        left.delete(p);
        const fresh = !p.to;
        p.to = s;
        p.body.group.visible = true;
        if (!jump && !fresh) continue;
        p.at.set(...s.at);
        p.face = s.face;
        place(p);
      }
      for (const p of left) {
        p.to = undefined;
        p.body.group.visible = false;
      }
    },
    step(dt) {
      for (const p of people) {
        if (!p.to) continue;
        const [dx, dz] = [p.to.at[0] - p.at.x, p.to.at[2] - p.at.z];
        const far = Math.hypot(dx, dz);
        // The place drifts on with the pour; they follow in steps, not on wheels.
        if (p.walked ? far > 0.03 : far > 0.4) {
          // Stepping over a mat of bars is slower than a sidewalk.
          const go = Math.min(far, dt * Math.min(0.85, 0.35 + far));
          p.walked += go;
          p.at.x += (dx / far) * go;
          p.at.z += (dz / far) * go;
          p.at.y += (p.to.at[1] - p.at.y) * Math.min(1, dt * 3);
          p.face += near(far > 1.2 ? Math.atan2(dx, dz) : p.to.face, p.face) * Math.min(1, dt * 3);
          if (!p.fixed) {
            const legs = walking(p.walked * (STRIDE / 0.95));
            // Over bars and in fresh concrete the knees stay bent, and the hands stay on the tool.
            const [x, y, z] = legs.hips;
            p.body.set({ ...working(p.job, p.t), hips: [x, y - 0.038, z], feet: legs.feet });
          }
          place(p);
          continue;
        }
        if (p.walked) {
          p.walked = 0;
          if (!p.fixed) p.body.set(working(p.job, p.t));
        }
        p.face += near(p.to.face, p.face) * Math.min(1, dt * 2);
        place(p);
        p.due += dt;
      }
      // Bending a body takes some milliseconds, so in each frame only whoever has waited longest moves on.
      const busy = people.filter((p) => p.to && !p.walked && !p.fixed && MOVING.has(p.job) && (p.job !== "strike" || p.tool));
      const next = busy.sort((a, b) => b.due - a.due)[0];
      if (!next) return;
      next.t += next.due;
      const pose = working(next.job, next.t);
      // The two at the straightedge work as one.
      for (const p of people) {
        if (p !== next && (next.job !== "strike" || p.job !== "strike")) continue;
        p.due = 0;
        if (p.to && !p.walked) p.body.set(pose);
      }
      if (next.tool) carried(next.job, pose, next.tool);
    },
    hands() {
      const p = people.find((q) => q.job === "hose" && q.to);
      return p && v3(...HOSE).applyAxisAngle(v3(0, 1, 0), p.face).add(p.at);
    },
  };
  for (let n = 1; n <= stands.length; n++) {
    yield;
    crew.set(stands.slice(0, n), true);
  }
  return crew;
}
