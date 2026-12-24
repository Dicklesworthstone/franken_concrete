/** Builds a lab in its room, at the far end of a stage's channel. Runs in the drawing worker, or on the page without one. */
import { labs } from "virtual:labs";
import "./keep";
import "./leaves";
import { type Lab, stageOn } from "./labs/stage";
import type { ToRoom } from "./link";
import { sure } from "./sure";

/** Between two readings that a lab passes on to the page, ms: faster than this nobody can read them. */
const READ = 120;

export async function openLab(name: string, canvas: OffscreenCanvas | HTMLCanvasElement, port: MessagePort) {
  const stage = stageOn(port, canvas);
  let lab: Lab | undefined;
  let newest: { scene: unknown } | undefined;
  const had: Record<string, unknown> = {};
  stage.listen((m: ToRoom) => {
    if (!("update" in m)) return;
    Object.assign(had, m.update);
    for (const name of m.same) m.update[name] = had[name];
    newest = { scene: m.update };
    lab?.update(m.update);
  });
  let due: ReturnType<typeof setTimeout> | undefined;
  let reading: unknown;
  let passed = -Infinity;
  const pass = () => {
    due = undefined;
    passed = performance.now();
    stage.say({ tell: reading });
  };
  // At once if it can, so that a gauge on the page and a label in the scene show the same moment.
  const tell = (now: unknown) => {
    reading = now;
    if (due) return;
    const wait = passed + READ - performance.now();
    if (wait > 0) due = setTimeout(pass, wait);
    else pass();
  };
  try {
    const { default: build } = await sure(labs[name]!);
    const made = await build(stage, (values) => stage.say({ choose: values }), tell);
    if (newest) made.update(newest.scene);
    lab = made;
    stage.say({ open: true });
  } catch (error) {
    console.warn(`The ${name} stage did not open`, error);
    stage.say({ failed: String(error) });
  }
}
