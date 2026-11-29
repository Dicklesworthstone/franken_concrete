"""Check E274's label: sum GHGRP Subpart H RY2023 rows by gas. Usage: python3 -I ghgrp_label.py <json>"""
import pathlib as _pl
_PLAN = _pl.Path(__file__).resolve().parents[4]  # .../planning
import collections
import json
import sys

rows = json.load(open(sys.argv[1] if len(sys.argv) > 1 else _PLAN / 'research' / 'R6_samples' / 'EPA-GHGRP' / 'envirofacts_H_SUBPART_LEVEL_INFORMATION_RY2023.json', encoding='utf-8'))
print('rows', len(rows))
print('keys', sorted(rows[0].keys()))
gas_key = 'ghg_name'
qty_key = next((k for k in rows[0] if 'quantity' in k.lower() or 'co2e' in k.lower() or 'emission' in k.lower()), None)
print('gas key', gas_key, 'quantity key', qty_key)
fac = {r.get('facility_id') or r.get('FACILITY_ID') for r in rows}
print('facilities', len(fac))
by = collections.defaultdict(float)
for r in rows:
    by[str(r.get(gas_key))] += float(r.get(qty_key) or 0)
for g, v in sorted(by.items()):
    print(repr(g), round(v, 1))
print('sample row', rows[0])
