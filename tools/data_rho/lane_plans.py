#!/usr/bin/env python3
"""GATE-DATA-RHO-01's lane planning record (plan P2 §10.5, §10.7; P5B §33.4; App. D.2; IR-19): per primary lane, the
sources' ArchiveAvailability, the conservative covariance scenarios, n_req, the planning n_eff and horizon, and the
planning label.

Run: python3 -I -S tools/data_rho/lane_plans.py [--check]      (standard library; deterministic; no network)

Inputs: each lane's Day-1 record in archive/forecasts/lanes.json (k = series_per_time_unit, alpha_i, delta_min, the
analysis month and its time units) and the archive audits under archive/forecasts/data_rho/ (the ALFRED manifest for
RL-CON-03; RL-CON-01/02's USGS audit is recorded as pending with its blocker until it is done).

Planning arithmetic, planning only (IR-19; GPR EM-12):
- n_req = ceil(((z_{1-alpha_i} + z_0.8) / delta)^2), delta = delta_min in SD units of the lane's loss differential;
- n_eff per year (App. D.2) = 12 * k / (1 + (k - 1) rho_d) * (1 - phi) / (1 + phi), with one measurand per series
  (m = 1), at the stress scenarios rho_d 0.30 and 0.35, phi 0.30 (P5B OPEN-DATA-RHO; rho_basis Stress, since no
  vintage estimate exists yet);
- the conservative plan is the lower bound (rho_d 0.35); the horizon is the months it needs to reach n_req;
- label: SkillCandidate when the conservative plan reaches n_req by the registered analysis month, else
  DescriptiveOnly{InsufficientEvidence}. It is a planning label; it never changes the Day-1 test.

With --check it recomputes the record and exits 1 if the committed file differs. Non-integers are written as
decimal strings (n_eff at 3 places), so the record stays inside the integer-only JSON subset xtask reads.
"""

import hashlib
import json
import math
import pathlib
import sys
from fractions import Fraction
from statistics import NormalDist

ROOT = pathlib.Path(__file__).resolve().parents[2]
LANES = ROOT / "archive" / "forecasts" / "lanes.json"
ALFRED = ROOT / "archive" / "forecasts" / "data_rho" / "alfred_rl-con-03.json"
RECORD = ROOT / "archive" / "forecasts" / "data_rho" / "lane_plans.json"
PRIMARY = ("RL-CON-01", "RL-CON-02", "RL-CON-03")
RHO_D = ("0.3", "0.35")                        # stress scenarios, written as recorded
PHI = "0.3"
POWER = 0.8
USGS_PENDING = {
    "kind": "Pending",
    "blocker": "the USGS NMIC cement page (the Mineral Industry Surveys issue archive) returned HTTP 504 and then "
               "'Site under maintenance' on 2026-12-03; the audit runs when it is back",
}


def day1(lane):
    rec = lane["day1"]["record"]
    return rec.get("registration", rec)


def n_eff_per_year(k, rho, phi):
    return 12.0 * k / (1.0 + (k - 1) * float(rho)) * (1.0 - float(phi)) / (1.0 + float(phi))


def sources(lane_id):
    if lane_id != "RL-CON-03":
        return [{"source": "USGS Mineral Industry Surveys, cement (monthly)", "archive": USGS_PENDING}]
    manifest_bytes = ALFRED.read_bytes()
    manifest = json.loads(manifest_bytes)
    digest = hashlib.sha256(manifest_bytes).hexdigest()
    out = []
    for row in manifest["series"]:
        d = row["derived"]
        out.append({
            "source": f"BLS PPI {row['series']} first prints in ALFRED (FRED API)",
            "archive": {
                "kind": "Partial" if d["gaps"] else "AuthenticVintages",
                "coverage": d["coverage"],
                "gaps": [g["month"] for g in d["gaps"]],
                "audited_at": manifest["captured_at"],
                "evidence": {"path": str(ALFRED.relative_to(ROOT)), "sha256": digest},
            },
        })
    return out


def build():
    lanes = {lane["lane"]: lane for lane in json.loads(LANES.read_text())["lanes"]}
    rows = []
    for lane_id in PRIMARY:
        r = day1(lanes[lane_id])
        alpha = Fraction(r["alpha_i"])
        delta = float(Fraction(r["delta_min"]))
        k = int(r["series_per_time_unit"])
        months = int(r["time_units_at_analysis"])
        analysis = r["test_family"]["FixedSingleLook"]["analysis_month"]
        z = NormalDist().inv_cdf(1.0 - float(alpha)) + NormalDist().inv_cdf(POWER)
        n_req = math.ceil((z / delta) ** 2)
        per_year = {rho: n_eff_per_year(k, float(rho), float(PHI)) for rho in RHO_D}
        lower = min(per_year.values())
        upper = max(per_year.values())
        reached = lower * months / 12.0 >= n_req
        rows.append({
            "lane": lane_id,
            "sources": sources(lane_id),
            "rho_basis": "Stress",
            "scenarios": {"rho_d": list(RHO_D), "phi": PHI},
            "k": k,
            "alpha_i": r["alpha_i"],
            "delta_min": r["delta_min"],
            "power": str(POWER),
            "n_req": n_req,
            "n_eff_per_year": {"lower": f"{lower:.3f}", "upper": f"{upper:.3f}"},
            "n_eff_at_analysis": {"months": months, "lower": f"{lower * months / 12.0:.3f}",
                                  "upper": f"{upper * months / 12.0:.3f}"},
            "horizon_months_at_lower": math.ceil(n_req / (lower / 12.0)),
            "analysis_month": analysis,
            "label": "SkillCandidate" if reached else "DescriptiveOnly{InsufficientEvidence}",
            "label_basis": f"the conservative plan (rho_d {RHO_D[-1]}) reaches n_req {n_req} by month {analysis}: "
                           f"{str(reached).lower()}",
        })
    return {
        "schema": "DATA-RHO-PLAN-1",
        "gate": "GATE-DATA-RHO-01",
        "note": "Planning quantities only (IR-19): none of them can change a lane's Day-1 test, critical value, "
                "alpha_i, delta_min or analysis month (GATE-FCST-01).",
        "lanes": rows,
    }


def main():
    text = json.dumps(build(), indent=1) + "\n"
    if "--check" in sys.argv[1:]:
        same = RECORD.is_file() and RECORD.read_text() == text
        print("record matches" if same else "record differs from its recomputation")
        return 0 if same else 1
    RECORD.write_text(text)
    for row in json.loads(text)["lanes"]:
        kinds = sorted({s["archive"]["kind"] for s in row["sources"]})
        print(f"{row['lane']}: k {row['k']}, n_req {row['n_req']}, n_eff at month {row['analysis_month']} "
              f"{row['n_eff_at_analysis']['lower']}-{row['n_eff_at_analysis']['upper']}, horizon "
              f"{row['horizon_months_at_lower']} months, {row['label']}; archive {kinds}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
