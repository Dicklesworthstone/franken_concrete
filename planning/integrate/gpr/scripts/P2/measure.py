import pathlib as _pl
_PLAN = _pl.Path(__file__).resolve().parents[4]  # .../planning
import sys
for l in open(sys.argv[1] if len(sys.argv) > 1 else _PLAN / "plan_parts" / "P2.md", encoding="utf-8"):
    l = l.rstrip("\n")
    if len(l) > 118:
        print(len(l), l)
print("done")
