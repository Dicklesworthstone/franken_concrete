/**
 * What code that draws or moves things has to know about the page. On the page it is read there. The worker that draws has
 * no page, so it gets the same facts as its name when it starts, and hears later when the tab is hidden.
 */
export interface Page {
  /** The reader asked for no motion. */
  still: boolean;
  /** There is a mouse, and so a pointer that can rest on something. */
  mouse: boolean;
  /** How finely machines are built: "light" on a phone or a small computer. */
  detail: "full" | "light";
  /** `?detail=full` or `light` in the address decides it, and keeps the picture at full resolution. */
  pinned: boolean;
  /** Where the physics is: its script, its module, and the worker that runs whole jobs on it. */
  physics?: [script: string, wasm: string, worker: string];
  /** Where the solver of the bridge column is: its script, its module, its worker, and the pour that it solves. */
  curing?: [script: string, wasm: string, worker: string, pour: string];
  /** The script of the helpers that grow trees. */
  grower?: string;
  /**
   * Every stage draws straight onto its canvas, in a worker of its own. In Firefox a picture that is copied from one canvas to
   * another in a worker goes through the computer's memory: 30 ms each time, where Chrome takes a tenth of one.
   */
  alone: boolean;
  hidden: boolean;
}

function read(): Page {
  const none: Page = { still: false, mouse: false, detail: "light", pinned: false, alone: false, hidden: false };
  if (typeof document === "undefined") {
    const name = (globalThis as { name?: unknown }).name;
    return typeof name === "string" && name.startsWith("{") ? JSON.parse(name) : none;
  }
  const mouse = matchMedia("(hover: hover)").matches;
  const said = new URLSearchParams(location.search).get("detail");
  const pinned = said === "full" || said === "light";
  const paths = (name: string) => document.querySelector<HTMLMetaElement>(`meta[name="${name}"]`)?.content.split(" ");
  const [physics, curing] = [paths("fconc-physics"), paths("fconc-curing")];
  document.addEventListener("visibilitychange", () => hide(document.hidden));
  return {
    still: matchMedia("(prefers-reduced-motion: reduce)").matches,
    mouse,
    // Finely on a computer with a mouse and more than four cores.
    detail: pinned ? said : mouse && (navigator.hardwareConcurrency ?? 8) > 4 && innerWidth >= 820 ? "full" : "light",
    pinned,
    ...(physics?.length === 3 ? { physics: physics as Page["physics"] } : {}),
    ...(curing?.length === 4 ? { curing: curing as Page["curing"] } : {}),
    // Only on a computer: a phone has less memory for it, and its pictures are small.
    alone: mouse && CSS.supports("-moz-appearance", "none"),
    hidden: document.hidden,
  };
}
export const page: Page = read();

const heard = new Set<() => void>();
export function hide(on: boolean) {
  page.hidden = on;
  for (const f of heard) f();
}
/** Calls `f` when the tab is hidden or shown again, until the function it gives back is called. */
export const onHidden = (f: () => void) => {
  heard.add(f);
  return () => void heard.delete(f);
};

/**
 * Says whether an element is on screen, or as near to it as `margin`, at once and whenever that changes. A busy page
 * hears of several changes in one go, the oldest first. One that left and came back in between is on screen.
 */
export const onScreen = (el: Element, margin: string, say: (on: boolean) => void) =>
  new IntersectionObserver((changes) => say(changes.at(-1)!.isIntersecting), { rootMargin: margin }).observe(el);
