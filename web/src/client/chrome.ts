/** What every page has around it: the header that follows the reader, the menu, the search, and panels coming in. */
import { fields, LATE, layOut } from "./later";
import { bring } from "./sure";

declare const SEARCH: string;

/** Something the search can find: what kind of thing, its name, a line about it, and where it is. */
export type Found = [kind: string, name: string, about: string, to: string];

const esc = (s: string) => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;");

export function chrome() {
  const root = document.documentElement;
  root.classList.add("js");

  /* ---------- Where the reader is ---------- */
  // On a chapter's own page its link is marked from the start. The front page marks them as they pass.
  const links = document.querySelector("[data-spy][aria-current]") ? [] : [...document.querySelectorAll<HTMLElement>("[data-spy]")];
  const chapters = [...document.querySelectorAll<HTMLElement>(".chapter section.opener")].map((s) => s.closest<HTMLElement>(".chapter")!);
  const bar = document.querySelector<HTMLElement>("[data-progress]");
  let queued = 0;
  const spy = () => {
    queued = 0;
    root.classList.toggle("scrolled", scrollY > 24);
    if (bar) bar.style.transform = `scaleX(${Math.min(1, scrollY / Math.max(1, root.scrollHeight - innerHeight)).toFixed(4)})`;
    const line = innerHeight * 0.4;
    const here = chapters.find((c) => {
      const box = c.getBoundingClientRect();
      return box.top <= line && box.bottom > line;
    })?.dataset.chapter;
    for (const a of links) {
      if (a.dataset.spy === here) a.setAttribute("aria-current", "true");
      else a.removeAttribute("aria-current");
    }
  };
  addEventListener("scroll", () => (queued ||= requestAnimationFrame(spy)), { passive: true });
  // The top of the page is painted before the rest is laid out (see `.laid` in the styles). Then one section after the
  // other gets its real height, each between two frames: all of them at once hold a phone up for most of a second.
  const late = [...document.querySelectorAll<HTMLElement>(LATE)];
  const waiting = late.filter((s) => !s.classList.contains("laid"));
  let round = 0;
  const lay = (mine: number) => {
    if (mine !== round) return;
    const next = waiting.shift();
    if (!next) return spy();
    layOut(next);
    requestAnimationFrame(() => setTimeout(lay, 0, mine));
  };
  requestAnimationFrame(() => setTimeout(lay, 0, round));
  // While a window's edge is dragged, every frame would lay out the whole page. What is far from the screen keeps its old
  // height until the window has come to rest, and then gets its new one in the same way. The reader keeps their place in
  // Safari too, thanks to `keepSeat`. A phone that is turned changes only once, and gains nothing.
  if (matchMedia("(hover: hover)").matches) {
    const near = new Set<Element>();
    const watch = new IntersectionObserver((entries) => entries.forEach((e) => near[e.isIntersecting ? "add" : "delete"](e.target)), { rootMargin: "100% 0px" });
    for (const s of late) watch.observe(s);
    let width = innerWidth;
    let rest = 0;
    addEventListener("resize", () => {
      if (innerWidth === width) return;
      width = innerWidth;
      for (const s of late) if (!near.has(s)) s.classList.remove("laid");
      waiting.splice(0, Infinity, ...late.filter((s) => !s.classList.contains("laid")));
      round++;
      clearTimeout(rest);
      rest = window.setTimeout(lay, 200, round);
    });
  }
  // A reader can scroll faster than that. The browser says when a section comes near.
  addEventListener("contentvisibilityautostatechange", (e) => (e as ContentVisibilityAutoStateChangeEvent).skipped || fields(e.target as HTMLElement));
  // Whoever follows a link before that is done lands where it points: the rest gets its height at once.
  addEventListener("hashchange", () => {
    if (!waiting.length) return;
    for (const el of waiting.splice(0)) layOut(el);
    document.getElementById(location.hash.slice(1))?.scrollIntoView({ behavior: "instant" });
  });

  /* ---------- Panels coming in ---------- */
  const seen = new IntersectionObserver(
    (entries) => {
      for (const e of entries)
        if (e.isIntersecting) {
          e.target.classList.add("seen");
          seen.unobserve(e.target);
        }
    },
    { rootMargin: "0px 0px -6% 0px" },
  );
  for (const el of document.querySelectorAll(".reveal")) seen.observe(el);

  /* ---------- The menu ---------- */
  const menu = document.querySelector<HTMLDetailsElement>(".menu");
  menu?.addEventListener("click", (e) => {
    if ((e.target as Element).closest("a")) menu.open = false;
  });

  /* ---------- Search ---------- */
  const dialog = document.querySelector<HTMLDialogElement>("[data-palette]")!;
  const input = dialog.querySelector<HTMLInputElement>("[data-find-box]")!;
  const list = dialog.querySelector<HTMLElement>("[data-find-list]")!;
  let all: Found[] | undefined;
  let hits: Found[] = [];
  let at = 0;
  const mark = () => {
    list.querySelectorAll<HTMLElement>("[role=option]").forEach((el, i) => {
      el.setAttribute("aria-selected", String(i === at));
      if (i === at) el.scrollIntoView({ block: "nearest" });
    });
    if (hits.length) input.setAttribute("aria-activedescendant", `found-${at}`);
    else input.removeAttribute("aria-activedescendant");
  };
  const show = () => {
    const words = input.value.toLowerCase().split(/\s+/).filter(Boolean);
    const score = ([kind, name, about]: Found) => {
      const [n, rest] = [name.toLowerCase(), `${kind} ${about}`.toLowerCase()];
      if (!words.every((w) => n.includes(w) || rest.includes(w))) return 0;
      return 1 + words.filter((w) => n.includes(w)).length * 2 + (n.startsWith(words[0] ?? "") ? 2 : 0) + (kind === "Section" ? 1 : 0);
    };
    hits = words.length
      ? (all ?? [])
          .map((f) => [score(f), f] as const)
          .filter(([s]) => s)
          .sort((a, b) => b[0] - a[0])
          .slice(0, 40)
          .map(([, f]) => f)
      : (all ?? []).slice(0, 18);
    at = 0;
    list.innerHTML = hits.length
      ? hits.map(([kind, name, about], i) => `<li role="option" id="found-${i}" aria-selected="false"><span class="micro">${kind}</span><b>${esc(name)}</b><small>${esc(about)}</small></li>`).join("")
      : `<li class="none" role="option" aria-disabled="true" aria-selected="false">${all ? "Nothing matches. Try one word, or a number such as 105." : "Loading…"}</li>`;
    mark();
  };
  const open = async () => {
    if (menu) menu.open = false;
    input.value = "";
    dialog.showModal();
    show();
    if (!all) {
      all = await bring(SEARCH, (r) => r.json());
      show();
    }
  };
  const go = (i: number) => {
    const found = hits[i];
    if (!found) return;
    dialog.close();
    location.href = found[3];
  };
  document.querySelector("[data-find]")?.addEventListener("click", () => void open());
  input.addEventListener("input", show);
  input.addEventListener("keydown", (e) => {
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      at = (at + (e.key === "ArrowDown" ? 1 : -1) + hits.length) % Math.max(1, hits.length);
      mark();
    } else if (e.key === "Enter") {
      e.preventDefault();
      go(at);
    }
  });
  list.addEventListener("click", (e) => {
    const el = (e.target as Element).closest("[id^=found-]");
    if (el) go(Number(el.id.slice(6)));
  });
  dialog.addEventListener("click", (e) => {
    if (e.target === dialog) dialog.close();
  });

  document.addEventListener("keydown", (e) => {
    const typing = (e.target as Element).closest?.("input:not([type=range]),textarea,select");
    if ((e.key === "/" && !typing && !e.metaKey && !e.ctrlKey) || (e.key === "k" && (e.metaKey || e.ctrlKey))) {
      e.preventDefault();
      if (!dialog.open) void open();
    } else if (e.key === "Escape" && menu?.open) {
      menu.open = false;
      menu.querySelector("summary")?.focus();
    }
  });
}
