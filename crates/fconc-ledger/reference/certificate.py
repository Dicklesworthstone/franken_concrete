#!/usr/bin/env python3
"""Certificates of answers (FMT-CERT-1) a second time, without any of the Rust: the hashing, the object digests, the
numeric profiles and the certificate's own digest (plan §12.4, GATE-LEDGER-01).

    python3 -I certificate.py check CERTIFICATE...          is it whole, and are its files still the same?
    python3 -I certificate.py check CERTIFICATE --answer ENVELOPE     and is this the answer that it certifies?
    python3 -I certificate.py make ENVELOPE TRIPLE -- WORD...   the certificate of a saved answer of `fconc`, given on
                                                                the machine type TRIPLE by `fconc WORD...`

It cannot run the command again; `fconc replay` does that. Paths are read from the current folder, as `fconc` does.
"""
import argparse
import json
import pathlib
import re
import sys

IV = (0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A, 0x510E527F, 0x9B05688C, 0x1F83D9AB, 0x5BE0CD19)
PERMUTE = (2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8)
COLUMNS = ((0, 4, 8, 12), (1, 5, 9, 13), (2, 6, 10, 14), (3, 7, 11, 15),
           (0, 5, 10, 15), (1, 6, 11, 12), (2, 7, 8, 13), (3, 4, 9, 14))
START, END, PARENT, ROOT, CONTEXT, MATERIAL = 1, 2, 4, 8, 32, 64
MASK = 0xFFFFFFFF


def compress(chain, block, counter, flags):
    """The 16 output words of BLAKE3's compression of one block of at most 64 bytes."""
    m = [int.from_bytes(block.ljust(64, b"\0")[i:i + 4], "little") for i in range(0, 64, 4)]
    v = [*chain, *IV[:4], counter & MASK, counter >> 32, len(block), flags]
    for _ in range(7):
        for k, (a, b, c, d) in enumerate(COLUMNS):
            for x, r, s in ((m[2 * k], 16, 12), (m[2 * k + 1], 8, 7)):
                v[a] = (v[a] + v[b] + x) & MASK
                t = v[d] ^ v[a]
                v[d] = (t >> r | t << 32 - r) & MASK
                v[c] = (v[c] + v[d]) & MASK
                t = v[b] ^ v[c]
                v[b] = (t >> s | t << 32 - s) & MASK
        m = [m[i] for i in PERMUTE]
    return [v[i] ^ v[i + 8] for i in range(8)] + [v[i + 8] ^ chain[i] for i in range(8)]


def words(chain):
    return b"".join(w.to_bytes(4, "little") for w in chain[:8])


def blake3(data, key=IV, mode=0):
    """The 32 bytes of BLAKE3, by its own tree: chunks of 1,024 bytes, the left side always the largest full tree."""
    def node(start, end, number, root):
        if end - start <= 1024:
            chain, blocks = key, [data[i:min(i + 64, end)] for i in range(start, end, 64)] or [b""]
            for i, block in enumerate(blocks):
                last = i == len(blocks) - 1
                chain = compress(chain[:8], block, number, mode | (i == 0) * START | last * END | (last and root) * ROOT)
            return chain
        half = 1024
        while half * 2 < end - start:
            half *= 2
        both = words(node(start, start + half, number, False)) + words(node(start + half, end, number + half // 1024, False))
        return compress(key, both, 0, mode | PARENT | root * ROOT)
    return words(node(0, len(data), 0, True))


def derived(context, data):
    """BLAKE3's key derivation: a hash that belongs to one purpose."""
    key = blake3(context.encode(), IV, CONTEXT)
    return blake3(data, [int.from_bytes(key[i:i + 4], "little") for i in range(0, 32, 4)], MATERIAL)


def stored(data):
    """{bytes, root} of FMT-CAS-1: leaves of 4 MiB, then groups of 16 digests, each object with its tag in front."""
    def digest(tag, payload):
        return derived("org.frankenconcrete.cas.object.v1", bytes([tag]) + payload)
    level = [digest(0, data[i:i + (4 << 20)]) for i in range(0, len(data), 4 << 20)] or [digest(0, b"")]
    while len(level) > 1:
        level = [digest(1, b"".join(level[i:i + 16])) for i in range(0, len(level), 16)]
    return {"bytes": str(len(data)), "root": level[0].hex()}


def canonical(value):
    text = json.dumps(value, separators=(",", ":"), ensure_ascii=False)
    # Python has short escapes for two more characters than the canonical form.
    short = {"\\b": "\\u0008", "\\f": "\\u000c"}
    return re.sub(r"\\.", lambda found: short.get(found[0], found[0]), text).encode()


def profile(kind, target, version="1.95.0", channel="Stable"):
    """One of the two registered numeric profiles, with its digest."""
    record = {
        "class": kind, "math": {"Exact": "exact-rational-v1", "BitwisePortable": "std-ieee754-no-fma-v1"}[kind],
        "toolchain": {"channel": channel, "version": version, "target": target}, "target_features": [],
        "fma": "Forbidden", "reduction": "Sequential",
        "nan_zero_subnormal": {"nan_refuses": True, "canonicalize_neg_zero": True, "keep_subnormals": True},
        "threshold_eps": {"num": "0", "den": "1"}}
    return {"digest": derived("org.frankenconcrete.numprof.v1", canonical(record)).hex(), "record": record}


LIMITATION = ("A certificate says how an answer was worked out, not that its inputs are true or that anybody approved "
              "it. Nobody has signed it, and it names no time.")
# The options of `fconc` that name a file, and the one command whose arithmetic is floating point.
FILES = ("--input", "--recipe", "--file", "--hours")
PORTABLE = (["twin", "bounds"],)


def make(envelope, command, target, folder=pathlib.Path()):
    """The certificate of an answer that `fconc` printed."""
    inputs = []
    for i, word in enumerate(command):
        option, inline, value = word.partition("=")
        if option in FILES:
            path = value if inline else command[i + 1]
            inputs.append({"option": option[2:], "path": path, **stored((folder / path).read_bytes())})
    kind = "BitwisePortable" if command[:2] in PORTABLE else "Exact"
    body = {
        "format": "FMT-CERT-1", "command": command, "build": envelope["anchor"]["build"], "inputs": inputs,
        "determinism": kind, "numeric_profile": profile(kind, target),
        "answer": {"exit": str(envelope["exit"]), **stored(canonical(envelope["data"]))},
        "anchor": None, "limitation": LIMITATION}
    return {**body, "certificate": stored(canonical(body))["root"]}


def wrong(certificate, envelope=None, folder=pathlib.Path()):
    """What is wrong with a certificate, or None."""
    body = {name: value for name, value in certificate.items() if name != "certificate"}
    if stored(canonical(body))["root"] != certificate.get("certificate"):
        return "its own digest does not fit: it was changed after it was made"
    pin = body["numeric_profile"]["record"]["toolchain"]
    kind = body["numeric_profile"]["record"]["class"]
    if kind not in ("Exact", "BitwisePortable") or \
            profile(kind, pin["target"], pin["version"], pin["channel"]) != body["numeric_profile"]:
        return "its numeric profile is not a registered one"
    if body["determinism"] == "Exact" and kind != "Exact" or body["determinism"] not in ("Exact", "BitwisePortable"):
        return f"it promises {body['determinism']}, and its profile gives {kind}"
    for row in body["inputs"]:
        found = {"option": row["option"], "path": row["path"], **stored((folder / row["path"]).read_bytes())}
        if found != row:
            return f"{row['path']} has changed"
    if envelope is not None and {"exit": str(envelope["exit"]), **stored(canonical(envelope["data"]))} != body["answer"]:
        return "this is another answer"
    return None


def load(path):
    """A certificate, or the one inside a saved answer of `fconc certify`."""
    value = json.loads(pathlib.Path(path).read_text())
    return value["data"] if value.get("verb") == "certify" else value


def main():
    a = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = a.add_subparsers(dest="do", required=True)
    check = sub.add_parser("check")
    check.add_argument("certificates", nargs="+")
    check.add_argument("--answer", help="a saved answer of `fconc`")
    maker = sub.add_parser("make")
    maker.add_argument("envelope")
    maker.add_argument("target")
    # The words of the command may look like options, so argparse does not see them.
    cut = sys.argv.index("--") if "--" in sys.argv else len(sys.argv)
    args, command = a.parse_args(sys.argv[1:cut]), sys.argv[cut + 1:]
    if args.do == "make":
        print(canonical(make(json.loads(pathlib.Path(args.envelope).read_text()), command, args.target)).decode())
        return 0
    answer = json.loads(pathlib.Path(args.answer).read_text()) if args.answer else None
    found = [(path, wrong(load(path), answer)) for path in args.certificates]
    for path, why in found:
        print(f"{path}: {why or 'whole, and its files are the same'}")
    return 8 if any(why for _, why in found) else 0


if __name__ == "__main__":
    sys.exit(main())
