/**
 * The answers worked out ahead of time, all by the real engine: a grid of broken mornings, the evidence rule for every
 * pair of classes, the country's cement without each of its origins, a mill's year on a tariff, and one agent's session,
 * recorded. They take minutes, so they are kept beside the engine and only worked out again when the engine or the
 * questions change.
 */
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { wrapped } from "./client/command";
import { engineDir, fixtures, knows } from "./data";
import { CLASSES, VIA } from "./figures/evidence";
import type { Ask, Tables } from "./figures/lib";
import { calm, play, thrown, type Played } from "./scenarios/day";
import { bills } from "./scenarios/tariff";

export interface Turn {
  /** What the agent is trying to find out. */
  aim: string;
  line: string;
  exit: number;
  /** The parts of the answer it acts on. */
  got: Record<string, unknown>;
}
/** What the top of the page needs of a morning. */
export type Broken = Omit<Played, "data" | "input">;
export interface Worked extends Tables {
  session: Turn[];
  /** The mornings that the four switches at the top of the page can make, by `thrown`. */
  broken: Record<string, Broken>;
}

const outages = [0, 10, 20, 30, 40, 50, 60];
const slows = [0, 2, 4, 6, 8, 10, 12];

async function mornings(ask: Ask): Promise<Tables["mornings"]> {
  const [yards, costs]: [number[][], number[][]] = [[], []];
  for (const slow of slows) {
    const row = [];
    for (const outage of outages) row.push(await play(ask, { ...calm, outage, slow }));
    yards.push(row.map((p) => p.delivered));
    costs.push(row.map((p) => Math.round(p.cost)));
  }
  return { outages, slows, yards, costs };
}

async function broken(ask: Ask): Promise<Worked["broken"]> {
  const all: Worked["broken"] = {};
  for (let i = 0; i < 16; i++) {
    const [down, posted, permit, driver] = [8, 4, 2, 1].map((bit) => (i & bit) > 0) as [boolean, boolean, boolean, boolean];
    const day = { ...calm, outage: down ? 60 : 0, posted, permit, driver };
    const { data: _data, input: _input, ...rest } = await play(ask, day);
    all[thrown(day)] = rest;
  }
  return all;
}

async function evidence(ask: Ask): Promise<Tables["evidence"]> {
  const classes = Object.keys(CLASSES);
  const all: Tables["evidence"] = {};
  for (const via of Object.keys(VIA)) {
    const grid = (all[via] = Object.fromEntries(classes.map((a) => [a, {} as Record<string, string>])));
    for (const [i, a] of classes.entries())
      for (const b of classes.slice(i)) {
        const r = await ask(["evidence", "derive", "--transform", via, "--inputs", `${a},${b}`]);
        grid[a]![b] = grid[b]![a] = r.data.output_class;
      }
  }
  return all;
}

/** The least haul of the country's cement without each of its origins in turn. */
export async function losses(ask: Ask): Promise<Tables["losses"]> {
  if (!knows.has("twin haul")) return [];
  const { origins } = (await ask(["twin", "haul"])).data;
  const all: Tables["losses"] = [];
  for (const { name } of origins) all.push([name, Number((await ask(["twin", "haul", "--without", name])).data.mean_km)]);
  return all;
}

/** An agent meets the project for the first time, plans two jobs, is refused a load, and looks up why. */
async function session(ask: Ask): Promise<Turn[]> {
  const turns: Turn[] = [];
  const say = async (aim: string, args: string[], files: Record<string, unknown>, got: (e: any) => Record<string, unknown>) => {
    const r = await ask(args, files);
    const e = JSON.parse(r.text);
    turns.push({ aim, line: wrapped(args), exit: r.exit, got: got(e) });
    return e;
  };
  const at = (us: string | null) => (us == null ? null : `${Number(us) / 60e6} min`);
  await say("What can I call here?", ["capabilities"], {}, (e) => ({ status: e.status, verbs: `${e.data.verbs.length} commands`, first: e.data.verbs[0].name, then: e.data.verbs[0].next_action }));
  await say("Two jobs want the same truck. Can both fit?", ["dispatch", "plan", "--input", "plan.json"], { "plan.json": fixtures["fixtures/dispatch/plan.json"]! }, (e) => ({
    served_yd3: e.data.served_yd3,
    after_repair: e.data.repair.served_yd3,
    best_possible: e.data.oracle.served_yd3,
  }));
  const p = await play(ask, { ...calm, outage: 60 });
  await say("Now play the morning with the plant down.", ["dispatch", "economics", "--input", "morning.json"], { "morning.json": p.input }, (e) => {
    const x = e.data.execution;
    const no = x.ticket_checks.find((c: any) => !c.accepted);
    return { ...x.volume_balance, first_hold: { load: `${no.pour} ${no.load}`, at: at(no.at_us), refusal: no.refusal, reason: no.reason } };
  });
  await say("What does 101 mean, and what do I do next?", ["refusal", "explain", "101"], {}, (e) => ({ code: e.data.code, name: e.data.name, exit: e.data.exit, effect_state: e.data.effect_state, next: e.data.fix_cmd_template }));
  return turns;
}

export async function worked(ask: Ask, engineHash: string): Promise<Worked> {
  const file = join(engineDir, "tables.json");
  const sources = ["tables.ts", "scenarios/day.ts", "scenarios/tariff.ts", "figures/evidence.ts"].map((f) => readFileSync(join(import.meta.dir, f), "utf8")).join("");
  const key = `${engineHash}-${Bun.hash(sources).toString(16)}`;
  if (existsSync(file)) {
    const kept = JSON.parse(readFileSync(file, "utf8"));
    if (kept.key === key) return kept.tables;
  }
  console.log("Working out the tables with the engine. This takes some minutes, once.");
  const tables = { mornings: await mornings(ask), evidence: await evidence(ask), losses: await losses(ask), bills: knows.has("mill bill") ? await bills(ask) : {}, session: await session(ask), broken: await broken(ask) };
  writeFileSync(file, JSON.stringify({ key, tables }));
  return tables;
}
