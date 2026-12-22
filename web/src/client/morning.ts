/**
 * The morning at the top of the page. A clock runs over the times the engine reported; the scene, the lanes and the
 * list of held loads all follow it. Breaking the morning runs the engine again and the clock carries on.
 */
import { lanes, loadName, summary, why, yardbar } from "../figures/day";
import { esc, redraw } from "../figures/lib";
import { calm, clock, play, type Day, type Played } from "../scenarios/day";
import { ask, warm } from "./engine";
import type { Scene } from "./scene";

const reduced = matchMedia("(prefers-reduced-motion: reduce)");
/** Minutes of the morning per second. */
const SPEED = 5;
const END = 130;

export function morning(root: HTMLElement) {
  const $ = <T extends HTMLElement>(s: string) => root.querySelector<T>(s)!;
  const button = $<HTMLButtonElement>("[data-play]");
  const time = $("[data-clock]");
  const scrub = $<HTMLInputElement>("[data-scrub]");
  const track = $("[data-lanes]");
  const stage = $("[data-stage]");
  const ran = $("[data-ran]");

  let day: Day = { ...calm };
  let result: Omit<Played, "data" | "input"> = JSON.parse($("#morning-data").textContent!);
  let at = 0;
  let playing = false;
  let scene: Scene | undefined;

  /* ---------- Drawing the current minute ---------- */
  const show = () => {
    const t = Math.min(at, END);
    time.textContent = clock(t);
    if (document.activeElement !== scrub || playing) scrub.value = String(t);
    track.style.setProperty("--p", `${(t / END) * 100}%`);
    scrub.setAttribute("aria-valuetext", clock(t));
    scene?.show(t);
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
    if (!playing || !visible || document.hidden) return;
    at += Math.min(0.1, (now - last) / 1000) * SPEED;
    last = now;
    // A rest at the end of the morning before it starts again.
    if (at > END + SPEED * 2.5) at = 0;
    show();
    raf = requestAnimationFrame(tick);
  };
  const wake = () => {
    if (raf || !playing || !visible || document.hidden) return;
    last = performance.now();
    raf = requestAnimationFrame(tick);
  };
  const setPlaying = (on: boolean) => {
    playing = on;
    button.setAttribute("aria-label", on ? "Pause" : "Play");
    button.querySelector("svg")!.innerHTML = on ? PAUSE : PLAY;
    wake();
  };
  button.addEventListener("click", () => {
    if (at >= END) at = 0;
    setPlaying(!playing);
  });
  scrub.addEventListener("input", () => {
    at = Number(scrub.value);
    setPlaying(false);
    show();
  });
  new IntersectionObserver(([e]) => {
    visible = e!.isIntersecting;
    wake();
  }).observe(stage);
  document.addEventListener("visibilitychange", wake);

  /* ---------- Breaking it ---------- */
  let busy = false;
  let again = false;
  const rerun = async () => {
    if (busy) return void (again = true);
    busy = true;
    root.classList.add("busy");
    do {
      again = false;
      let ms = 0;
      try {
        result = await play(async (args, files) => {
          const r = await ask(args, files);
          ms += r.ms;
          return r;
        }, day);
        report();
        scene?.load(result.trips, day.outage);
        ran.textContent = `${result.runs} runs, ${Math.round(ms)} ms`;
      } catch (error) {
        console.error(error);
        ran.textContent = "Last answer";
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
      if (!reduced.matches) {
        at = 0;
        setPlaying(true);
      }
      void rerun();
    });
  $(".breaks").addEventListener("pointerenter", warm, { once: true });
  $(".breaks").addEventListener("focusin", warm, { once: true });

  /* ---------- The scene ---------- */
  // The still picture is the page's first paint; the model takes its place once it has drawn a frame.
  const begin = async () => {
    try {
      const { build } = await import("./scene");
      scene = await build(stage);
      scene.load(result.trips, day.outage);
      show();
      stage.classList.add("live");
    } catch (error) {
      console.warn("The model needs WebGL. The picture stays.", error);
    }
  };
  // With reduced motion the clock waits at 07:44, when all four trucks are out, until somebody plays or drags it.
  if (reduced.matches) at = 44;
  setPlaying(!reduced.matches);
  show();
  if ("requestIdleCallback" in window) requestIdleCallback(() => void begin(), { timeout: 1200 });
  else setTimeout(() => void begin(), 200);
}
