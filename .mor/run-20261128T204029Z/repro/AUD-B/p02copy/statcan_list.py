"""List StatCan WDS vector data points (refPer, value, releaseTime) from an untrusted sample.
Usage: python3 -I statcan_list.py <json>"""
import sys, json
with open(sys.argv[1], "rb") as f:
    d = json.loads(f.read().decode("utf-8"))
for item in d:
    o = item.get("object", {})
    print("vector", o.get("vectorId"), "coord", o.get("coordinate"), "n", len(o.get("vectorDataPoint", [])))
    for p in o.get("vectorDataPoint", []):
        print("   ", p.get("refPer"), p.get("value"), p.get("releaseTime"), "status", p.get("statusCode"), "sym", p.get("symbolCode"))
