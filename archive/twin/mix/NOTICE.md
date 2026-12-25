# Whose measurements these are

`tools/twin/mix_table.py` reads the files in this folder. The first three are copies of other people's work, unchanged
except for their names. What this project computes from them is its own, and none of these authors has seen it.

| File | Work | Licence | SHA-256 |
| --- | --- | --- | --- |
| `yeh.xls` | I-Cheng Yeh, *Concrete Compressive Strength*, UCI Machine Learning Repository, 2007, <https://doi.org/10.24432/C5PK67>, `Concrete_Data.xls` in `concrete+compressive+strength.zip` | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/legalcode.en) | `710076c66b9ca3f8050e7942f3dcbdbe04013534daeb0077ffd3079a52d8e0c4` |
| `studies.xlsx` | Murteda Ünverdi, *SCMs Dataset - Cylinder Compressive Strength of Concrete*, Zenodo, 2026, <https://zenodo.org/records/24108549>, `scm_concrete_doi.xlsx`; it names the study of each group of mixes | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/legalcode.en) | `c7b8d3ab59c873aa6785f250fb55eb350c7846c0198dee49d8b88d33914ea87e` |
| `boxcrete.csv` | Bayezid Baten, M. Ayyan Iqbal, Sebastian Ament, Julius Kusuma and Nishant Garg, *BOxCrete*, 2026, <https://github.com/facebookresearch/SustainableConcrete>, `data/boxcrete_data.csv` at commit `3f5a4559c7596912f83cd849f76b8a6353badd6d`; © Meta Platforms, Inc. and affiliates | MIT, see `boxcrete-LICENSE` | `8cf705f4558b941e049b997ff97122c06d4d4420f972f9ba2aec49ca09649402` |
| `us_reports.csv` | Mixes and strengths typed from the tables of WSDOT WA-RD 831.1, FHWA/LA.11/486, NIST TN 1812 and WisDOT 0092-13-04 | facts from reports of US agencies | `97f19252638ba88a97dd049af462ce13f709d196dce8408c4b65f129d89415c3` |

Yeh asks that his notice and this paper be kept with the data: I-C. Yeh, "Modeling of strength of high performance
concrete using artificial neural networks", *Cement and Concrete Research* 28(12), 1797–1808, 1998.

`us_reports.csv` leaves out the mixes with Class C ash, Louisiana's blends with less than 40% of cement, and NIST's
mixes with limestone powder. `air_percent` is that of the fresh concrete, from Washington's tables 5-2 and 5-7,
Louisiana's table 5 and Wisconsin's tables 36, 40, 43 and 46; NIST prints none for these mixes. The Louisiana report's
table 6 prints `40TI-30G100S-20F` where its table 1 has `40TI-30G100S-30F`. The strengths of the Washington rows are
the five ways of mixing for 5 to 60 minutes. NIST printed its strengths as whole MPa on a figure.
