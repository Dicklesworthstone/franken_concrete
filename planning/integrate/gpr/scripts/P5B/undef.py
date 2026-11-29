import pathlib as _pl
_PLAN = _pl.Path(__file__).resolve().parents[4]  # .../planning
import pathlib
import re
import sys

sys.path.insert(0, str(_PLAN / 'tools' / 'integrate'))
import registers  # noqa: E402

defined = {i for _, i, _, _ in registers.blocks()}
FAMS = r'(?:GATE|KILL|OPEN|ADR|BET|FOIL|PX|RL|UA|FMT|INV|BL|KAT|INT|RISK|PM-CON|WP|BD|FX|G)'
ID_RE = re.compile(r'(?<![A-Za-z0-9_-])(' + FAMS + r'-[A-Z0-9][A-Za-z0-9-]*[A-Za-z0-9])')
REF_RE = re.compile(r'FCONC-REF-(\d{3})')
text = (_PLAN / 'plan_parts' / 'P5B.md').read_text()
und = {}
for n, l in enumerate(text.splitlines(), 1):
    for m in ID_RE.finditer(l):
        i = m.group(1)
        if i in defined or any(d.startswith(i + '-') for d in defined):
            continue
        und.setdefault(i, []).append(n)
    for m in REF_RE.finditer(l):
        i = 'FCONC-REF-' + m.group(1)
        if i not in defined:
            und.setdefault(i, []).append(n)
for k, v in sorted(und.items()):
    print(k, v[:6])
