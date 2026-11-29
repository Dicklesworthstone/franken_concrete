#!/usr/bin/env python3
"""B6 regulatory-status representation test (pass B6, sub_6).

Run from the workspace root:  python3 -I deliverables/scripts/b6_status_lattice.py

Encodes verified status cases (sources in the comments; E### = MOR_CASE rows; T0-n = B6 §3 T0 re-checks)
and asks two questions:
  Q1 (refuter of H-B6-A): can each case be stated by ONE value of R2's seven-value enum
      {Effective, Proposed, UnderReconsideration, Stayed, Repealed, ContractualOnly, PermitCondition}
      without losing a distinction that changes what binds?
  Q2 (support for H-B6-C): does a product type (stage x modifiers x source kind x applicability, with
      precedence and depends_on edges) give the binding answer at three as-of dates?
This is a structured encoding of cited facts, not new evidence. Every value is the analyst's reading.
"""
from dataclasses import dataclass, field
from datetime import date

R2_ENUM = {"Effective", "Proposed", "UnderReconsideration", "Stayed", "Repealed", "ContractualOnly",
           "PermitCondition"}


@dataclass
class Case:
    cid: str
    instrument: str
    source: str
    r2_labels_true: set            # every R2 label that is simultaneously true of the instrument
    needs: list                    # distinctions the binding answer needs that R2's enum lacks
    stage: str                     # product type: legal stage of the instrument
    modifiers: list = field(default_factory=list)   # (kind, start, end_or_None, source)
    applicability: str = "all"
    precedence: str = ""
    depends_on: list = field(default_factory=list)


CASES = [
    Case("S1", "40 CFR 63 Subpart LLL (Portland cement NESHAP)", "E262-E265; T0-2 (no NPRM in FR API)",
         {"Effective", "UnderReconsideration"}, ["pending action is Planned (agenda), not Proposed"],
         "Effective", [("PendingAction:Planned RIN 2060-AV00 NPRM 11/2026 (agenda pubId 202510; start date approximate)", date(2025, 10, 1), None, "E264")],
         "existing vs new kiln limits differ (E263)"),
    Case("S2", "40 CFR 98 Subpart H (GHGRP cement)", "E266-E273; T0-1",
         {"Effective", "Proposed", "UnderReconsideration"},
         ["removal is a separate Proposed action", "RY2025 deadline moved by a FINAL interim rule",
          "RY2024 data unpublished (publication status is not legal status)"],
         "Effective",
         [("PendingAction:Proposed removal 2025-17923", date(2025, 9, 16), None, "E269"),
          ("ReportingDeadlineMoved RY2025 -> 2027-03-10", date(2026, 10, 14), None, "E271")]),
    Case("S3", "MSHA 2024 silica rule (30 CFR 56/57 conforming amendments)", "T0-3 (91 FR 17143); T0-4 [EXT-U]",
         {"Effective", "Stayed"},
         ["the stay covers compliance deadlines, not the rule", "the OLD MNM standard keeps binding",
          "MNM conforming amendments delayed indefinitely (final rule)"],
         "Final",
         [("JudicialStay:compliance deadlines (8th Cir.)", date(2025, 4, 11), None, "T0-4 EXT-U"),
          ("EffectiveDateDelayed:MNM conforming amendments, indefinite", date(2026, 4, 6), None, "T0-3")],
         "MNM mines incl. cement plants (MSHA jurisdiction, E280)",
         "old MSHA MNM silica standard binds while the stay holds"),
    Case("S4", "29 CFR 1910.1053 (OSHA general-industry silica)", "T0-5 (eCFR)",
         {"Effective"}, [], "Effective", [], "OSHA-jurisdiction activities (ready-mix, off-mine terminals; E280)"),
    Case("S5", "40 CFR 241 NHSM (scrap tires as kiln fuel)", "T0-6 (91 FR 13804); [U] current 241 text",
         {"Effective", "Proposed"},
         ["the amendment is Proposed while the base rule is Effective",
          "applicability depends on the fuel lot's provenance (collection program vs abandoned pile) [U]"],
         "Effective", [("PendingAction:Proposed 2026-05586 tires in cement kilns non-waste", date(2026, 3, 23), None, "T0-6")],
         "per fuel lot provenance [U]"),
    Case("S6", "ASTM C94/C94M (ready-mixed concrete)", "E258-E261",
         {"Effective", "ContractualOnly"},
         ["which EDITION the contract pins", "the per-order discharge limit is a contract term (E260)"],
         "Effective (edition series)", [("Edition:C94-21 removed default 90-min limit (date [U])", date(2021, 1, 1), None, "E260"),
                                        ("Edition:C94-26d active", date(2026, 10, 22), None, "E259")], "per order; edition pinned by contract"),
    Case("S7", "40 CFR 60 Subpart F (NSPS, kilns)", "E265",
         {"Effective"}, ["applicability by kiln commencement date (after 2008-06-16)"],
         "Effective", [], "kilns commenced after 2008-06-16"),
    Case("S8", "2 CFR 184 (BABA) for cement", "E283",
         {"Effective"}, ["NotApplicable: cement is a section 70917(c) material, not a manufactured product"],
         "Effective", [], "cement: not_applicable{2 CFR 184.3}; precast: OPEN [U]"),
    Case("S9", "FHWA manufactured-products rule (RIN 2125-AG13)", "E284-E285",
         {"Effective"}, ["time-phased requirements (2025-10-01 final assembly; 2026-10-01 >55%) [EXT-U]"],
         "Effective(2025-03-17)",
         [("Phase:final assembly", date(2025, 10, 1), None, "E285"), ("Phase:>55% domestic", date(2026, 10, 1), None, "E285")]),
    Case("S10", "NSF 1112 concrete PCR (v2.3 -> v3.0)", "T0-7 [EXT-U]; E352",
         set(), ["voluntary document with validity windows and versions; not representable as legal status"],
         "Voluntary", [("Valid:v2.3 until 2026-08-31", date(2019, 1, 1), date(2026, 8, 31), "T0-7"),
                       ("Valid:v3.0 until 2031-04-30 (start derived: 2026-08-31 minus 90 d)", date(2026, 6, 2), date(2031, 4, 30), "T0-7")]),
    Case("S11", "IRC 45Q (carbon oxide sequestration credit)", "E292; E270",
         {"Effective"}, ["eligibility depends_on GHGRP MRV subparts that the 2025 proposal would remove"],
         "Effective", [], "begin construction before 2033-01-01 (E292)", "",
         ["S2-family: GHGRP reconsideration 2025-17923"]),
    Case("S12", "Title V operating permit (generic)", "DR:131; [U] 40 CFR 70",
         {"Effective", "PermitCondition"}, ["permit revision and expiry/application shield [U]"],
         "Effective", [], "per permit revision"),
]


def main():
    print("Q1: cases that one R2 enum value cannot state without losing a binding distinction")
    fail = 0
    for c in CASES:
        multi = len(c.r2_labels_true) != 1
        lost = bool(c.needs)
        bad = multi or lost
        fail += bad
        print(f"  {c.cid:4} {'FAIL' if bad else 'ok  '} labels={sorted(c.r2_labels_true) or ['(none)']}"
              f" needs={c.needs if c.needs else '-'}")
    print(f"  => {fail} of {len(CASES)} cases not representable by a single R2 value")

    print("\nQ2: product-type reading at three as-of dates (valid time; record time = 2026-11-28)")
    for d in (date(2025, 1, 1), date(2026, 6, 1), date(2026, 11, 28)):
        print(f"  as of {d}:")
        for c in CASES:
            mods = [m[0] for m in c.modifiers if m[1] <= d and (m[2] is None or d <= m[2])]
            extra = f" | precedence: {c.precedence}" if c.precedence and mods else ""
            dep = f" | depends_on: {c.depends_on} -> eligibility Indeterminate while pending" if c.depends_on and d >= date(2025, 9, 16) else ""
            print(f"    {c.cid:4} stage={c.stage}; modifiers={mods or '-'}{extra}{dep}")


if __name__ == "__main__":
    main()
