/** The home page's behavior: figures that wake as they come near, the chapter marker, the morning, and the boards. */
import { figures } from "virtual:figures";
import { machines } from "virtual:machines";
import { refusalRow, type RefusalRow } from "../refusal";
import { chrome } from "./chrome";
import { start } from "./figure";
import { startMachine } from "./machine";
import { morning } from "./morning";

declare const REFUSALS: string;

/* A chapter's own page is the whole site opened at that chapter, and a link can name any section. Late images, fonts and
   heights can move either one, so it is held in place until the reader does something, or for a few seconds. */
const named = location.hash.slice(1);
const returning = (performance.getEntriesByType("navigation")[0] as PerformanceNavigationTiming | undefined)?.type !== "navigate";
const opening = named || document.body.dataset.start;
if (opening && !(named && returning)) {
  const target = document.getElementById(opening);
  if (target) {
    if (!named) history.scrollRestoration = "manual";
    const pin = () => target.scrollIntoView({ block: "start", behavior: "instant" });
    const grown = new ResizeObserver(pin);
    const release = () => grown.disconnect();
    for (const kind of ["wheel", "touchstart", "keydown", "pointerdown"]) addEventListener(kind, release, { once: true, passive: true });
    setTimeout(release, 4000);
    grown.observe(document.querySelector("main")!);
  }
}

/* ---------- Figures ---------- */
const near = new IntersectionObserver(
  (entries) => {
    for (const e of entries) {
      if (!e.isIntersecting) continue;
      near.unobserve(e.target);
      const el = e.target as HTMLElement;
      const { fig, machine } = el.dataset;
      (machine ? machines[machine]!().then((m) => startMachine(el, m.default)) : figures[fig!]!().then((m) => start(el, m.default)))
        .catch((error) => console.error(`${machine ?? fig} did not start`, error));
    }
  },
  { rootMargin: "800px 0px" },
);
for (const el of document.querySelectorAll("[data-fig], [data-machine]")) near.observe(el);

/* ---------- Every refusal: the squares and the search over them ---------- */
const box = document.querySelector<HTMLInputElement>("[data-refusal-search]");
const list = document.querySelector<HTMLElement>("[data-refusal-list]");
const count = document.querySelector<HTMLElement>("[data-refusal-count]");
const atlas = document.querySelector<HTMLElement>("[data-atlas]");
if (box && list && count && atlas) {
  const [firstList, firstCount] = [list.innerHTML, count.textContent];
  const squares = new Map([...atlas.querySelectorAll<HTMLElement>("[data-ref]")].map((el) => [el.dataset.ref!, el]));
  let all: Promise<RefusalRow[]> | undefined;
  const load = () => (all ??= fetch(REFUSALS).then((r) => r.json() as Promise<RefusalRow[]>).catch((error) => {
      // Not kept, so the next letter typed asks again.
      all = undefined;
      throw error;
    }));
  const light = (rows?: RefusalRow[]) => {
    const lit = rows && new Set(rows.map((r) => r[0].slice(-3)));
    atlas.classList.toggle("sifted", !!lit);
    for (const [ref, el] of squares) el.classList.toggle("lit", !!lit?.has(ref));
  };
  const search = async () => {
    const typed = box.value;
    const words = typed.toLowerCase().split(/\s+/).filter(Boolean);
    if (!words.length) {
      list.innerHTML = firstList;
      count.textContent = firstCount;
      return light();
    }
    const rows = await load();
    // The list can take a moment the first time, and the box may say something else by then.
    if (box.value !== typed) return;
    const hits = rows.filter((r) => words.every((w) => r.join(" ").toLowerCase().includes(w)));
    list.innerHTML = hits.slice(0, 60).map(refusalRow).join("");
    list.scrollTop = 0;
    count.textContent = hits.length ? `${hits.length} of ${rows.length}${hits.length > 60 ? ", showing 60" : ""}` : "Nothing matches. Try one word, or a number.";
    light(hits);
  };
  box.addEventListener("focus", () => void load(), { once: true });
  box.addEventListener("input", () => void search());
  atlas.addEventListener("pointerenter", () => void load(), { once: true });
  // Pointing at a square shows its refusal; pressing one keeps it there.
  let shown = "";
  const point = async (e: Event) => {
    const ref = (e.target as HTMLElement).dataset.ref;
    if (!ref || ref === shown) return;
    shown = ref;
    const row = (await load()).find((r) => r[0].endsWith(ref));
    if (!row || shown !== ref || box.value) return;
    list.innerHTML = refusalRow(row);
    count.textContent = "The square you’re pointing at";
  };
  atlas.addEventListener("pointerover", (e) => void point(e));
  atlas.addEventListener("click", (e) => {
    const ref = (e.target as HTMLElement).dataset.ref;
    if (!ref) return;
    box.value = ref;
    void search();
  });
  atlas.addEventListener("pointerleave", () => {
    shown = "";
    if (!box.value) void search();
  });
}

/* ---------- The agent's session, one turn at a time ---------- */
for (const root of document.querySelectorAll<HTMLElement>("[data-session]")) {
  const tabs = [...root.querySelectorAll<HTMLButtonElement>("[role=tab]")];
  const pick = (tab: HTMLButtonElement, focus = false) => {
    for (const t of tabs) {
      const on = t === tab;
      t.setAttribute("aria-selected", String(on));
      t.tabIndex = on ? 0 : -1;
      document.getElementById(t.getAttribute("aria-controls")!)!.hidden = !on;
    }
    if (focus) tab.focus();
  };
  for (const [i, tab] of tabs.entries()) {
    tab.addEventListener("click", () => pick(tab));
    tab.addEventListener("keydown", (e) => {
      const step = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[e.key];
      if (!step) return;
      e.preventDefault();
      pick(tabs[(i + step + tabs.length) % tabs.length]!, true);
    });
  }
}

chrome();
morning(document.querySelector<HTMLElement>(".hero")!);
