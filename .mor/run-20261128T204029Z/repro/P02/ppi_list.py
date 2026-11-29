"""List BLS PPI series in the untrusted R6 sample with footnotes. Usage: python3 -I ppi_list.py <json>"""
import sys, json
with open(sys.argv[1], "rb") as f:
    d = json.loads(f.read().decode("utf-8"))
for s in d["Results"]["series"]:
    data = s["data"]
    foot = {}
    for r in data:
        for fn in r.get("footnotes", []):
            if fn:
                key = (fn.get("code"), fn.get("text"))
                foot.setdefault(key, []).append(r["year"] + r["period"])
    pts = sorted((r["year"] + r["period"], r["value"]) for r in data)
    print(s["seriesID"], len(data), pts[0], pts[-1])
    for k, v in foot.items():
        if k != (None, None):
            print("   footnote", k, v[:6])
