/**
 * An invented Saturday: the loads of `fixtures/tickets/morning.json` and the bills that went out for them, seven entries of
 * which do not fit the ticket or the contract. Each can be put right here, and the engine then judges the whole pile again.
 */
import book from "../../../fixtures/tickets/morning.json";
import sent from "../../../fixtures/recon/morning.json";

export interface Line {
  ticket_id: string;
  charge: string;
  quantity: string;
  usd_each: string;
  usd: string;
}
export interface Credit {
  credit_id: string;
  ticket_id: string;
  charge: string;
  usd: string;
  cause: string | null;
}
export type Bills = Omit<typeof sent, "invoices" | "credits"> & { invoices: { invoice_id: string; lines: Line[] }[]; credits: Credit[] };
export const loads = book;

const ticket = (tail: string) => `ticket:0000000000000001${tail.padStart(16, "0")}`;
/** Hours and minutes of an event on the site's clock. */
const [zero] = sent.clock;
const minute = (at: string) => Number((BigInt(at) - BigInt(zero!.at_us)) / 60_000_000n);
const shown = (m: number) => `${Math.floor(m / 60) % 12 || 12}:${String(m % 60).padStart(2, "0")}`;

export interface Trip {
  ticket: string;
  contract: string;
  yards: number;
  /** Minutes since midnight. */
  printed: number;
  arrived: number;
  empty: number;
}
/** What the tickets say of the four loads that were delivered, by the time their tickets were printed. */
export const trips: Trip[] = book.loads
  .flatMap((load) => {
    const events = load.events as any[];
    const last = events.findLastIndex((e) => e.event === "Ticketed");
    const after = events.slice(last);
    const [arrived, done] = ["Arrived", "Discharged"].map((name) => after.find((e) => e.event === name));
    if (last < 0 || !done) return [];
    const order = events.findLast((e, i) => i < last && e.event === "Ordered").order_id;
    return {
      ticket: events[last].ticket_id,
      contract: sent.contracts.find((c) => c.orders.includes(order))!.contract_id,
      yards: Number(done.quantity.thousandths) / 1000,
      printed: minute(events[last].at_us),
      arrived: minute(arrived.at_us),
      empty: minute(done.at_us),
    };
  })
  .sort((a, b) => a.printed - b.printed);
const trip = (tail: string) => trips.find((t) => t.ticket === ticket(tail))!;
export const clock = shown;

interface Fix {
  id: string;
  ticket: string;
  charge: string | null;
  /** What the ticket and the contract say. */
  why: string;
  put(b: Bills): void;
}
const line = (b: Bills, id: string, charge: string) => b.invoices.flatMap((i) => i.lines).find((l) => l.ticket_id === id && l.charge === charge)!;
/** One more line on the invoice that has the ticket already. */
const add = (b: Bills, id: string, charge: string, quantity: string, usd_each: string, usd: string) =>
  b.invoices.find((i) => i.lines.some((l) => l.ticket_id === id))!.lines.push({ ticket_id: id, charge, quantity, usd_each, usd });
const [first, second, third, fourth] = [ticket("1b"), ticket("1e"), ticket("22"), ticket("28")];

export const FIXES: Fix[] = [
  {
    id: "saturday",
    ticket: first,
    charge: "after_hours",
    why: `On site at ${shown(trip("1b").arrived)} on a Saturday, $50.00 a load`,
    put: (b) => add(b, first, "after_hours", "1", "50.00", "50.00"),
  },
  { id: "credit", ticket: first, charge: "haul", why: "Given back, and no reason on file", put: (b) => (b.credits = b.credits.filter((c) => c.credit_id !== "K-3")) },
  {
    id: "price",
    ticket: second,
    charge: "concrete",
    why: "9 yd³ at the price of May. Since June 1 a yard costs $121.00",
    put: (b) => Object.assign(line(b, second, "concrete"), { usd_each: "121.00", usd: "1089.00" }),
  },
  {
    id: "yards",
    ticket: third,
    charge: "concrete",
    why: `Billed for 8 yd³, and ${trip("22").yards} went into the forms`,
    put: (b) => Object.assign(line(b, third, "concrete"), { quantity: "7.5", usd: "907.50" }),
  },
  { id: "back", ticket: third, charge: "returned", why: "Half a yard came back, $60.00 a yard", put: (b) => add(b, third, "returned", "0.5", "60.00", "30.00") },
  {
    id: "waiting",
    ticket: third,
    charge: "waiting",
    why: `${trip("22").empty - trip("22").arrived} minutes on site, 30 of them free, then $2.00 each`,
    put: (b) => add(b, third, "waiting", "3", "2.00", "6.00"),
  },
  {
    id: "whole",
    ticket: fourth,
    charge: null,
    why: `${trip("28").yards} yd³ poured by ${shown(trip("28").empty)}, and no invoice names the ticket`,
    put: (b) =>
      b.invoices.push({
        invoice_id: "I-3",
        lines: [
          { ticket_id: fourth, charge: "concrete", quantity: "6", usd_each: "121.00", usd: "726.00" },
          { ticket_id: fourth, charge: "haul", quantity: "1", usd_each: "25.00", usd: "25.00" },
          { ticket_id: fourth, charge: "after_hours", quantity: "1", usd_each: "50.00", usd: "50.00" },
        ],
      }),
  },
];
export const ALL = FIXES.map((f) => f.id).join(" ");

/** The bills with some of the entries put right. */
export function bills(fixed: string): Bills {
  const b = structuredClone(sent) as Bills;
  for (const f of FIXES) if (fixed.split(" ").includes(f.id)) f.put(b);
  return b;
}
/** The same choice with one entry more or less, always in the same order. */
export const flip = (fixed: string, id: string) => FIXES.filter((f) => fixed.split(" ").includes(f.id) !== (f.id === id)).map((f) => f.id).join(" ");
