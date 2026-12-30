/** Brings a figure that the build already drew to life: its controls, its command line, and the engine behind both. */
import { clamp, redraw, tables, type Ask, type Figure, type Shot, type Tables } from "../figures/lib";
import { controls, takeOver } from "./controls";
import { wrapped } from "./command";
import { ask, crew, warm, warmBeside } from "./engine";
import "./keep";
import { type Opened, openStage } from "./stages";
import { bring } from "./sure";

declare const TABLES: string;
let grid: Promise<Tables> | undefined;
tables.load = () => (grid ??= bring(TABLES, (r) => r.json() as Promise<Tables>).catch((e) => ((grid = undefined), Promise.reject(e))));

export function save(name: string, text: string) {
  const a = document.createElement("a");
  a.href = URL.createObjectURL(new Blob([text], { type: "application/json" }));
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 10_000);
}

export async function copy(button: HTMLElement, text: string) {
  const was = button.dataset.label ?? (button.dataset.label = button.textContent ?? "");
  try {
    await navigator.clipboard.writeText(text);
    button.textContent = "Copied";
  } catch {
    button.textContent = "Press ⌘/Ctrl+C";
    const range = document.createRange();
    const code = button.parentElement?.querySelector("code");
    if (code) range.selectNodeContents(code), getSelection()?.removeAllRanges(), getSelection()?.addRange(range);
  }
  setTimeout(() => (button.textContent = was), 1800);
}

export function start(root: HTMLElement, spec: Figure) {
  const state: Record<string, any> = { ...spec.state };
  const view = root.querySelector<HTMLElement>("[data-view]")!;
  const say = root.querySelector<HTMLElement>("[data-say]")!;
  const command = root.querySelector<HTMLElement>("[data-line]")!;
  const exit = root.querySelector<HTMLElement>("[data-exit]")!;
  let shot: Shot | undefined;
  let busy: Promise<void> | undefined;
  let stale = false;
  let place: Opened | undefined;
  let scene: unknown;
  /** The answer on show, for a figure that follows its stage's clock. */
  let shown: unknown;

  const answer = async () => {
    root.classList.add("busy");
    do {
      stale = false;
      const s = { ...state };
      let ms = 0;
      let code = undefined as number | undefined;
      try {
        const timed = (to: Ask): Ask => async (args, files) => {
          const r = await to(args, files);
          ms += r.ms;
          code = r.exit;
          return r;
        };
        const show = (data: unknown) => {
          redraw(view, spec.view(s, (shown = data)));
          if (spec.scene) place?.update((scene = spec.scene(s, data)));
        };
        const data = await spec.run(Object.assign(timed(ask), spec.crew ? { crew: crew().map(timed) } : {}), s, show);
        show(data);
        const sentence = spec.say(s, data);
        if (say.innerHTML !== sentence) say.innerHTML = sentence;
        shot = spec.shot(s, data);
        command.innerHTML = wrapped(shot.args);
        // An answer that the figure had already keeps the line that came with it. The time doesn't tell the two apart: Firefox
        // counts whole milliseconds, and a small question takes less than one.
        if (code !== undefined) {
          exit.textContent = `exit ${code} · ran here in ${Math.max(1, Math.round(ms))} ms`;
          exit.dataset.exit = String(code);
        }
        root.classList.remove("failed");
      } catch (error) {
        console.error(root.id, error);
        root.classList.add("failed");
        say.textContent = "The engine didn’t answer, so this still shows the last result. Try the control again.";
      }
    } while (stale);
    root.classList.remove("busy");
    busy = undefined;
  };
  const run = () => {
    if (busy) stale = true;
    else busy = answer();
    return busy!;
  };

  const set = controls(root, spec as Required<Figure>, state, () => void run());
  root.addEventListener("click", async (e) => {
    const el = (e.target as Element).closest<HTMLElement>("button[data-do]");
    if (!el || !root.contains(el)) return;
    if (el.dataset.do === "copy") void copy(el, command.textContent ?? "");
    else if (el.dataset.do === "save") {
      // The page was drawn when it was built; the input behind that drawing is made on demand.
      if (!shot) await run();
      for (const [name, body] of Object.entries(shot?.files ?? {})) save(name, JSON.stringify(body, null, 2) + "\n");
    }
  });

  /* Dragging on a chart moves the sliders that belong to its axes. */
  let held: { box: DOMRect; axes: Record<"x" | "y", [key: string, lo: number, hi: number] | null> } | undefined;
  const drag = (e: PointerEvent) => {
    if (!held) return;
    const { box, axes } = held;
    const at = { x: (e.clientX - box.left) / box.width, y: 1 - (e.clientY - box.top) / box.height };
    const next: Record<string, number> = {};
    for (const axis of ["x", "y"] as const) {
      const [key, lo, hi] = axes[axis] ?? [];
      const slider = key && root.querySelector<HTMLInputElement>(`input[data-key="${key}"]`);
      if (!slider) continue;
      const [min, max, step] = [Number(slider.min), Number(slider.max), Number(slider.step) || 1];
      const v = clamp(min + Math.round((lo! + at[axis] * (hi! - lo!) - min) / step) * step, min, max);
      if (v !== state[key]) next[key] = v;
    }
    if (Object.keys(next).length) set(next);
  };
  view.addEventListener("pointerdown", (e) => {
    const plot = (e.target as Element).closest<HTMLElement>("[data-drag]");
    if (!plot || e.button) return;
    held = { box: plot.getBoundingClientRect(), axes: JSON.parse(plot.dataset.drag!) };
    view.setPointerCapture(e.pointerId);
    drag(e);
  });
  view.addEventListener("pointermove", drag);
  for (const kind of ["pointerup", "pointercancel"] as const) view.addEventListener(kind, () => (held = undefined));
  root.addEventListener("pointerenter", warm, { once: true });
  root.addEventListener("focusin", warm, { once: true });
  if (!spec.ahead) warmBeside(root);
  const stage = root.querySelector<HTMLElement>("[data-stage3]");
  if (stage) {
    scene = JSON.parse(root.querySelector("[data-scene]")!.textContent!);
    if (spec.follow && scene) shown = spec.follow(scene);
    const tell = (now: Record<string, unknown>) => {
      // Not while the engine works on another question, nor against a hand that holds a slider.
      if (!spec.follow || shown === undefined || busy || root.querySelector("input:active")) return;
      set(now, true);
      redraw(view, spec.view(state, shown));
    };
    openStage(root.dataset.fig!, stage, set, tell)
      .then((made) => {
        place = made;
        made.update(scene);
        root.dataset.staged = "";
      })
      // Without 3D the picture stays, and everything beside it still works.
      .catch((error) => console.warn(`The ${root.dataset.fig} stage did not open`, error));
  }
  root.dataset.ready = "";
  takeOver(root, set);
}
