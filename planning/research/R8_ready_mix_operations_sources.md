# Sourced numbers for the ready-mix day simulation

Written by a research subagent on 2026-12-22 for the closed loop (plan §44.10) and the load on its way (§44.24). "I" is
that agent. The lead has not reread every page it cites. The PDFs stayed on the machine that fetched them, because
several are copyrighted; the links are the record.

**Status labels**
- Everything in sections 1–5 was read on the page or figure by me, unless marked otherwise.
- **[INF]** is my own calculation or chart reading.
- **[2nd]** is a source quoting another source.
- "Not confirmed" items are in section 6 and gaps are in section 7.
- Where no quote is given, the support is the cited table or figure.

**Main results**
- US phase means exist (MIT, 36,000 deliveries), but no US per-phase SDs. Spread has to come from Colombia, Hong Kong or Saudi Arabia.
- I could not download any instance files for the delivery problem. The best open set (Quebec, CC BY 4.0) blocks automated downloads.
- 110 loads / 35 trucks = 3.14 loads per truck per day, against a measured US 3.1.

## 1. Truck cycle

**S1. MIT CSHub, US, 36,000 deliveries, telematics.** "As the Drum Rolls" slides, 21 Sept 2023, slide 4. https://www.concrete.org/portals/0/files/pdf/webinars/ws_F23_ElizabethMoore.pdf. Public PDF, no licence stated.

| Batch | Dispatch | Drive to site | Wait to pour | Pour | Wash | Drive to plant |
|---|---|---|---|---|---|---|
| 6 | 11 | 25 | 19 | 16 | 8 | 29 |

- Values are mean minutes, read from the chart image. They sum to 114, but the slide says 120. Wait-to-wash is about 0.
- "Avg deliveries: 3.1/Day".
- Executive summary, pp. 3–4 (https://cshub.mit.edu/wp-content/uploads/2025/06/CDPExecSummary_01.09.24.pdf): "on average, a CDP takes 120 minutes to deliver a load of concrete".
- No SDs or plant locations are given.
- [INF] Approximate ranges from the violin plots, all right-skewed: batch 1–39, dispatch 1–42, drive out 8–100, wait 0–56, pour 5–60, wash 1–58, return 7–64. Low confidence.

**S2. NRMCA Performance Benchmarking Survey, 2023 data.** 174 producers, 133 M yd³, 33% of US volume. https://www.nrmca.org/wp-content/uploads/Performance_Benchmarking_Survey_and_State_of_the_Industry.pdf. Publicly posted.

| Slides 36–37 | Bottom quartile | Average | Top quartile |
|---|---|---|---|
| Minutes per round trip | 108 | 114 | 117 |
| Miles per round trip | 29 | 28 | 28 |
| Average load, yd³ | 9.7 | 8.5 | 8.5 |
| Total round trips | 563 | 630 | 650 |
| yd³ per truck per year | 5,444 | 5,380 | 5,551 |
| yd³ per driver hour | 3.2 | 3.1 | 2.9 |
| Mixer trucks | 128 | 142 | 104 |
| Plants | 13 | 14 | 9 |
| Delivery cost per driver minute | $1.67 | $1.64 | $1.59 |
| Delivery cost per round-trip minute | $2.79 | $2.41 | $2.35 |

- "Measures average time per roundtrip".
- [INF] Round trips are per truck per year (5,380/8.5 = 633).
- Slide 22, the average producer in 2023, $ per yd³: revenue 159.68, materials 89.01, delivery 32.07. Slide 37 gives
  delivery as 29.42, which is slide 22's figure for 2022.

**S3. NRMCA 2026 Quality Benchmark.** 51 companies, about 51 M yd³, about 14% of the US. https://www.nrmca.org/wp-content/uploads/2026-NRMCA-Quality-benchmark-report.pdf. Publicly posted.
- p. 11 item 30, "Average time per truck between loading and leaving the plant" (mixing, washdown, slump rack). Share of respondents:

| Year | <7 min | 7–12 min | >12 min | No reply |
|---|---|---|---|---|
| 2026 | 14% | 82% | 0% | 4% |
| 2025 | 12% | 71% | 8% | 8% |
| 2024 | 16% | 71% | 6% | 8% |

- p. 8 item 21: jobsite slump or air adjustment on <30% of loads for 80% of respondents, and on 30–60% of loads for 12%.
- p. 8 item 22: rejected at the jobsite, 0.54% of production (0.68% in the 2025 report).
- p. 11 item 31, returned concrete, share of respondents: <0.5% of production 61%; 0.5–1% 12%; 1–2% 10%; >2% 4%.

**S4. NRMCA fleet study, in 2017 slides.** https://nrmca.org/wp-content/uploads/2019/07/UsingFleetBenchmarkingSurveySaveMoney.pdf. "Industry Average is 34% Idle Time" (p. 2); 3.14 mpg (p. 1).

**S5. Colombia, one city, 3 plants.** WSC 2017, Table 1, p. 2408. https://www.informs-sim.org/wsc17papers/includes/files/197.pdf. Public proceedings; sample sizes not stated. Arena fits, minutes:

| Phase | Fit | [INF] mean / SD |
|---|---|---|
| Loading | 4.5+LOGN(4.53,2.83) | 9.0 / 2.83 |
| Sampling | CONT(0.400,1.5, 0.833,2.5, 0.933,3.5, 0.967,5.5, 1,6.5) | – |
| Wash | 0.5+ERLA(0.603,5) | 3.5 / 1.35 |
| Exit | CONT(0.067,0.5, 0.511,1.5, 1,2.5) | – |
| Load, m³ | DISC(0.170,4.5, 0.250,4.95, 0.350,5.85, 0.866,7.0, 0.955,7.5, 1.000,8.0) | 6.4 |

- "the loading times vary between 5 to 20 minutes".
- Order gaps, EXPO mean minutes, hourly from 08h to 16h: 5.4, 5.2, 6, 5.7, 5.1, 5, 5.8, 8.3, 11.7.
- Table 2 (p. 2409) has travel-time fits by 5 distance bands × 8 times of day. Examples:
  - 0–4 km, 07–09h: 9.5+49·BETA(0.623,1.82)
  - 4–8 km, 07–09h: 9.5+ERLA(6.92,3)
  - 8–12 km, 11–13h: NORM(36.4,13.4)
- Some cells are only "Empirical". Site time is not published.

**S6. Hong Kong, one truck.** WSC 2005, Table 2, pp. 2576–77. https://www.informs-sim.org/wsc05papers/322.pdf. "over 89 typical operational days", 187 pours, "266 truckmixer trips". Triangular (min,max,mode):

| Site | km | Trips | Method | Out, min | Return, min | Placing, min/m³ | [INF] modal m³/min |
|---|---|---|---|---|---|---|---|
| 1 | 18 | 20 | pump | 30,42,35 | 20,35,25 | 2.1,4,2.9 | 0.34 |
| 3 | 7 | 66 | pump | 20,32,28 | 18,27,20 | 1.3,3.2,1.6 | 0.63 |
| 9 | 25 | 78 | pump | 35,51,38 | 25,40,30 | 1.9,5.7,2.9 | 0.34 |
| 11 | 38 | 27 | pump | 51,67,57 | 30,45,40 | 1.5,3.9,2.4 | 0.42 |
| 2 | 32 | 13 | crane skip | 39,55,50 | 28,42,35 | 2.9,4.1,3.6 | 0.28 |
| 7 | 6 | 11 | crane skip | 23,38,33 | 18,25,20 | U(5,8) | ~0.15 |
| 10 | 6 | 17 | crane skip | 17,30,22 | 16,25,20 | 2.4,6,4.8 | 0.21 |
| 4 | 6 | 13 | hoist, barrow | 26,41,34 | 17,28,25 | U(4.1,7.6) | ~0.17 |

**S7. Saudi Arabia, one plant, unloading minutes.** KFUPM MSc thesis 2021, Tables 7–19, pp. 40–60. https://eprints.kfupm.edu.sa/id/eprint/142126/1/Thesis%20Final%20Draft%20DV1.pdf. © author, open repository. Raw observations are printed in the thesis.

| Element | 9 m³: n, mean, SD | 10 m³ | 11 m³ | [INF] m³/min if full |
|---|---|---|---|---|
| Column | 30, 17.06, 2.42 | 30, 17.53, 2.24 | 30, 20.48, 2.81 | 0.53–0.57 |
| Beam | 30, 15.68, 2.01 | 30, 17.34, 3.04 | 30, 19.34, 2.85 | ~0.57 |
| Foundation | 78, 10.74, 2.01 | 49, 11.10, 1.33 | 55, 12.23, 1.05 | 0.84–0.90 |
| Slab | 40, 11.54, 1.82 | 40, 13.24, 2.76 | 44, 13.80, 2.81 | 0.76–0.80 |

- [INF] All pumped, because the daily schedules are listed per pump.
- Pooled fits: column Beta-PERT(13.086,16.880,30.388); beam Beta-PERT(10.095,17.171,26.103); foundation Laplace(10.75,1.6434); slab Laplace(12.5,2.5576).
- Travel (mean, SD, range in minutes): 6–12 km 31.6, 4.3, 22–40; 13–18 km 35.4, 4.7, 28–52; 19–30 km 45, 5.5, 32–60.
- "the cancellation rate was about 10%".
- Loading and site waiting are modelled in the thesis, not measured.

**S8. Variability within a pour, 15 real Hong Kong pours.** HKIE Transactions 29(1), 2022. https://www.hkie.org.hk/hkietransactions/upload/2022-03-31/HKIE_Transactions_THIE-2021-0018.pdf. © HKIE, free PDF.
- "A sample of 15 real pours revealed average roughnesses of 30% for J, 47% for the dispatch interval" and 42% for unloading time (J is the journey time).
- Ranges are 17–50%, 25–70% and 13–60%.
- "Roughness" r is a uniform spread of ±r about the mean. [INF] CV = r/√3: journey 17%, dispatch interval 27%, unloading 24%.
- The 20-minute journey and unloading means in that paper are simulation inputs.

**S9. Chute discharge.** NISTIR 7333, p. 16. https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nistir7333.pdf. US government. "to discharge completely is approximately five minutes" for a full truck. This is an estimate, not a measurement.

**S10. Whole-pour rates (not truck discharge rates).** IISTE CER 7(10) 2015, pp. 27–29. https://www.iiste.org/Journals/index.php/CER/article/viewFile/26228/26874
- Lagos, own data: crane and skip 11.24 m³/h, 35 pours.
- [2nd] Pumped: UK 15.5 m³/h (70 pours), West Germany 20.5 (32), Singapore 15.5 (32).
- [2nd] Hong Kong: 17.4 m³/h (154 pours) and craned 12.2 (43).

## 2. Data sets

**D1. Quebec, real company data.** Data in Brief 48 (2023) 109189, https://doi.org/10.1016/j.dib.2023.109189. Data: https://data.mendeley.com/datasets/b78bc94d95/1, **CC BY 4.0**, 269 files, 1.1 MB, MATLAB .mat.
- **Not obtained.** Metadata loaded, but every file returned 403. Someone can use "Download All" in a browser.
- Content: 263 daily instances plus fleet, plants and parameters.
- Order fields: OrderDayID, ClientDayID, Usage, DefaultLoadSize (m³), OrderedQuantity (m³), OrderedTime, ExpectedDeliveryTime, LoadInterval (min), MixCode. Travel matrices are in minutes.
- Fleet table is 8 plants × 24 capacity types. About 24% of trucks are 7.5 m³. The total number of trucks is not stated.
- There are no time windows, only a requested first delivery and a load interval.
- [INF] Orders per day from file names (262 of 263): 5–80, mean 35.3, SD 21.8. These may be size groups.
- **Trap 1:** the 10-minute default unloading time is not measured: "These values are assumptions when data are incomplete or cannot be gathered".
- **Trap 2:** Eq. 4 prints mean loading rate as (max − min)/2, which is a half-range. Check it before using LoadingRates.

**D2. Kinable et al. 2014, synthetic.** Thesis pp. 73–74, https://fspieksma.win.tue.nl/papers/PhDThesis_JorisKinable.pdf
- "Due to the lack of publicly available benchmark data for the CDP, two data sets are created".
- Set A: 64 instances, 10–20 customers, 2–5 trucks. Set B: 128 instances, up to 50 customers and 20 trucks. Up to 4 stations.
- Demand 10–75 in steps of 5; capacity 10–25; processing time = capacity; window = λ·demand with λ 1.1–2.1; time lag 5. Units are abstract.
- The host, https://sites.google.com/site/cdplib/, redirected to a sign-in page. Licence unknown.

**D3. Others**
- Asbach et al.: "the problem instances are inaccessible due to a non-disclosure agreement" (Kinable p. 55).
- Schmid et al.: 27–60 orders (same page). I found no public files.

## 3. Orders, loads and mixes

| Item | Value | Source |
|---|---|---|
| Average load | 8.5 yd³ | S2, slide 37 |
| yd³ per truck per year, 2019–2023 | 5,648; 5,489; 5,808; 5,740; 5,380 | S2, slide 34 |
| Same, 2024 → 2025 | 4,937 → 4,403 [2nd] | vendor page: https://www.materialmotion.ai/resources/the-other-half-of-the-record |
| Volume share, average column | commercial 44, residential 31, roads 11, public works 9, parking 5, flowable fill 2% | S2, slide 35 |
| US totals, 2023 | 400 M yd³, 7,500 plants, 70,000 trucks, "50 million trips" ([INF] 8 yd³/trip) | S2, slide 7 |
| US production, 2024 | 379,149,000 yd³; 75% of cement goes to ready-mix | https://www2.nrmca.org/my.nrmca.org/ProductionStatisticsEmbed/2025ProductionStats04_files/sheet002.htm |
| Mean specified strength, two most common mixes ≤5,000 psi | 4,121 psi (2026), 3,897 (2025), 3,902 (2024) | S3, p. 5 item 11 |
| Plant output, 489 plants | mean 62,207 yd³/yr, range 263–412,066; 81% transit mix, 19% central mix | Table A1, p. 46: https://www.nrmca.org/wp-content/uploads/2022/02/NRMCA_LCAReportV3-2_20220224.pdf |

- **Order size, Saudi plant, one week (S7, Table 6):** 8.82 + Expon(52.93) m³; 83% of orders were 15–160 m³.
- [INF] **US orders are smaller.** An order's last truck is seldom full, so small orders make light loads. If orders were
  exponential and trucks held 10 yd³ (both assumed), the US average load of 8.5 yd³ would mean about 28 yd³ an order. The
  Saudi fit gives more than 70. Weight limits also make loads light, and then orders are larger than this.

## 4. Fresh concrete in the drum

**F1. Texas, 19 real truck loads, Sept 1987, average ambient above 90 °F.** FHWA/TX-89+1117-2. https://library.ctr.utexas.edu/digitized/TexasArchive/phase2/1117-2.pdf. Public state report. 5-sack gravel mix. Load size not found.
- Average concrete temperature 85.5 ±4.5 °F at the start (p. 178).
- Average temperature rise for superplasticizer added at 30 / 60 / 90 min: **1.25 / 3.25 / 6 °F** (Fig. 5.21, p. 177). [INF] This is the rise up to the time of addition.
- No retarder: "an average 69% greater temperature rise during the two hour time period" (p. 178).
- [INF, read by eye from Figs 4.85–4.90, pp. 142–147] Rise of 4.4 °F/h, SD 1.8, range 1.3–8.4, n = 19. No retarder 6.0 (n = 4); retarder 3.9 (n = 15).
- [INF, read by eye from Figs 4.73–4.78, pp. 130–135] Slump in inches @ minutes, before superplasticizer. Water was sometimes added to reach the target slump.

| Mix | Retarder, oz/cwt | Slump @ min |
|---|---|---|
| F4 | 0 | 3.0@20, 1.75@40, 1.5@55 |
| F7 | 0 | 1.75@14, 1.5@22, 1.25@43, 0.5@57 |
| F17 | 0 | 6.0@20, 5.0@37, 4.0@52, 3.5@67, 2.75@87 |
| F5 | 3 | 3.5@22, 2.5@47, 2.5@61 |
| F8 | 3 | 2.5@21, 2.25@41, 1.4@60, 1.0@77 |
| F6 | 5 | 3.0@20, 2.0@40, 1.25@59 |
| F13 | 5 | 3.5@24, 2.75@44, 2.0@59 |
| F19 | 5 | 7.0@31, 5.25@46, 4.75@61, 3.75@76, 3.0@91 |

**F2. Washington State, one plant, real truck mixer, Class 4000.** WA-RD 831.1 (2014), Table 7-4, p. 268. https://www.wsdot.wa.gov/research/reports/fullreports/831.1.pdf. Public report. Slump in inches, mean of 2 tests:

| Drum rpm | Retarder | 5 min | 15 | 60 | 90 | 120 |
|---|---|---|---|---|---|---|
| 4 | no | 3.88 | 3.25 | 2.38 | 1.63 | 0.38 |
| 4 | yes | 4.00 | 3.63 | 1.38 | 0.75 | 0.38 |
| 8 | no | 3.75 | 3.25 | 1.50 | 0.25 | 0.00 |
| 8 | yes | 4.25 | 3.25 | 1.50 | 0.75 | 0.25 |
| 15 | no | 5.38 | 4.25 | 0.88 | 0.00 | – |
| 15 | yes | 5.75 | 3.88 | 0.50 | 0.25 | – |

- Fits for slump ÷ slump at 5 min, t in minutes (pp. 270–273). Valid 5–120 min, and 5–90 min at 15 rpm:
  - No retarder: 4 rpm −44.5+45.5e^(−0.000159t); 8 rpm −0.46+1.54e^(−0.010t); 15 rpm −0.19+1.33e^(−0.022t). R² 99%.
  - Retarder: 4 rpm 0.053+1.10e^(−0.021t); 8 rpm 0.033+1.01e^(−0.026t); 15 rpm 0.0013+1.123e^(−0.041t). R² 99, 94, 99%.
- By revolutions n (p. 304, R² 94%, valid 40–1,350): no retarder −0.095+1.12e^(−0.0022n); retarder 0.045+1.12e^(−0.0039n).
- pdftotext drops the minus signs in these equations. I took them from the page images.
- Lab, by initial temperature (Table 5-1, p. 82), slump at 5/15/60 min at 8 rpm: 71 °F 4.50/5.25/3.50 in; 79 °F 3.75/4.25/2.50 in.

**F3. Riyadh, summer.**
- 80 trucks, 6 plants. ACI Materials Journal 105(5), 2008, abstract only, https://www.concrete.org/publications/internationalconcreteabstractsportal.aspx?m=details&ID=19972: "increased by an average of 1.1 °C (2.0 °F) and slump lost 37% of its initial value during delivery".
- 12 trucks. Table 1, p. 143, https://faculty.kfupm.edu.sa/ee/sbaiyat/events/sec2002/vol3/P137.pdf: air 35–48 °C, concrete on arrival 31–39 °C.

**F4. Cold-weather drop over a 1-hour delivery, ACI 306R-88 §3.8, Eqs 3-6 to 3-8.** © ACI; third-party copy, PDF pp. 6–7: https://www.sarjeants.com/wp-content/uploads/ACI-Cold-Weather-Concrete.pdf

| Vehicle | Drop over 1 h |
|---|---|
| Revolving drum | **0.25(tr − ta)** |
| Covered dump body | **0.10(tr − ta)** |
| Open dump body | **0.20(tr − ta)** |

- tr is the concrete temperature required at the job; ta is the air temperature. Works in °F or °C.
- "proportionally adjusted for delivery times greater than or less than one hour".
- Example: 0.25(50 − 20) = 7.5 °F. Use 0.10 if the drum turns only for initial mixing and at discharge.

**F5. Drum speeds and revolution limits.**
- Caltrans Concrete Technology Manual ch. 4 (2013), PDF pp. 27–28, https://dot.ca.gov/-/media/dot-media/programs/engineering/documents/structureconstruction/ctm/sc-ctm-chpt4-a11y.pdf:
  - "agitating speed is usually between 2 and 4 revolutions per minute".
  - Mixing at least 6 rpm and at most 225 ft/min peripheral speed.
  - Discharge "within 90 minutes, or before 250 drum revolutions".
- NISTIR 7333, p. 16: mixing 4–22 rpm; load limit 63% of drum volume for mixing and 80% for agitating.
- State revolution limits for central-mixed concrete (WA-RD 831.1, Table 2-2, p. 14): 25 states or territories 300; Washington 250; Kansas 200; Minnesota 150.

**F6. ASTM C94/C94M-20.** © ASTM; reprint, PDF pp. 16–20: https://www.pacaweb.org/uploads/documents/SUB-CP1ACICMP_PACA-Apr-Jun-2022.pdf

| Clause | Limit |
|---|---|
| 9.1 | cementitious ±1% cumulative (scale above 30% of capacity) |
| 9.2 | aggregate ±2% individual, ±1% cumulative; ±0.3% of scale capacity for small batches |
| 9.3 | batch water ±1% of mixing water; total mixing water ±3% |
| 9.4 | admixtures ±3% |
| 7.1.3 | slump ≤2 in ±½; >2–4 in ±1; >4 in ±1½ |
| 7.2 | slump to hold for "a period of 30 min" from arrival or initial adjustment |
| 12.5 | "70 to 100 revolutions at the mixing speed designated by the manufacturer" |
| 12.7 | water only on arrival, before discharge, within the design maximum, recorded, then ≥30 revolutions |
| 12.9 | discharge within 1½ h; purchaser may waive if placeable without added water |

**F7. C94 from 2021 on: the 90-minute limit is gone.**
- NRMCA notice, https://www.naylornetwork.com/nrc-nwl/articles/print.asp?aid=672559: "the time limit of 1 ½ hours to discharge has been removed".
- C94-24d §6.1.9, quoted in a California notice (https://hcai.ca.gov/document/pin-82-ready-mix-concrete-placement-times): "If no drum revolution limit is stated by purchaser, the producer shall determine and communicate the limit to the purchaser prior to delivery."
- §6.1.10 says the same for time, and the limit must be on the ticket.
- That California agency still imposes 1½ h and 300 revolutions, of which at most 100 are at mixing speed.

## 5. Yield stress and viscosity against slump

**NISTIR 6094 (1998).** https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nistir6094.pdf. US government. 78 mixtures, BTRHEOM rheometer. Equations checked on page images. s in mm, ρ in kg/m³, τ₀ in Pa.
- Eq. 18 (Hu), p. 43: τ₀ = (ρ/270)(300 − s). Average error 195 Pa over 100–2,000 Pa.
- **Eq. 19, p. 44: τ₀ = (ρ/347)(300 − s) + 212.** "162 Pa average error". Use for slump above 100 mm.
- [INF] At ρ = 2,400: 100 mm → 1,595 Pa; 150 → 1,249; 200 → 904.
- Eq. 20, p. 46, with T = seconds to slump 100 mm: μ = 1.08ρT(s − 175) for 200–260 mm; μ = 25ρT below 200 mm. Average error 66 Pa·s for slumps of 120–260 mm. The unit scaling of ρT is as printed; check it on the page before coding.
- **Plastic viscosity is not a function of slump alone.** It needs the slump time.

**NISTIR 7333, Table 7, p. 31.** One day, one truck, 9 mixes, ICAR rheometer, torque units only. Slump mm / yield N·m / viscosity N·m·s: 38/4.11/0.121; 64/4.66/0.154; 64/2.34/0.126; 70/4.38/0.321; 114/3.04/0.155; 121/2.73/0.105; 152/1.97/0.151; 171/2.65/0.115; 243/1.43/0.086.

## 6. Not confirmed (search summaries only, pages not opened)
- Minnesota LRRB 2011-26: average slump loss 1.7 in.
- 2012 NRMCA fleet survey: average load 7.71 yd³, average full load 9.75 yd³.
- TMMB 100 (truck mixer manufacturers' standard): mixing 6–18 rpm, agitating ≤6 rpm. I found no public copy of the standard.
- De Gruyter eng-2020-0030: unloading 5–20 min.

## 7. Nothing found
- US SDs or fitted distributions per cycle phase.
- Measured discharge rate by chute anywhere, or by any method in the US.
- US share of volume by strength class.
- US order-size distribution.
- A 2022 Economic Census figure.
- An ACI 305 temperature formula.
- An in-truck heating rate tied to air temperature. F1 gives heating against time, with air known only as "above 90 °F".

## 8. Checked on the printed pages for the load model (BD-110)

Written by the session that built `crates/fconc-world/src/load.rs`, from page images and not from extracted text. Only
what the model uses was checked. SHA-256 is that of the copy that was read.

| Used for | Document and page | SHA-256 |
|---|---|---|
| Slump by minute, drum speed and retarder | [WA-RD 831.1](https://www.wsdot.wa.gov/research/reports/fullreports/831.1.pdf), table 7-4, p. 268 | `fb3bacbb362b50d40dfddacc61a1898b5ea623fe2b78530f6a063db2048b41c6` |
| Yield stress | [NISTIR 6094](https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nistir6094.pdf), eq. 19, p. 44; its range, p. 50 | `8dc19770dfffaf905466828b2b6aa52f5614b93b098b7a717d8ad6934c9b48b2` |
| Warming in hot air | [FHWA/TX-89+1117-2](https://library.ctr.utexas.edu/digitized/TexasArchive/phase2/1117-2.pdf), fig. 5.21, p. 177; pp. 48 and 178 | `e1d4f03859c7d9c62760d7622136cc9cb85c5846d9d3fa656ae079863fd2790f` |
| Cooling in cold air | [ACI 306R-88, a hosted copy](https://www.sarjeants.com/wp-content/uploads/ACI-Cold-Weather-Concrete.pdf), eq. 3-6, p. 306R-7 | `aea2ae528657d5464cd0e9193ff41a895d0a3a94731e121280913e35ca3821b9` |
| Weighing and slump tolerances | [ASTM C94/C94M-20 as reprinted by PACA](https://www.pacaweb.org/uploads/documents/SUB-CP1ACICMP_PACA-Apr-Jun-2022.pdf), 7.1.2, 9.1 to 9.4 | `0025400c72cb9a7448a2a7a11003208a2370bbbedb802fa77f6942d19f541ff2` |
| The mix | [NRMCA regional benchmark, V3.0](https://www.nrmca.org/wp-content/uploads/2020/02/NRMCA_REGIONAL_BENCHMARK_Nov2019.pdf), table B5, p. 74, Pacific Northwest, 4000 psi | `6eb8cb78079078c786617641cd5f69b6fc69c43d10eb02711be673a495f653cf` |

- **One row of the slump table contradicts itself.** At 8 rpm with retarder, the inches (F2 above) and the millimetres
  (121, 70, 41, 16, 6) differ. The millimetres give the report's printed R² of 94%; the inches give 96%. The model uses
  the millimetres. For the other five rows, the fits recomputed from the table give 97.8 to 99.9% against 99% printed.
- **The retarder made slump loss faster**, not slower. The report says so itself.
- **Equation 19 was recomputed** from the report's own mixtures (appendices IV to VI, 62 between 100 and 2,000 Pa). The
  average error is 165 Pa against 162 printed.
- **The Texas rise is counted from arrival.** The trucks arrived 10 to 15 minutes after batching. The report does not say
  that its rise starts at that first reading; the steady rates that result (4.3 to 5.0 °F an hour) support it.
- **The mix is an average, not the tested one.** The slump report does not print its field mix.
- **Not found:** any temperature rule for air between 40 and 90 °F. The model gives no temperature there. What water
  does to slump on site was found later (section 9).

## 9. Slump at the site (BD-116)

Read by the session that wrote `crates/fconc-world/src/slump.rs`. SHA-256 is that of the copy that was read.

| Used for | Document and page | SHA-256 |
|---|---|---|
| What water gives back | [FHWA/TX-88+1117-1](https://library.ctr.utexas.edu/digitized/TexasArchive/phase2/1117-1.pdf), figs. 4.1 to 4.4, pp. 45-48; tables 3.1 to 3.4, pp. 32-35 | `1d8a1fe531a564385d97f610bfee9129632cb7b45f4c63716f29e604995482eb` |
| How much water | [NRMCA, CIP 26](https://cdn.zephyrcms.com/96eb9229-5ba3-4614-a548-6c89dd618433/-/inline/yes/cip-26-jobsite-addition-of-water.pdf) (1995, 2014), a hosted copy, p. 1 | `2ab6d4597579a2a38016c9fbc8a1c520ded0b7828e1fedd22987916c2029966d` |
| Loads refused in the industry | [NRMCA Quality Benchmark Report 2025](https://www.nrmca.org/wp-content/uploads/2025-NRMCA-Quality-benchmark-report.pdf), items 3 and 25 | `a1fcc6077eb6a8e1e8435b8d9b6ece34706f3f032c3953c68a2d1f289520d762` |

- **The 18 gains were read off the figures**, because the report prints no table of them. Each marker's height was
  measured in pixels against the axis, and all lie within 0.06 in of a quarter inch, to which slump is read. The
  trucks held 5 or 7 sacks of cement a cubic yard, at 89 to 99 °F, and turned 25 times at mixing speed after each
  addition.
- **A gallon in each cubic yard gave 1.35 in on average**, from 0.35 to 2.8. CIP 26 says about 1, as "a rule of thumb
  that works reasonably well".
- **The loss curve was held against these trucks.** Ten times a truck was tested twice with no water between. On
  average 80% of the slump was left at the second test. The curve in use (WA-RD 831.1, 4 turns a minute, no retarder)
  says 74%, and its other concretes up to 8 turns are further off. Single trucks kept between 50% and 107%.
- **What the industry reports.** 49 companies with 52 million cubic yards, about 14% of US production. The report of
  2025 has 0.68% of their concrete refused at the site, the one of 2024 0.31%, for slump, air, temperature, density,
  time or drum turns together. At 78% of them, fewer than 30% of the loads for tested projects needed water or air on
  site.
- **Not found:** how much water a plant keeps back, how fast drums turn when water is mixed in, and how strictly sites
  refuse a load for its slump. The model assumes 5%, 12 turns a minute, and every load.

## 10. Waiting at the site (BD-099)

Read by the session that wrote `Day::ready` in `crates/fconc-world/src/day.rs`. SHA-256 is that of the copy that was
read. Both papers are under their publisher's copyright, so only the numbers are kept here.

| Used for | Document and page | SHA-256 |
|---|---|---|
| How trucks and crews wait | [Siu, Wong and Anson, HKIE Transactions 29(1), 2022](https://www.hkie.org.hk/hkietransactions/doc.php?id=887), pp. 17-25 | `234378a91c649e72a7398c2f39dbe7a2cbbaf9491a5522a9c73d5c5f5db9e614` |
| What the two shares mean | [Anson and Siu, the same journal](https://www.hkie.org.hk/hkietransactions/doc.php?id=886) | `a94672adf432ebd512d390e8a78b02d5ae3a35163b583a44637d898e0b503571` |

| Hong Kong pours of more than 20 m³, one truck unloading at a time | 118 pours, 1999 to 2000 | 77 pours, 2018 to 2020 |
|---|---|---|
| Share of the pour in which the crew had no concrete, mean | 13% | 24% |
| Pours where it was under 10%, and under 40% | 57%, 95% | 30%, 82% |
| Time that trucks spent waiting and unloading, against the pour's length, mean | 127% | 116% |
| Pours where it was under 150%, and the largest | 80%, 200% | 95%, 179% |
| Pours where trucks waited more than 10 minutes on average | 52% | not given |

- **Small pours.** On 176 pours of less than 20 m³ from the older study, trucks waited more than 10 minutes on average
  on 37%. [INF] Few trucks queue behind each other there, so a site that is not ready is the likely reason. An
  exponential delay with a mean of 10 minutes is longer than 10 minutes 37% of the time (e⁻¹), and the model uses that.
- **What this rests on.** Hong Kong, not the US; one number for the mean; and an assumed shape. Nothing else in the
  tables was used to set the model, so they can test it: `day.py us late match 1 60` prints them beside our days.
- **Getting into place.** A fixed 5 minutes for each truck to get into place was tried too. Then no crew is idle for
  less than 10% of its pour, against 57% of the measured pours, so it was left out.
- **Not found:** any US measurement of how long sites keep trucks waiting because they are not ready. MIT's US mean
  from arrival to pour, 19 minutes (S1), does not say why trucks wait.
