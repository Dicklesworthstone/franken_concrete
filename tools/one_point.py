#!/usr/bin/env python3
"""Do the tests notice when one thing in the code is wrong? (plan §44.12, GATE-M0-VERIFY-01)

    python3 -I tools/one_point.py list ledger                   every change it could make, with a count of each sort
    python3 -I tools/one_point.py run ledger --seed 7           draws 59 of them and tries each; one remote job

A one-point change is the smallest mistake: `<` where `<=` belongs, a plus for a minus, an `and` for an `or`, a `not`
left out, a number one too high, a refusal that is not there. This script lists every such change to the files of one
group, draws from the list at random with the seed that you give, and runs the group's tests and gates with each change
in place. A change that nothing notices has survived. It shows a hole in the tests, unless it changes no behaviour.

If all of 59 are noticed, then with 95% confidence at most 4.95% of the list would escape. This holds because the draw
is random: write the seed down before you run, and draw again with a new seed after a repair. The number is about one
group at one commit, and about its tests and gates together, not about the gate alone.

All drawn changes go into one build, and the variable FCONC_ONE_POINT switches one of them on. A change where the
compiler wants a constant, or that does not compile beside its original, gets a build of its own. One that does not
compile at all is caught by the compiler. It is left out, and the next of the draw takes its place. A change counts as
noticed only if the same program fails twice with it. A switched one must also pass in between without it.

What it does not list: code inside macros such as `matches!` and `format!`, tests, code for other systems than the
workers', floating-point numbers, bit operators, `..` for `..=`, a `?` whose value is used, and anything that is not
Rust. The list needs rust-analyzer on this machine; the worker needs only cargo.
"""
import argparse
import collections
import json
import math
import os
import pathlib
import random
import re
import resource
import shutil
import signal
import subprocess
import sys
import tempfile
import time

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import head_green  # noqa: E402
import quick_types  # noqa: E402

OUT = "one-point-out"
WANT = 59
SPARE = 40  # drawn as well, to take the place of changes that do not compile
STOP_S = head_green.JOB_LIMIT_S - 3600  # start nothing new after this, so that the job ends by itself
# A changed program may loop and write without end, and other people's jobs share the machine.
FILE_LIMIT, MEMORY_LIMIT, TEMP_LIMIT = 1 << 30, 8 << 30, 2 << 30
ON = ('{ static ON: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var("FCONC_ONE_POINT")'
      '.is_ok_and(|n| n == "%d")); *ON }')

LEDGER, CORE, READER = "crates/fconc-ledger/src/", "crates/fconc-core/src/", "crates/fconc-verify/src/ledger.rs"
# The integrity gates' code: the files that the gates name, the packages whose tests cover them, and the gates' own
# commands. `check-sealer-isolation` only reads source text, so the sealer's own tests have to notice everything.
GROUPS = {
    "seal": (["crates/fconc-sealer/src"], ["fconc-sealer"], ["check-sealer-isolation"]),
    "ledger": ([READER, *(LEDGER + name for name in ("journal.rs", "mmr.rs", "cas.rs", "archive.rs", "durable",
                                                     "conservation/persistence.rs", "conservation/persistence"))],
               ["fconc-ledger", "fconc-verify"], ["check-ledger", "check-crash"]),
    "conservation": ([*(LEDGER + "conservation" + name for name in (
        ".rs", "/carbon.rs", "/checks.rs", "/chemistry.rs", "/model.rs", "/observations.rs", "/replay.rs")),
        *(CORE + name for name in ("kiln.rs", "water.rs", "units/measure.rs", "units/rational.rs"))],
        ["fconc-ledger", "fconc-core"], ["check-cons", "check-kiln"]),
    "rights": ([CORE + "source_rights.rs", CORE + "conf.rs"], ["fconc-core"],
               ["check-data-rights", "check-rights-ev", "check-conf"]),
    "witness": ([LEDGER + "witness.rs", LEDGER + "witness", LEDGER + "preledger.rs"], ["fconc-ledger", "fconc-cli"],
                ["check-anchor"]),
    "calibration": ([LEDGER + "forecast_registry/calibration.rs"], ["fconc-ledger", "fconc-cli"], ["check-post"]),
}

SWAPS = {"<": "<=", "<=": "<", ">": ">=", ">=": ">", "==": "!=", "!=": "==", "+": "-", "-": "+", "*": "/", "/": "*",
         "+=": "-=", "-=": "+=", "*=": "/=", "/=": "*=", "&&": "||", "||": "&&"}
SORTS = {**dict.fromkeys(("<", "<=", ">", ">=", "==", "!="), "comparison"), "&&": "and/or", "||": "and/or"}
# Where the compiler needs a value before the program runs, or a pattern.
FIXED = {"CONST", "STATIC", "VARIANT", "ARRAY_TYPE", "CONST_ARG", "LITERAL_PAT", "RANGE_PAT", "CONST_BLOCK_PAT"}
OTHER_SYSTEM = re.compile(rb"\bcfg!\([^{]*(?:macos|aarch64)")  # false on every worker


class Node:
    """A piece of the syntax tree. `start` and `end` count bytes."""

    def __init__(self, kind, start, end, parent):
        self.kind, self.start, self.end, self.parent, self.children = kind, start, end, parent, []

    def up(self):
        node = self.parent
        while node:
            yield node
            node = node.parent

    def token(self, kinds):
        return next((c for c in self.children if c.kind in kinds), None)


def parse(source, analyzer):
    """Every node of a Rust file, in the order of the text."""
    said = subprocess.run([analyzer, "parse"], input=source, capture_output=True, check=True).stdout.decode()
    path, nodes = [], []
    for line in said.splitlines():
        m = re.match(r"( *)(\w+)@(\d+)\.\.(\d+)", line)
        if m is None:
            if line.startswith("error"):
                raise SystemExit(f"rust-analyzer cannot read this file: {line}")
            continue
        depth = len(m[1]) // 2
        del path[depth:]
        node = Node(m[2], int(m[3]), int(m[4]), path[-1] if path else None)
        if path:
            path[-1].children.append(node)
        path.append(node)
        nodes.append(node)
    return nodes


def is_test(node, source):
    attrs = [source[c.start:c.end] for c in node.children if c.kind == "ATTR"]
    return any(re.search(rb"\bcfg\(\s*test\s*\)|^#\[test\]", a) for a in attrs)


def for_another_system(node, source):
    """The end of the block of an `if` that is never true on a worker, or None."""
    if node.kind != "IF_EXPR":
        return None
    then = node.token({"BLOCK_EXPR"})
    return then.end if then and OTHER_SYSTEM.search(source[node.start:then.start]) else None


def needs_constant(node):
    """Whether the compiler wants a constant or a pattern here, so that no switch can be asked at run time."""
    below = node
    for above in node.up():
        if above.kind in FIXED or above.kind == "FN" and above.token({"CONST_KW"}):
            return True
        if above.kind == "ARRAY_EXPR" and (semi := above.token({"SEMICOLON"})) and below.start > semi.start:
            return True
        if above.kind == "FN":
            return False
        below = above
    return False


def one_more(text):
    """An integer literal that is one higher, with its suffix."""
    m = re.fullmatch(r"(0x[0-9a-fA-F_]+?|0b[01_]+|0o[0-7_]+|[0-9][0-9_]*)([iu](?:8|16|32|64|128|size))?", text)
    if m is None:
        raise ValueError(text)
    return str(int(m[1].replace("_", ""), 0 if m[1][:2] in ("0x", "0b", "0o") else 10) + 1) + (m[2] or "")


def changes(name, source, nodes):
    """Every one-point change of a file. `edits` are (start, end, new text) inside the changed range."""
    out = []

    def add(node, sort, edits, statement=False):
        out.append({"file": name, "line": source.count(b"\n", 0, node.start) + 1, "sort": sort, "start": node.start,
                    "end": node.end, "edits": edits, "statement": statement, "own": needs_constant(node)})

    skip = 0  # up to here everything belongs to a test, or to code for another system
    for node in nodes:
        if node.start < skip:
            continue
        if (end := node.end if is_test(node, source) else for_another_system(node, source)):
            skip = end
            continue
        text = source[node.start:node.end].decode()
        if node.kind == "BIN_EXPR":
            op = next(c for c in node.children if source[c.start:c.end].decode() in SWAPS or c.kind == "EQ" or
                      not c.children and c.kind not in ("WHITESPACE", "COMMENT"))
            sign = source[op.start:op.end].decode()
            if sign not in SWAPS:
                continue
            # `a && let Some(b) = c` has no form with an or.
            if sign in ("&&", "||") and any(n.kind == "LET_EXPR" and n.parent.kind == "BIN_EXPR" for n in within(node)):
                continue
            add(node, SORTS.get(sign, "arithmetic"), [(op.start, op.end, SWAPS[sign])])
        elif node.kind == "PREFIX_EXPR" and (op := node.token({"BANG", "MINUS"})):
            add(node, "not" if op.kind == "BANG" else "arithmetic", [(op.start, op.end, "")])
        elif node.kind == "LITERAL":
            if (number := node.token({"INT_NUMBER"})):
                add(node, "number", [(number.start, number.end, one_more(text))])
            elif text in ("true", "false"):
                add(node, "number", [(node.start, node.end, "false" if text == "true" else "true")])
        elif node.kind == "RETURN_EXPR" and re.match(r"return\s+Err\b", text):
            whole = node.parent if node.parent.kind == "EXPR_STMT" else node
            # The block after `let … else` and the arm of a match cannot do without it.
            if whole.parent.kind == "STMT_LIST" and whole.parent.parent.parent.kind != "LET_ELSE":
                add(whole, "refusal", [(whole.start, whole.end, "")], statement=True)
        elif node.kind == "TRY_EXPR" and node.parent.kind == "EXPR_STMT":
            mark = node.token({"QUESTION"})
            add(node.parent, "refusal", [(node.start, node.start, "let _ = "), (mark.start, mark.end, "")],
                statement=True)
    return out


def within(node):
    for child in node.children:
        yield child
        yield from within(child)


def plain(source, change):
    """The file with this change in it."""
    out, at = [], 0
    for start, end, text in change["edits"]:
        out += [source[at:start], text.encode()]
        at = end
    return b"".join([*out, source[at:]])


def switched(source, inside):
    """(the file with a switch around each of `inside`, the place of each in it: [(start, end, number)])."""
    places = []

    def render(start, end, points, edits, at):
        """The text from `start` to `end` with `edits` made and `points` switched; it will stand at `at`."""
        out, here = bytearray(), start
        todo = sorted([(p["start"], -p["end"], 1, p) for p in points] + [(e[0], -e[1], 0, e) for e in edits],
                      key=lambda x: x[:3])
        for begin, _, is_point, what in todo:
            if begin < here:
                continue  # inside something that was rendered or edited away already
            out += source[here:begin]
            if not is_point:
                out += what[2].encode()
                here = what[1]
                continue
            nested = [p for p in points if p is not what and what["start"] <= p["start"] and p["end"] <= what["end"]]
            on = (ON % what["number"]).encode()
            first = at + len(out)
            # The inner brackets keep `if a { b } else { c } + d` one expression.
            before, between, after = ((b"if ", b" } else { ", b" }") if what["statement"] else
                                      (b"(if ", b") } else { (", b") })"))
            out += before + on + (b" { " if what["statement"] else b" { (")
            out += render(what["start"], what["end"], [], what["edits"], at + len(out))  # only one is ever on
            out += between
            out += render(what["start"], what["end"], nested, [], at + len(out))
            out += after
            places.append((first, at + len(out), what["number"]))
            here = what["end"]
        return bytes(out + source[here:end])

    text = render(0, len(source), inside, [], 0)
    return text, places


def shown(source, change):
    """The changed line, before and after."""
    first = source.rfind(b"\n", 0, change["start"]) + 1
    last = source.find(b"\n", change["end"])
    after = plain(source, change)
    grown = len(after) - len(source)
    clean = lambda text: re.sub(r"\s+", " ", text.decode()).strip()[:160]  # noqa: E731
    return clean(source[first:last]), clean(after[first:last + grown])


def files_of(group, root):
    out = []
    for name in GROUPS[group][0]:
        path = root / name
        out += sorted(path.rglob("*.rs")) if path.is_dir() else [path]
    return [p.relative_to(root).as_posix() for p in out if p.stem != "tests"]


def population(group, root):
    chain = quick_types.toolchain()
    if chain is None:
        raise SystemExit("no toolchain here has rust-analyzer")
    out = []
    for name in files_of(group, root):
        source = (root / name).read_bytes()
        out += changes(name, source, parse(source, chain / "bin/rust-analyzer"))
    return out


def at_most(survived, tried):
    """The largest share of the list that could survive, with 95% confidence, when so many of the drawn ones did."""
    low, high = survived / tried, 1.0
    for _ in range(60):
        mid = (low + high) / 2
        chance = sum(math.comb(tried, k) * mid**k * (1 - mid) ** (tried - k) for k in range(survived + 1))
        low, high = (mid, high) if chance > 0.05 else (low, mid)
    return high


# ---------------------------------------------------------------------------------------------------------- the worker
# What the compiler says when a changed line cannot exist, whatever stands beside it.
IMPOSSIBLE = {"E0308", "E0277", "E0369", "E0368", "E0600", "E0614", "E0381", "overflowing_literals"}


def limited():
    resource.setrlimit(resource.RLIMIT_FSIZE, (FILE_LIMIT, FILE_LIMIT))
    if sys.platform == "linux":
        resource.setrlimit(resource.RLIMIT_AS, (MEMORY_LIMIT, MEMORY_LIMIT))


def size(path):
    """The bytes of a file, or of all files under a folder that is being written to."""
    total = 0
    for name in ([path] if not path.is_dir() else
                 [os.path.join(above, name) for above, _, names in os.walk(path) for name in names]):
        try:
            total += os.lstat(name).st_size
        except FileNotFoundError:
            pass
    return total


class Worker:
    """Builds the drawn changes and runs the tests with each."""

    def __init__(self, order):
        self.order, self.points = order, {p["number"]: p for p in order["points"]}
        self.sources = {name: (ROOT / name).read_bytes() for name in {p["file"] for p in order["points"]}}
        self.own = {n for n, p in self.points.items() if p["own"]}
        self.impossible, self.limit = set(), {}
        build = os.environ.get("CARGO_TARGET_DIR") or str(ROOT / "one-point-build")
        memory = pathlib.Path("/dev/shm")
        try:  # the tests wait for the disk most of the time, so give them memory
            self.temp = tempfile.mkdtemp(prefix="fconc-one-point-", dir=memory if memory.is_dir() else None)
            trial = pathlib.Path(self.temp, "trial")
            trial.write_bytes(bytes(1 << 26))  # fails where the memory folder is over its quota
            trial.unlink()
        except OSError:
            if hasattr(self, "temp"):
                shutil.rmtree(self.temp, ignore_errors=True)
            self.temp = tempfile.mkdtemp(prefix="fconc-one-point-")
        self.env = {**os.environ, "CARGO_TARGET_DIR": build, "CARGO_BUILD_BUILD_DIR": build, "TMPDIR": self.temp,
                    "CARGO_PROFILE_DEV_DEBUG": "0", "CARGO_PROFILE_TEST_DEBUG": "0", "CARGO_INCREMENTAL": "1"}
        self.env.pop("FCONC_ONE_POINT", None)

    def build(self):
        """(the programs to run, compiler errors): [(name, argv, folder)], [(code, file, first byte, words)]."""
        programs, errors = [], []
        packages = [x for name in self.order["packages"] for x in ("-p", name)]
        ours = ["-p", "xtask", "-p", "fconc-cli", "-p", "fconc-sealer"]
        for argv in (["test", "--no-run", *packages], ["build", *ours]):
            p = subprocess.run(["cargo", argv[0], "--locked", "-j", "1", "--message-format=json", *argv[1:]], cwd=ROOT,
                               env=self.env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
                               errors="replace")
            for line in p.stdout.splitlines():
                said = json.loads(line) if line.startswith("{") else {}
                message = said.get("message") or {}
                if said.get("reason") == "compiler-artifact" and said.get("executable") and argv[0] == "test" and \
                        said["profile"]["test"]:
                    folder = pathlib.Path(said["manifest_path"]).parent
                    kind, name = said["target"]["kind"][0], said["target"]["name"]
                    programs.append((f"{folder.name} {kind} {name}", [said["executable"]], folder))
                elif said.get("reason") == "compiler-message" and message["level"] == "error" and message["spans"]:
                    span = next((s for s in message["spans"] if s["is_primary"]), message["spans"][0])
                    errors.append(((message.get("code") or {}).get("code", ""), span["file_name"], span["byte_start"],
                                   message["message"]))
            if p.returncode != 0 and not errors:
                raise SystemExit(f"cargo {argv[0]} failed:\n{p.stderr[-3000:]}")
            if errors:
                return [], errors
        tool = str(pathlib.Path(self.env["CARGO_TARGET_DIR"]) / "debug/xtask")
        for check in self.order["checks"]:
            records = f"{self.temp}/records"
            programs.append((check, [tool, check, "--commit", self.order["commit"], "--records", records], ROOT))
        return programs, []

    def build_switched(self):
        """One build with a switch for each change that can have one. Changes that do not compile are set aside."""
        while True:
            places = {}
            for name, source in self.sources.items():
                inside = [p for n, p in self.points.items() if p["file"] == name and
                          n not in self.own and n not in self.impossible]
                text, places[name] = switched(source, inside)
                (ROOT / name).write_bytes(text)
            programs, errors = self.build()
            if not errors:
                return programs
            before = len(self.own) + len(self.impossible)
            for code, name, at, words in errors:
                around = [(end - start, n) for start, end, n in places.get(name, []) if start <= at < end]
                hit = min(around, default=None)
                if hit is None:
                    raise SystemExit(f"{name} at byte {at}: {code} {words}: this error belongs to none of the changes")
                (self.impossible if code in IMPOSSIBLE else self.own).add(hit[1])
                print(f"change {hit[1]} has no place beside its original: {code} {words}"[:200], flush=True)
            if len(self.own) + len(self.impossible) == before:
                raise SystemExit("the same errors again")

    def restore(self):
        for name, source in self.sources.items():
            (ROOT / name).write_bytes(source)

    def one(self, name, argv, folder, env, limit_s):
        """How one program ends: its exit code, "too slow" or "too much written". Nothing it started stays behind."""
        with open(ROOT / OUT / "last.log", "wb") as log, \
                subprocess.Popen(argv, cwd=folder, env=env, stdin=subprocess.DEVNULL, stdout=log,
                                 stderr=subprocess.STDOUT, start_new_session=True, preexec_fn=limited) as p:
            end, code = time.monotonic() + limit_s, None
            try:
                while code is None:
                    try:
                        code = p.wait(timeout=1)
                    except subprocess.TimeoutExpired:
                        if time.monotonic() > end:
                            code = "too slow"
                        elif sum(map(size, self.written(p.pid))) > TEMP_LIMIT:
                            code = "too much written"
            finally:
                try:
                    os.killpg(p.pid, signal.SIGKILL)  # servers that a failed test left running, too
                except (ProcessLookupError, PermissionError):
                    pass
        for left in self.written(p.pid):
            if left.is_dir() and not left.is_symlink():
                shutil.rmtree(left, ignore_errors=True)
            else:
                left.unlink(missing_ok=True)
        return code

    def written(self, pid):
        """What a program wrote: our own folder, and the paths outside it that some tests name after their process."""
        return [*pathlib.Path(self.temp).iterdir(), *pathlib.Path("/tmp").glob(f"fconc-*-{pid}"),
                *pathlib.Path("/dev/shm").glob(f"fconc-*-{pid}-*")]

    def run(self, programs, number=None, alone=False):
        """The first program that fails, how, and the first failed test in it; or None. With a change, which is either
        switched on (`number`) or built in (`alone`), it has to fail twice; a switched one must pass in between."""
        env = self.env if number is None else {**self.env, "FCONC_ONE_POINT": str(number)}
        for name, argv, folder in programs:
            code = self.one(name, argv, folder, env, self.limit[name])
            if code == 0:
                continue
            test = re.search(rb"^test (\S+) \.\.\. FAILED", self.said(), re.M)
            if number is not None:
                t0 = time.monotonic()
                if (plainly := self.one(name, argv, folder, self.env, 4 * self.limit[name])) != 0:
                    raise SystemExit(f"{name} now fails without any change ({plainly})")
                self.allow(name, time.monotonic() - t0)
            twice = number is not None or alone
            if twice and self.one(name, argv, folder, env, self.limit[name] * (1 + alone)) == 0:
                print(f"{name} failed once ({code}) and then passed with the same change: not counted", flush=True)
                continue
            return f"{name} ({code})" + (f": {test[1].decode()}" if test else "")
        return None

    def allow(self, name, took):
        """Ten times as long as it takes without a change, and never less than before."""
        self.limit[name] = max(self.limit.get(name, 60), min(10 * took, max(1200, 3 * took)))

    def said(self):
        """The start and the end of what the last program printed, which can be a gigabyte."""
        with open(ROOT / OUT / "last.log", "rb") as log:
            head = log.read(1 << 22)
            log.seek(max(len(head), log.seek(0, os.SEEK_END) - (1 << 22)))
            return head + log.read()

    def go(self):
        (ROOT / OUT).mkdir(exist_ok=True)
        signal.signal(signal.SIGTERM, lambda *_: sys.exit(4))  # unwinds, so the temporary files go
        try:
            return self.try_all()
        finally:
            self.restore()
            shutil.rmtree(self.temp, ignore_errors=True)
            if "CARGO_TARGET_DIR" not in os.environ:
                shutil.rmtree(ROOT / "one-point-build", ignore_errors=True)

    def try_all(self):
        results, started = {}, time.monotonic()

        def save(finished=False):
            (ROOT / OUT / "results.json").write_text(
                json.dumps({**self.order, "finished": finished, "results": results}, indent=1) + "\n")

        def note(point, outcome):
            results[point["number"]] = outcome
            print(f"{point['number']}: {point['file']}:{point['line']} {point['before']}  ->  {point['after']}: "
                  f"{outcome}", flush=True)
            save()

        def attempt(point, programs, number):
            failed = self.run(programs, number, alone=number is None)
            note(point, f"noticed by {failed}" if failed else "SURVIVED")

        def still_good(programs):
            # A changed program can spoil a file that later ones read, or a disk can fill. Then nothing counts.
            if (failed := self.run(programs)):
                raise SystemExit(f"{failed} fails without any change after the runs, so the results are worth nothing")
            print("all still pass without a change", flush=True)

        programs = self.build_switched()
        print(f"built in {time.monotonic() - started:.0f} s; {len(programs)} programs to run", flush=True)
        took = {}
        for name, argv, folder in programs:
            t0 = time.monotonic()
            if self.one(name, argv, folder, self.env, 3600) != 0:
                print(self.said()[-3000:].decode(errors="replace"))
                raise SystemExit(f"{name} fails without any change, so nothing can be learned")
            took[name] = time.monotonic() - t0
            self.allow(name, took[name])
        programs.sort(key=lambda p: took[p[0]])  # most changes are noticed by a quick test
        print("all pass without a change: " + ", ".join(f"{n} {s:.1f} s" for n, s in sorted(took.items())), flush=True)

        # The first `want` that can exist count, in the order of the draw. Those with a switch go first, in one build.
        possible = [n for n in sorted(self.points) if n not in self.impossible]
        for number in sorted(self.impossible):
            note(self.points[number], "does not compile")
        for number in [n for n in possible[:self.order["want"]] if n not in self.own]:
            if time.monotonic() - started < STOP_S:
                attempt(self.points[number], programs, number)
        still_good(programs)
        waiting = [n for n in possible[:self.order["want"]] if n in self.own]
        spare = possible[self.order["want"]:]
        rebuilt = bool(waiting)
        while waiting and time.monotonic() - started < STOP_S:
            number = waiting.pop(0)
            point = self.points[number]
            self.restore()
            if number in self.own:
                (ROOT / point["file"]).write_bytes(plain(self.sources[point["file"]], point))
                programs, errors = self.build()
                if errors:
                    note(point, f"does not compile: {errors[0][3][:80]}")
                    waiting += spare[:1]
                    del spare[:1]
                    continue
            else:
                programs = self.build_switched()
            programs.sort(key=lambda p: took[p[0]])
            attempt(point, programs, None if number in self.own else number)
        if rebuilt:
            still_good(self.build_switched())
        save(finished=True)
        (ROOT / OUT / "last.log").unlink(missing_ok=True)
        return summary(self.order, results)


def summary(order, results):
    tried = [n for n, r in results.items() if not r.startswith("does not compile")]
    left = [n for n in tried if results[n] == "SURVIVED"]
    print(f"{order['group']} at {order['commit']}, seed {order['seed']}: {len(tried)} of {order['of']} changes tried, "
          f"{len(tried) - len(left)} noticed, {len(left)} survived; {len(results) - len(tried)} more do not compile")
    if len(tried) < order["want"]:
        print(f"this is not the whole draw of {order['want']}, so it supports no bound")
    else:
        print(f"with 95% confidence at most {at_most(len(left), len(tried)):.2%} of the list would survive")
    return 8 if left or len(tried) < order["want"] else 0


def main():
    a = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = a.add_subparsers(dest="do", required=True)
    for name in ("list", "run"):
        s = sub.add_parser(name)
        s.add_argument("group", choices=GROUPS)
        s.add_argument("--commit", default="HEAD")
        if name == "run":
            s.add_argument("--seed", type=int, required=True, help="write it down before you run")
            s.add_argument("--draw", type=int, default=WANT)
            s.add_argument("--wait-hours", type=float, default=24)
    sub.add_parser("on-worker").add_argument("order")
    args = a.parse_args()
    if args.do == "on-worker":
        return Worker(json.loads((ROOT / args.order).read_text())).go()
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(4))  # unwinds, so the request and the export are cleaned up
    commit = head_green.git("rev-parse", "--verify", args.commit + "^{commit}")
    with tempfile.TemporaryDirectory(prefix="fconc-one-point-") as folder:
        tree = pathlib.Path(folder)
        tar = subprocess.run(["git", "archive", commit], cwd=ROOT, check=True, capture_output=True).stdout
        subprocess.run(["tar", "-x", "-m", "-C", folder], input=tar, check=True)
        for name in ("one_point.py", "head_green.py", "quick_types.py") if args.do == "run" else ():
            there = tree / "tools" / name
            if not there.exists() or there.read_bytes() != (ROOT / "tools" / name).read_bytes():
                print(f"NotRun: tools/{name} is not in that commit as it is here, and the worker runs the commit's")
                return 4
        every = population(args.group, tree)
        if args.do == "list":
            for p in every:
                before, after = shown((tree / p["file"]).read_bytes(), p)
                print(f"{p['file']}:{p['line']} {p['sort']}{' (own build)' if p['own'] else ''}: {before}  ->  {after}")
            print(f"{len(every)} changes in {len({p['file'] for p in every})} files: " +
                  ", ".join(f"{n} {sort}" for sort, n in collections.Counter(p["sort"] for p in every).most_common()) +
                  f"; {sum(p['own'] for p in every)} need a build of their own")
            return 0
        random.Random(args.seed).shuffle(every)
        drawn = every[:args.draw + SPARE]
        for number, p in enumerate(drawn, 1):
            p["number"] = number
            p["before"], p["after"] = shown((tree / p["file"]).read_bytes(), p)
        _, packages, checks = GROUPS[args.group]
        order = {"group": args.group, "commit": commit, "seed": args.seed, "of": len(every), "want": args.draw,
                 "packages": packages, "checks": checks, "points": drawn}
        (tree / "one-point.json").write_text(json.dumps(order))
        dest = ROOT / "target/one-point" / f"{args.group}-{args.seed}-{commit[:12]}-{int(time.time())}"
        dest.mkdir(parents=True)
        (dest / "order.json").write_text(json.dumps(order, indent=1) + "\n")
        print(f"drew {len(drawn)} of {len(every)}; results will be in {dest.relative_to(ROOT)}", flush=True)
        argv = ["python3", "-I", "tools/one_point.py", "on-worker", "one-point.json"]
        e, code = head_green.job(argv, OUT, folder, dest, args.wait_hours * 3600)
    print(f"rch: {e.get('outcome', 'no result')} on {e.get('worker_id')}, exit {code}")
    return told(dest / OUT / "results.json", code)


def told(results, code):
    """Says what the worker found, and only if it says itself that it got to the end."""
    if not results.exists():
        print("NotRun: the worker sent no results back")
        return 3
    found = json.loads(results.read_text())
    if not found["finished"] or code not in (0, 8):
        print(f"NotRun: the worker did not get to the end, so what is in {results} counts for nothing")
        return 3
    points = {p["number"]: p for p in found["points"]}
    for n, r in found["results"].items():
        if r == "SURVIVED":
            p = points[int(n)]
            print(f"  survived: {p['file']}:{p['line']} {p['before']}  ->  {p['after']}")
    return summary(found, found["results"])


if __name__ == "__main__":
    sys.exit(main())
