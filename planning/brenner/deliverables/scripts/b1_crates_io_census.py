"""B1 crates.io name and version census (read-only GETs, generic user agent).

Usage: python3 -I b1_crates_io_census.py name [name ...]
Prints one line per crate: name, HTTP status, max_version, updated date,
and (with --deps) the asupersync requirement of the max version.
"""
import json
import sys
import time
import urllib.error
import urllib.request

UA = "crate-name-census/0.1 (generic)"


def get(url):
    req = urllib.request.Request(url, headers={"User-Agent": UA})
    try:
        with urllib.request.urlopen(req, timeout=20) as r:
            return r.status, json.loads(r.read().decode("utf-8"))
    except urllib.error.HTTPError as e:
        return e.code, None
    except Exception as e:  # network failure is reported, not hidden
        return f"ERR:{type(e).__name__}", None


def main(argv):
    deps = "--deps" in argv
    names = [a for a in argv if not a.startswith("--")]
    for n in names:
        status, body = get(f"https://crates.io/api/v1/crates/{n}")
        if status != 200 or body is None:
            print(f"{n}\t{status}")
            time.sleep(0.5)
            continue
        c = body["crate"]
        line = f"{n}\t200\tmax={c['max_version']}\tupdated={c['updated_at'][:10]}"
        if deps:
            s2, d = get(f"https://crates.io/api/v1/crates/{n}/{c['max_version']}/dependencies")
            if s2 == 200 and d:
                req = [
                    f"{x['crate_id']} {x['req']} {x['kind']}{' optional' if x['optional'] else ''}"
                    for x in d["dependencies"]
                    if x["crate_id"] == "asupersync"
                ]
                line += "\tasupersync: " + ("; ".join(req) if req else "none")
        print(line)
        time.sleep(0.5)


if __name__ == "__main__":
    main(sys.argv[1:])
