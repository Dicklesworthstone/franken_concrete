"""Read-only JSON structure peek for untrusted files. Usage: python3 -I json_peek.py <json> [maxdepth]"""
import sys, json


def walk(x, d, maxd, pre=""):
    if d > maxd:
        return
    if isinstance(x, dict):
        for k, v in list(x.items())[:25]:
            t = type(v).__name__
            s = repr(v)[:90] if not isinstance(v, (dict, list)) else ("len=%d" % len(v))
            print("  " * d + pre + str(k)[:50], ":", t, s)
            walk(v, d + 1, maxd)
    elif isinstance(x, list):
        for i, v in enumerate(x[:3]):
            print("  " * d + "[%d]" % i, type(v).__name__, repr(v)[:120] if not isinstance(v, (dict, list)) else "")
            walk(v, d + 1, maxd)


with open(sys.argv[1], "rb") as f:
    data = json.loads(f.read().decode("utf-8"))
walk(data, 0, int(sys.argv[2]) if len(sys.argv) > 2 else 4)
