"""Write the bead counts into the two READMEs that state them, from br's export, and the numbers of gates and kill
criteria, from the plan's registers (plan §44.11; BD-100). Also write the list of the closed gate beads, which
`xtask check-rec-keep` reads.

    python3 -I planning/tools/beads/counts.py [--check]

With `--check` it writes nothing, prints what is stale and exits 8. `tools/head_green.py` runs that on the commit
it is about to test, because `.beads/` is not sent to the build machines.
"""
import collections
import importlib.util
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
GRAPH = "planning/integrate/beads/README.md"
CLOSED = "planning/integrate/beads/closed_gates.jsonl"
# Where each number stands: the file, the text around the number, and what it counts.
PLACES = [
    ("README.md", r"It has (\d+) beads: \d+ generated from the plan", "all"),
    ("README.md", r"It has \d+ beads: (\d+) generated from the plan", "generated"),
    ("README.md", r"^\| Milestone epics \| (\d+) \|", "milestone"),
    ("README.md", r"^\| Seed beads \| (\d+) \|", "seed"),
    ("README.md", r"^\| Gate beads \| (\d+) \|", "gate"),
    ("README.md", r"^\| Kill beads \| (\d+) \|", "kill"),
    ("README.md", r"^\| Deliverables \| (\d+) \|", "deliverable"),
    ("README.md", r"The graph has (\d+) dependency edges", "edges"),
    ("README.md", r"^The plan defines (\d+) gates,", "GATE"),
    ("README.md", r"and (\d+) kill criteria, each with a fallback", "KILL"),
    (GRAPH, r"\*\*What is in it\*\* \((\d+) generated beads", "generated"),
    (GRAPH, r"^- (\d+) milestone epics", "milestone"),
    (GRAPH, r"^- (\d+) seed beads", "seed"),
    (GRAPH, r"^- (\d+) gate sub-beads", "gate"),
    (GRAPH, r"^- (\d+) kill beads", "kill"),
    (GRAPH, r"^- (\d+) deliverable beads", "deliverable"),
]


def count(rows, generated):
    """What each number should be, from the beads and the ids of those that `load.py` created."""
    out = collections.Counter(all=len(rows), generated=0)
    for row in rows:
        out["edges"] += sum(d["type"] == "blocks" for d in row.get("dependencies") or [])
        if row["id"] in generated:
            out["generated"] += 1
            out.update({"milestone", "seed", "gate", "kill", "deliverable"} & set(row.get("labels") or []))
    return out


def closed_gates(rows):
    """The closed gate beads, one line each."""
    gates = sorted((r["id"], r["title"]) for r in rows if r["status"] == "closed" and r["title"].startswith("GATE-"))
    lines = [json.dumps({"id": i, "title": t, "status": "closed"}, ensure_ascii=False) + "\n" for i, t in gates]
    return "".join(lines)


def registered():
    """How many ids of each kind the plan registers."""
    spec = importlib.util.spec_from_file_location("model", pathlib.Path(__file__).with_name("model.py"))
    model = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(model)
    return collections.Counter(name.split("-")[0] for name in model.registers(model.load()))


def main(argv):
    rows = [json.loads(line) for line in (ROOT / ".beads/issues.jsonl").read_text().splitlines() if line.strip()]
    want = count(rows, set(json.loads((ROOT / "planning/integrate/beads/idmap.json").read_text()).values()))
    want.update(registered())
    stale = 0
    for name, pattern, key in PLACES:
        path = ROOT / name
        text = path.read_text()
        found = list(re.finditer(pattern, text, re.M))
        if len(found) != 1:
            raise SystemExit(f"{name}: {pattern!r} matches {len(found)} times, not once")
        said = found[0]
        if said.group(1) != str(want[key]):
            stale += 1
            print(f"{name}: {key} is {want[key]}, the text said {said.group(1)}")
            if "--check" not in argv:
                path.write_text(text[: said.start(1)] + str(want[key]) + text[said.end(1) :])
    print(f"{len(PLACES)} counts, {stale} stale")
    closed, path = closed_gates(rows), ROOT / CLOSED
    if not path.exists() or path.read_text() != closed:
        stale += 1
        print(f"{CLOSED}: stale; {closed.count(chr(10))} gate beads are closed")
        if "--check" not in argv:
            path.write_text(closed)
    return 8 if stale and "--check" in argv else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
