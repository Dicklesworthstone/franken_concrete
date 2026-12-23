/** Builds a lab in its room, at the far end of a stage's channel. Runs in the drawing worker, or on the page without one. */
import { labs } from "virtual:labs";
import "./keep";
import "./leaves";
import { type Lab, stageOn } from "./labs/stage";
import type { ToRoom } from "./link";
import { sure } from "./sure";

/** Between two readings that a lab passes on to the page, ms: faster than this nobody can read them. */
const READ = 100;

export async function openLab(name: string, canvas: OffscreenCanvas | HTMLCanvasElement, port: MessagePort) {
  const stage = stageOn(port, canvas);
  let lab: Lab | undefined;
  let newest: { scene: unknown } | undefined;
  stage.listen((m: ToRoom) => {
    if (!("update" in m)) return;
    newest = { scene: m.update };
    lab?.update(m.update);
  });
  let due: ReturnType<typeof setTimeout> | undefined;
  let reading: unknown;
  const tell = (now: unknown) => {
    reading = now;
    due ??= setTimeout(() => {
      due = undefined;
      stage.say({ tell: reading });
    }, READ);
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
