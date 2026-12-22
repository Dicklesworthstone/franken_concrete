# R9. A named kiln with published shell temperatures (BD-111, step 1)

Written on 2026-12-22 by a research agent for plan §44.24, and kept as it was delivered, less its local file paths.
The session that asked for it checked Table 20 of the 2017 paper (the 60 shell temperatures) and Table 19 against the
paper's own text; nothing else here was read a second time. The papers are not in the repository, because their rights
are reserved or unknown. SHA-256 of the main one: `d9838a6a1a8b2023313ccc289a982e75df021e7e4258983770b7681997f1452e`.

**Recommendation:** use the Elizabeth Cimentos kiln (Alhandra, Paraíba, Brazil). It has 60 printed shell temperatures, one per metre, with ambient temperature, wind, chemistry, gas flows and a plant heat balance. The runner-up, Mugher line 3 (Ethiopia), is close. It has only 7 temperature zones, but it prints slope, rpm, the fuel split and which end is x = 0.

**Main limit:** neither source gives the refractory lining or the shell thickness. The shell profile can therefore calibrate a lining/coating resistance, but it is not a blind test of one. No US or Canadian dry kiln with an openly printed profile was found.


## A. Ranked candidates

| # | Kiln | 1 Geometry | 2 Operating point | 3 Shell T against distance | 4 Ambient / wind |
|---|---|---|---|---|---|
| 1 | Elizabeth Cimentos, Alhandra, Brazil | L and D only | Nearly full; fuel split and kiln-inlet meal temperature not printed | **60 points, printed** | Yes / yes |
| 2 | Mugher Cement, line 3, Ethiopia | L, D, slope, rpm | Good | 7 zones × 3 readings, printed, x = 0 stated | Yes / yes |
| 3 | Semen Indonesia, Tuban, kiln RKC III | L, inside D | None seen for this kiln | 8 bins of 10 m, every 30 min for 24 h | Not seen |
| 4 | Unnamed plant, Minas Gerais, Brazil | L, radii, brick, coating, steel, k values | None | Plot only | Ambient only |

**1. Elizabeth Cimentos**
- **Main source:** Mochizuki, V. de L., *Balanço térmico do forno rotativo e do resfriador da fábrica Elizabeth Cimentos Ltda.*, undergraduate final paper, Universidade Federal da Paraíba (UFPB), 2017, 55 pp.
  - Record: https://repositorio.ufpb.br/jspui/handle/123456789/13534
  - PDF: https://repositorio.ufpb.br/jspui/bitstream/123456789/13534/1/VLM01122017.pdf
  - Rights: "Acesso aberto". The site footer reserves all rights unless indicated otherwise, and I found no CC licence.
  -
- **Same kiln, supplement 1:** Silva, V. M. da, *Avaliação do efeito de parâmetros de processos nas características microestruturais do cimento Portland*, master's dissertation, UFPB, 2019.
  - PDF: https://repositorio.ufpb.br/jspui/bitstream/123456789/19279/1/VilmarManoelDaSilva_Dissert.pdf
  - Rights: CC BY-ND 3.0 BR.
- **Same kiln, supplement 2:** Diniz, D. P., *Influência da cristalinidade e finura da sílica na estrutura da alita*, master's dissertation, UFPB, 2019.
  - PDF: https://repositorio.ufpb.br/jspui/bitstream/123456789/19280/1/DegmarPeixotoDiniz_Dissert.pdf
  - Rights: CC BY-ND 3.0 BR.

**2. Mugher**
- Feleke Bayu, *Energy Audit in Mugher Cement Enterprise (MCE)*, MSc thesis, Addis Ababa University, June 2014.
- PDF: https://etd.aau.edu.et/bitstreams/a7bdd63b-cd23-484e-baba-7bd458f447b5/download
- Licence not determined. PDF page = printed page + 9.

**3. Tuban**
- Student field-work report, UPN "Veteran" Jawa Timur, chapter IX. Author not recorded and licence not found.
- PDF: https://repository.upnjatim.ac.id/45940/9/21031010054-BAB%209.pdf
-

**4. Minas Gerais**
- P.H.G. da Silva et al., "Numerical analysis of the thermal profile inside the wall of a rotary cement kiln", *Cerâmica* 66 (2020) 496–506.
- https://www.scielo.br/j/ce/a/q3bmLJHsHhZy4wcmMdfWT3s/
- Licence text not found in the PDF.

## B1. Elizabeth Cimentos: all numbers

Pages are the printed pages of the 2017 paper unless marked. The process is dry: 5-cyclone tower, calciner, and grate cooler with 7 fans. Measured 15 February 2017 (p.38). A repeat on 9 March 2017 gave "similar conclusions" (p.53), but its data are not printed.

**Geometry and ambient (Table 19, p.46)**

| Item | Printed |
|---|---|
| Kiln diameter | 4 m (inside or outside not stated) |
| Kiln length | 60 m |
| Ambient | 30 °C |
| "Velocidade do ar" | 3 (no unit; Eq. 3 defines V in m/s) |
| Slope, rpm, shell thickness, refractory by zone, k values, coating, tyres, maker | **not given** |

**Shell temperature (Table 20, pp.46–47).** Pyrometer, one point per metre (pp.32, 45). Format is point in m: °C. I checked every row against the page images.

- 1:100, 2:103, 3:133, 4:165, 5:171, 6:200, 7:307, 8:278, 9:249, 10:244
- 11:244, 12:229, 13:220, 14:258, 15:244, 16:276, 17:262, 18:284, 19:267, 20:268
- 21:256, 22:244, 23:255, 24:267, 25:307, 26:236, 27:309, 28:309, 29:283, 30:239
- 31:238, 32:237, 33:237, 34:236, 35:238, 36:238, 37:232, 38:235, 39:234, 40:216
- 41:220, 42:212, 43:211, 44:200, 45:212, 46:214, 47:158, 48:210, 49:209, 50:207
- 51:207, 52:203, 53:207, 54:203, 55:206, 56:200, 57:200, 58:200, 59:200, 60:200

The mean is 227.1 °C (my calculation).

**x = 0 is NOT stated in the source.** I infer the discharge/burner end:
- The hot, irregular stretch is at 7–29 m, followed by a smooth fall to 200 °C.
- Silva (p.7) puts the burning zone in about the final third of the kiln, which agrees.

**Operating point (Table 6, p.38)**

| Item | Printed |
|---|---|
| Clinker | 2901.6 t/d |
| Meal feed | 195 t/h (214.5 t/h with 10 % tower dust, 19.5 t/h) |
| Coke, kiln + calciner | 10.5 t/h |
| LHV / HHV | 8369.5 / 8555 kcal/kg |
| Specific heat | 726.88 kcal/kg clinker |
| Meal / meal transport air | 76.71 °C / 74 °C |
| Cooler excess air | 227 °C |
| "Temperatura do Gás Saída da Torre" | 895.74 °C |
| Clinker | 100 °C |
| Meal/clinker | 1.7741935 |

**Chemistry, % (Table 7, pp.38–39)**

| | SiO2 | Al2O3 | Fe2O3 | CaO | MgO | K2O | Na2O | SO3 | P2O5 | LOI |
|---|---|---|---|---|---|---|---|---|---|---|
| Meal | 13.4 | 3.1 | 1.9 | 41.8 | 2.1 | 0.5 | 0.0 | 0.5 | 0.2 | 36.5 |
| Clinker | 20.8 | 4.9 | 2.8 | 65.7 | 3.1 | 0.8 | 0.0 | 1.2 | 0.4 | 0.2 |

My derived clinker ratios are LSF 99.8, SM 2.70 and AM 1.75.

**Fuel (Table 9, p.39):** petcoke with volatiles 12.5 %, moisture 6.0 %, ash 0.3 %. Ultimate analysis: C 91.5, H 3.7, S 2.8, N 1.9, O 0.0. Theoretical LHV is 8282.6 kcal/kg.

**Air and gas**

| Stream | Printed | Source |
|---|---|---|
| Minimum air | 9.20072 Nm³/kg coke (also 9.1823) | T10, p.40 |
| Excess air | 15 % | T10, p.40 |
| Kiln inlet gas | O2 4 %, CO 0.01 %, CO2 19 % (calculated) | T11, p.41 |
| Total air entering kiln | 61,616.23 kg/h = 0.5096462 kg/kg | T11 |
| Primary air, external | 73 °C, 1880.542 kg/h, 304.780 m/s | T12, pp.41–42 |
| Primary air, tangential | 75 °C, 1169.111 kg/h, 222.335 m/s | T12 |
| Primary air, central | 48 °C, 284.928 kg/h, 299.478 m/s | T12 |
| Coke transport air, kiln / calciner | 71 / 76 °C, 2296.545 / 3191.756 kg/h | T13, p.42 |
| Primary air share; flame momentum | 10.43 %; 1886.24 %·m/s | T14, p.43 |
| Exhaust gas | 323 °C, 194,946.2 Nm³/h, 288,267 kg/h, 2.384342 kg/kg | T15, pp.43–44 |
| Cooler air, 7 fans | 29.4 °C, 255,318.8 kg/h, 2.111818 kg/kg | T16–17, pp.44–45 |
| Cooler excess air | 121 °C, 122,657 kg/h, 1.01453 kg/kg | T18, p.45 |
| **Secondary air** | 0.51 kg/kg at **1133 °C** | T24, p.50 |
| **Tertiary air** | 0.59 kg/kg at **999 °C** | T24, p.50 |

The fuel split is not printed. Working back from the kiln air equation gives about 4,504 kg/h coke to the kiln, or about 43 % (my inference).

**Kiln-system heat balance, kcal/kg clinker (Table 23, pp.49–50)**

| In | | Out | |
|---|---|---|---|
| Combustion | 760.476 | Reaction (491.92 in T8, p.39) | 491.923 |
| Meal | 29.066 | Exhaust gas, 323 °C | 180.929 |
| Cooler air | 14.757 | Cooler excess air, 278 °C | 68.647 |
| Fuel sensible | 1.627 | Clinker, 160 °C | 31.142 |
| Primary air | 0.852 | Kiln shell | 28.454 |
| Calciner transport air | 0.515 | Tower / cooler shell | 5.777 / 0.419 |
| **Total** | **807.292** | **Total** | **807.292** |

**Cooler balance (Table 24, p.50), kcal/kg**
- In, total 455.477: clinker at 1450 °C 383.235; clinker dust (0.15 kg/kg) 57.485; air 14.757.
- Out: secondary air 151.960; tertiary air 152.679; excess air 68.647; clinker 39.744; dust 42.028; shell 0.419.
- Efficiency 79.5 %. Cooler area by fan (T26, p.52): 1.74, 3.54, 8.9, 8.9, 11.8, 11.8, 13.8 m².

**Extra data for the same kiln from the two dissertations.** These cover January 2017 to March 2019, not the measurement day.

| Item | Value | Source |
|---|---|---|
| Meal temperature entering kiln | "em torno de 1000 °C" (general statement) | Silva p.7 |
| Clinker leaving kiln | 1200 °C (general statement) | Silva p.8 |
| Degree of calcination at kiln inlet | Most common bin 97–98 %; text range 89 to 100 % | Silva Fig. 14, p.21 |
| Kiln residence time | Most common bin 18–19 min; **calculated by formula, not measured** | Silva Fig. 15, p.22 |
| Residence time | "20 minutos … aproximado" | Diniz p.31 |
| Kiln-inlet meal SO3 | varies 1.50–2.50 % | Diniz p.28 |
| Burning-zone temperature | Mostly 1150–1250 °C bins | Silva Fig. 16, p.22 |

Residence-time counts, read from plot, ± 20: ≤17: 15; 18: 240; 19: 570; 20: 120; 21: 75; 22: 50; above: 35. I read each bin label as its upper limit.

## B2. Mugher line 3: all numbers

**Shell temperature (Table 4.15, p.40).** x = 0 is the kiln **outlet**, stated in the text.

| Zone from outlet (m) | °C, three readings |
|---|---|
| 0–6.58 | 311, 311, 311 |
| 6.58–16.05 | 405, 404, 405 |
| 16.05–26.55 | 365, 362, 371 |
| 26.55–35.25 | 375, 375, 373 |
| 35.25–44.53 | 308, 307, 305 |
| 44.53–53.53 | 309, 308, 306 |
| 53.53–58.78 | 259, 259, 258 |
| 58.78–66 | not in table; the calculation uses 473.15 K |

**Geometry and operating point**

| Item | Printed | Source |
|---|---|---|
| Kiln; inclination; maximum rpm | Φ4.4 × 66 m; 3.5 %; 4 | T4.12, p.36 |
| **Actual rpm** | 3.85–3.86, average 3.855 | T4.2, p.24 |
| Kiln / precalciner fuel | 3892 / 6634 kg/h | T4.2 |
| Clinker, five samples | 142, 139, 133, 126, 114; average 130.8 t/h | T4.2 |
| Feed; moisture | 210 t/h; 0.6 % | T4.13, p.37 |
| Heavy fuel oil heating value | min 9500 kcal/kg (spec); **10,760 used** | T4.3, p.25; p.55 |
| Ambient; wind | 25 °C; about 1.5 m/s | T4.13; text |
| Altitude; pressure | 2468 m; 0.74 bar | text |
| Primary air | 48 °C, 11,460.8 Nm³/h | p.55 |
| Secondary + tertiary air | 130,635 Nm³/h, 60 % tertiary; temperatures not given | text |
| Preheater exit gas | 185,866 Nm³/h, 350 °C | text |
| Cooler vent | 62,849.5 Nm³/h, 450 °C | text; T4.13 |
| Fuel / clinker out | 110 °C / 310 °C | T4.13 |
| Preheater dust | 4.32 % of feed | T4.13 |
| Material temperature C6, C5, C4, C3, C2, C1A, C1B | 856, 691, 567, 529, 486, 325, 332 °C | p.37 |
| Calcination in precalciner | "about 95%" | text |
| Kiln inlet O2 | about 4.45 % (T4.5); 3.93 % (T4.6) | |
| Refractory, shell thickness | not found; "brick" and "refractory" appear only in passing | |

**Chemistry, %.** Raw meal is the average of Table 4.11, which is mislabelled as clinker. Clinker is four samples from Table 6.1 (p.80).

| | CaO | SiO2 | Al2O3 | Fe2O3 | MgO | SO3 | Na2O | K2O |
|---|---|---|---|---|---|---|---|---|
| Raw meal | 42.5 | 13.026 | 3.68 | 2.14 | 0.70 | 0.25875 | 0.08125 | 0.05 |
| Clinker 1 | 66.23 | 22.34 | 5.06 | 3.32 | 1.01 | 1.15 | 0.12 | 0.42 |
| Clinker 2 | 66.54 | 22.06 | 5.05 | 3.61 | 1.01 | 1.29 | 0.12 | 0.44 |
| Clinker 3 | 66.26 | 21.84 | 5.06 | 3.51 | 1.01 | 1.15 | 0.12 | 0.43 |
| Clinker 4 | 65.67 | 23 | 4.98 | 3.42 | 1.01 | 1.12 | 0.12 | 0.42 |

Free lime is 1.68, 0.84, 1.12, 0.7 %. Printed ratios are AM 1.45, SM 2.57 and liquid phase 25.6 %.

**Heat balance (Tables 4.21–4.22, pp.54–56), kcal/kg clinker**
- Out, total 905.4: clinker formation 369; exit gas 198.54; radiation and convection 156.8; clinker 84.54; cooler exhaust 79; moisture 6.654; dust 5.18; incomplete combustion 4.2906.
- In, total 906.52: combustion 903.8; fuel sensible 2.06; primary air 0.6176.

## B3. Tuban and Minas Gerais profiles

**Tuban RKC III (Table IX.2, pp.94–97).** 80 m long, inside diameter 5.6 m. These are 24-hour means of the printed hourly means (my calculation). The x = 0 end was not stated anywhere I read.

| Bin (m) | 0–10 | 10–20 | 20–30 | 30–40 | 40–50 | 50–60 | 60–70 | 70–80 |
|---|---|---|---|---|---|---|---|---|
| °C | 350.5 | 336.3 | 338.2 | 368.8 | 380.4 | 353.6 | 296.5 | 232.9 |

One printed 256,00 in the 50–60 m bin looks like a typo for 356.

**Minas Gerais.** 60 m long, x = 0 at the flame end. Radii are 1.4 / 1.5 / 1.9 / 2.0 m: coating 0.1 m, magnesia-spinel brick 0.4 m, steel 0.1 m. Conductivities are steel 13.4, brick 4.0, coating 0.5 W/m·K; emissivity 0.54; ambient 298.15 K (Table II).

Fig. 10a (p.503), **read from plot, ± 8 °C, ± 0.5 m**:
- 0:316, 1:317, 2:321, 3:330, 4:336, 5:262, 6:257, 7:329, 8:267, 9:238, 10:252, 12:226, 14:198
- 16:183, 18:160, 20:175, 22:180, 24:220, 25:280, 26:219, 28:290, 30:284, 32:281, 34:265, 36:217
- 38:268, 40:274, 42:220, 44:184, 46:190, 47:156, 48:180, 49:232, 51:222, 53:216, 55:195, 57:222, 59:238, 60:219

Fig. 10b redraws the measured shell curve of Mastorakos et al. 1999 (about 83 m). It is the only open copy of that data I found.

## C. Residence time

**Formula:** t = 1.77·√A·L / (S·D·N), with t in minutes, A = repose angle in degrees, S = slope in **degrees**, N = rpm, and L and D in the same unit.

- **Used for the Elizabeth kiln:** Silva Eq. 2, p.7. It is printed without units, and the values of slope, repose angle and rpm are not given.
- **Printed check with units:** "Appendix B, Combustion Chamber Residence Time Calculations", hosted by US EPA. It cites Allis-Chalmers Bulletin 22b 1212-2 and Perry's, and describes a hazardous-waste kiln, not a cement kiln.
  - Inputs: A 10°, L 32.8 ft, D 9.67 ft, S 2.291°, N 0.20 rpm gives **41 min**. I recompute 41.4.
  - Also 0.15 rpm: 55; 0.25: 33; 0.30: 28; 0.50: 17 min.
  - Stated range: slope 0.596–2.98°, fill 0.060–0.125.
  - https://www.epa.gov/system/files/documents/2026-02/appendix-b-residence-time-calculations-06-jan-26.pdf

**Measured in real cement kilns (La-140 tracer):** Ube Industries, *Radioisotopes* 13(4), 1964, 293–298. Both are **wet** kilns with chains.
- https://www.jstage.jst.go.jp/article/radioisotopes1952/13/4/13_4_293/
- Kiln 1: 4.2/3.8/4.2 × 116 m, 3.5 %, 0.97 rpm, 1000 t/d. Kiln 2: 4.8/5.2 × 140 m, 3.2 %, 0.97 rpm, 1630 t/d.
- Half the tracer reached the clinker belt at 150 min in both, including about 20 min from outlet to belt, so about 130 min in the kiln.
- The 1.77 formula gives 160 and 165 min (my calculation, assuming A = 35°, D = 3.9 and 5.0 m). It over-predicts by roughly 25 %.

**My estimates, not printed values**
- Elizabeth: 18–20 min with D = 4 m and A = 35–40° implies S·N = 7.9–9.3 deg·rpm, or about 3.9–4.7 rpm at a 3.5 % slope. Using a smaller inside diameter raises this.
- Mugher: 20–24 min at 3.855 rpm, for A = 35–40° and D = 4.4 or 4.0 m.
- For comparison, a paper on Slite kiln 8 (5.6 × 80 m) prints 25.1 min by Sullivan's equation (doi 10.1021/acs.iecr.5c00704, Table 7).

## D. What is missing, and what was searched

**Missing for Elizabeth:**
- Lining: refractory by zone, coating, shell thickness, inside diameter.
- Mechanical: slope and rpm (only their product can be inferred), tyre positions, shell fans.
- Process on the day: kiln/calciner fuel split, calcination and meal temperature at the kiln inlet.
- The x = 0 end.

**Missing for Mugher:** refractory, shell thickness, secondary and tertiary air temperatures, and a measured temperature for 58.78–66 m.

**Search themes that gave no better kiln:**
- English queries on kiln shell temperature, heat balance and refractory zones.
- US DOE/PCA, UNIDO/USAID, JICA.
- Norcem Brevik, Cementa, DTU/FLSmidth, Finnsementti, PPC, CIMPOR/SECIL.
- East and southern Africa, Ghana, South Asia, Egypt, Jordan.
- Portuguese, Spanish, Turkish and Indonesian queries.
- Elizabeth Cimentos supplier and refractory.

**Opened, no printed shell profile found:**
- Cementa Slite kiln 8 (Chalmers MSc 257463 and the IECR 2025 paper).
- Messebo line 1, Ethiopia: one shell value only, 573 K.
- Keyword scan only: theses or reports from Polimi, Miskolc, Bilecik, UNIFEI, UFMG and TU Delft, plus UNIDO and ECCJ reports.

**Could not open:**
- 403: core.ac.uk, abdn.elsevierpure.com, pureadmin.unileoben.ac.at.
- Bot wall: Western University (the Csernyei thesis), HAL, UNT Digital Library (Bureau of Mines TP 384).
- Timeout, DNS or server error: iasj.rdd.edu.iq, ru.dgb.unam.mx, iptek.its.ac.id, repository.must.ac.tz, arastirmax.com, three UFMG files.
- No open full text found: Engin & Ari 2005, Kabir 2010, Mujumdar & Ranade, Mastorakos 1999. Atmaca & Yumrutaş appeared only on Scribd.

**Leads from your list not searched:** Çamdali 2004, Goshayeshi & Poor 2016, Shahin 2016, Agrawal & Ghoshdastidar 2017, Pieper 2020, Gorog/Brimacombe, Boateng, ECRA/Holcim. One JICA scan (59 pages, no text layer) was downloaded but not read.

**No-repeat rule:** I broke it once. I sent one further request to Western University before noticing its bot wall. I also requested two HAL files in one batch. Neither site was retried afterwards.

## E. Doubts

**Elizabeth**
1. **Shell loss counts convection twice.** It adds radiation, natural and forced convection. The printed total is 3,684,282 kcal/h. Recomputed from the printed temperatures:

   | Terms | kcal/h | MW | kcal/kg clinker |
   |---|---|---|---|
   | Radiation + forced | about 2.78 million | 3.24 | 23.0 |
   | Radiation + natural | about 2.75 million | 3.20 | 22.8 |

   Compare a model with the **temperatures**, not the printed loss.
2. The printed 28.454 kcal/kg does not follow from the printed total. 3,684,282 / 120,900 is 30.47.
3. Points 56–60 all read exactly 200 °C, which looks like an instrument floor or a filled value. Points 1–5 (100–171 °C) are very cool for a discharge end, perhaps from nose cooling. Point 47 (158 °C) is a one-point dip, possibly a tyre. I would leave these out of a fit.
4. The heat balance closes only because combustion heat was solved for: 760.48 against 726.88 kcal/kg from metered coke, a gap of about 5 %. Mass does not close: 4.146 kg/kg in, 4.399 out.
5. The same quantity has different values in different tables:
   - Gas at tower exit: 895.74 or 323 °C. The first is probably gas at the bottom of the tower.
   - Cooler excess air: 227, 121 or 278 °C.
   - Clinker out: 100 or 160 °C.
   - Production: 2901.6 or 2700 t/d.
   - LHV: 8369.5 or 8282.6 kcal/kg.
6. "Secondary air" equals the total kiln combustion air; primary air was not subtracted. The secondary and tertiary temperatures come from the cooler balance table, so do not treat them as measured.
7. The printed natural-convection values do not follow the printed Eq. 2. They match when (T−T0) is not halved. The radiation column implies a constant of 4.306·10⁻⁸, not the 4·10⁻⁸ in Eq. 1.
8. The heat of reaction uses CaO 74.2 % (meal × 1.774), not the clinker analysis.
9. Tower data for cyclone 05 repeat cyclone 01 exactly, so do not use them.
10. Silva's burning-zone temperatures (1150–1250 °C) are well below the 1450 °C used elsewhere. Treat them as a relative pyrometer signal.

**Mugher**
1. The balance mixes two production rates. Its kcal/kg figures correspond to 108 t/h, not 130.8 t/h.
2. Fuel at 10,529 kg/h × 10,760 kcal/kg is 113.3 million kcal/h, but the table prints 97.5 million. At 130.8 t/h that is 866 kcal/kg, not 903.8.
3. The printed kiln shell loss (11,745,689 kcal/h) is unusable. Area was taken as 2πDL, twice the true value; zone 16.05–26.55 m was skipped; and the last zone does not equal the sum of its parts.
4. Diameter appears as both 4.4 and 4.2 m.
5. Clinker output varied from 114 to 142 t/h at constant feed, so the 130.8 average is soft.
6. 60 % of the secondary + tertiary air is about 78,400 Nm³/h, but 73,392 is printed.

**Minas Gerais:** a 0.1 m steel shell and 0.4 m brick look too thick. The related UFMG dissertation uses different conductivities (steel 21, brick 2.7, coating 1.0 W/m·K).

**Suggested use**
- Run Elizabeth as the main case, scoring points 6–55 without point 47.
- Fit one lining/coating resistance per zone and say it was fitted.
- Run Mugher as the second case. Its slope, rpm, fuel split and x = 0 are all printed, so it is the better test of bed motion.
