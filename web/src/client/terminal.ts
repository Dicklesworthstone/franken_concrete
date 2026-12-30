/** The terminal: takes a command line, runs it on the project's fixtures, and prints the answer. */
import { chrome } from "./chrome";
import { labels, paint } from "./console";
import { ask, warm } from "./engine";
import { refusalCard, type RefusalRow } from "../refusal";
import { highlights, mistaken, refused } from "./highlights";
import { bring } from "./sure";

declare const FIXTURES: string;
declare const REFUSALS: string;

const $ = <T extends HTMLElement>(s: string) => document.querySelector<T>(s)!;
const form = $<HTMLFormElement>("[data-term]");
const input = $<HTMLInputElement>("#command");
const out = $("[data-out] code");
const read = $("[data-read]");
const status = $("[data-status]");
const files: Record<string, string> = {};
let ready: Promise<void> | undefined;
const load = () =>
  (ready ??= bring(FIXTURES, (r) => r.json())
    .then((all) => void Object.assign(files, all, { ...files }))
    .catch((error) => {
      ready = undefined;
      throw error;
    }));

/** Splits a command line the way a shell would, quotes included. */
export function split(text: string) {
  const args: string[] = [];
  for (const m of text.matchAll(/(?:'([^']*)'|"([^"]*)"|[^\s'"]+)+/g)) args.push(m[0].replace(/'([^']*)'|"([^"]*)"/g, (_, a, b) => a ?? b ?? ""));
  return args;
}

/* ---------- A line in an answer reads out the point under the pointer ---------- */
let on: HTMLElement | undefined;
const leave = () => {
  if (!on) return;
  on.querySelector("small")!.textContent = on.dataset.rest!;
  on.style.removeProperty("--at");
  on = undefined;
};
const follow = (e: PointerEvent) => {
  const line = (e.target as Element).closest<HTMLElement>(".spark");
  if (line !== on) leave();
  if (!line) return;
  const is = line.dataset.is!.split("|");
  const box = line.querySelector("svg")!.getBoundingClientRect();
  const i = Math.max(0, Math.min(is.length - 1, Math.round(((e.clientX - box.left) / box.width) * (is.length - 1))));
  const small = line.querySelector("small")!;
  line.dataset.rest ??= small.textContent!;
  small.textContent = is[i]!;
  line.style.setProperty("--at", `${(i / (is.length - 1)) * 100}%`);
  on = line;
};
read.addEventListener("pointermove", follow);
read.addEventListener("pointerdown", follow);
// A finger that lifts leaves too, and has only then read it.
read.addEventListener("pointerleave", (e) => e.pointerType === "mouse" && leave());

/* ---------- All rows of a long table ---------- */
read.addEventListener("click", (e) => {
  const all = (e.target as Element).closest(".every");
  const sheet = all?.previousElementSibling as HTMLElement | undefined;
  if (!sheet) return;
  for (const row of sheet.querySelectorAll<HTMLElement>("tr[hidden]")) row.hidden = false;
  sheet.focus({ preventScroll: true });
  all!.remove();
});

/* ---------- What the typed command does, and its other examples ---------- */
const buttons = [...document.querySelectorAll<HTMLButtonElement>("[data-run]")];
const line = $("[data-about-line]");
const more = $("[data-more-list]");
function describe(typed: string) {
  // On its own, fconc runs triage.
  const text = typed.trim() || "triage";
  // Longest name first, so that no command is taken for one it starts with.
  const b = buttons.filter((b) => b.dataset.verb && `${text.trim()} `.startsWith(`${b.dataset.verb} `)).sort((x, y) => y.dataset.verb!.length - x.dataset.verb!.length)[0];
  for (const x of buttons) x === b ? x.setAttribute("aria-current", "true") : x.removeAttribute("aria-current");
  // Beside the console the list scrolls on its own, so bring the command into it without moving the page.
  const shelf = document.querySelector(".shelf")!;
  if (b && shelf.scrollHeight > shelf.clientHeight) {
    const [box, own] = [shelf.getBoundingClientRect(), b.getBoundingClientRect()];
    if (own.top < box.top || own.bottom > box.bottom) shelf.scrollTop += own.top - box.top - box.height / 3;
  }
  line.textContent = b?.dataset.about ?? "";
  const examples: string[] = b ? JSON.parse(b.dataset.more!) : [];
  const names = labels(examples, b?.dataset.verb ?? "");
  more.replaceChildren(
    ...(examples.length > 1 ? examples : []).map((e, i) => {
      const chip = document.createElement("button");
      chip.type = "button";
      chip.textContent = names[i]!;
      chip.title = `fconc ${e}`;
      chip.setAttribute("aria-pressed", String(e === text.trim()));
      chip.addEventListener("click", () => void run((input.value = e)));
      return chip;
    }),
  );
}

/* ---------- The response ---------- */
const parts = [...document.querySelectorAll<HTMLElement>("[data-part]")];
let part = "read";
let response: Record<string, any> = {};
/** The registry's words for each refusal. The engine names one by its number, and the page adds the rule. */
let refusals: RefusalRow[] = [];
const learn = () =>
  bring(REFUSALS, (r) => r.json())
    .then((all) => void (refusals = all))
    // Without them the answer still says what the engine does.
    .catch(() => {});
/** Whether a command that the engine suggests is one that it has. */
const has = (command?: string) => !!command && buttons.some((b) => b.dataset.verb && `${command.replace(/^fconc\s+/, "")} `.startsWith(`${b.dataset.verb} `));
/** The answer in words and tables, or every field the engine sent. */
function print() {
  read.hidden = part !== "read";
  out.parentElement!.hidden = part === "read";
  if (part === "read") {
    const no = response.refusal;
    const { error } = response.data ?? {};
    const [step] = response.next_actions ?? [];
    const next = step && ["fconc", step.verb, ...step.argv].join(" ");
    const own = no?.code ? refused({ ...no, fix_cmd: has(no.fix_cmd) ? no.fix_cmd : undefined }) : typeof error === "string" ? mistaken(error, has(next) ? next : undefined) : "";
    const row = response.verb === "refusal explain" && refusals.find((r) => r[0] === response.data?.code);
    read.innerHTML = row
      ? refusalCard(row, response.data.exit)
      : own + (response.data && error === undefined ? highlights(response.data) : own ? "" : `<p>${String(response.error?.message ?? "Press JSON to see what came back.")}</p>`);
    read.scrollTop = 0;
  } else {
    out.innerHTML = paint(response);
    out.parentElement!.scrollTop = 0;
  }
}
for (const b of parts)
  b.addEventListener("click", () => {
    part = b.dataset.part!;
    for (const x of parts) x.setAttribute("aria-pressed", String(x === b));
    print();
  });

/** Puts the command after the #, so it stays in the browser and a reload brings it back. */
function remember(text: string) {
  try {
    window.history.replaceState(null, "", "#run=" + encodeURIComponent(text));
  } catch {
    // Safari allows a hundred of these in ten seconds. The answer matters more than the address.
  }
}

const history: string[] = [];
let at = 0;
let turn = 0;
async function run(text: string) {
  const args = split(text.replace(/^\s*fconc\b/, ""));
  const mine = ++turn;
  describe(text.replace(/^\s*fconc\b/, ""));
  if (history.at(-1) !== text) history.push(text);
  at = history.length;
  status.textContent = "Running…";
  status.dataset.exit = "";
  try {
    await load();
    const mounted = Object.fromEntries(Object.entries(files).filter(([path]) => args.some((a) => a.replace(/^\.?\//, "") === path)));
    // A certificate names the files that its command read, and a replay reads them again.
    for (const text of Object.values(mounted))
      if (text.includes('"FMT-CERT-1"')) for (const [path, own] of Object.entries(files)) if (text.includes(`"${path}"`)) mounted[path] ??= own;
    const r = await ask(args, mounted);
    const answer = JSON.parse(r.text);
    if (answer.verb === "refusal explain" && !refusals.length) await learn();
    if (mine !== turn) return;
    response = answer;
    print();
    const meaning: Record<number, string> = { 0: "answered", 2: "didn’t understand the command", 3: "refused", 4: "answered in part", 5: "couldn’t read a file", 8: "rejected a proof" };
    status.textContent = `exit ${r.exit}: ${meaning[r.exit] ?? "stopped"}${r.refusal ? ` with ${r.refusal.code}` : ""}, in ${Math.max(1, Math.round(r.ms))} ms`;
    status.dataset.exit = String(r.exit);
    remember(text);
  } catch (error) {
    if (mine !== turn) return;
    status.textContent = `The engine stopped: ${error instanceof Error ? error.message : error}`;
    status.dataset.exit = "1";
  }
}

form.addEventListener("submit", (e) => {
  e.preventDefault();
  void run(input.value);
});
input.addEventListener("keydown", (e) => {
  const step = e.key === "ArrowUp" ? -1 : e.key === "ArrowDown" ? 1 : 0;
  if (!step || !history.length) return;
  e.preventDefault();
  at = Math.min(history.length, Math.max(0, at + step));
  input.value = history[at] ?? "";
});
for (const b of buttons)
  b.addEventListener("click", () => {
    input.value = b.dataset.run!;
    void run(input.value);
    // Beside the list the console is already in view. Under it, on a narrow screen, it isn't.
    if (!matchMedia("(min-width: 1000px)").matches) $(".term").scrollIntoView({ block: "start", behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth" });
  });

const picker = $<HTMLInputElement>("[data-file]");
$("[data-open]").addEventListener("click", () => picker.click());
picker.addEventListener("change", async () => {
  const file = picker.files?.[0];
  if (!file) return;
  files[file.name] = await file.text();
  status.textContent = `${file.name} is on the disk. Name it in a command, such as --input ${file.name}.`;
  status.dataset.exit = "";
  input.focus();
});

const asked = () => new URLSearchParams(location.hash.slice(1)).get("run");
input.value = asked() ?? input.value;
// The page arrives with the first command's answer on it, which is no answer to another one.
if (input.value !== input.defaultValue) read.replaceChildren();
addEventListener("hashchange", () => {
  const text = asked();
  if (text) void run((input.value = text));
});
chrome();
warm();
void run(input.value);
