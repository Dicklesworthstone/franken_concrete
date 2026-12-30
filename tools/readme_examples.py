#!/usr/bin/env python3
"""Run every `fconc` and `fconc-verify` command that README.md shows and compare the results its text states (plan §44.11; BD-100).

    python3 -I tools/readme_examples.py [--build] [--out DIR] [--list]

Each command runs as written, on the built binaries, and must exit 0 or as `EXITS` says. Then every number in the
section's text must stand in what its commands printed or in an input file they name, to the decimals the text gives, or
be a code that the registry lets one of its commands refuse with. A number that comes from elsewhere is named in
`ELSEWHERE` with its source; an entry that is no longer needed is an error.

It does not check whole numbers below 100 or years, nor whether a right number stands beside the right words. The last
line says how many of the checked numbers it would have noticed if the text gave each one unit more in its last place.
"""
import argparse
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import tomllib
from fractions import Fraction

ROOT = pathlib.Path(__file__).resolve().parents[1]
CLI = re.compile(r"^(?:\./target/debug/fconc|cargo run --locked -p fconc-cli --|fconc)(?= )")
VERIFY = re.compile(r"^cargo run --locked -p fconc-verify --(?= )")
EXAMPLE = re.compile(r"^cargo run --locked -p fconc-(?:core|ledger) --example (\w+)(?: --)?")
INPUT = re.compile(r"\bfixtures/[\w./-]+\.json")
# The commands that must not exit 0, by a part of their text that no other command has.
EXITS = {
    "--target-psi 4897.99": 3,
    "fconc doctor": 4,
    "--plant 2300284 --for decide --as-of 2026-12-01": 3,
    "--taken-for reported-co2e": 3,
    "mirror verify --repo .": 4,
}
# Numbers in a section's text that none of its commands prints: {section: {number: where it is from}}.
ELSEWHERE = {
    "Read an answer": {
        "4898": "what `fconc quality fcr` answers in the section 'Run the quality calculators'",
    },
    "Give a long command its time": {
        "300": "`default_timeout_s` of the three commands in registries/verbs.toml",
    },
    "Let thinking take time": {
        "25,536": "the section 'Dispatch a simulated ready-mix day', whose commands print it",
        "39,252": "the same section",
        "45,203": "the same section",
    },
    "Find how many trucks are worth having": {
        "4,937": "https://www.materialmotion.ai/resources/the-other-half-of-the-record, a vendor's"
                 " page, which names NRMCA's fleet benchmarking for 2025",
        "4,403": "the same page",
        "18,000": "`checks.quarters_of_the_days.Minnesota.four_more_lose`: their standard deviation, halved",
    },
    "See where each power plant's fly ash went": {
        "31.2 million": "archive/twin/ash.json: `total` of the two rows of `national`, added",
        "10.9 million": "the same two rows: `sold`",
        "11.5 million": "the same two rows: `landfill`",
        "86,100": "archive/twin/ash.json: what Montour sold",
    },
    "Read an early break": {
        "209": "the committee of the American Concrete Institute that the curve is named after",
    },
    "See where cement comes ashore": {
        "136": "tools/twin/test_docks_table.py: the docks of which the Corps tells what their silos hold",
        "250": "tools/twin/test_docks_table.py: the short tons an hour at which it parts the docks",
    },
    "See whether the stock lasts from today on": {
        "946": "tools/twin/test_kiln_stock.py: the second file without its row of bought clinker",
        "224": "tools/twin/test_kiln_stock.py: the second file with the stops of the kiln at Glens Falls",
    },
    "Look up the weather a plant really had": {
        "170": "NOAA's file of one station: a reading that test_weather_table.py plants too",
        "1.1": "tools/twin/weather_daily.py: 2 degrees Fahrenheit",
        "19,827": "tools/twin/weather_daily.py: the days it compared",
    },
    "Dispatch a simulated ready-mix day": {
        "185": "`price_yd3` in `rules`, in cents",
        "112": "`material_yd3` in `rules`, in cents",
        "110.02": "`fconc twin cost`: `concrete.price_usd_per_yard`",
        "57.29": "`fconc twin cost`: the first of `concrete.costs`",
        "9,170": "`lines` of both comparisons over 200 days, sales times 110.02 / 185, materials times 57.29 / 112",
        "21,923": "the same sum",
        "27,292": "the same sum",
        "110": "the `materials` line of 200 days: 940 cubic yards a day, in trucks of 8.5",
    },
    "Dispatch on a real map": {
        "1.3": "crates/fconc-world/CONTRACT.md: the row `Drives`",
    },
    "Choose when the kiln has its overhaul": {
        "124": "USGS, Minerals Yearbook 2019, cement, table 5: kilns without Puerto Rico's",
    },
    "Let sites be late": {
        "176": "planning/research/R8_ready_mix_operations_sources.md, section 10: the small pours",
        "118": "the same section: the larger pours",
        "127": "the same section's table",
        "135": "python3 -I crates/fconc-world/reference/day.py us late match 1 60",
        "116": "the same command",
        "130": "the same command",
    },
    "Give the day US-sized orders": {
        "13,717": "the section `Dispatch a simulated ready-mix day`",
    },
    "List the real US cement plants": {
        "10.4": "the second command's `nearest`: 10426 metres",
        "806,015.6": "archive/twin/plants.json: Newberry's `co2_2023_t`",
        "0.715": "archive/twin/plants.json: Florida's `co2_per_clinker` in `districts`",
        "2.1": "the same row's `gj_per_t_if`: 2.13 on bituminous coal",
        "4,888": "archive/twin/plants.json: the hours of Mitchell's stack",
        "123": "archive/twin/plants.json: `stacks_2023` of `plants` (118) and of `kilns_closed` (5)",
        "119": "those of the 123 with more than 0 `hours`",
        "97,942": "archive/twin/plants.json: NOX in `emissions_2023`, added over the plants whose `kiln` is observed",
        "2,962": "the same for mercury, 7439976",
    },
    "See what it costs to bring cement somewhere": {
        "268": "archive/twin/route.json: the rows of `terminals`",
        "3,108": "the same file: the rows of `counties`",
    },
    "List the real US cement terminals": {
        "200": "archive/twin/terminals.json: the positions of the three, 97, 101 and 196 metres apart",
    },
    "Audit every supplied load limit": {
        "58,600": "crates/fconc-core/tests/load_limits.rs: the load on four axles",
        "69,950": "crates/fconc-core/tests/load_limits.rs: the load on five axles",
    },
    "Replay load-water adjustments and physical observations": {
        "1,024": "crates/fconc-cli/src/app/adjustment/input.rs: the longest event id",
    },
    "Keep load qualification through rolling revisions": {
        "8,192": "crates/fconc-cli/src/app/dispatch_plan/replan/qualified.rs: MAX_CANDIDATES",
        "32,768": "the same file: MAX_CONSTRAINTS",
        "131,072": "the same file: MAX_EVIDENCE_ITEMS",
    },
    "Audit driver hours from complete supplied histories": {
        "60/7": "49 CFR 395.3(b)(1): 60 hours on duty in 7 days",
        "70/8": "49 CFR 395.3(b)(2): 70 hours on duty in 8 days",
    },
    "Replay complete supplied scenarios": {
        "4096": "crates/fconc-cli/src/app/scenario.rs: MAX_ITEMS",
    },
    "Persist conserved inventory": {
        "4096": "crates/fconc-ledger/src/conservation/persistence.rs: MAX_ITEMS",
    },
    "Inspect the public forecast lanes": {
        "808": "archive/forecasts/lanes.json on that day: its `registrations`, added",
        "1.2": "tools/week1/test_bids_preledger.py: what the forecast gains on 1,077 past months",
    },
    "Forecast cement from its weather": {
        **dict.fromkeys(("5.5", "10.9"), "archive/forecasts/rl-con-02-wx.jsonl: the total for 2026-11, as a "
                        "change in percent; tools/data_rho/test_wx_replay.py compares it"),
        **dict.fromkeys(("202", "210", "187", "176"), "archive/forecasts/data_rho/wx_replay.json; the same test"),
        "360": "the sealed records in archive/forecasts/day1-wx.jsonl: `alpha` is 1/360",
    },
    "Functional library slices": {
        "1,000,000": "10,000 quanta in a cent and 100 cents in a dollar",
        "10,000": "a yen is its own minor unit",
    },
}


def sections(text):
    """[(heading, [command], prose)] for each section that shows a command."""
    out, heading, commands, prose = [], "", [], []

    def close():
        if commands:
            out.append((heading, list(commands), "\n".join(prose)))
        commands.clear()
        prose.clear()

    for i, part in enumerate(re.split(r"^```(?:\w*)\n(.*?)^```$", text, flags=re.S | re.M)):
        if i % 2:
            setting = []  # a block's `name=value` and `mkdir -p name` lines come before each command after them
            for line in re.sub(r"\\\n\s*", " ", part).splitlines():
                if re.match(r"(\w+=\S*|mkdir -p [\w-]+)$", line):
                    setting.append(line)
                elif CLI.match(line) or VERIFY.match(line) or EXAMPLE.match(line):
                    commands.append("; ".join([*setting, line]))
            continue
        for chunk in re.split(r"^(?=#{2,} )", part, flags=re.M):
            if chunk.startswith("##"):
                close()
                heading, _, chunk = chunk.partition("\n")
                heading = heading.lstrip("# ")
            prose.append(chunk)
            for inline in re.findall(r"`(fconc [^`]+)`", chunk):
                if " --input " in inline:
                    commands.append(" ".join(inline.split()))
    close()
    return out


def stated(prose):
    """The numbers the text gives as results: {as written: (value, decimals)}."""
    prose = re.sub(r"\]\([^)]*\)", "]", prose)  # link targets
    out = {}
    for m in re.finditer(r"(?<![\w.,/#-])(\d+)/(\d+)(?![\w/])", prose):
        out[m.group()] = (Fraction(int(m[1]), int(m[2])), None)
    for m in re.finditer(r"(?<![\w.,/#-])(\d{1,3}(?:,\d{3})+|\d+)(\.\d+)?(?![\w/-]|\.\d|,\d)(\s+million\b)?", prose):
        whole, part, power = m[1].replace(",", ""), m[2] or "", 6 if m[3] else 0
        year = not part and "," not in m[1] and re.fullmatch(r"(19|20)\d\d", whole)
        if part or power or (int(whole) >= 100 and not year):
            # The place of the last digit: 1 for 2.5, -5 for 2.5 million.
            out[" ".join(m.group().split())] = (Fraction(whole + part) * 10**power, max(0, len(part) - 1) - power)
    return out


def held(text):
    """Every number in an output or an input file, with `{numerator, denominator}` pairs as their quotient."""
    out = {abs(Fraction(n)) for n in set(re.findall(r"(?<![\w.])-?\d+(?:\.\d+)?(?![\w.]|\.\d)", text))}
    if '"unit":"thousand short tons"' in text:
        out |= {1000 * n for n in out}
    if "half cubic yards, cents" in text:  # the gym's averages, which have decimals
        out |= {n / 100 for n in out if n.denominator > 1}
    out |= {abs(Fraction(int(n), 10**9)) for n in re.findall(r'_ug":\s*"(-?\d+)"', text)}  # kilograms
    pairs = re.findall(r'"numerator":\s*"(-?\d+)",\s*"denominator":\s*"(\d+)"', text)
    pairs += [(n, d) for d, n in re.findall(r'"denominator":\s*"(\d+)",\s*"numerator":\s*"(-?\d+)"', text)]
    pairs += re.findall(r"(?<![\w./])-?(\d+)/(\d+)(?![\w/])", text)
    return out | {abs(Fraction(int(n), int(d))) for n, d in set(pairs) if int(d)}


def misplaced(text):
    """What is wrong with the index at the top: it links every later section once, in their order."""
    text = re.sub(r"^```.*?^```$", "", text, flags=re.S | re.M)
    _, _, rest = text.partition("## Find what you need\n")
    index, *later = re.split(r"^(?=## )", rest, flags=re.M)
    links = re.findall(r"\]\(#([^)]*)\)", index)
    names = [part.partition("\n")[0][3:] for part in later]
    anchors = [re.sub(r"[^\w\- ]", "", name.lower()).replace(" ", "-") for name in names]
    wrong = [f"the index at the top does not lead to: {name}" for name, at in zip(names, anchors) if at not in links]
    wrong += [f"the index at the top leads nowhere with #{link}" for link in links if link not in anchors]
    if not wrong and links != anchors:
        wrong = ["the index at the top and the sections have another order"]
    return wrong if later else ["there is no index at the top (`## Find what you need`)"]


def refusals(line, verbs):
    """The codes that the registry lets the command's verb refuse with."""
    words = line.split()[1:]
    return {Fraction(code) for name, codes in verbs.items() if words[:len(name.split())] == name.split() for code in codes}


def shown(value, decimals, values):
    """Whether a stated number stands among `values`, itself or as the rounding of a longer one."""
    slack = 0 if decimals is None else Fraction(10) ** -decimals / 2
    return value in values or (slack and any(abs(v - value) <= slack for v in values))


def main():
    a = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    a.add_argument("--build", action="store_true", help="build the two programs and the examples first")
    a.add_argument("--out", type=pathlib.Path, help="keep each command's output here")
    a.add_argument("--list", action="store_true", help="print the commands and stop")
    args = a.parse_args()
    readme = (ROOT / "README.md").read_text()
    found = sections(readme)
    if args.list:
        for heading, commands, _ in found:
            print(heading, *(f"  {c}" for c in commands), sep="\n")
        return 0
    if args.build:
        what = ["-p", "fconc-cli", "-p", "fconc-core", "-p", "fconc-ledger", "-p", "fconc-verify", "--bins", "--examples"]
        subprocess.run(["cargo", "build", "--locked", "-j", "1", *what], cwd=ROOT, check=True)
    built = pathlib.Path(os.environ.get("CARGO_TARGET_DIR") or ROOT / "target").resolve() / "debug"
    registry = tomllib.loads((ROOT / "registries/verbs.toml").read_text())["verb"]
    verbs = {verb["name"]: verb["refusals"] for verb in registry}
    env = {**os.environ, "PATH": f"{built}:{built / 'examples'}:{os.environ['PATH']}"}
    if args.out:
        args.out.mkdir(parents=True, exist_ok=True)
    ran, checked, noticed, wrong, unused = 0, 0, 0, [], {(s, n) for s, numbers in ELSEWHERE.items() for n in numbers}
    with tempfile.TemporaryDirectory(prefix="fconc-readme-") as home:
        # The commands name files from the repository root, and some write beside them; keep those out of the checkout.
        # What the commands make is left out: somebody may have run them in the checkout.
        made = {name for _, commands, _ in found for command in commands
                for name in re.findall(r"(?: \./|mkdir -p )([\w-]+)(?=[ ;]|$)", command)}
        for entry in ROOT.iterdir():
            if entry.name not in made:
                (pathlib.Path(home) / entry.name).symlink_to(entry)
        for heading, commands, prose in found:
            texts, codes = [], set()
            for command in commands:
                *setting, line = command.split("; ")
                line = EXAMPLE.sub(r"\1", VERIFY.sub("fconc-verify", CLI.sub("fconc", line)))
                p = subprocess.run(["bash", "-c", "\n".join([*setting, line])], cwd=home, env=env, capture_output=True,
                                   text=True, check=False)
                ran += 1
                if args.out:
                    (args.out / f"{ran:03}.txt").write_text(f"$ {line}\nexit {p.returncode}\n{p.stdout}{p.stderr}")
                want = next((code for part, code in EXITS.items() if part in line), 0)
                if p.returncode != want:
                    wrong.append(f"{heading}: `{line}` exited {p.returncode}, not {want}: {(p.stdout + p.stderr)[-300:]}")
                codes |= refusals(line, verbs)
                texts += [line, p.stdout, *((ROOT / name).read_text() for name in INPUT.findall(line))]
            values = codes.union(*map(held, texts))
            for number, (value, decimals) in stated(prose).items():
                if shown(value, decimals, values):
                    checked += 1
                    one = Fraction(1, value.denominator) if decimals is None else Fraction(10) ** -decimals
                    noticed += not shown(value + one, decimals, values)
                elif (heading, number) in unused:
                    unused.discard((heading, number))
                else:
                    wrong.append(f"{heading}: no command shows {number}")
    wrong += misplaced(readme)
    wrong += [f"{heading}: ELSEWHERE need not name {number}" for heading, number in sorted(unused)]
    print("\n".join(wrong))
    print(f"{ran} commands in {len(found)} sections, {checked} numbers found, {len(wrong)} wrong")
    print(f"{noticed} of the {checked} would be noticed one unit higher")
    return 8 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
