#!/usr/bin/env python3
"""Run every `fconc` command that README.md shows and compare the results its text states (plan §44.11; BD-100).

    python3 -I tools/readme_examples.py [--build] [--out DIR] [--list]

Each command runs as written, on the built binaries, and must exit 0 or as `EXITS` says. Then every number in the
section's text must stand in what its commands printed or in an input file they name, to the decimals the text gives. A
number that comes from elsewhere is named in `ELSEWHERE` with its source; an entry that is no longer needed is an error.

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
from fractions import Fraction

ROOT = pathlib.Path(__file__).resolve().parents[1]
CLI = re.compile(r"^(?:\./target/debug/fconc|cargo run --locked -p fconc-cli --|fconc)(?= )")
EXAMPLE = re.compile(r"^cargo run --locked -p fconc-(?:core|ledger) --example (\w+)(?: --)?")
INPUT = re.compile(r"\bfixtures/[\w./-]+\.json")
# The commands that must not exit 0, by a part of their text that no other command has.
EXITS = {
    "--target-psi 4897.99": 3,
    "fconc doctor": 4,
    "mirror verify --repo .": 4,
}
# Numbers in a section's text that none of its commands prints: {section: {number: where it is from}}.
ELSEWHERE = {
    "See where each power plant's fly ash went": {
        "31.2 million": "archive/twin/ash.json: `total` of the two rows of `national`, added",
        "10.9 million": "the same two rows: `sold`",
        "11.5 million": "the same two rows: `landfill`",
        "86,100": "archive/twin/ash.json: what Montour sold",
    },
    "Look up the weather a plant really had": {
        "100": "archive/twin/plants.json: its rows",
        "170": "NOAA's file of one station: a reading that test_weather_table.py plants too",
        "1.1": "tools/twin/weather_daily.py: 2 degrees Fahrenheit",
        "19,827": "tools/twin/weather_daily.py: the days it compared",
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
            setting = []  # a block's `name=value` lines hold for the commands after them
            for line in re.sub(r"\\\n\s*", " ", part).splitlines():
                if re.match(r"\w+=\S*$", line):
                    setting.append(line)
                elif CLI.match(line) or EXAMPLE.match(line):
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
    pairs = re.findall(r'"numerator":\s*"(-?\d+)",\s*"denominator":\s*"(\d+)"', text)
    pairs += [(n, d) for d, n in re.findall(r'"denominator":\s*"(\d+)",\s*"numerator":\s*"(-?\d+)"', text)]
    pairs += re.findall(r"(?<![\w./])-?(\d+)/(\d+)(?![\w/])", text)
    return out | {abs(Fraction(int(n), int(d))) for n, d in set(pairs) if int(d)}


def shown(value, decimals, values):
    """Whether a stated number stands among `values`, itself or as the rounding of a longer one."""
    slack = 0 if decimals is None else Fraction(10) ** -decimals / 2
    return value in values or (slack and any(abs(v - value) <= slack for v in values))


def main():
    a = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    a.add_argument("--build", action="store_true", help="build the CLI and the two crates' examples first")
    a.add_argument("--out", type=pathlib.Path, help="keep each command's output here")
    a.add_argument("--list", action="store_true", help="print the commands and stop")
    args = a.parse_args()
    found = sections((ROOT / "README.md").read_text())
    if args.list:
        for heading, commands, _ in found:
            print(heading, *(f"  {c}" for c in commands), sep="\n")
        return 0
    if args.build:
        what = ["-p", "fconc-cli", "-p", "fconc-core", "-p", "fconc-ledger", "--bins", "--examples"]
        subprocess.run(["cargo", "build", "--locked", "-j", "1", *what], cwd=ROOT, check=True)
    built = pathlib.Path(os.environ.get("CARGO_TARGET_DIR") or ROOT / "target").resolve() / "debug"
    env = {**os.environ, "PATH": f"{built}:{built / 'examples'}:{os.environ['PATH']}"}
    if args.out:
        args.out.mkdir(parents=True, exist_ok=True)
    ran, checked, noticed, wrong, unused = 0, 0, 0, [], {(s, n) for s, numbers in ELSEWHERE.items() for n in numbers}
    with tempfile.TemporaryDirectory(prefix="fconc-readme-") as home:
        # The commands name files from the repository root, and some write beside them; keep those out of the checkout.
        for entry in ROOT.iterdir():
            (pathlib.Path(home) / entry.name).symlink_to(entry)
        for heading, commands, prose in found:
            texts = []
            for command in commands:
                *setting, line = command.split("; ")
                line = EXAMPLE.sub(r"\1", CLI.sub("fconc", line))
                p = subprocess.run(["bash", "-c", "\n".join([*setting, line])], cwd=home, env=env, capture_output=True,
                                   text=True, check=False)
                ran += 1
                if args.out:
                    (args.out / f"{ran:03}.txt").write_text(f"$ {line}\nexit {p.returncode}\n{p.stdout}{p.stderr}")
                want = next((code for part, code in EXITS.items() if part in line), 0)
                if p.returncode != want:
                    wrong.append(f"{heading}: `{line}` exited {p.returncode}, not {want}: {(p.stdout + p.stderr)[-300:]}")
                texts += [line, p.stdout, *((ROOT / name).read_text() for name in INPUT.findall(line))]
            values = set().union(*map(held, texts))
            for number, (value, decimals) in stated(prose).items():
                if shown(value, decimals, values):
                    checked += 1
                    one = Fraction(1, value.denominator) if decimals is None else Fraction(10) ** -decimals
                    noticed += not shown(value + one, decimals, values)
                elif (heading, number) in unused:
                    unused.discard((heading, number))
                else:
                    wrong.append(f"{heading}: no command shows {number}")
    wrong += [f"{heading}: ELSEWHERE need not name {number}" for heading, number in sorted(unused)]
    print("\n".join(wrong))
    print(f"{ran} commands in {len(found)} sections, {checked} numbers found, {len(wrong)} wrong")
    print(f"{noticed} of the {checked} would be noticed one unit higher")
    return 8 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
