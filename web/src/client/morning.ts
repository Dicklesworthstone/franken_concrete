/**
 * The morning at the top of the page. A clock runs over the times the engine reported; the scene, the lanes and the
 * list of held loads all follow it. Breaking the morning runs the engine again, and the clock goes to where the trouble
 * starts. The scene decides how fast the clock runs, so that trucks keep to the speeds of real ones.
 *
 * The engine is 3 MB, which a phone may need some seconds for. Until it is here, the answers it gave when the page was
 * built stand in for it, and then it plays the same morning itself.
 */
import { lanes, loadName, summary, why, yardbar } from "../figures/day";
import { esc, redraw } from "../figures/lib";
import { calm, clock, play, thrown, type Day, type Played } from "../scenarios/day";
import { ask, warm } from "./engine";
import type { Moment, Morning } from "./labs/opening";
import { onScreen } from "./page";
import { type Opened, openStage, warmStages } from "./stages";
import { bring } from "./sure";

declare const BROKEN: string;
type Result = Omit<Played, "data" | "input">;
let kept: Promise<Record<string, Result>> | undefined;
/** Those answers, a few kilobytes. Without them the engine's own come a little later. */
const stored = (): Promise<Record<string, Result>> =>
  (kept ??= bring(BROKEN, (r) => r.json() as Promise<Record<string, Result>>).catch(() => {
    kept = undefined;
    return {};
  }));

const reduced = matchMedia("(prefers-reduced-motion: reduce)");
/** Minutes of the morning per second, for a page without the scene. */
const PLAIN = 1.2;
const END = 130;

export function morning(root: HTMLElement) {
  const $ = <T extends HTMLElement>(s: string) => root.querySelector<T>(s)!;
  const button = $<HTMLButtonElement>("[data-play]");
  const time = $("[data-clock]");
  const scrub = $<HTMLInputElement>("[data-scrub]");
  const head = $(".head-line");
  const stage = $("[data-stage]");
  const ran = $("[data-ran]");

  let day: Day = { ...calm };
  let result: Result = JSON.parse($("#morning-data").textContent!);
  let at = 0;
  let playing = false;
  /** Undefined while it is being built, and null on a device that cannot draw it. The scene keeps the clock while it runs. */
  let scene: Opened | undefined | null;
  const tell = (m: Morning) => scene?.update(m);

  /* ---------- Drawing the current minute ---------- */
  let said = "";
  const show = () => {
    head.style.transform = `translateX(${((at / END) * 100).toFixed(2)}%)`;
    const now = clock(at);
    if (now === said) return;
    said = now;
    time.textContent = now;
    if (document.activeElement !== scrub || playing) scrub.value = String(at);
    scrub.setAttribute("aria-valuetext", now);
  };
  const quiet = $("[data-held]").innerHTML;
  const report = () => {
    const lost = result.trips.filter((t) => t.status !== "Delivered");
    $("[data-say]").innerHTML = summary(result as Played);
    $("[data-placed]").textContent = String(result.delivered);
    $("[data-lost]").textContent = result.cost ? `−$${Math.round(result.cost).toLocaleString("en-US")}` : "";
    $("[data-outcome]").classList.toggle("short", lost.length > 0);
    redraw($("[data-yardbar]"), yardbar(result.trips));
    redraw($("[data-bars]"), lanes(result.trips, day.outage, END));
    $("[data-held]").innerHTML = lost.length
      ? lost.map((t) => `<li>${t.code ? `<code class="ref">${t.code.replace("FCONC-", "")}</code>` : ""}<b>${loadName(t)}, Truck ${t.truck.slice(1)}</b> ${esc(why(t))}</li>`).join("")
      : quiet;
  };

  /* ---------- The clock ---------- */
  let raf = 0;
  let last = 0;
  let visible = true;
  const PAUSE = '<path d="M9 5v14M15 5v14"/>';
  const PLAY = '<path d="M8 5.500v13l10.500-6.500z"/>';
  const tick = (now: number) => {
    raf = 0;
    // The morning starts when there is something to see, and with a scene the scene says what time it is.
    if (!playing || !visible || document.hidden || scene !== null) return;
    const seconds = Math.min(0.1, (now - last) / 1000);
    last = now;
    at = at < END ? Math.min(END, at + seconds * PLAIN) : 0;
    show();
    raf = requestAnimationFrame(tick);
  };
  const wake = () => {
    if (raf || !playing || !visible || document.hidden || scene !== null) return;
    last = performance.now();
    raf = requestAnimationFrame(tick);
  };
  const setPlaying = (on: boolean) => {
    playing = on;
    button.setAttribute("aria-label", on ? "Pause" : "Play");
    button.querySelector("svg")!.innerHTML = on ? PAUSE : PLAY;
    tell({ at, playing });
    wake();
  };
  button.addEventListener("click", () => {
    if (at >= END) at = 0;
    setPlaying(!playing);
    show();
  });
  scrub.addEventListener("input", () => {
    at = Number(scrub.value);
    setPlaying(false);
    show();
  });
  onScreen(stage, "0px", (on) => {
    visible = on;
    wake();
  });
  document.addEventListener("visibilitychange", wake);

  /* ---------- Breaking it ---------- */
  let found: ((minute: number) => void) | undefined;
  let busy = false;
  let again = false;
  /** Whether the engine has answered here, and which morning is on the page. */
  let ready = false;
  let shown = thrown(day);
  let line: Promise<unknown> = Promise.resolve();
  /** One after the other, because the scene answers each with the minute where its trouble starts. */
  const put = (next: Result, of: Day) => (line = line.then(() => place(next, of)));
  const place = async (next: Result, of: Day) => {
    // The reader has gone on, and the answer to that is on its way.
    if (of !== day) return;
    result = next;
    shown = thrown(of);
    report();
    root.classList.remove("busy");
    const trouble = scene ? await new Promise<number>((done) => ((found = done), tell({ trips: result.trips, outage: day.outage }))) : 0;
    if (!reduced.matches) {
      at = trouble;
      setPlaying(true);
    } else tell({ at });
  };
  const early = async () => {
    const of = day;
    const next = (await stored())[thrown(of)];
    // The reader has gone on, or the engine was sooner.
    if (!next || ready || of !== day) return;
    ran.textContent = "Stored answer";
    void put(next, of);
  };
  const rerun = async () => {
    root.classList.add("busy");
    if (!ready) void early();
    if (busy) return void (again = true);
    busy = true;
    do {
      again = false;
      let ms = 0;
      try {
        const own = await play(async (args, files) => {
          const r = await ask(args, files);
          ms += r.ms;
          return r;
        }, day);
        ready = true;
        await line;
        if (again) continue;
        // Where the stored answer to it stands already, the clock goes on.
        if (shown === thrown(day)) result = own;
        else await put(own, day);
        ran.textContent = `${own.runs} runs, ${Math.round(ms)} ms`;
      } catch (error) {
        console.error(`The morning's answer did not come: ${error}`);
        if (shown !== thrown(day)) ran.textContent = "Last answer";
      }
    } while (again);
    busy = false;
    root.classList.remove("busy");
    show();
  };
  for (const b of root.querySelectorAll<HTMLButtonElement>("button[data-key]"))
    b.addEventListener("click", () => {
      const on = b.getAttribute("aria-pressed") !== "true";
      b.setAttribute("aria-pressed", String(on));
      const key = b.dataset.key as keyof Day;
      day = { ...day, [key]: key === "outage" ? (on ? 60 : 0) : on };
      void rerun();
    });
  $(".breaks").addEventListener("pointerenter", warm, { once: true });
  $(".breaks").addEventListener("focusin", warm, { once: true });

  /* ---------- The scene ---------- */
  // The still picture is the page's first paint; the model takes its place once it has drawn a frame.
  const begin = async () => {
    try {
      scene = await openStage("opening", stage, undefined, (m: Moment) => {
        if (m.trouble !== undefined) found?.(m.trouble);
        if (m.at === undefined || !playing) return;
        at = m.at;
        show();
      });
      tell({ trips: result.trips, outage: day.outage, at, playing });
    } catch (error) {
      scene = null;
      console.warn("The model needs WebGL. The picture stays.", error);
    }
    wake();
    void stored();
  };
  // With reduced motion the clock waits at 07:44, when all four trucks are out, until somebody plays or drags it.
  if (reduced.matches) at = 44;
  setPlaying(!reduced.matches);
  show();
  warmStages();
  void begin();
}
