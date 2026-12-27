/**
 * `recon run`: the bills of a morning held against its tickets and its contracts. Every entry that doesn't fit is a button
 * that puts it right, and the engine goes through the whole pile again.
 */
import { bills, clock, FIXES, flip, loads, trips, type Trip } from "../scenarios/bills";
import { esc, figure, fmt, reads, usd } from "./lib";

export interface State {
  /** The entries that were put right, by name. */
  fixed: string;
}
interface Item {
  kind: string;
  usd: number;
  charge: string | null;
  ticket: string;
}
export interface Data {
  missing: number;
  /** For each cubic yard that was delivered. */
  yard: number;
  over: number;
  ask: number;
  items: Item[];
}
const NAMES: Record<string, string> = { concrete: "Concrete", haul: "Haul", after_hours: "Saturday", returned: "Brought back", waiting: "Waiting" };
const CAUSES: Record<string, string> = { late: "came late" };

function row(s: State, name: string, amount: string, item: Item | undefined, fix: (typeof FIXES)[number] | undefined) {
  if (!fix || (!item && !s.fixed.split(" ").includes(fix.id))) return `<li><span>${esc(name)}</span><b>${amount}</b></li>`;
  const set = esc(JSON.stringify({ fixed: flip(s.fixed, fix.id) }));
  if (!item) return `<li class="right"><button type="button" data-set="${set}" aria-pressed="true"><span>${esc(name)}</span><b>${amount}</b><small>Put right</small></button></li>`;
  const off = item.kind === "billed_over" ? `${usd(item.usd, 2)} too much` : item.kind === "credit_without_cause" ? `${usd(item.usd, 2)} to ask about` : `${usd(item.usd, 2)} missing`;
  return `<li class="off${item.kind === "billed_over" || item.kind === "credit_without_cause" ? " ask" : ""}"><button type="button" data-set="${set}" aria-pressed="false"><span>${esc(name)}</span><b>${amount}</b><small>${esc(fix.why)}</small><em>${off}</em></button></li>`;
}

/** One load: what its ticket says, and under it the lines of its bill. */
function slip(s: State, d: Data, t: Trip, n: number) {
  const b = bills(s.fixed);
  const lines = b.invoices.flatMap((i) => i.lines).filter((l) => l.ticket_id === t.ticket);
  const credits = b.credits.filter((c) => c.ticket_id === t.ticket);
  const found = (charge: string | null, credit = false) => d.items.find((i) => i.ticket === t.ticket && i.charge === charge && (i.kind === "credit_without_cause") === credit);
  const fixFor = (charge: string | null, credit = false) => FIXES.find((f) => f.ticket === t.ticket && f.charge === charge && (f.id === "credit") === credit);
  const rows: string[] = [];
  const whole = fixFor(null);
  if (!lines.length) rows.push(row(s, "No bill at all", "$0.00", found(null), whole));
  else {
    for (const l of lines) rows.push(row(s, NAMES[l.charge] ?? l.charge, usd(Number(l.usd), 2), found(l.charge), fixFor(l.charge)));
    // What the contract asks for and nobody wrote down.
    for (const i of d.items) if (i.ticket === t.ticket && i.kind === "charge_missing") rows.push(row(s, NAMES[i.charge!] ?? i.charge!, "not billed", i, fixFor(i.charge)));
    for (const c of credits) rows.push(row(s, c.cause ? `Credit, ${CAUSES[c.cause] ?? c.cause}` : `Credit, ${(NAMES[c.charge] ?? c.charge).toLowerCase()}`, `−${usd(Number(c.usd), 2)}`, found(c.charge, true), c.cause ? undefined : fixFor(c.charge, true)));
  }
  const gone = fixFor("haul", true);
  if (gone && s.fixed.split(" ").includes(gone.id)) rows.push(row(s, "Credit, haul", "taken back", undefined, gone));
  const wrong = d.items.some((i) => i.ticket === t.ticket);
  const undo = whole && lines.length ? `<button type="button" class="undo" data-set="${esc(JSON.stringify({ fixed: flip(s.fixed, whole.id) }))}">Take the bill back</button>` : "";
  const sum = lines.reduce((a, l) => a + Number(l.usd), 0) - credits.reduce((a, c) => a + Number(c.usd), 0);
  return `<li class="${wrong ? "wrong" : "fits"}"><header><b>Load ${n}</b><span>${fmt(t.yards, t.yards % 1 ? 1 : 0)} yd³</span><span>Contract ${esc(t.contract)}</span></header>
<p><span>Ticket <b>${clock(t.printed)}</b></span><span>On site <b>${clock(t.arrived)}</b></span><span>Empty <b>${clock(t.empty)}</b></span></p>
<ol>${rows.join("")}</ol><footer><span>On the bill</span><b>${usd(sum, 2)}</b>${undo}</footer></li>`;
}

export default figure<State, Data>({
  state: { fixed: "" },
  needs: "recon run",
  async run(ask, s) {
    const { summary, items } = (await ask(["recon", "run", "--loads", "loads.json", "--billing", "billing.json"], { "loads.json": loads, "billing.json": bills(s.fixed) })).data;
    return {
      missing: Number(summary.undercharged_usd),
      yard: Number(summary.undercharged_usd_per_yd3),
      over: Number(summary.overcharged_usd),
      ask: Number(summary.to_ask_usd),
      items: items.map((i: any) => ({ kind: i.kind, usd: Number(i.usd), charge: i.charge, ticket: i.ticket_ids[0] })),
    };
  },
  say(s, d) {
    if (!d.items.length) return `<b>Every bill fits its ticket and its contract.</b> The engine went through all of them again and has nothing left to ask.`;
    const rest = [d.over && `${usd(d.over, 2)} was charged too much`, d.ask && `a credit of ${usd(d.ask, 2)} has no reason on file`].filter(Boolean).join(", and ");
    const more = rest && ` ${rest[0]!.toUpperCase()}${rest.slice(1)}.`;
    if (!d.missing) return `<b>Nothing is left off the bills any more.</b>${more}`;
    return `<b>${usd(d.missing, 2)} was left off the bills.</b> That’s ${usd(d.yard, 2)} for every cubic yard the four trucks delivered.${more}`;
  },
  view(s, d) {
    return `<div class="billing">${reads([
      ["Left off the bills", usd(d.missing, 2), `${usd(d.yard, 2)} a yard delivered`, d.missing ? "hold" : "go"],
      ["Charged too much", usd(d.over, 2), undefined, d.over ? "hold" : "go"],
      ["Credits without a reason", usd(d.ask, 2), undefined, d.ask ? "hold" : "go"],
      ["Entries to look at", fmt(d.items.length), undefined, d.items.length ? "hold" : "go"],
    ])}<ol class="slips">${trips.map((t, i) => slip(s, d, t, i + 1)).join("")}</ol>
<p class="fine">Two more loads are still open: one truck hasn’t emptied its drum yet, and one order was called off before its ticket was printed.</p></div>`;
  },
  shot: (s) => ({ args: ["recon", "run", "--loads", "loads.json", "--billing", "billing.json"], files: { "billing.json": bills(s.fixed), "loads.json": loads } }),
});
