# fconc-ingest CONTRACT (`M0:AP`)

Std-only, zero-dependency offline source-registry and first-print manifest ingestion verifier (`P5B §33`,
`ADR-DATA-02`, `ADR-DATA-03`, `INV-DATA-5`, `INV-DATA-6`, `GATE-DATA-02`, `BD-003`).

## Inputs

- `registries/sources.toml` (its `source_id` rows, and its `[[label]]` rows for a file that holds several sources).
- `archive/first-print/MANIFEST.jsonl` (append-only first-print capture rows) and repository-stored capture
  files.

## Outputs

- `verify_capture_observations` returns stored responses and transport failures in capture order. A failure
  with `store: null` carries its registered source, capture time and diagnostic and has no snapshot bytes.
  `verify_manifest_rows` validates the whole manifest and returns the stored response rows for object consumers.
- Refusals with registered codes (`250` unknown `source_id`, `272` missing archived object, `276` unproven
  `TrueZeroRecords` / empty-body classification error).

## Invariants

- Zero external dependencies and zero workspace dependencies (`deps = []`, `external = []` per `atlas.toml`).
- Every manifest row must cite a `source_id` registered in `registries/sources.toml`, or a label whose sources all are
  (`FCONC-REF-250`).
- Every repo-stored manifest row must exist on disk with exact declared byte length (`FCONC-REF-272`, no
  silent stand-in fallback).
- A failed poll can never supply a reporting period, publication time, or evidence of true zero.
- Empty bodies (`bytes == 0`) or `TrueZeroRecords` without evidence refuse `FCONC-REF-276`.

## Refusals

Returns typed `IngestRefusal` records carrying the plan's registered codes `250`, `272`, and `276` with
closed exit classes.

## What it does not claim

Live HTTP polling, SQLite projection (`ingest/` workspace with `fsqlite` is deferred until needed), or
cryptographic digest recomputation (performed alongside `fconc-verify` and `tools/week1/verify_capture.py`).
