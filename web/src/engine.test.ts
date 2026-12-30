/**
 * Runs the browser engine the way the page does, over the repository's own fixtures: every example command that this
 * engine documents, which are all that the site shows, then the worked results the README and the site state in words.
 */
import { expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { labels } from "./client/console";
import { highlights } from "./client/highlights";
import { run } from "./client/wasi";
import { fixtures, outside, verbs } from "./data";
import { opening } from "./terminal";

const dist = resolve(import.meta.dir, "../engine/dist");
const wasm = readFileSync(join(dist, "fconc.wasm"));
const module = await WebAssembly.compile(wasm);
const files = new Map<string, Uint8Array>([["self/fconc.wasm", wasm]]);
for (const [path, text] of Object.entries(fixtures)) files.set(path, new TextEncoder().encode(text));

async function fconc(line: string, extra: Record<string, unknown> = {}) {
  const all = new Map(files);
  for (const [path, value] of Object.entries(extra)) all.set(path, new TextEncoder().encode(typeof value === "string" ? value : JSON.stringify(value)));
  const args = [...line.matchAll(/'([^']*)'|(\S+)/g)].map((m) => m[1] ?? m[2]!);
  const r = await run(module, args, all);
  return { ...r, json: JSON.parse(r.stdout) };
}

const examples = verbs.flatMap((v) => v.examples.map((e) => [v.name, e] as const));

test("every verb has an example, and every example file exists", () => {
  expect(verbs.length).toBeGreaterThanOrEqual(46);
  for (const v of verbs) expect(v.examples.length, v.name).toBeGreaterThan(0);
  for (const [, e] of examples) for (const [, path] of e.matchAll(/--(?:input|recipe|file|loads|billing|artifact) (\S+)/g)) if (path!.startsWith("fixtures/")) expect(existsSync(resolve(import.meta.dir, "../..", path!)), e).toBe(true);
});

test.each([...new Set(verbs.map((v) => v.cluster))])("every documented example of %s runs in the browser build", async (group) => {
  const bad: string[] = [];
  for (const line of verbs.filter((v) => v.cluster === group).flatMap((v) => v.examples)) {
    if (outside(line)) continue;
    const r = await fconc(line.replace(/^fconc\s*/, ""));
    // 0 is an answer, 3 a refusal, 4 a degraded answer. 2 is a usage error, 5 a failed read, 8 a failed check.
    if (![0, 3, 4].includes(r.exit)) bad.push(`${line} -> ${r.exit} ${r.stdout.slice(0, 300)}`);
    // The terminal shows the answer in words first, so there have to be some.
    if (!r.json.data) continue;
    const words = highlights(r.json.data).replace(/<[^>]+>/g, " ").replace(/\s+/g, " ").trim();
    // One refusal's own sentence speaks of NaN. A word that the answer doesn't have is a fault of ours.
    const own = JSON.stringify(r.json.data);
    const ours = ["undefined", "NaN", "[object", "reads best as JSON"].some((w) => words.split(w).length > own.split(w).length);
    if (words.length < 40 || ours) bad.push(`${line} reads “${words.slice(0, 200)}”`);
  }
  expect(bad).toEqual([]);
}, 180_000);

test("a command that can be asked something opens with an answer of its own", async () => {
  const bad: string[] = [];
  for (const v of verbs) {
    if (outside(opening(v)) || v.name === "mill bill") continue;
    const { json } = await fconc(opening(v).replace(/^fconc\s*/, ""));
    if (json.data && json.data.told === null) bad.push(opening(v));
  }
  expect(bad).toEqual([]);
}, 180_000);

test("the answer in words has its units, its days and its money right", async () => {
  /** What stands beside a name, and the cells under one. */
  const read = async (line: string) => {
    const html = highlights((await fconc(line)).json.data);
    const plain = (s: string) => s.replace(/<[^>]+>/g, "");
    return {
      html,
      fact: (name: string) => [...html.matchAll(/<dt>(.*?)<\/dt><dd>(.*?)<\/dd>/g)].filter((m) => m[1] === name).map((m) => plain(m[2]!)),
      columns: [...html.matchAll(/<th [^>]*>(.*?)<\/th>/g)].map((m) => m[1]),
    };
  };
  // The gym counts in cents, half cubic yards and seconds since midnight.
  const day = await read("gym play --seed 3 --dispatcher nearest");
  expect([day.fact("Opens"), day.fact("Closes"), day.fact("Truck holds"), day.fact("Price"), day.fact("Cold joint")]).toEqual([["5:30"], ["20:00"], ["8.5 yd³"], ["$185 per yd³"], ["$2,500"]]);
  const money = (s: string) => Number(s.replace("−", "-").replace(/[$,]/g, ""));
  const parts = ["Sales", "Materials", "Trucks", "Overtime", "Crew waiting", "Cold joints", "Dumping", "Short"].map((n) => money(day.fact(n)[0]!));
  expect(parts.reduce((a, b) => a + b)).toBeCloseTo(money(day.fact("Total")[0]!), 2);
  // Heat for a tonne is no tonnes, a margin of error no money, and a count of Class C ashes no temperature.
  expect((await read("kiln ash --input fixtures/kiln/ash.json")).fact("Heat")).toEqual(["4.4 GJ per t"]);
  const stock = await read("kiln stock --input fixtures/kiln_stock/before_the_season.json");
  expect(stock.fact("Today")).toEqual(["Feb 8, 2027"]);
  // The answer to the question comes first, and whose data it rests on comes last, with links that lead there.
  const early = await read("quality early --age-days 7 --psi 2800 --made-month 6 --fc-psi 4000");
  expect(early.html.startsWith("<section><h2>Your answer")).toBe(true);
  expect(early.fact("Made month")).toEqual(["June"]);
  const docks = await read("twin docks --state FL");
  expect(docks.html).toMatch(/<footer class="from">.*href="https:\/\/coast\.noaa\.gov.*Read up to [A-Z][a-z]{2} \d+, 20\d\d\.<\/p><\/footer>$/);
  expect(docks.html).not.toMatch(/<dd>[\d,]+ days/);
  expect((await read("twin bids")).columns).toContain("Per yd³");
  // Gases and units are spelled as people write them, and minutes and dollars for an hour say what they are.
  const carbon = await read("kiln carbon --input fixtures/kiln_carbon/average_dry_kiln.json");
  expect([carbon.fact("CH₄").length, carbon.fact("N₂O").length, carbon.fact("Clinker in the cement")]).toEqual([1, 1, ["90.9%"]]);
  const left = await read("recon margin --loads fixtures/tickets/morning.json --billing fixtures/recon/morning.json --costs fixtures/recon/costs.json");
  expect([left.fact("Truck"), left.fact("Site"), left.fact("Left")[1]]).toEqual([["326 min", "$423.80"], ["95 min"], "$112.64 per truck hour"]);
}, 60_000);

test("a table keeps what its rows' parts share apart, and a series is drawn with every month", async () => {
  const plain = (s: string) => s.replace(/<[^>]+>/g, "");
  const show = (tons: string) => Number(tons).toLocaleString("en-US");
  // Demand, kilns, imports and clinker each have their own `tons`.
  const { run } = (await fconc("twin run --start 2008")).json.data;
  const html = highlights({ run });
  const years = html.slice(html.indexOf(">Years<"));
  const cells = [...years.matchAll(/<t[hd][^>]*>(.*?)<\/t[hd]>/g)].map((m) => plain(m[1]!));
  expect(cells.slice(0, 5)).toEqual(["Months", "Demand", "Kilns", "Imports", "Clinker"]);
  expect(cells.slice(6, 11)).toEqual(["Jan 2008 to Dec 2008", ...["demand", "kilns", "imports", "clinker"].map((k) => `${show(run.years[0][k].tons)} tons`)]);
  // What a truck weighs stands beside what the law lets it weigh.
  const limits = (await fconc("load limits --input fixtures/load_limits/bridge_4_axle.json")).json.data;
  expect(plain(highlights(limits))).toMatch(/ObservedLimit.*58,550 to 58,65058,500/s);
  // A long table has every row ready, and says how often it decided what.
  const { rules } = (await fconc("reg binding --site 1300095 --valid 2026-12-25 --record 2026-12-25")).json.data;
  const long = highlights({ rules });
  expect([long.split("<tr hidden>").length - 1, long.split("<tr").length - 2]).toEqual([rules.length - 8, rules.length]);
  for (const says of ["Yes", "No", "Indeterminate"]) expect(long).toContain(`<b>${rules.filter((r: { binds: string }) => r.binds === says).length}</b> ${says}`);
  const market = (await fconc("twin market")).json.data;
  const { nation, months } = market;
  const labels = [...highlights(market).matchAll(/role="region" aria-label="(.*?)"/g)].map((m) => m[1]);
  expect(labels.length).toBeGreaterThan(3);
  expect(new Set(labels).size).toBe(labels.length);
  const lines = [...highlights({ months, nation }).matchAll(/<figure class="spark" data-is="(.*?)"><figcaption>(.*?)<small>/g)].map((m) => [m[2], m[1]!.split("|")] as const);
  const cement = lines.find(([name]) => name === "Cement")![1];
  expect(cement.length).toBe(months.length);
  expect(cement[0]).toBe(`Jan 2025: ${show(nation.cement[0])}`);
  expect(cement.at(-1)).toEndWith(`: ${show(nation.cement.at(-1))}`);
}, 60_000);

test("no two examples of a command have the same name", () => {
  for (const v of verbs) {
    const names = labels([...new Set(v.examples)], v.name);
    expect(new Set(names).size, `${v.name}: ${names.join(" | ")}`).toBe(names.length);
  }
});

test("each reply names the module that produced it", async () => {
  const r = await fconc("triage");
  expect(JSON.stringify(r.json.anchor)).toMatch(/"build":"[0-9a-f]{64}"/);
});

test("a reply that gets the digest of the build handed to it is the same to the byte", async () => {
  const first = await fconc("triage");
  const later = await fconc("triage", { "self/blake3": first.json.anchor.build });
  expect(later.stdout).toBe(first.stdout);
});

// An engine from before this went into engine/build.ts hashes itself each time.
test.skipIf(!wasm.includes("/self/blake3"))("it hashes itself only when no digest is handed to it", async () => {
  const { build } = (await fconc("triage")).json.anchor;
  const files = new Map([["self/blake3", new TextEncoder().encode(build)]]);
  const alone = await run(module, ["triage"], files);
  expect(alone.exit).toBe(0);
  expect(JSON.parse(alone.stdout).anchor.build).toBe(build);
});

test("required average strength: 4,000 psi, s = 600, 30 tests is exactly 4,898", async () => {
  const r = await fconc("quality fcr --fc-psi 4000 --sd-psi 600 --tests 30");
  expect(r.exit).toBe(0);
  expect(r.stdout).toContain('"4898"');
  const low = await fconc("quality fcr --fc-psi 4000 --sd-psi 600 --tests 30 --target-psi 4897.99");
  expect(low.exit).toBe(3);
  expect(low.stdout).toContain("FCONC-REF-131");
});
