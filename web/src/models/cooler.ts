/**
 * The clinker cooler and the kiln hood: a reciprocating grate of 126 m² in eight air compartments, with fans, hoppers,
 * hammer crusher and pan conveyor, under the hood that closes the kiln's outlet and the floor the burner runs back on.
 * cooler-dims.ts holds the sources and the dimensions. Drawn in the line's frame: ground at y = 0, clinker moving to +x.
 */
import * as THREE from "three";
import { v3 } from "./kit";
import { COOLER, COOLER_AREA, COOLER_MASS, LAYER_SPEED, grateY } from "./cooler-dims";
import { makeGrate } from "./cooler-grate";
import { FANS_Z, housing, liner } from "./cooler-hood";
import { isCoarse } from "./kiln-fuse";
import { makeHeat } from "./kiln-heat";
import { TAU, add, bolt, coarse, cyl, forged, machine, revolve, settle, settling } from "./kiln-parts";
import { atOnce } from "./slowly";

export { COOLER, COOLER_AREA, COOLER_MASS, LAYER_SPEED, grateY };

export interface CoolerPose {
  /** Position of the moving rows, metres, 0 to COOLER.stroke. */
  stroke: number;
  /** How far the clinker layer has travelled, metres. */
  travel: number;
  /** Falls from the kiln's lip to the grate, counted: 1.5 is half way through the second. */
  fall: number;
  /** Turn of the crusher's rotor and of the fans' shafts, radians. */
  crusher: number;
  fans: number;
  /** How far the pan conveyor has run, metres. */
  belt: number;
  /** Heat of clinker and lining, 0 cold to 1 at work. */
  heat: number;
}
export interface CoolerOptions {
  /** Take the near side off hood and cooler, and cut the clinker layer along its length. */
  open?: boolean;
  detail?: "full" | "light";
}
export interface Cooler {
  group: THREE.Group;
  set(pose: Partial<CoolerPose>): void;
  /** Strength of all glow: 1 suits daylight. */
  setGlow(strength: number): void;
}

export const makeCooler = (options: CoolerOptions = {}): Cooler => atOnce(coolerInSteps(options));
export function* coolerInSteps(options: CoolerOptions): Generator<void, Cooler> {
  const parts = build(options);
  for (;;) {
    // Something else may be built between two parts, so the setting for detail holds for one part only.
    const part = coarse(options.detail === "light", () => parts.next());
    if (part.done) return part.value;
    yield;
  }
}
function* build({ open = false }: CoolerOptions): Generator<void, Cooler> {
  const group = new THREE.Group();
  const light = isCoarse();
  const heat = makeHeat();
  const fans = open ? -1 : 1;
  group.add(yield* settling(yield* housing({ open, fans }), { mudTop: 1.4, mudBottom: 0, mud: 0.5, dust: 0.9 }));
  const grate = makeGrate(heat, { open });
  group.add(grate.group);
  yield;

  if (open) {
    // Lining on the inside of what is left: far walls, roof, and the hood round the kiln's nose.
    const mat = liner(heat, true);
    const { half, hood: H, roof, to } = COOLER;
    const pos: number[] = [];
    const quad = (...p: [number, number, number][]) => {
      for (const i of [0, 1, 2, 0, 2, 3]) pos.push(...p[i]!);
    };
    const end = to + 0.5;
    const [z, hz] = [-half, -(H.half - 0.3)];
    quad([H.x1, grateY(H.x1) - 0.1, z], [end, grateY(end) - 0.1, z], [end, roof - 0.02, z], [H.x1, roof - 0.02, z]);
    quad([H.x1, roof - 0.02, z], [end, roof - 0.02, z], [end, roof - 0.02, half], [H.x1, roof - 0.02, half]);
    quad([COOLER.inlet - 0.05, 5.6, z], [H.x1, 5.6, z], [H.x1, 7.05, z], [COOLER.inlet - 0.05, 7.05, z]);
    quad([H.x0 + 0.02, 7.05, hz], [H.x1, 7.05, hz], [H.x1, 14.7, hz], [H.x0 + 0.02, 14.7, hz]);
    quad([H.x0 + 0.02, 14.7, hz], [H.x1, 14.7, hz], [H.x1, 15.7, hz + 1], [H.x0 + 0.02, 15.7, hz + 1]);
    quad([H.x0 + 0.02, 15.7, hz + 1], [H.x1, 15.7, hz + 1], [H.x1, 15.7, 1.3], [H.x0 + 0.02, 15.7, 1.3]);
    quad([H.x1 - 0.02, 7.05, -0.75], [H.x1 - 0.02, 7.05, hz], [H.x1 - 0.02, 15.7, hz], [H.x1 - 0.02, 15.7, -0.75]);
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
    g.computeVertexNormals();
    const lining = new THREE.Mesh(g, mat);
    lining.receiveShadow = true;
    group.add(lining);
  }

  /* ---------- Fan shafts ---------- */
  const shaft = new THREE.Group();
  cyl(shaft, forged, 0.045, 1.0, -0.5, 0, 0, { axis: "x", seg: 14 });
  add(shaft, machine, revolve([[0.05, -0.78], [0.14, -0.78], [0.14, -0.72], [0.09, -0.71], [0.09, -0.6], [0.05, -0.6]], 20));
  for (let i = 0; i < 6; i++) bolt(shaft, -0.72, 0.112 * Math.cos((i * TAU) / 6), 0.112 * Math.sin((i * TAU) / 6), "x", 0.016);
  const part = settle(shaft, { mud: 0, dust: 0 }).children[0] as THREE.Mesh;
  const shafts = new THREE.InstancedMesh(part.geometry, part.material, COOLER.compartments.length);
  shafts.frustumCulled = false;
  if (!light) group.add(shafts);
  let from: number = COOLER.inlet;
  const spots = COOLER.compartments.map((long) => {
    from += long;
    return v3(from - long / 2, 1.05, fans * FANS_Z);
  });

  const pose: CoolerPose = { stroke: 0, travel: 0, fall: 0, crusher: 0, fans: 0, belt: 0, heat: 1 };
  const [m, q, one] = [new THREE.Matrix4(), new THREE.Quaternion(), v3(1, 1, 1)];
  const [side, turned] = [new THREE.Quaternion().setFromAxisAngle(v3(0, 1, 0), fans < 0 ? Math.PI : 0), new THREE.Quaternion()];
  const set = (next: Partial<CoolerPose>) => {
    Object.assign(pose, next);
    heat.uHeat.value = pose.heat;
    grate.set(pose);
    q.copy(side).multiply(turned.setFromAxisAngle(v3(1, 0, 0), pose.fans));
    spots.forEach((p, i) => shafts.setMatrixAt(i, m.compose(p, q, one)));
    shafts.instanceMatrix.needsUpdate = true;
  };
  set({});
  return {
    group,
    set,
    setGlow(strength) {
      heat.uGlow.value = strength;
    },
  };
}

/** The cooler `t` seconds in, at full output: the frame goes forward slowly and back fast. */
export function coolerAt(t: number): Partial<CoolerPose> {
  const beat = (((t * COOLER.strokesPerMinute) / 60) % 1 + 1) % 1;
  const ease = (v: number) => v * v * (3 - 2 * v);
  return {
    stroke: COOLER.stroke * (beat < 0.65 ? ease(beat / 0.65) : 1 - ease((beat - 0.65) / 0.35)),
    travel: LAYER_SPEED * t,
    fall: t / 0.75,
    crusher: (t * COOLER.crusher.rpm * TAU) / 60,
    fans: (t * 1480 * TAU) / 60,
    belt: 0.25 * t,
  };
}

/** The studio's ways of looking: "open" and "light", with "glow=" for a dark page. */
export function exhibit(option: string) {
  const c = makeCooler({ open: option.includes("open"), detail: option.includes("light") ? "light" : "full" });
  c.group.position.x = -54;
  c.setGlow(Number(/glow=([\d.]+)/.exec(option)?.[1] ?? 1));
  return { object: c.group, reach: 30, at: (t: number) => c.set(coolerAt(t)) };
}
