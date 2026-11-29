# Marching order: Phase 6a per-family distillation

Read `analyses/ADJ_lead_X1-X7.md` in full. Then read your family's passes and cross-exams.

| Family | Pane | Your files | Output |
|---|---|---|---|
| cc (Claude) | cc_1 | B1, B3, B6, B7, X3, X4, X7 | `distillations/by_cc.md` |
| cod (GPT/Codex) | cod_2 | B2, B4, X1, X5 | `distillations/by_cod.md` |
| agy (Gemini) | agy_1 | B5, X2, X6 | `distillations/by_agy.md` |

Write 4–8 KB, no filler, with these sections:

1. **What this family's work established** that no other family's did: at most 6 bullets, each citing file:line.
2. **Where you dispute an ADJ ruling.** Name the ruling (R-xx, or a § row), your counter-evidence with locators or a recomputation, and the change you want. Saying that you dispute none is valid, if true.
3. **Residual risks** the ADJ under-weights: at most 4, each with a cheap test.
4. **Hypotheses still alive,** each with its falsifier and the cheapest discriminating test.

Rules:
- Write only your file. Never delete anything.
- Do not run cargo.
- Mark anything unverified **[U]**.

When done, print exactly: `DISTILL <family> DONE distillations/<file>`.
