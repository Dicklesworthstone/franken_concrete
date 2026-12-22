# R10. Equations and constants for a dry-process rotary kiln (BD-111, step 2)

Written on 2026-12-22 by a research agent for plan §44.24, and kept as it was delivered, less its local file paths.
What the kiln model uses was checked again when it was coded; see `workers/fsim/reference/kiln1d.py`. The papers are
not in the repository. R9 holds the measurements of the two named kilns.

Coverage is partial. The convection, radiation, gas heat capacity, clinker heat capacity and brick conductivity laws are usable. Kinetics are only tuning-grade, and no full printed gas/bed/wall table for a dry kiln was found.

**Marks**
- [IMG] = I saw the page image.
- [TXT] = extracted text only.
- [WEB] = web page or source code.
- [CALC] = my own calculation.

I used about 62 searches/fetches. Nothing in the repository was changed.

## Traps to read first
1. **Bed speed law is about 7 times too fast if ω is in rad/s.**
   - This is Svensen Eq 18, in section 3. ω's unit is not stated beside it.
   - For their demo kiln with a 40° repose angle, it gives 7.0 times the uniform-depth Saeman value with rad/s, and 1.12 times with rev/s [CALC].
   - Use rev/s there, but keep rad/s in Re_ω.
2. **Do not use Svensen's solid cp table.**
   - It drops terms from the polynomials printed in Hanein 2020.
   - CaO at 1000 K gives 70.8 against NIST 53.7 J/mol·K. Al2O3 gives 222.9 against 124.9 [CALC].
3. **Do not use Svensen's formation enthalpies for C2S or C4AF.** They give both reaction heats the wrong sign [CALC].
4. **The shell convection law in Romero-Valle Eq 13 has no numeric prefactor as printed.** It gives about 94 W/m²K for a 4.4 m shell at 300 °C in still air [CALC], which is far too high, so a factor appears to be missing. I found no source for it.

## 1. Convection
**Sources**
- **S24:** Svensen et al., "A Dynamical Simulation Model of a Cement Clinker Rotary Kiln", 2024, https://arxiv.org/pdf/2405.03200, p3 [IMG].
- **S25:** Svensen et al., "Dynamical Simulation Model of the Pyro-Process in Cement Clinker Production", 2025, https://arxiv.org/pdf/2504.02886, p9 [IMG].
- **M00:** Martins, Oliveira, Franca, ENCIT 2000, https://abcm.org.br/anais/encit/2000/arquivos/s13/s13p28.pdf, PDF pp3-4 [IMG].
- **RV:** Romero-Valle et al., TU Delft Report 13-09, 2013, https://repository.tudelft.nl/file/File_9abc59e4-ccf7-4496-913f-8b884c05bcad, pp3-4 [IMG]. Copyright, no reproduction without permission.
- Licences for S24, S25 and M00 were not checked.

**Gas side (credited to Tscheng & Watkinson 1979; all four sources agree)**
- Gas to bed: h = 0.46 (k_g/D_e) Re_D^0.535 Re_ω^0.104 η^−0.341
- Gas to wall: h = 1.54 (k_g/D_e) Re_D^0.575 Re_ω^−0.292
- Re_D = ρ_g v_g D_e/μ_g
- Re_ω = ρ_g ω D_e²/μ_g, with ω in rad/s
- η = (θ − sin θ)/(2π), with θ the **full** fill angle in rad
- D_e = 2r(π − θ/2 + (sin θ)/2)/(π − θ/2 + sin(θ/2)). This equals 4A/P of the gas space: 3.6125 m both ways for r = 2 m and 13 % fill [CALC].
- M00 Eq 7 prints a different D_e that uses the covered wall area. RV calls θ the "half angle", but its formula needs the full angle.
- Range of validity: **not found**.

**Covered wall to bed: two laws**
- S24 Eq 31 and M00 Eq 10: h = 11.6 (k_s/l_w)(ω r² θ/α_B)^0.3, with l_w = rθ, α_B = k_s/(ρ_s c_p), ω in rad/s.
- RV Eq 16 (credited to Li 2005): h = [χ d_p/k_g + 0.5/sqrt(2 k_b ρ_b c_pb n/φ)]⁻¹, with χ = 0.096-0.198 and φ the central half angle. n is printed as "r.p.m."; SI consistency needs rev/s.
- RV Eq 18, bed conductivity: k_b = (1−e)/(1/k_s + 1/(4σεd_pT³)) + e·4σεd_pT³.
- S24 Eq 28 prints the gas-wall coefficient for wall-to-bed heat, an apparent misprint.

**Shell to air**
- Silva et al., Cerâmica 66 (2020) p501 [IMG, local scielo.pdf]: Nu = 0.027 Re^0.805 Pr^(1/3), for Re 40,000-400,000, with V = rotation × circumference. Printed worked case: Re 145,719, h = 2.9 W/m²K. I recompute 2.906. ✓
- J77 (Jenkins PhD, University of Surrey, 1977, CC BY-NC-SA 4.0, https://openresearch.surrey.ac.uk/esploro/outputs/doctoral/Heat-transfer-in-rotary-cement-kilns/99512497902346), PDF pp 65-67 and 141:
  - Nu = 0.13 (Gr·Pr)^0.33 for Gr 10⁷-10¹².
  - Shell ε = 0.96 − 5.2e-4(t−373) or 0.95 − 4.0e-4(t−273), t in K.
  - Check at 200 °C shell, 5 °C air: recomputed 3106 against printed 3150 kcal/m²h. ✓

**Gas transport values for these laws** (S24 Table IV, p5 [IMG]), at 300 K / 1000 K:

| Gas | k (10⁻³ W/mK) | μ (µPa·s) |
|---|---|---|
| CO2 | 16.77 / 70.78 | 15.0 / 41.18 |
| N2 | 25.97 / 65.36 | 17.89 / 41.54 |
| O2 | 26.49 / 71.55 | 20.65 / 49.12 |
| H2O | 609.5 / 95.877 | 853.74 / 37.615 |

The 300 K H2O entries are for **liquid** water. Do not interpolate from them.

## 2. Radiation
**Exchange laws**
- Gas to surface k (S24 Eqs 39-40, RV Eq 4, M00 Eq 4) [IMG]: Q = σA(1+ε_k)(ε_g T_g⁴ − α_g T_k⁴)/2, valid for ε above 0.8.
- Wall to bed: Q = σ A_w ε_w ε_s Ω (T_w⁴ − T_s⁴). M00 Eq 8 adds a factor (1 − ε_g); S24 and RV do not.
- Ω = L_c/(2(π − X)r), with L_c the bed chord. S24 prints X = kiln inclination ψ; RV prints X = angle of repose.
- Geometry requires X = the **half** fill angle. At 13 % fill that gives 0.348, against 0.250 (ψ) and 0.320 (repose 40°) [CALC].
- α_g = ε_g(T_s) P S sqrt(T_s/T_g), with S = 0.95(2r − h) (S24 Eq 46).

**Surface emissivities**

| Surface | Value | Source |
|---|---|---|
| Bed / refractory / shell | 0.9 / 0.85 / 0.8 | S25 p9 |
| Bed: preheating / calcining / sintering | 0.80 / 0.70 / 0.88 | J77 PDF 169-170 [TXT] |
| Internal surfaces | 0.88 | J77 PDF 169-170 [TXT] |
| Bed / wall | 0.90 / 0.75 | Burman & Engvall, Chalmers MSc 2019, p23 [TXT] |
| Shell | 0.54 | Silva 2020 (R9) |

**Gas emissivity: Smith, Shen & Friedman 1982**
- Printed in Marzouk & Huckaby 2011, https://arxiv.org/pdf/2411.18467, Table 7, p12 [IMG].
- ε = Σ a_i(1 − exp(−k_i pL)), a_i = b1 + b2T + b3T² + b4T³. p = p_H2O + p_CO2, pL in atm·m.
- Range: 600-2400 K, 0.001-10 atm·m, 1 atm total.

| R = H2O/CO2 | k_i | b1 | b2 | b3 | b4 |
|---|---|---|---|---|---|
| CO2 only | 0.3966 | 0.4334e-1 | 2.620e-4 | −1.560e-7 | 2.565e-11 |
| | 15.64 | −0.4814e-1 | 2.822e-4 | −1.794e-7 | 3.274e-11 |
| | 394.3 | 0.5492e-1 | 0.1087e-4 | −0.3500e-7 | 0.9123e-11 |
| 1 | 0.4303 | 5.150e-1 | −2.303e-4 | 0.9779e-7 | −1.494e-11 |
| | 7.055 | 0.7749e-1 | 3.399e-4 | −2.297e-7 | 3.770e-11 |
| | 178.1 | 1.907e-1 | −1.824e-4 | 0.5608e-7 | −0.5122e-11 |
| 2 | 0.4201 | 6.508e-1 | −5.551e-4 | 3.029e-7 | −5.353e-11 |
| | 6.516 | −0.2504e-1 | 6.112e-4 | −3.882e-7 | 6.528e-11 |
| | 131.9 | 2.718e-1 | −3.118e-4 | 1.221e-7 | −1.612e-11 |

- Interpolate linearly in R/(1+R) between 0, 1/2 and 2/3 (Appendix B).
- The R = 2 row is printed identically in Khare et al. 2017, PDF p10 [TXT], https://eprints.whiterose.ac.uk/id/eprint/172110/, CC BY-NC-ND.

**Cross-check at pL = 1 atm·m, R = 1** [CALC]

| T (K) | Smith | Bordbar 2014 | J77 |
|---|---|---|---|
| 1000 | 0.413 | 0.485 | 0.490 |
| 1600 | 0.326 | 0.359 | 0.307 |
| 2300 | 0.221 | 0.229 | 0.214 |

- The Bordbar 2014 coefficients come from source code, not the paper [WEB]: https://ignite.byu.edu/radlib_documentation/rad__wsgg_8cc_source.html. There are 120 constants for H2O/CO2 0.01-4; I did not transcribe them.
- Its pure-gas constants differ slightly from the Bordbar 2020 manuscript, Tables 2-3 [IMG].

**Soot and dust** (J77 PDF 53-58)
- ε = Σ a_n(1 − exp(−K_n L)), K_n = U c_d + k_s,n c_s + k_g,n p.
- For R = 1:

| n | k_g (m⁻¹atm⁻¹) | a | k_s soot (m²/kg) [TXT] |
|---|---|---|---|
| 0 | 0 | 1.00294 − 735.29/T | 1000 |
| 1 | 0.7858 | 0.01125 + 562.50/T | 600 |
| 2 | 13.65 | −0.004877 + 182.93/T | 500 |

- Dust: U = 3/(2 d_p ρ_p). Printed 7.01 m²/kg for 125 µm and 1715 kg/m³; I recompute 6.997. ✓
- Flame emissivity with dust and fuel: 0.8-0.9 (PDF 169).

## 3. Bed depth and residence time
**Saeman ODE**
- Fakt, licentiate thesis, Chalmers 2026, © author, https://research.chalmers.se/publication/552304/file/552304_Fulltext.pdf, p34 [IMG].
- dh/dz = (3 tan θ_r/(4πn)) V̇ [R² − (h − R)²]^(−3/2) − tan β/cos θ_r
- The page prints R, not R²; dimensions require R².
- n is rev/s, V̇ is m³/s, and the start value is the bed height at the outlet.
- Fill = (ε − sin ε)/(2π) with ε the full angle. The thesis prints ε = arccos(1 − h/R), which is the half angle.

**Bed speed** (S24 Eq 18 [IMG])
- v = ω (ψ + φ cos ξ)/sin ξ · πL_c/asin(L_c/2r), with φ = atan(−dh/dz) and ξ the repose angle.
- See trap 1. With rev/s it agrees with uniform-depth Saeman to 1 % at 0.5 % fill, 6 % at 5 % and 12 % at 13 % [CALC].

**Worked example**
- No printed depth profile was found, and no Kramers-Croockewit source.
- The only fully recomputable example is the residence-time one in R9: 41 min printed, 41.4 recomputed.
- Partial check, Fakt pilot kiln (p36): L 2.9 m, R 0.29 m, 300 kg/h, 6 rpm, 3°, average fill 10.54 %, 33 min. Repose angle and bed density were not found. Those figures imply 2043 kg/m³ [CALC].

## 4. Clinker reactions
*Added when the model was coded, from the page itself:* the equilibrium pressure of CO2 over calcite is
4.137e7 exp(−20474/T) atm (T in K). Stanmore and Gilot, "Review: calcination and carbonation of limestone during thermal
cycling for CO2 sequestration", Fuel Processing Technology 86 (2005), Eq. 1, which quotes Silcox et al. Other papers
print 4.083e7; the two differ by less than 1 K here. SHA-256 of the PDF
20656abf1f46ae55cdfc410ef1d64d4fe7696068b14cd9482dd7de173942c0fa.

**Kinetics** (S24 Table I, p4 [IMG]): r = k exp(−E/RT) Π C^α, C in mol/L.

| Reaction | Orders | Spang 1972, 1/hr: k, E (kJ/mol) | Mastorakos 1999, kg/(m³s): k, E |
|---|---|---|---|
| CaCO3 → CaO + CO2 | 1 | 1.64e35, 804.8 | 1e8, 175.7 |
| 2CaO + SiO2 → C2S | 2,1 | 14.8e8, 193.1 | 1e7, 240 |
| CaO + C2S → C3S | 1,1 | 4.8e8, 255.9 | 1e9, 420 |
| 3CaO + Al2O3 → C3A | 3,1 | 300e8, 193.8 | 1e8, 310 |
| 4CaO + Al2O3 + Fe2O3 → C4AF | 4,1,1 | 30e11, 184.9 | 1e8, 330 |

- These are secondary prints; neither original was open.
- S25 p8 calls them "guiding values for tuning". S24 multiplied rates by 5 to 5e6, and S25 by up to 5e10.
- S25 adds C3S → C2S + CaO: 0.09 s⁻¹, 96.58 kJ/mol.

**Heats, kJ/kg of compound (negative = exothermic)**

| Reaction | Rodrigues 2017, p3124 [IMG] | J77, PDF 216 [IMG], converted | Hanein 2020 h(298) [CALC] | S24 ΔHf [CALC] |
|---|---|---|---|---|
| CaCO3 | +1766 | +1767 | – | +1790 |
| MgCO3 | +1188 | +1298 | – | – |
| C2S from oxides | −717 | −716 | −730 | **+740** |
| C3S from oxides | −528 | −528 | −513 | **+487** |
| C3S from C2S + CaO | – | – | +38 | −71 |
| C3A | −15 | −15 | −25 | −82 |
| C4AF | −84 | −84 | −74 | **+84** |

- Rodrigues: https://www.scielo.br/j/aabc/a/WzPw7PVyWYvDC6phTZv8MRj/. The Hanein C4AF figure uses S24's Fe2O3 value.
- Its Spang nomenclature lists C3S +11 and CaCO3 1275 Btu/lb [TXT]. The second is far above 1766 kJ/kg and may be per lb of CaO.
- Temperature windows (Table II): C2S 800-1200 °C; C3A and C4AF 1095-1205; C3S 1260-1455; liquid crystallises 1455-1300.
- **Liquid formation rate and heat: not found.**

## 5. Heat capacities
**Gases and oxides: NIST Shomate** [WEB, no page numbers, rights not checked]
- cp = A + Bt + Ct² + Dt³ + E/t², J/mol·K, t = T/1000. URL pattern: `https://webbook.nist.gov/cgi/cbook.cgi?ID=<ID>&Units=SI&Mask=1` (Mask=2 for solids).

| Species (ID) | Range K | A | B | C | D | E |
|---|---|---|---|---|---|---|
| CO2 (C124389) | 298-1200 | 24.99735 | 55.18696 | −33.69137 | 7.948387 | −0.136638 |
| | 1200-6000 | 58.16639 | 2.720074 | −0.492289 | 0.038844 | −6.447293 |
| H2O (C7732185) | 500-1700 | 30.09200 | 6.832514 | 6.793435 | −2.534480 | 0.082139 |
| | 1700-6000 | 41.96426 | 8.622053 | −1.499780 | 0.098119 | −11.15764 |
| N2 (C7727379) | 100-500 | 28.98641 | 1.853978 | −9.647459 | 16.63537 | 0.000117 |
| | 500-2000 | 19.50583 | 19.88705 | −8.598535 | 1.369784 | 0.527601 |
| | 2000-6000 | 35.51872 | 1.128728 | −0.196103 | 0.014662 | −4.553760 |
| O2 (C7782447) | 100-700 | 31.32234 | −20.23531 | 57.86644 | −36.50624 | −0.007374 |
| | 700-2000 | 30.03235 | 8.772972 | −3.988133 | 0.788313 | −0.741599 |
| | 2000-6000 | 20.91111 | 10.72071 | −2.020498 | 0.146449 | 9.245722 |
| CaO (C1305788) | 298-3200 | 49.95403 | 4.887916 | −0.352056 | 0.046187 | −0.825097 |
| SiO2 quartz (C14808607) | 298-847 | −6.076591 | 251.6755 | −324.7964 | 168.5604 | 0.002548 |
| | 847-1996 | 58.75340 | 10.27925 | −0.131384 | 0.025210 | 0.025601 |
| Al2O3 α (C1344281) | 298-2327 | 102.4290 | 38.74980 | −15.91090 | 2.628181 | −3.007551 |

The Fe2O3 page I fetched showed no Shomate table.

**Clinker phases: Hanein, Glasser, Bannerman 2020**
- https://eprints.whiterose.ac.uk/id/eprint/159379/, CC BY-NC-ND, Tables II-III, printed pp 12-13 [IMG].
- cp = C₋₂T⁻² + C₋₀.₅T^−0.5 + C₀ + C₁T + C₂T², J/mol·K.

| Phase | Range K | C₋₂ | C₋₀.₅ | C₀ | C₁ | C₂ | h(298) J/mol |
|---|---|---|---|---|---|---|---|
| C2S β | 200-1000 | 0 | −2094.286 | 249.689 | 0 | 0 | −2306697 |
| C2S α′ | 950-1750 | 0 | 0 | 161.6203 | 0 | 1.8897e-5 | −2309710 |
| C2S α | 1650-1800 | 0 | 0 | 199.6 | 0 | 0 | −2317614 |
| C3S | 200-1800 | −65259.72 | −2766.085 | 333.9197 | −2.325287e-3 | 0 | −2933130 |
| C3A | 298-1800 | −50.24984e5 | 0 | 260.57952 | 4.79068e-3 | 0 | −3587800 |
| C4AF | 298-1863 | 0 | 0 | 374.42616 | 18.2004e-3 | 0 | −5076016 |
| CaO | 200-1800 | −255577 | −431.99 | 71.6851 | −3.08248e-3 | 0.223862e-5 | −635094 |

- Table III prints 2C₁ and −C₋₂; I converted both.
- At 1000 K: C2S α′ 1.05, C3S 1.07, C3A 0.96, C4AF 0.81 kJ/kg·K [CALC].

**Raw meal and clinker**
- CaCO3, 300-600 K only (S24 p5): 23.12 + 0.2634T − 19.86e-5T². This gives 84.0 at 298 K.
- S25's five-term CaCO3 row gives −1.4 as printed, so its column units are wrong.
- Clinker bulk: 0.26 kcal/kg·°C (J77 PDF 170).
- A bulk raw-meal law, and CaCO3 above 750 K: not found.

## 6. Spreading the burner heat
All J77 values come from a **wet** kiln (45.7 m long, 0.834 m inner radius).
- **Moles, Lain & Shaw** (PDF 147 [IMG]): L_f/d_o = 20.02 + 2.89/(n−1) + 0.39(D² − d_o²)/d_o² − 0.32 U_o/U_a. d_o is the nozzle diameter, D the kiln diameter, U_o and U_a the primary and secondary velocities. Printed results are 8.63 and 11.1 m; I could not fully recompute them because U_o/U_a was not found.
- **Ruhland** (PDF 37 [IMG]):
  - L = d_o √K [3.21(2/3 + B_o) + 3.862 (1/(n_o−1))^0.442 e^(a+b)]
  - K = (ṁ_o+ṁ_a)/[(ṁ_o/ρ_o + ṁ_a/ρ_a)ρ_f]
  - a = 2.12(ṁ_a/ṁ_o)(d_o/(D−d_o))^1.245
  - b = 0.1052(D−d_o)/d_o. The page writes D as "2L".
- **Burnout curve** (PDF 153, read from the plot, ±2), % flame length → % burnt: 0→0, 24→63, 30→74, 33→79, 38→84, 45→87, 100→100. The text gives both "75 %" and "60 %" for the first 30 %.
- **Constant release:** Rodrigues 2017 p3125 uses 326.7 kW/m, tuned by trial and error.
- **Dry kiln (Slite):** maximum flame 2100 °C, flame length 25 m, both model inputs (Burman & Engvall p23 [TXT]).

## 7. Conductivities
**Brick against temperature**
- Eschner, refractories WORLDFORUM 8 (2016) [4], pp 68-70 [IMG], https://www.refractories-worldforum.com/wp-content/uploads/2023/08/11620.pdf, rights not checked.
- λ = e^N · T^n (T in K, λ in W/mK), n = aN + b. One known value fixes the curve: N = (ln λ* − b ln T*)/(1 + a ln T*).

| Group | a | b |
|---|---|---|
| Magnesia | −0.13165 | 0.1295 |
| Corundum | −0.12190 | 0.0880 |
| Bauxite | −0.13160 | 0.0946 |
| Mullite | −0.13860 | 0.0771 |
| Fireclay | −0.12440 | 0.0800 |

- Measured 300-1400 °C. Most deviations are ±3 %, the maximum −12 %.
- Worked example: 5.0 W/mK at 673 K gives N 5.35, n −0.57, mean 5.0 over 300-1300 K. I get 5.356, −0.575 and 5.00. ✓
- Magnesia grades with N below 1.5 hold more than 40 % chrome ore and vary little with temperature. No anchor value for magnesite-chrome or high-alumina kiln brick was found.

**Magnesite-spinel, measured:** US Patent 4,833,109, col. 4 Table I, Example 1 [IMG], converted from BTU·in/(ft²h°F).

| °C | 266 | 404 | 543 | 682 | 821 | 960 |
|---|---|---|---|---|---|---|
| W/mK | 4.59 | 3.55 | 3.36 | 3.49 | 3.71 | 3.72 |

Eschner's magnesia line, anchored at 682 °C, gives 3.18 at 960 °C, about 15 % low.

**Constants used in models (sources disagree), W/mK**

| Source | Steel | Brick | Coating |
|---|---|---|---|
| Silva 2020 (R9) | 13.4 | 4.0 | 0.5 |
| UFMG dissertation (R9) | 21 | 2.7 | 1.0 |
| Alturki & Ficzere 2025, p17 [TXT] | 45 | 2.5 | 2.0 |
| Burman & Engvall 2019, p24 [TXT] | 80.4 | 0.15 | 0.5 |

Alturki & Ficzere (https://doi.org/10.32972/dms.2025.002) print the units as W/(m²°C). Steel and coating against temperature: not found.

## 8. Check cases
**Best dry case: S25 Table 12, p16 [IMG], end segments only.** It is a tuned model, not a measurement.

| °C | Feed end (K1) | Burner end (K10) |
|---|---|---|
| Solids | 888.7 | 1453.0 |
| Gas | 1177.8 | 2166.4 |

- Kiln (p13 [TXT]): L 51 m, inner radius 1.98 m, brick outer radius 2.18 m, 2°, 4 rpm.
- Flows: meal 85.7 kg/s to the tower, kiln fuel 3.57 kg/s, primary air 2.01 kg/s at 43.8 °C.
- The gas-bed coefficient was multiplied by 3; untuned feed-end gas was about 1300 °C. No wall temperature is printed.

**Others**
- S24 demo (pp5-6): 50 m, r 2 m, 2 % slope, 4 rpm, 13 % fill, 102 t/h fed at 800 °C. Gas 1870 → 1090 °C, solids 800 → above 1450 °C. Heat loss neglected.
- Slite, 80 m, r 2.6 m (modelled 2.1), two cases [TXT]: kiln exit gas 1050 / 881 °C; product 1394 / 1451 °C. Profiles are plots only.
- J77 Table 5.12 (PDF 173 [IMG]) is a full gas/wall/flux table over 40 zones of 0.278 m, but for a **wet** kiln's flame zone: `jl-173.png`.
- J77 Fig 2.2 plots measured gas and solids for three kilns. Solids enter near ambient, so these are not preheater kilns.

## Missing
- Tscheng & Watkinson's validity range.
- A printed Saeman depth example, and Kramers-Croockewit.
- Liquid-phase rate and heat.
- The Spang and Mastorakos originals.
- Johansson's emissivity coefficients.
- cp of CaCO3 above 750 K and of bulk raw meal; an Fe2O3 polynomial.
- Conductivity against temperature for steel and coating; anchors for magnesite-chrome and high-alumina brick.
- A full gas/bed/wall table for a dry kiln.

## Sites that refused (do not retry)
- open.library.ubc.ca: access block. Holds the Tscheng, Gorog and Barr theses.
- scispace/typeset.io: empty reply.
- repo.bibliothek.uni-halle.de: bot wall.
- orbit.dtu.dk: 403.
- White Rose 141214 (Hanein 2017): restricted. Chalmers 138740: record only.
- Scribd and SlideShare copies were not used.

## Saved PDFs (SHA-256)
The files themselves are not in the repository, because their rights are reserved or unknown.

Used:
- `svensen2024.pdf` 13f2a233dd6ae84c226455b8a3de423a0b6034564ed4325bae1c28a4757f2965
- `svensen2025.pdf` b14d56ec399fb6e8e48f0d2c49b0b2493a127b25c6e0ea42d9689098242130e2
- `encit2000.pdf` 2df4a7bdc3baafb67df8a74344ca39e02df70bcf9c5d4811587fd89eec0639eb
- `tudelft.pdf` fa07e6c76687a34f771c6c1ba98e96534bd7b25b04492e3939c3066ced443272
- `jenkins1977.pdf` 5d03de6f10166c4fbb887870c5cd9945f56652493d2d852afb3251b031e06eb2
- `aabc.pdf` f864997c399bd7d4c62ba70ff95c73b8a5a5f9729d356cf62a2799e8ec14c64c
- `wsgg2411.pdf` cba8d73a08b14510f70fbb92093d3e91e32b7ae7e690aa8118160cfb1dbdf495
- `bordbar2020.pdf` 636fdd0fdb04544ecdf3c3e815bc517aa3f82bef87f947ad9a7403fecf7b6277
- `chalmers552304.pdf` 02568f5936be188dd69ef678bf48ba6b142776ec87f43dfb6bbf5153ea0fce01
- `chalmers257463.pdf` e2bf2b7da8ec6f70c9b182794ca85e6fced6fe0027a5a8b91e5764f96487fa69
- `wr159379.pdf` efbac8028ec1bf72e084b78d974cabeb2da48992b8a1450865a50a9cafae1042
- `wr172110.pdf` 5ae851854f769617a2b91a055e7bbd53587590a0cd206e31b524801f8e3b59b9
- `eschner.pdf` 90a56ee40004c1e82605d9cfc15148487a642aa76d248a223b3acfa15ea9b5a2
- `miskolc.pdf` f402b6895f9da907bcc917c587441830cac9ddb3c1de0d4fc762bd5c72b637f7
- `us4833109.pdf` d8b82ca8993368ceb3d5dd47330e0fba790fe946256bf434a4a5cb0edb01ac6d

Saved but not used:
- `be63.pdf` 3ad797476108a902f04e50840d0175ea36b5cc9c0411a162b05030c0143387c3
- `chalmers518031.pdf` b927d18b7a61185df9cf98ae51c9414e7e81348afb43fa7332df80310b9a9bf6
- `mdpi_flame.pdf` f44edd1f2a5f56a563ba7bd62f70785be29971de79a3d6f4ee4ac8bbf6b566aa
- `uts_thesis.pdf` 78087638888372e20d1b94fd9f3886aff56b373c45ed00ed2d598b323ce834b0
- `snu.pdf` 30151e616155e6e7878d8a82e22677e16862827089ff5ec4d850b61c2a21ec1c
- `us5565390.pdf` cea81baee876de5c699c21515b6427f22182b5b8bdec4a932a1506e20e9b1fca
- `us6261983.pdf` 05a6b5a1e45937e0323c4a87aaf960f7d20dc7126362d1a646b1efeb723c44c5
