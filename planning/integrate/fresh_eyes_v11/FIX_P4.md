# FIX_P4: dispositions for the v1.1 fresh-eyes round on P4 (§27–§29), 2026-11-29

Scope: `planning/plan_parts/P4.md` only. Line numbers are post-fix P4 lines. Numbers were recomputed with
`python3 -I` (stdlib `statistics.NormalDist`, `math`); the scripts are in the session scratchpad
(`fx_p4_checks.py`, `fx_p4_checks2.py`, `fx_p4_checks3.py`). Checks after the fix:
- `assemble.py --out <scratch>/fx_p4_plan.md --stats`: 16,344 lines.
- `xref.py`: 0 undefined FCONC-REF codes and 0 prose lines over 118 columns. Undefined ids fell from 51 to 49,
  with none new. The undefined ids inside P4's range (OPEN-B7-*, KAT-B7-TP-02, BL-C4-class, PX-B6-01,
  GATE-VALUE-01) are the same ones as at baseline.
- `registers.py report`: 0 cross-part collisions.
- A local P4 width check (xref misses part of P4's range) finds no prose line over 118 columns. The one register
  row over 118 is noted at FE3-04.
- FX-ENV-EX-01 parses as JSON with no duplicate keys. Its `epistemic` key order equals P2's `Epistemic` struct,
  and its `refusal` keys equal the canonical list.

| id | verdict | what changed (P4 line; new ids) | reason |
|---|---|---|---|
| FE4-02 | FIXED | GATE-GYM-FOIL-01 P4:1053-1063 defines *selected*: a paired LB > 0 against each row of the control's registered rival slate. The slate excludes rule-identical rows (BL-C2a, NC-GYM-1), the oracle BL-C7, and rows that are optimal in the cell. A control that is only within tolerance gets an NI leg at −δ_ctrl. PC-GYM-5 is restated at P4:552-556 and the class key at P4:532-535. OPEN-GYM-2 gains δ_ctrl, default δ_cell (P4:1213; reg P4:2215) | Confirmed: the rules are identical (P4:514, 604), the tolerance clause sits at old P4:534, and BL-C7 dominates (old P4:557). Applied per L-15 |
| FE4-03 | FIXED | Visibility P4:492. `score explain --exposures` returns per-family aggregates only (P4:1008-1009). Per-exposure detail moves behind a `qual:admin` grant flag, `--per-exposure`, never MCP (P4:1010; note at P4:1023 in §27.21). Workbench exposure pane P4:1934. K-8 diagnostics release as per-family counts (P4:270). G-POST-1 P4:947; reg P4:2069 | Confirmed text conflicts with 608, G-POST-1 and §27.21. Applied per L-16 |
| FE4-04 | FIXED | K-2 P4:237-241 defines `DiscoveryReward` as realized actual cash at settlement dates, with no valuation; it stays `critic_only`. §27.21 discovery row: "rewards" leaves "Sees" and joins "Never sees". G-POST-1 says so | Confirmed. Design choice (L-16 allowed either branch): kept `critic_only`, because a per-settlement stream would expose per-exposure realized amounts, which L-16 reserves for `qual:admin` |
| FE4-05 | FIXED | K-3 P4:245-248: agent-visible stream ids come from (campaign, cluster, process, event) only, and member-law cache lookups are constant-time and unobservable. K-7 P4:262-263 names the member key sealer-internal. FX-NONINT-01 checks both (P4:280; reg P4:2293) | Confirmed: K-7 keyed streams on the member, against K-3 |
| FE4-06 | FIXED | GATE-CEGIS-01(b) P4:1130-1137 is now a paired NI test against uniform search on the same planted instances: LB > −m_cegis, default 0.05 (OPEN-GYM-10 P4:1221; reg P4:2223). Seeds 171 / 1,234 / 524 give power 0.80 at zero difference. The old k/20 rule is withdrawn with its pass odds, and the redundant "≥ 0.90" clause is dropped | Verified: uniform p 0.9642/0.4744/0.1203; required k 20/10/3 of 20; P(pass) 0.1049 at uniform and 0.4501 at min(1, 64ℓ) (narrowest leg 0.4812). Seeds = ((z.95 + z.80)/0.05)²·2p(1−p) = 170.7, 1,233.3, 523.3 |
| FE4-07 | FIXED | ADR-GYM-08 P4:110-111 and GATE-GYM-DESIGN-01 P4:1148-1149 now read median 1.18–1.26× and mean 1.38–1.44× of fixed n | Verified: 183/155 = 1.181, 196/155 = 1.265, 214/155 = 1.381, 223/155 = 1.439; 321/155 = 2.071, 322/155 = 2.077, 145/69 = 2.101. P4 never carried "185 vs 88"; that part of the finding belongs to the lead, P2 and App D (L-02) |
| FE4-08 | FIXED | §27.15 P4:822-825: the C = 4 multipliers are labelled, union bound 2.10/3.39/3.98/5.95× and independence 2.06/3.33/3.92/5.87×. P4:832-835: the NI legs under the union bound are 402 / 1,605 (5,217) / 6,418 per leg (19,656); under independence they are 393 / 1,569 (5,100) / 6,276 per leg (19,221). "Total" is defined | Verified: union power 0.95 gives 2.102/3.393/3.983/5.948 and n 401.07→402, 1,604.29→1,605, 6,417.14→6,418. Independence power 0.94574 gives 2.055/3.334/3.919/5.870 and n 392.23→393, 1,568.92→1,569, 6,275.67→6,276. FE4-08 wrote "6,417 per leg", but the ceiling is 6,418, the value its own 19,656 total implies |
| FE4-09 | FIXED | GATE-GYM-POWER-01 P4:1043-1047 (reg P4:2159). The per-member pilot uses BL-C4 as the registered stand-in candidate against BL-C2a, BL-C4a and BL-C3 plus the late-minutes leg, which measures all 16 contrasts. Transfer to any other candidate is ASSUMED, at the 90% UCB | Confirmed: the pilot measured one contrast while the gate sizes on the minimum of 16 |
| FE4-10 | FIXED | `CertScope` P4:352-355: the CAP-CEGIS condition applies to every basis except `Coverage`. `Coverage` carries `cegis: None` and covers only its finite set. GATE-CON-BL-01 cites this (P4:907-909) | Confirmed. Chose FE4-10's first option: a finite support tested in full needs no search |
| FE4-11 | FIXED | GATE-SEAL-01 is staged at P4:1034-1040 (reg P4:2158): M0 covers admission, keys, commitments and transcript; M1 runs the full battery with the inference attacks and FX-NONINT-01. `tasks`, `world describe`, `family show` and `policy check\|compile` are re-tagged [M1] (P4:1001). Note at P4:1010-1011: an M0 sealer refusal whose fix verb ships at M1 carries `fix_cmd: null` (P2 INV-ENV-3) | Confirmed. Applied per L-06. The null-fix note closes the gap the re-tag opens for 601 |
| FE4-12 | FIXED | §28.14 P4:1637-1642: `ratify` moves to [M3]; `revoke\|kill` stay M2. KILL-AUTH-RATIFY-CONC is tagged M3 (P4:1703; reg P4:2207). §28.18 P4:1729 now reads "No ratification is signed until GATE-REVIEW-01-CONC passes". GATE-PERM-01 P4:1679 is staged (reg P4:2188) | Confirmed. Applied per L-21. Design choice: GATE-PERM-01's M2 issuance would otherwise need the M3 verb, so M2 issues Sim permissions through the Sim world's scripted authority (§28.4), and ratification-issued permissions start at M3 |
| FE4-13 | FIXED | §28.5 P4:1456: truck and plant assignment now has conduit `Human` applying a ratified `Configuration` diff, and release is a human act. P4:1458: Load size had the same defect and gets the same fix. Note at P4:1468: L3 `Incumbent{Configuration}` appears only after an OPEN-AUTH-1 statement | Confirmed against INV-OT-1 and CC-2. The Load-size row was an unflagged instance of the same pattern |
| FE4-14 | FIXED | §27.12 P4:658-664: the run-out doubles iff LB(PV_res_lo) < threshold ≤ LB(PV_res_hi), and the test uses LB(PV_res_lo). Also §27.6 P4:302 and GATE-GYM-TERMINAL-01 P4:1119 | Confirmed: both counter-cases hold |
| FE4-15 | FIXED | §29.5 P4:1826-1846 holds the canonical `RefusalExplanation` {retryable, what, where, why, requires_input, fix_hint, alternatives, docs}, plus `FixCmd {verb, argv}` and `Action {verb, argv, why, unlocks}`. Bullet P4:1856; §29.7 P4:1900 cites it; the example's refusal and `next_actions` are regenerated | Confirmed: three lists and two element schemas. Applied per L-25. Design choices: the list is the union of §29.5 and §29.7; `fix_cmd` stays `FixCmd`; wire order is P2's `RefusalBody` first; every field is present, with null for an empty Option |
| FE4-16 | FIXED | 315's fix is now `fconc effect reconcile <key>` with optional `--evidence <ref>` (P4:1608). The §28.14 signature matches (P4:1637) | Confirmed against IR-26 L9. Applied per L-25 |
| FE4-17 | FIXED | GATE-PARITY-01 P4:1964 (reg P4:2193): MCP moves to M2, workbench stays M3. §29.8 P4:1926-1929 states GATE-WIRE-LOSSLESS-01's three stages | Confirmed. Applied per L-07. GATE-AGENT-01's MCP arm stays at M3, since L-07 moves only parity |
| FE4-18 | FIXED | GATE-GYM-VOI-01 P4:1152-1155 (reg P4:2169) and GATE-WORKBENCH-01 P4:1977-1983 (reg P4:2195) now pass on paired decision-value gain, with regret as a diagnostic. Release table P4:1367-1368. OPEN-SURF-3 P4:2010 (reg P4:2233): the material lift is a dollar gain fixed before testing | Confirmed: regret_A − regret_B = V_B − V_A, so the gain needs no oracle. Applied per L-22. For the workbench the gain is per task, since "per dollar" fits VOI only |
| FE4-19 | FIXED | GATE-GYM-FOIL-01 → KILL-GYM-CTRL (P4:1064). The new kill at P4:1183-1191 carries class, quarantine, fallback, residual exit and reentry per IR-21. KILL-GYM-ACC is B6 futility only (P4:1182, P4:596). New id **KILL-GYM-CTRL**, reg P4:2199 | Confirmed. Applied per L-15. `rg '^KILL-GYM-CTRL '` finds no other part |
| FE4-20 | FIXED | NC-GYM-1's class reads "— (NC-*)" (P4:530); key P4:532-535; §27.13 P4:735; the gate text grants the exemption; reg P4:2272 | Confirmed. Applied per L-15: NC-* carries an expected-outcome row and is exempt from 647 |
| FE4-21 | FIXED | P4:341-342 now reads "seven groups of three" | Verified: L8 plus foldover; the 21 two-factor interactions form 7 alias groups of 3; every main effect is orthogonal to every 2FI |
| FE4-22 | FIXED | GATE-POST-01 P4:1082-1089: X_c is not predictable; λ_c is, fixed at cluster admission. E[X_c \| F_admission] = 0 by the tower property. `MonitorSpec` now reads "predictable bets" | Confirmed. P2's `MonitorSpec` was already correct, so P2 needs no change |
| FE4-23 | FIXED | Rung L0 is "observe and compute only; no effect leaves any world" (P4:1339). P4:1345-1347 adds that Sim acts at every rung and what Replay's L0 means | Confirmed |
| FE4-26 | FIXED | P4:755-760: owning parts state the classes; P4 registers the spine's foils (§S13.3 list); owners register only their own new foils | Confirmed: the ownership was circular. Applied per L-20 |
| FE4-27 | FIXED | P4:869-871: 12.096 B is "20 hooks plus one epoch, 20 days", and 3.456 B is "5 hooks plus one epoch, 20 days" | Verified ×1,200×12,000×2/10⁹: 21×20 = 12.096, 20×20 = 11.52, 6×20 = 3.456, 5×20 = 2.88, 11×30 = 9.504, 3×(6×20) = 10.368 |
| FE4-28 | FIXED | P4:1457 now reads "quote life < the 900-s veto window" | Confirmed: the class's veto window is 900 s (FX-ENV-EX-01) |
| FE3-04 | FIXED | Reg P4:2266, FOIL-MKT-GOUGE: `DominatedUnderFixture`; a reaction gain maps through FenceEligibility, with RestrictivePair Block 707 and one-sided or Indeterminate Hold 713 | Confirmed against P3C ADR-FENCE-04 and INV-FENCE-6; the §27.13 table row was already right. Applied per L-20. The row is 147 characters, kept whole so it carries L-20's mapping; P3C's register rows are of similar length |
| FE3-13 | FIXED | P4:700-703 now lists PX-ACC-25/26 (§25.9), PX-MKT-01…05, PX-REG-01…04, PX-CO2-01/02, plus a clause covering the other parts' PX-<AREA> rows | Confirmed against P3C's register (2120-21, 2182-85, 2240-41, 2348). P3A's PX-MILL, SILO, TERM and SCM rows were also unlisted; APP H puts all PX-<AREA> rows in exploits.toml |
| FE1-06 | FIXED | Same edit as FE4-11: GATE-SEAL-01 is staged in P4 §27.22 (P4:1034-1040; reg P4:2158) | Confirmed. The §41.1 and §41.2 listing is the lead's |
| L-26 (FE2-06, P4 part) | FIXED | FX-ENV-EX-01's `epistemic` is regenerated in struct order (P4:1806-1809): `states`, `uu: null`, `calibration: "NotAssessed"`, `families`, `absence`, `determinations`. Explanation P4:1848-1852; negative variants extended P4:1868 | Confirmed: the old example lacked five non-optional fields. Design choice: `"NotAssessed"` uses the unit-variant string spelling (as `"Derived"` and `"NotCombinable"` do), and `uu` is null, as `tenant` and `occurrence` are. No `flips_if` is needed because `uu` is null |

Not P4 changes: FE4-01 needs none (L-01: the lead amends IR-07; P4 keeps its text). FE4-24 and FE4-25 go to the
P3B fixer.

## Cross-part requests

1. **Lead, §41 / P7:**
   - Stage GATE-SEAL-01 at M0 (admission, keys, commitments, transcript) and at M1 (full battery with
     FX-NONINT-01).
   - The gym verbs `tasks`, `world describe`, `family show` and `policy check|compile` are now [M1].
   - Move GATE-PARITY-01's MCP leg to M2 and keep the workbench leg at M3 (P7:117).
   - Move KILL-AUTH-RATIFY-CONC and `fconc-authd authority ratify` to M3 (P7:103 lists the kill under M2).
   - Add KILL-GYM-CTRL to the M1 kills.
   - Stage GATE-PERM-01 at M1 (verify), M2 (Sim issuance) and M3 (ratification-issued).
2. **Lead, P01 BET-2 and P6 PM-CON-06:** point control-audit failures at KILL-GYM-CTRL. KILL-GYM-ACC is B6
   futility only (L-15).
3. **P2:**
   - (a) P2:1282-1286: replace the comment "(what, why, fix_hint, docs, requires_input)" and `Action /* cmd, why,
     unlocks */` with a citation of P4 §29.5's `RefusalExplanation` {retryable, what, where, why, requires_input,
     fix_hint, alternatives, docs} and `Action {verb, argv, why, unlocks}`; `fix_cmd` is `FixCmd {verb, argv}`.
   - (b) P2:1479: add the optional `--evidence <ref>` flag to `fconc effect reconcile <key>`.
   - (c) FX-ENV-EPI-01: use P4's spellings, `"calibration":"NotAssessed"` and `null` for an empty Option, so
     the two fixtures agree.
   - (d) P2:430: stage GATE-WIRE-LOSSLESS-01 (L-07).
4. **P3C:**
   - Apply FE4-14's flip rule where §27.12 is mirrored (P3C:1801, P3C:1991): double iff LB(PV_res_lo) <
     threshold ≤ LB(PV_res_hi), and test on LB(PV_res_lo).
   - State FOIL-MKT-GOUGE's class in §22.9 prose and add no register row (L-20).
   - State FOIL-CAP-LIQ's class in §26.9; P4 keeps its register row.
5. **P3B:**
   - State the classes of FOIL-ACC-FLOOR and FOIL-ACC-SREC in §20, with no register rows (FE3-14, L-20).
   - Optionally extend INV-QUAL-2 with "per-exposure detail is `qual:admin` only (P4 §27.21)" (L-16).
   - Also FE4-24 and FE4-25.
6. **P5A:** stage GATE-WIRE-LOSSLESS-01: M0 the CLI and the JS codec through FC's decoder, M2 `fconc-mcp`, M3
   workbench payloads (L-07; P5A:1985).
7. **P5B:** GATE-OBS-01 shares GATE-GYM-VOI-01's paired statistic, so restate it on paired decision-value gain
   per $ and per day, with regret as a diagnostic. Reword BET-OBS-1 as L-22 says.
