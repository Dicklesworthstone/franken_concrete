"""Read-only stdlib xlsx peek (untrusted file; XML parsed, nothing executed).
Usage: python3 -I xlsx_check.py <xlsx> <sheet-name-substring> <row1,row2,...>
"""
import sys, zipfile, re
import xml.etree.ElementTree as ET
NS = {"m": "http://schemas.openxmlformats.org/spreadsheetml/2006/main",
      "r": "http://schemas.openxmlformats.org/officeDocument/2006/relationships"}
path, want, rows = sys.argv[1], sys.argv[2], [int(x) for x in sys.argv[3].split(",")]
z = zipfile.ZipFile(path)
ss = []
if "xl/sharedStrings.xml" in z.namelist():
    root = ET.fromstring(z.read("xl/sharedStrings.xml"))
    for si in root.findall("m:si", NS):
        ss.append("".join(t.text or "" for t in si.iter("{%s}t" % NS["m"])))
wb = ET.fromstring(z.read("xl/workbook.xml"))
rels = ET.fromstring(z.read("xl/_rels/workbook.xml.rels"))
rmap = {r.get("Id"): r.get("Target") for r in rels}
sheets = [(s.get("name"), rmap[s.get("{%s}id" % NS["r"])]) for s in wb.find("m:sheets", NS)]
print("sheets:", [s[0] for s in sheets])
for name, target in sheets:
    if want.lower() not in name.lower():
        continue
    t = target.lstrip("/")
    t = t if t.startswith("xl/") else "xl/" + t
    sh = ET.fromstring(z.read(t))
    for row in sh.iter("{%s}row" % NS["m"]):
        rn = int(row.get("r"))
        if rn not in rows:
            continue
        vals = []
        for c in row.findall("m:c", NS):
            v = c.find("m:v", NS); typ = c.get("t")
            if v is None:
                isel = c.find("m:is", NS)
                vals.append("".join(x.text or "" for x in isel.iter("{%s}t" % NS["m"])) if isel is not None else "")
                continue
            vals.append(ss[int(v.text)] if typ == "s" else v.text)
        print(name, rn, " | ".join(x for x in vals if x not in (None, "")))
