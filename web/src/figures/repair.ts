/** `dispatch plan`: two jobs that want the same truck and pump, booked in order and then with one exchange. */
import plan from "../../../fixtures/dispatch/plan.json";
import { figure, gantt, key, reads, type Bar } from "./lib";

const min = (us: string) => Number(us) / 60_000_000;
const NAMES: Record<string, string> = { "single-footing": "Footing", "continuous-deck": "Deck" };

export default figure({
  state: { stage: "booked" as "booked" | "repaired" },
  run: (ask) => ask(["dispatch", "plan", "--input", "plan.json"], { "plan.json": plan }).then((r) => r.data),
  say: (s, d) =>
    s.stage === "booked"
      ? `<b>${d.served_yd3} of ${d.oracle.served_yd3} yards.</b> The deck took the early slot, so the footing has nowhere to go.`
      : `<b>${d.repair.served_yd3} of ${d.oracle.served_yd3} yards.</b> The deck moves to its later slot and the footing goes first.`,
  view(s, d) {
    const pours: any[] = s.stage === "booked" ? d.pours : d.repair.pours;
    const trips = pours.flatMap((p) => (p.trips ?? []).map((t: any) => ({ ...t, pour: p.pour })));
    const kind = (pour: string) => (pour === "single-footing" ? "alt" : "work");
    const lane = (truck: string): Bar[] =>
      trips
        .filter((t) => t.truck === truck)
        .flatMap((t) => [
          { from: min(t.batch_us), to: min(t.return_us), kind: `${kind(t.pour)} soft` },
          { from: min(t.discharge_us), to: min(t.finish_us), kind: kind(t.pour), text: `${t.volume_yd3} yd³` },
        ]);
    const pump: Bar[] = trips.map((t) => ({ from: min(t.discharge_us), to: min(t.finish_us), kind: kind(t.pour), text: NAMES[t.pour] }));
    const served = Number(s.stage === "booked" ? d.served_yd3 : d.repair.served_yd3);
    return (
      gantt(
        [
          { label: "Truck 1", bars: lane("T1") },
          { label: "Truck 2", bars: lane("T2") },
          { label: "Truck 3", sub: "busy at the start", bars: [{ from: -4, to: 2, kind: "busy" }, ...lane("T3")] },
          { label: "Pump", bars: pump },
        ],
        -4,
        104,
        [0, 20, 40, 60, 80, 100].map((m) => [m, `${m} min`]),
      ) +
      key([
        ["work", "Deck, two loads"],
        ["alt", "Footing, one load"],
        ["busy", "Already booked"],
      ]) +
      reads([
        ["Booked", `${served}\u00a0yd³`, s.stage === "booked" ? "footing waitlisted" : "both jobs"],
        ["Best possible", `${d.oracle.served_yd3}\u00a0yd³`, `all ${d.oracle.combinations} combinations tried`],
        ["Left on the table", `${Number(d.oracle.served_yd3) - served}\u00a0yd³`, undefined, served < Number(d.oracle.served_yd3) ? "hold" : "go"],
      ])
    );
  },
  shot: () => ({ args: ["dispatch", "plan", "--input", "plan.json"], files: { "plan.json": plan } }),
});
