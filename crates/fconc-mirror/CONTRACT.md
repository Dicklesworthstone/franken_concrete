# fconc-mirror CONTRACT (`M0:AP`)

Std-only, zero-dependency mirror rights, provenance-DAG obligation join, confidentiality separation, and
CBI/suppression firewall (`P5B §33.4–§33.5`, `ADR-DATA-02`, `ADR-DATA-05`, `GATE-DATA-01`, `BD-003`).

## Inputs

- Per-source `SourceRights` matrices (9 operations, work kind, optional hashed terms digest, matdb flag).
- Ancestor provenance lists and separate confidentiality labels (`Public`, `Tenant`, `Cbi`).
- Raw cell values (`CellValue<T>`): `Observed`, `Preliminary`, `Suppressed`, `CbiWithheld`.

## Outputs

- Met `LicenceObligations` (union of all ancestor obligations; per-operation meet `Denied < Unknown <
  RequiresPermission < GrantedWith < Granted`).
- Pass/refusal decisions with exact registered refusal numbers (`211`, `212`, `250`, `253`, `254`, `258`,
  `272`, `274`, `275`, `276`, `548`) and closed exit classes.

## Invariants

- Zero external dependencies and zero workspace dependencies (`deps = []`, `external = []` per `atlas.toml`).
- A source without hashed primary terms (`terms_sha256: None`) forces every operation beyond `Access` to
  `Right::Unknown` (refusing `275`, never silently `Denied` or a tier label).
- Matdb-pack rights failures always refuse `548`, never `253` or `275` (`IR-27 F09`).
- Confidentiality (`Tenant` -> `211`, `Cbi` -> `212`) is checked independently of licence rights (`IR-27 F10`).
- `Suppressed` and `CbiWithheld` cells can never be coerced into `Observed` (`258`).
- `ShareAlike(ODbL)` blocks non-ODbL `RedistributeDerivedDatabase` (`254`) while permitting `PublishProducedWork`
  when attribution obligations are preserved in `NOTICE`.

## Refusals

Returns typed `FirewallRefusal` records carrying the plan's registered codes `211`, `212`, `253`, `254`,
`258`, `274`, `275`, and `548` with closed exit classes.

## What it does not claim

Live HTTP polling or network transport (handled outside the Rust egress-free core/ingest builds by audited
first-print capture scripts or dedicated offline mirrors).
