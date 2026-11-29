from collections import Counter
import csv
from fractions import Fraction
import hashlib
from pathlib import Path
import re
import runpy
import subprocess


project = Path.cwd()
siblings = project.parent
run = project / ".mor/run-20261128T204029Z"
toy_dir = run / "repro/P03"


def license_at(revision):
    return subprocess.check_output(
        ["git", "-C", str(siblings / "asupersync"), "show", f"{revision}:LICENSE"]
    )


def without_copyright_line(text):
    lines = text.splitlines(keepends=True)
    return b"".join(lines[:2] + lines[3:])


reference = license_at("a97b22e9")
print("C005 tag equality and sha256", license_at("v0.7.0") == reference,
      hashlib.sha256(reference).hexdigest())
suite = ("frankensim", "franken_mining", "franken_accounting", "frankenscipy",
         "franken_networkx", "frankensqlite", "fastmcp_rust", "frankentui")
for name in suite:
    license_text = (siblings / name / "LICENSE").read_bytes()
    print("license match excluding line 3", name,
          without_copyright_line(license_text) == without_copyright_line(reference))
files = [p for p in siblings.glob("*/LICENSE*") if p.is_file()]
print("current readable LICENSE* file count", len(files), "rider count",
      sum(b"OpenAI/Anthropic Rider" in path.read_bytes() for path in files))

sample = project / ("planning/research/R6_samples/MSHA-MINES/"
                    "msha_mines_primary_sic_cement_20261127.csv")
with sample.open(newline="", encoding="utf-8-sig") as f:
    active = [r for r in csv.DictReader(f) if r["PRIMARY_SIC_CD"] == "324100"
              and r["CURRENT_MINE_STATUS"] == "Active"]
controllers = Counter(r["CURRENT_CONTROLLER_ID"] for r in active)
controller_names = Counter(r["CURRENT_CONTROLLER_NAME"] for r in active)
print("C045 MSHA active IDs", len({r["MINE_ID"] for r in active}),
      "largest 10 controller IDs", sum(n for _, n in controllers.most_common(10)),
      "largest 10 named controllers", sum(n for _, n in controller_names.most_common(10)),
      "facility IDs", sum(r["CURRENT_MINE_TYPE"] == "Facility" for r in active))

planning = project / "planning/research"
r2 = (planning / "R2_mining_subsystems_and_concrete_analogues.md").read_text()
r4 = (planning / "R4_franken_accounting_and_concrete_pack.md").read_text()
block2 = r2.split("### 9.3", 1)[1].split("### 9.4", 1)[0]
block4 = r4.split("### 5.3", 1)[1].split("### 5.4", 1)[0]
ids = [set(re.findall(r"^\| (PX-CON-\d{2}) \|", block, re.M)) for block in (block2, block4)]
print("C099 R2, R4 and exact overlap", len(ids[0]), len(ids[1]), len(ids[0] & ids[1]))

t3 = runpy.run_path(str(toy_dir / "t3_inventory_mark.py"))
for policy, transition_steps in (("P1", 4), ("P2", 1)):
    deltas = []
    for horizon in t3["HORIZONS"]:
        same_period_base_carry = sum(
            t3["CARRY"] * t3["TARGET"] * t3["d"](horizon + step)
            for step in range(1, transition_steps + 1)
        )
        deltas.append(t3["score"](policy, "CONT", horizon)
                      - t3["score"]("P0", "CONT", horizon) + same_period_base_carry)
    print("C090/C102 carry corrected", policy, round(sum(deltas) / len(deltas)))
print("C090/C102 special same-H buyer", "toy netback", t3["DUMP_NETBACK"],
      "base variable replacement cost", t3["VC"])

debt = 197_000_000
expensed_ebitda = 55_500_000
payment = 4_800_000
maximum_leverage = Fraction(7, 2)
expensed = Fraction(debt, expensed_ebitda)
capitalized = Fraction(debt, expensed_ebitda + payment)
print("C092/C104 leverage under nominal book formula", float(expensed), float(capitalized))
assert capitalized < maximum_leverage < expensed
assert Fraction(debt, expensed_ebitda + payment - payment) == expensed
print("C092/C104 contract that deducts the same cash payment has no policy-only flip")
print("C103 a 0.1% floor at $83M does not exclude a larger pure-policy result:",
      200_000 > 83_000_000 / 1_000)

# Abstract cash units only. This checks the attribution logic, not material behavior.
avoided_return_cost = 8
expected_in_place_liability = 12
omitted_liability_delta = avoided_return_cost
attributed_liability_delta = avoided_return_cost - expected_in_place_liability
assert omitted_liability_delta > 0 > attributed_liability_delta
print("C098 conditional cash delta, omitted/attributed/legitimate recovery",
      omitted_liability_delta, attributed_liability_delta, avoided_return_cost - 0)

t5 = runpy.run_path(str(toy_dir / "t5_rival_reaction.py"))
for rival in ("FOLLOW", "NASH", "BR"):
    baseline, path = t5["season"]("BL", rival)
    cost_live, _ = t5["season"]("COST", rival)
    cost_frozen, _ = t5["season"]("COST", rival_path=path)
    print("C093/C105 COST live minus frozen (points)", rival,
          round(100 * (cost_live - cost_frozen) / baseline, 4))
