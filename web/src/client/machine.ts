/** Brings a machine that the build drew to life: its controls, its stage, and the gauges the stage reports. */
import { redraw } from "../figures/lib";
import type { Machine } from "../machines/lib";
import { controls, takeOver } from "./controls";
import { type Opened, openStage } from "./stages";

/** Between two readings of the gauges, ms: faster than this nobody can read them. */
const READ = 120;

export function startMachine(root: HTMLElement, spec: Machine) {
  const state: Record<string, any> = { ...spec.state };
  const view = root.querySelector<HTMLElement>("[data-view]")!;
  const say = root.querySelector<HTMLElement>("[data-say]")!;
  const chip = root.querySelector<HTMLElement>("[data-chip]")!;
  const stage = root.querySelector<HTMLElement>("[data-stage3]")!;
  let place: Opened | undefined;
  let now: unknown;
  let due: ReturnType<typeof setTimeout> | undefined;
  const paint = () => {
    due = undefined;
    redraw(view, spec.view(state, now));
  };
  const put = controls(root, spec as Required<Machine>, state, () => {
    const sentence = spec.say(state);
    if (say.innerHTML !== sentence) say.innerHTML = sentence;
    place?.update({ ...state });
    paint();
  });
  /** The stage calls this with every step of the physics. Only then does the panel say that it is live. */
  const tell = (reading: unknown) => {
    if (now === undefined) {
      chip.textContent = spec.live ?? "Live physics";
      chip.classList.add("on");
    }
    now = reading;
    due ??= setTimeout(paint, READ);
  };
  openStage(root.dataset.machine!, stage, put, tell)
    .then((made) => {
      place = made;
      made.update({ ...state });
      root.dataset.staged = "";
    })
    // Without 3D the picture stays.
    .catch((error) => console.warn(`The ${root.dataset.machine} stage did not open`, error));
  root.dataset.ready = "";
  takeOver(root, put);
}
