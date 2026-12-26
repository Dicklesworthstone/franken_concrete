/** The home page's behavior: figures that wake as they come near, the chapter marker, the morning, and the boards. */
import { figures } from "virtual:figures";
import { machines } from "virtual:machines";
import { refusalNote, refusalRow, type RefusalRow } from "../refusal";
import { chrome } from "./chrome";
import { copy, start } from "./figure";
import { startMachine } from "./machine";
import { morning } from "./morning";
import { field, fields, LATE, layOut } from "./later";
import { comeBack } from "./place";
import { keepSeat } from "./seat";
import { sure } from "./sure";

declare const REFUSALS: string;

/* A chapter's own page is the whole site opened at that chapter, and a link can name any section. Late images, fonts and
   heights can move either one, so it is held in place until the reader does something, or until it has all settled. */
const named = location.hash.slice(1);
const opening = named || document.body.dataset.start;
if (!comeBack() && opening) {
  const target = document.getElementById(opening);
  if (target) {
    // What the reader is about to see is whole from its first moment, and so is what comes just before it.
    const late = [...document.querySelectorAll(LATE)];
    const at = late.findIndex((s) => s.contains(target) || target.contains(s) || target.compareDocumentPosition(s) & Node.DOCUMENT_POSITION_FOLLOWING);
    if (at >= 0) for (const s of late.slice(Math.max(0, at - 1), at + 2)) layOut(s);
    // Older Safaris don't keep a reader's place when something above it grows, so there all of that is done beforehand.
    if (!CSS.supports("overflow-anchor", "auto"))
      for (const s of late) if (target.compareDocumentPosition(s) & Node.DOCUMENT_POSITION_PRECEDING) layOut(s);
    if (!named) history.scrollRestoration = "manual";
    let [held, placed] = [true, false];
    const pin = () => {
      placed = true;
      target.scrollIntoView({ block: "start", behavior: "instant" });
    };
    const grown = new ResizeObserver(pin);
    const release = () => {
      held = false;
      grown.disconnect();
    };
    // Whoever touches the page at once starts from the right place all the same. Later the page must not move under a
    // press: its release would come down on something else, and the click would be lost.
    const touched = () => {
      if (held && !placed) pin();
      release();
    };
    for (const kind of ["wheel", "touchstart", "keydown", "pointerdown"]) addEventListener(kind, touched, { once: true, passive: true });
    // Four seconds are for late pictures and fonts. A slow phone takes longer to give every section its height.
    const settled = () => {
      if (!late.every((s) => s.classList.contains("laid"))) return void setTimeout(settled, 250);
      if (held) pin();
      release();
    };
    setTimeout(settled, 4000);
    grown.observe(document.querySelector("main")!);
  }
}

/* ---------- Figures ---------- */
/** The last button pressed in a figure that was not listening yet. It is pressed again as soon as the figure is. */
const pressed = new Map<Element, HTMLElement>();
addEventListener(
  "click",
  (e) => {
    const button = (e.target as Element).closest<HTMLElement>("button[data-key], [data-set]");
    const fig = button?.closest<HTMLElement>("[data-fig], [data-machine]");
    if (button && fig && fig.dataset.ready === undefined) pressed.set(fig, button);
  },
  { capture: true },
);
const near = new IntersectionObserver(
  (entries) => {
    for (const e of entries) {
      if (!e.isIntersecting) continue;
      near.unobserve(e.target);
      fields(e.target as HTMLElement);
      const el = e.target as HTMLElement;
      const { fig, machine } = el.dataset;
      (machine ? sure(machines[machine]!).then((m) => startMachine(el, m.default)) : sure(figures[fig!]!).then((m) => start(el, m.default)))
        .then(() => pressed.get(el)?.click())
        .catch((error) => console.error(`${machine ?? fig} did not start`, error));
    }
  },
  { rootMargin: "800px 0px" },
);
for (const el of document.querySelectorAll("[data-fig], [data-machine]")) near.observe(el);

/* ---------- Every refusal: the squares and the search over them ---------- */
const box = field<HTMLInputElement>("[data-refusal-search]");
const list = document.querySelector<HTMLElement>("[data-refusal-list]");
const count = document.querySelector<HTMLElement>("[data-refusal-count]");
const atlas = document.querySelector<HTMLElement>("[data-atlas]");
if (box && list && count && atlas) {
  // Where the list stands below the squares, a note at the foot of the screen answers for it.
  const note = atlas.querySelector<HTMLElement>("[data-picked]")!;
  const [firstList, firstCount, firstNote] = [list.innerHTML, count.textContent, note.innerHTML];
  const tell = (row?: RefusalRow) => {
    note.innerHTML = row ? refusalNote(row) : firstNote;
    note.classList.remove("tall");
    const rule = note.querySelector("span");
    if (row && rule && rule.scrollHeight > rule.clientHeight + 2) note.classList.add("tall");
  };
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
      list.classList.remove("long");
      tell();
      return light();
    }
    const rows = await load();
    // The list can take a moment the first time, and the box may say something else by then.
    if (box.value !== typed) return;
    const hits = rows.filter((r) => words.every((w) => r.join(" ").toLowerCase().includes(w)));
    // The one with that very number goes before those that mention it.
    const named = words.length === 1 ? hits.findIndex((r) => r[0].endsWith(`-${words[0]}`)) : -1;
    if (named > 0) hits.unshift(...hits.splice(named, 1));
    tell(named < 0 ? undefined : hits[0]);
    list.innerHTML = hits.slice(0, 60).map(refusalRow).join("");
    list.classList.toggle("long", hits.length > 5);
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
    list.classList.remove("long");
    tell(row);
    count.textContent = "The square you’re pointing at";
  };
  atlas.addEventListener("pointerover", (e) => void point(e));
  atlas.addEventListener("click", (e) => {
    const square = e.target as HTMLElement;
    const ref = square.dataset.ref;
    if (!ref) return;
    // Pressing it again lets go of it.
    box.value = box.value === ref ? "" : ref;
    // On a phone the note needs room below the square, which its scroll margin asks for.
    void search().then(() => box.value === ref && square.scrollIntoView({ block: "nearest" }));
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

for (const button of document.querySelectorAll<HTMLElement>("[data-take]"))
  button.addEventListener("click", () => void copy(button, [...button.parentElement!.querySelectorAll("code")].map((c) => c.textContent).join("\n")));

chrome();
keepSeat();
morning(document.querySelector<HTMLElement>(".hero")!);
