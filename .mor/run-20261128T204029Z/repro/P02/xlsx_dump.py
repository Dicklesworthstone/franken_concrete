"""Read-only stdlib xlsx dumper for untrusted files (XML parsed, nothing executed).
Usage: python3 -I xlsx_dump.py <xlsx> <sheet-name-exact|LIST> [rowmin rowmax]
Prints row number and (col, value) pairs. Importable: load(path), rows(z, ss, target)."""
import sys, zipfile, re
import xml.etree.ElementTree as ET
NS = {"m": "http://schemas.openxmlformats.org/spreadsheetml/2006/main",
      "r": "http://schemas.openxmlformats.org/officeDocument/2006/relationships"}


def load(path):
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
    return z, ss, sheets


def rows(z, ss, target):
    t = target.lstrip("/")
    t = t if t.startswith("xl/") else "xl/" + t
    sh = ET.fromstring(z.read(t))
    out = {}
    for row in sh.iter("{%s}row" % NS["m"]):
        rn = int(row.get("r"))
        vals = []
        for c in row.findall("m:c", NS):
            ref = c.get("r")
            col = re.match(r"[A-Z]+", ref).group(0)
            v = c.find("m:v", NS)
            typ = c.get("t")
            if v is None:
                isel = c.find("m:is", NS)
                val = "".join(x.text or "" for x in isel.iter("{%s}t" % NS["m"])) if isel is not None else ""
            else:
                val = ss[int(v.text)] if typ == "s" else v.text
            if val not in (None, ""):
                vals.append((col, val))
        out[rn] = vals
    return out


if __name__ == "__main__":
    path, want = sys.argv[1], sys.argv[2]
    z, ss, sheets = load(path)
    if want == "LIST":
        print([s[0] for s in sheets])
        sys.exit(0)
    lo = int(sys.argv[3]) if len(sys.argv) > 3 else 1
    hi = int(sys.argv[4]) if len(sys.argv) > 4 else 10 ** 9
    for name, target in sheets:
        if name != want:
            continue
        R = rows(z, ss, target)
        for rn in sorted(R):
            if lo <= rn <= hi:
                print(rn, " | ".join("%s=%s" % (c, v[:40]) for c, v in R[rn]))
