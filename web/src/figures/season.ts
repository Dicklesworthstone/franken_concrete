/** `quality season`: seven strength tests, one lab report that comes in late, and what is known on each day. */
import base from "../../../fixtures/quality/season_report_runout.json";
import { esc, figure, gantt, key, reads, type Bar, type Row } from "./lib";

interface State {
  day: number;
}
const DAY = 86_400_000_000;
const input = ({ day }: State) => ({
  ...base,
  as_of_us: String(day * DAY),
  reports: (base as any).reports.filter((r: any) => r.specimens.every((x: any) => Number(x.reported_at_us) <= day * DAY)),
});
const n = (test: string) => Number(test.replace("test-", ""));
const span = (tests: string[]) => `tests ${n(tests[0]!)} to ${n(tests.at(-1)!)}`;

export default figure<State, any>({
  state: { day: 14 },
  run: (ask, s) => ask(["quality", "season", "--input", "season.json"], { "season.json": input(s) }).then((r) => r.data),
  show: { day: (v) => `day ${v}` },
  say(_, d) {
    const late = d.tests.find((t: any) => t.report_status === "Overdue");
    if (d.cases.length === 0) return "<b>No case yet.</b> Three results in a row are needed before the running average can fail.";
    if (d.cases.length > 1) return `<b>Two open cases.</b> Test 4 ${late ? "is overdue" : "isn’t back"}, so nobody can say whether they are one problem.`;
    const c = d.cases[0];
    return c.tests.length > 3 ? "<b>One case, all seven tests.</b> The late report joined the two runs, and the engine merged them." : `<b>One open case,</b> ${span(c.tests)}: their average is below 4,000 psi.`;
  },
  view(s, d) {
    const rows: Row[] = d.tests.map((t: any) => {
      const cast = Number(t.sampled_at_us) / DAY;
      const at = t.available_at_us ? Number(t.available_at_us) / DAY : null;
      const due = cast + 7;
      const bars: Bar[] = [{ from: cast, to: Math.min(due, s.day), kind: "road", title: "curing" }];
      if (at) bars.push({ from: at, to: at + 0.9, kind: t.reported_beyond_lag ? "wait mark" : "work mark", text: "3,950" });
      else if (s.day > due) bars.push({ from: due, to: s.day, kind: t.report_status === "Overdue" ? "held" : "wait" });
      bars.push({ from: s.day - 0.05, to: s.day + 0.05, kind: "now" });
      return { label: `Test ${n(t.test)}`, bars, note: undefined, tone: t.report_status === "Overdue" ? "hold" : undefined };
    });
    const cases = d.cases.length
      ? d.cases.map((c: any) => `<li><b>${esc(span(c.tests)[0]!.toUpperCase() + span(c.tests).slice(1))}</b><span>opened day ${Number(c.opened_at_us) / DAY}, still open</span><span>owes: a correction to the process</span></li>`).join("")
      : "<li class=\"none\">No open cases</li>";
    return `${gantt(rows, 0, 20, [0, 4, 8, 12, 16].map((v) => [v, v ? `day ${v}` : "start"]))}${key([
      ["road", "Cylinders curing"],
      ["work", "Report back, psi"],
      ["wait", "Waiting on the lab"],
      ["held", "Overdue"],
      ["now", "Today"],
    ])}<ul class="cases">${cases}</ul>${reads([
      ["Reports back", `${d.tests.filter((t: any) => t.available_at_us).length} of 7`],
      ["Season", ({ InSeason: "Casting", ReportRunOut: "Reports owed", ReportsComplete: "Complete" } as Record<string, string>)[d.status] ?? d.status],
    ])}`;
  },
  shot: (s) => ({ args: ["quality", "season", "--input", "season.json"], files: { "season.json": input(s) } }),
});
