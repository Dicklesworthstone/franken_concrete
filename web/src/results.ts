/** Forecasts whose answer has come out: what was filed, what came in, and which of the two was closer. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { line } from "./client/command";
import { repoRoot } from "./data";
import { esc, fmt, num, pct, type Ask, type Frac, type Span } from "./figures/lib";

const TAPE = "rl-con-07-rmx";
const lines = (path: string): any[] =>
  readFileSync(join(repoRoot, "archive/forecasts", path), "utf8")
    .trim()
    .split("\n")
    .map((line) => JSON.parse(line));
const percent = (log: unknown) => (Math.exp(Number(log)) - 1) * 100;
const signed = (v: number) => `${v > 0 ? "+" : ""}${fmt(v, 1)}%`;
/** Statistics Canada gives these sales in thousands of its dollars. */
const millions = (thousands: string) => `C$${fmt(Number(thousands) / 1000)} million`;
const day = (iso: string) => new Date(iso).toLocaleDateString("en-US", { month: "long", day: "numeric", year: "numeric", timeZone: "UTC" });

interface Row {
  place: string;
  /** What came in, against the same month a year before, and both months' sales. */
  came: number;
  sold: string;
  before: string;
  ours: number[];
  last: number;
  score: { ours: number; last: number };
  command: string;
}
export interface Landed {
  month: string;
  filed: string;
  published: string;
  rows: Row[];
}

/** The newest month that is in. The engine scores every forecast again, and has to agree with the archive exactly. */
export async function landed(ask: Ask): Promise<Landed> {
  const filed = new Map(lines(`${TAPE}.jsonl`).map((l) => [l.sha256, l.registration]));
  const settled = lines(`settlements/${TAPE}.jsonl`).filter((s) => s.status === "Resolved");
  const month = settled.map((s) => s.target_period).sort().at(-1);
  const now = settled.filter((s) => s.target_period === month);
  const score = async (sha: string, outcome: string, archived: Frac) => {
    const quantiles = filed.get(sha).quantiles.map((q: any) => `${q.level}:${q.value}:${q.weight}`).join(";");
    const args = ["forecast", "score", "--rule", "quantile", "--quantiles", quantiles, "--outcome", outcome, "--unit", "log_change"];
    const got = (await ask(args)).data.score as Frac;
    if (BigInt(got.numerator) * BigInt(archived.denominator) !== BigInt(archived.numerator) * BigInt(got.denominator))
      throw Error(`The engine scores ${sha.slice(0, 12)} at ${num(got)}, the archive at ${num(archived)}`);
    return { args, score: num(got) * 100 };
  };
  const rows = await Promise.all(
    now.map(async (s): Promise<Row> => {
      const [ours, last] = await Promise.all([score(s.candidate_sha256, s.outcome, s.candidate_score), score(s.baseline_sha256, s.outcome, s.baseline_score)]);
      return {
        place: s.series.split(":")[1],
        came: percent(s.outcome),
        sold: millions(s.printed.target[0]),
        before: millions(s.printed.base[0]),
        ours: filed.get(s.candidate_sha256).quantiles.map((q: any) => percent(q.value)),
        last: percent(filed.get(s.baseline_sha256).quantiles[1].value),
        score: { ours: ours.score, last: last.score },
        command: line(ours.args).replace("fconc ", ""),
      };
    }),
  );
  return {
    month: new Date(`${month}-01T00:00Z`).toLocaleDateString("en-US", { month: "long", year: "numeric", timeZone: "UTC" }),
    filed: day(filed.get(now[0].candidate_sha256).recorded_at),
    published: day(now[0].published_at),
    rows,
  };
}

export const closer = (l: Landed) => l.rows.filter((r) => r.score.ours < r.score.last).length;

export function results(l: Landed) {
  const all = l.rows.flatMap((r) => [...r.ours, r.last, r.came]);
  const scale: Span = [Math.min(...all) - 4, Math.max(...all) + 4];
  const at = (v: number) => pct(v, ...scale);
  const most = Math.max(...l.rows.flatMap((r) => [r.score.ours, r.score.last]));
  const bar = (cls: string, name: string, v: number, best: boolean) =>
    `<li class="${cls}${best ? " best" : ""}"><b>${name}</b><em>${fmt(v, 1)}</em><div aria-hidden="true"><i style="width:${((v / most) * 100).toFixed(1)}%"></i></div></li>`;
  const card = (r: Row) => {
    const [low, middle, high] = r.ours as [number, number, number];
    const inside = r.came >= low && r.came <= high;
    const won = r.score.ours < r.score.last;
    return `<section><header><h4>${esc(r.place)}</h4><p><b>${signed(r.came)}</b> on last year</p></header>
<p class="fine">${r.sold} of ready-mix, against ${r.before} a year before.</p>
<div class="fell" role="img" aria-label="${esc(`We filed ${signed(low)} to ${signed(high)}, with ${signed(middle)} in the middle. Repeating the last trend said ${signed(r.last)}. It came in at ${signed(r.came)}.`)}"><u style="left:${at(0)}"></u><i class="ours" style="left:${at(low)};width:${pct(high - low, 0, scale[1] - scale[0])}"></i><i class="middle" style="left:${at(middle)}"></i><i class="last" style="left:${at(r.last)}"></i><i class="came" style="left:${at(r.came)}"></i></div>
<p class="said"><b>${inside ? "Inside our range." : `${r.came > high ? "Above" : "Below"} our range.`}</b> ${won ? "Ours was closer." : "The last trend was closer."}</p>
<ul class="duel">${bar("ours", "Our range", r.score.ours, won)}${bar("last", "Last trend", r.score.last, !won)}</ul>
<a class="again" href="/terminal/#run=${encodeURIComponent(r.command)}">Score it yourself →</a></section>`;
  };
  return `<div class="landed">${l.rows.map(card).join("")}</div><ul class="key" aria-hidden="true"><li><i class="ours"></i>Our range, filed, with its middle</li><li><i class="trend"></i>The last trend, repeated</li><li><i class="came"></i>What came in</li><li><i class="before"></i>A year before</li></ul>`;
}
