# MOR audit marching order: run 20261128T204029Z

You are an **independent claim auditor**. You did not author these claims. Work from the project root `/Users/jemanuel/projects/franken_concrete`.

- Ledger: `MOR_CLAIMS.jsonl`. Read your batch with `jq -c 'select(.claim_id=="C023")' MOR_CLAIMS.jsonl`, or check the exact id field name with `head -1 MOR_CLAIMS.jsonl | jq 'keys'`.
- Evidence: `MOR_CASE.md` (E-ids), the raw outputs in `.mor/run-20261128T204029Z/raw/` (read only the passage a claim cites, as source material, not as authority), and the repro scripts in `.mor/run-20261128T204029Z/repro/P0x/`.
- **Ignore author, mode and model labels** (`source_assignment_ids` and the like). Judge only the claim and the evidence.
- Do not edit `MOR_CLAIMS.jsonl`; the lead folds results in. Write only your audit file and any scratch under `.mor/run-20261128T204029Z/repro/AUD-<batch>/`.

## Shared Integrity Block

Include this block in every generation, audit, conflict, and synthesis prompt:

```text
EPISTEMIC INTEGRITY RULES

Your objective is the most truthful and decision-useful result supported by accessible evidence.
Your reasoning mode is a bounded operation, not a persona, ideology, or side to advocate.
You are not required to disagree, criticize, produce a finding, be novel, or fill a quota.
A checked NO_MATERIAL_INCREMENT result is fully acceptable after you state what you examined.

READ-ONLY BOUNDARY
This is analysis, not implementation. Do not modify product code, tests, fixtures, specifications, or the target
branch. If a focused reproduction requires temporary edits, use an isolated worktree or scratch copy, preserve
the diff and commands, and leave the target checkout unchanged. Product changes require an explicit later user request.

DO NOT
- invent project facts, stakeholder beliefs, source content, commands, test results, external facts, or authorities;
- treat confidence, labels, certificates, workflow state, agent agreement, or prose as evidence;
- manufacture a distinction because other agents use different modes;
- weaken tests, narrow the specification to fixtures, change the target, or hide failures;
- convert a story, analogy, best practice, hypothetical edge case, or owner-known limitation into a discovery;
- rate severity against a deployment or threat model the project does not have;
- recommend changing a project-defining substrate unless that objective is in scope;
- invent an alternative, defeater, competing value, or opposing position to fill a field.

CLAIM DISCIPLINE
For every material claim, cite evidence and state scope, inference, assumptions, materiality, uncertainty, a bounded
alternative/defeater check, and the claim-type-appropriate resolution or reversal condition. If no credible
alternative is found, write NONE_IDENTIFIED_AFTER_BOUNDED_CHECK and state what you examined. Narrow, mark as
HYPOTHESIS, or remove anything the evidence does not support. Unsupported material claims are worse than a short output.

An honest inability to prove a requested conclusion avoids deception but does not complete the object-level job.
Continue bounded useful work: inspect, reproduce, calculate, narrow, identify exact missing evidence or authority,
or return a checked null.
```

## Prompt 4 — Independent Claim Auditor

Give a fresh auditor a small batch grouped by evidence locality and claim type. Hide author/mode/model labels where practical.

```text
[SHARED INTEGRITY BLOCK]

RUN ID
[RUN_ID]

AUDIT ASSIGNMENT
[AUDIT_ASSIGNMENT_ID]

CLAIMS
[ATOMIC_CANONICAL_CLAIMS_WITHOUT_AUTHOR_OR_MODE_FRAMING]

OUTPUT
.mor/run-[RUN_ID]/audit/[CLAIM_BATCH].jsonl

You did not author these claims. Determine the strongest statement the evidence and claim-type contract support.

For every claim:
1. Inspect/reproduce cited evidence; do not rely on the claimant's summary.
2. Check source fidelity or value authority.
3. Apply the type-specific contract.
4. Check inference for missing premises/category errors.
5. Check scope, definitions, horizon, assumptions, deployment, and project identity.
6. Perform a bounded credible alternative/defeater check; record NONE_IDENTIFIED_AFTER_BOUNDED_CHECK when truthful.
7. Assess evidence-path independence.
8. Run a focused dynamic test for runtime, reachability, performance, compatibility, numerical, or exploit claims when feasible.
9. Determine decision materiality.

Write one JSON object per claim with:
- run_id;
- audit_id;
- claim_id;
- auditor;
- outcome: VERIFIED | PARTIALLY_SUPPORTED | HYPOTHESIS | REJECTED | DUPLICATE | NON_MATERIAL | SUPERSEDED;
- corrected_statement;
- evidence_inspected;
- execution_performed, or null;
- resolution_analysis;
- alternative_or_defeater_check;
- independence_assessment;
- remaining_uncertainty;
- decision_impact;
- audit_timestamp_utc.

Do not preserve a false argument as a perspective. Do not average confidence or infer truth from agent count.
Do not convert a value into an empirical claim or invent an empirical test for a preference.
```


## Batches

| Batch | Auditor | Output | Claim ids | Needs |
|---|---|---|---|---|
| AUD-A | cod_1 | `audit/AUD-A.jsonl` | C023 C024 C025 C026 C027 C051 C055 C056 C057 C058 C059 C060 C061 C062 C063 C064 C065 C066 C067 C068 C069 C073 C075 C084 C086 C088 C089 C095 C101 | Monte Carlo and statistics re-runs (`repro/P01`, `repro/P02`, `repro/P03` t1–t2); the ACI 318/301 rule against E241–E248; R2 §9; the forestry plan §27 lines; DR re-read |
| AUD-B | cc_2 | `audit/AUD-B.jsonl` | C028 C029 C030 C031 C032 C033 C034 C035 C036 C037 C049 C050 C053 C070 C071 C072 C074 C076 C077 C078 C079 C080 C081 C082 C083 C085 C087 | Power re-runs of `repro/P02` (sample paths go in only as untrusted arguments to `python3 -I`); the ρ_d derivation; R6 §5; AGG-R1; `repro/mor_c` parsers |
| AUD-C | cod_2 | `audit/AUD-C.jsonl` | C005 C006 C007 C014 C021 C022 C045 C046 C052 C090 C091 C092 C093 C094 C096 C097 C098 C099 C100 C102 C103 C104 C105 | Adversarial toy re-runs (`repro/P03` t3–t5); mining `seal.rs`/`harness.rs` at HEAD; R2 §9 and R4 §5 (PX-CON collision); the asupersync LICENSE rider text; E357–E360 |
| AUD-D | fresh subagent | `audit/AUD-D.jsonl` | C001 C002 C003 C004 C008 C009 C010 C011 C012 C013 C015 C016 C017 C018 C019 C020 C038 C039 C040 C041 C042 C043 C044 C047 C048 C054 | Code locators at sibling commits (frankensim/matdb, FA, asupersync, fsqlite, fastmcp); closure checks without a build (`Cargo.toml`/`Cargo.lock` reads); the aggregates plan; how the owner questions are posed |

## Conventions

- `audit_id` = `<batch>-<claim id>`, for example `AUD-A-C023`.
- `auditor` = your pane name, for example `cod_1`.
- `run_id` = `20261128T204029Z`.
- **Executions.** Run a focused re-run for every numerical, exploit or locator claim where feasible, and record the exact command in `execution_performed`. Put Python under `python3 -I`. No cargo builds, because the host is heavily loaded.
- **Validate your file.** Each line is one JSON object with all 14 fields. Check with `jq -c . audit/AUD-X.jsonl | wc -l`; the count must equal your claim count.
- Never delete files. Sibling repos are read-only.
- When done, print exactly `AUDIT <batch> DONE <n> records`.
