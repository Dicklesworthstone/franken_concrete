//! Qualification at every rolling snapshot, with immutable historical admission provenance.
use super::super::{PreparedSnapshot, Trip, TripIdentity, drivers, prepare_snapshot, returns};
use super::{CliError, Json, JsonDocument, Selection, VerbOutput, instant, replan, s, string};
use fconc_core::blake3::hash_domain;
use fconc_core::dispatch::routes::{Counts, History};
use fconc_core::refusal::RefusalCode;
use std::collections::{BTreeMap, BTreeSet};

const SCHEMAS: &[&str] = &[
    "fconc.dispatch.load-qualified-routes.v1",
    "fconc.dispatch.return-qualified-routes.v1",
    "fconc.dispatch.driver-qualified-routes.v1",
];
const MAX_CANDIDATES: usize = 8192;
const MAX_CONSTRAINTS: usize = 32_768;
const MAX_EVIDENCE_ITEMS: usize = 131_072;
const DIGEST_ENCODING: &str = "RecursiveKeySortedJsonV1";

fn invalid(reason: impl Into<String>) -> CliError {
    CliError::domain(RefusalCode::InfeasibleAction, reason)
}

fn add(total: &mut usize, count: usize, cap: usize, label: &str) -> Result<(), CliError> {
    *total = total.checked_add(count).ok_or_else(|| invalid("qualified replay work count overflowed"))?;
    if *total > cap {
        return Err(invalid(format!("qualified replay exceeds {cap} aggregate {label}")));
    }
    Ok(())
}

#[derive(Default)]
struct Work {
    candidates: usize,
    constraints: usize,
    evidence: usize,
    driver_records: usize,
    return_events: usize,
}

impl Work {
    fn snapshot(&mut self, doc: &Json, schema: &str) -> Result<(), CliError> {
        if string(doc, "schema")? != schema || !SCHEMAS.contains(&schema) {
            return Err(CliError::usage(
                "every qualified replay snapshot must retain the initial load-, return- or driver-qualified schema",
            ));
        }
        let mut starts = BTreeMap::new();
        for shift in s::array(s::required(doc, "shifts")?, "shifts")? {
            let count = s::array(s::required(shift, "batch_starts_us")?, "batch starts")?.len();
            if starts.insert(string(shift, "truck")?, count).is_some() {
                return Err(CliError::usage("duplicate truck shift"));
            }
        }
        for pour in s::array(s::required(doc, "pours")?, "pours")? {
            for load in s::array(s::required(pour, "loads")?, "loads")? {
                let holds = s::array(s::required(load, "site_holds_us")?, "site holds")?.len();
                for eligible in s::array(s::required(load, "eligible")?, "eligible")? {
                    let truck = string(eligible, "truck")?;
                    let starts = starts.get(&truck).ok_or_else(|| invalid("candidate names an unknown truck shift"))?;
                    let combinations =
                        starts.checked_mul(holds).ok_or_else(|| invalid("candidate work count overflowed"))?;
                    add(&mut self.candidates, combinations, MAX_CANDIDATES, "candidate combinations")?;
                }
            }
        }
        for mapping in s::array(s::required(doc, "route_segments")?, "route segments")? {
            add(
                &mut self.evidence,
                s::array(s::required(mapping, "segments")?, "segments")?.len(),
                MAX_EVIDENCE_ITEMS,
                "evidence items",
            )?;
        }
        for entry in s::array(s::required(doc, "load_evidence")?, "load evidence")? {
            // Parse exact operands through the same decoder, but run no load audit or route expansion.
            let audit = crate::app::load_limits::parse_input(s::required(entry, "audit")?)?;
            add(&mut self.constraints, audit.constraints.len(), MAX_CONSTRAINTS, "constraints")?;
            for count in [
                audit.constraints.len(),
                audit.required_constraints.len(),
                audit.gross.batches.len(),
                audit.context.route_segments.len(),
            ] {
                add(&mut self.evidence, count, MAX_EVIDENCE_ITEMS, "evidence items")?;
            }
            if let Some(rule) = &audit.context.route_rule {
                add(&mut self.evidence, rule.precedence.len(), MAX_EVIDENCE_ITEMS, "evidence items")?;
            }
            for constraint in &audit.constraints {
                if let Some(rule) = &constraint.rule {
                    add(&mut self.evidence, rule.precedence.len(), MAX_EVIDENCE_ITEMS, "evidence items")?;
                }
                if let Some(permit) = &constraint.permit {
                    add(&mut self.evidence, permit.route_segments.len(), MAX_EVIDENCE_ITEMS, "evidence items")?;
                }
            }
        }
        if schema == "fconc.dispatch.driver-qualified-routes.v1" {
            for row in s::array(s::required(doc, "driver_clocks")?, "driver clocks")? {
                let clock = crate::app::driver_clocks::parse_input(s::required(row, "clock")?)?;
                let available = s::array(s::required(row, "available")?, "driver availability")?.len();
                add(
                    &mut self.driver_records,
                    clock.segments.len() + clock.short_haul.len() + available,
                    MAX_EVIDENCE_ITEMS,
                    "driver records",
                )?;
            }
            add(
                &mut self.driver_records,
                s::array(s::required(doc, "driver_assignments")?, "driver assignments")?.len(),
                MAX_EVIDENCE_ITEMS,
                "driver records",
            )?;
        }
        if schema != SCHEMAS[0] {
            let inventory = s::required(doc, "returned_inventory")?;
            add(
                &mut self.return_events,
                s::array(s::required(inventory, "events")?, "return events")?.len(),
                MAX_EVIDENCE_ITEMS,
                "return events",
            )?;
        }
        Ok(())
    }

    fn json(&self) -> Json {
        Json::obj(vec![
            ("candidate_combinations", Json::Str(self.candidates.to_string())),
            ("constraints", Json::Str(self.constraints.to_string())),
            ("evidence_items", Json::Str(self.evidence.to_string())),
            ("driver_records", Json::Str(self.driver_records.to_string())),
            ("return_events", Json::Str(self.return_events.to_string())),
        ])
    }
}

fn canonical(value: &Json) -> Json {
    match value {
        Json::Obj(fields) => {
            let mut fields: Vec<_> = fields.iter().map(|(key, value)| (key.clone(), canonical(value))).collect();
            fields.sort_by(|a, b| a.0.cmp(&b.0));
            Json::Obj(fields)
        }
        Json::Arr(values) => Json::Arr(values.iter().map(canonical).collect()),
        _ => value.clone(),
    }
}

fn scope(id: Option<&str>) -> Json {
    match id {
        None => Json::obj(vec![("kind", Json::str("Initial"))]),
        Some(id) => Json::obj(vec![("kind", Json::str("Revision")), ("id", Json::str(id))]),
    }
}

fn scoped_reference(reference: &Json, scope: &Json, digest: &str) -> Result<Json, CliError> {
    Ok(Json::obj(vec![
        ("snapshot", scope.clone()),
        ("snapshot_digest", Json::str(digest)),
        ("pour", Json::Str(string(reference, "pour")?)),
        ("load", Json::Str(string(reference, "load")?)),
        ("alternative", Json::Str(string(reference, "alternative")?)),
    ]))
}

fn replace(value: &mut Json, name: &str, replacement: Json) -> Result<(), CliError> {
    let Json::Obj(fields) = value else { return Err(invalid("internal replay output must be an object")) };
    let (_, value) = fields
        .iter_mut()
        .find(|(key, _)| key.as_str() == name)
        .ok_or_else(|| invalid(format!("internal replay output is missing {name}")))?;
    *value = replacement;
    Ok(())
}

fn append(value: &mut Json, fields: Vec<(&str, Json)>) -> Result<(), CliError> {
    let Json::Obj(target) = value else { return Err(invalid("internal replay output must be an object")) };
    for (key, value) in fields {
        if target.iter().any(|(name, _)| name == key) {
            return Err(invalid(format!("duplicate internal replay output field {key}")));
        }
        target.push((key.into(), value));
    }
    Ok(())
}

fn generation(counts: &Counts) -> Json {
    Json::obj(vec![
        ("generated", Json::Str(counts.generated.to_string())),
        ("above_payload", Json::Str(counts.payload.to_string())),
        ("before_decision", Json::Str(counts.past.to_string())),
        ("outside_shift", Json::Str(counts.shift.to_string())),
        ("outside_site_window", Json::Str(counts.site.to_string())),
    ])
}

struct CurrentAudit {
    reference: Json,
    admitted: bool,
}

struct Snapshot {
    prepared: PreparedSnapshot,
    references: BTreeMap<TripIdentity, CurrentAudit>,
    descriptor: Json,
}

fn scope_candidates(report: &Json, scope: &Json, digest: &str) -> Result<Json, CliError> {
    let mut report = report.clone();
    let mut candidates = s::array(s::required(&report, "candidates")?, "candidate audits")?.to_vec();
    for candidate in &mut candidates {
        let reference = scoped_reference(s::required(candidate, "identity")?, scope, digest)?;
        replace(candidate, "identity", reference)?;
    }
    replace(&mut report, "candidates", Json::Arr(candidates))?;
    Ok(report)
}

impl Snapshot {
    fn prepare(
        doc: &Json,
        file_digest: &str,
        id: Option<&str>,
        history: Option<&History>,
        driver_history: Option<&drivers::History>,
        return_history: Option<&returns::History>,
    ) -> Result<Self, CliError> {
        let prepared = prepare_snapshot(doc, file_digest, history, driver_history, return_history)?;
        let scope = scope(id);
        let digest =
            hash_domain("org.frankenconcrete.dispatch.snapshot-json.v1", canonical(doc).encode().as_bytes()).to_hex();
        let mut load_report =
            prepared.load_report.clone().ok_or_else(|| invalid("qualified snapshot lost its load audit"))?;
        let candidates = s::array(s::required(&load_report, "candidates")?, "candidate audits")?;
        let mut references = BTreeMap::new();
        let mut scoped = Vec::new();
        for candidate in candidates {
            let mut candidate = candidate.clone();
            let original = s::required(&candidate, "identity")?;
            let key = (string(original, "pour")?, string(original, "load")?, string(original, "alternative")?);
            let reference = scoped_reference(original, &scope, &digest)?;
            let admitted = matches!(candidate.get("admitted"), Some(Json::Bool(true)));
            replace(&mut candidate, "identity", reference.clone())?;
            if references.insert(key, CurrentAudit { reference, admitted }).is_some() {
                return Err(invalid("duplicate original candidate audit identity"));
            }
            scoped.push(candidate);
        }
        replace(&mut load_report, "candidates", Json::Arr(scoped))?;
        let return_report =
            prepared.return_report.as_ref().map(|report| scope_candidates(report, &scope, &digest)).transpose()?;
        if let Some(report) = &return_report {
            for candidate in s::array(s::required(report, "candidates")?, "return candidates")? {
                let identity = s::required(candidate, "identity")?;
                let key = (string(identity, "pour")?, string(identity, "load")?, string(identity, "alternative")?);
                let current = references.get_mut(&key).ok_or_else(|| invalid("return audit lost its load identity"))?;
                current.admitted = matches!(candidate.get("admitted"), Some(Json::Bool(true)));
            }
        }
        let (_, counts) =
            prepared.generation.as_ref().ok_or_else(|| invalid("qualified snapshot requires route traces"))?;
        let tickets =
            prepared.ticket_report.as_ref().ok_or_else(|| invalid("qualified snapshot requires ticket results"))?;
        let mut fields = vec![
            ("snapshot", scope.clone()),
            ("snapshot_digest", Json::Str(digest.clone())),
            ("snapshot_digest_encoding", Json::str(DIGEST_ENCODING)),
            ("source_schema", Json::Str(string(doc, "schema")?)),
            ("generation", generation(counts)),
            ("ticket_qualification", super::super::tickets::summary(tickets)),
            ("load_qualification", load_report),
        ];
        if let Some(report) = return_report {
            fields.push(("return_qualification", report));
        }
        if let Some(drivers) = &prepared.drivers {
            fields.push(("driver_qualification", scope_candidates(&drivers::summary(drivers)?, &scope, &digest)?));
        }
        let descriptor = Json::obj(fields);
        Ok(Self { prepared, references, descriptor })
    }
}

struct Origin {
    trip: Trip,
    pump: String,
    volume_yd3: u64,
    rendered: Json,
    reference: Json,
    driver: Option<fconc_core::dispatch::drivers::Assignment>,
    returned: bool,
}

#[derive(Default)]
struct Origins(BTreeMap<TripIdentity, Vec<Origin>>);

impl Origins {
    fn find(&self, key: &TripIdentity, trip: &Trip, context: (&str, u64)) -> Option<&Origin> {
        self.0
            .get(key)?
            .iter()
            .rev()
            .find(|origin| &origin.trip == trip && origin.pump == context.0 && origin.volume_yd3 == context.1)
    }

    fn admit(&mut self, snapshot: &Snapshot, pour: &str, load: &str, trip: &Trip) -> Result<(), CliError> {
        let key = (pour.into(), load.into(), trip.id.clone());
        let model = &snapshot.prepared.model;
        let p = model.pours.iter().position(|p| p.id == pour).ok_or_else(|| invalid("selected pour is absent"))?;
        let l =
            model.pours[p].loads.iter().position(|l| l.id == load).ok_or_else(|| invalid("selected load is absent"))?;
        let selected = &model.pours[p].loads[l];
        let context = (model.pours[p].pump.as_str(), selected.volume_yd3);
        let driver = snapshot.prepared.drivers.as_ref().and_then(|value| drivers::binding(value, &key)).cloned();
        if let Some(origin) = self.find(&key, trip, context) {
            if origin.driver == driver || trip.batch < model.as_of {
                return Ok(());
            }
        }
        let audit = snapshot
            .references
            .get(&key)
            .filter(|audit| audit.admitted)
            .ok_or_else(|| invalid("selected trip has no current admitted load and ticket audit"))?;
        let t = selected
            .alternatives
            .iter()
            .position(|candidate| candidate == trip)
            .ok_or_else(|| invalid("selected trip differs from its qualified current alternative"))?;
        let trace = snapshot.prepared.generation.as_ref().map(|(traces, _)| &traces[p][l][t]);
        let rendered = super::super::trip_output(load, selected.volume_yd3, trip, trace);
        self.0.entry(key).or_default().push(Origin {
            trip: trip.clone(),
            pump: context.0.to_owned(),
            volume_yd3: context.1,
            rendered,
            reference: audit.reference.clone(),
            driver,
            returned: snapshot.prepared.return_state.is_some(),
        });
        Ok(())
    }

    fn selected(&mut self, snapshot: &Snapshot, selection: &Selection) -> Result<(), CliError> {
        for (pour, picks) in snapshot.prepared.model.pours.iter().zip(selection) {
            if let Some(picks) = picks {
                for (load, &index) in pour.loads.iter().zip(picks) {
                    self.admit(snapshot, &pour.id, &load.id, &load.alternatives[index])?;
                }
            }
        }
        Ok(())
    }

    fn revision(&mut self, snapshot: &Snapshot, report: &replan::Report) -> Result<(), CliError> {
        for fixed in &report.frozen {
            let key = (fixed.pour.clone(), fixed.load.clone(), fixed.trip.id.clone());
            if self.find(&key, &fixed.trip, (&fixed.pump, fixed.volume_yd3)).is_none() {
                return Err(invalid("retained trip lost its original qualified admission provenance"));
            }
        }
        for (outcome, pour) in report.pours.iter().zip(&snapshot.prepared.model.pours) {
            if let Some(trips) = &outcome.trips {
                for (load, trip) in pour.loads.iter().zip(trips) {
                    self.admit(snapshot, &pour.id, &load.id, trip)?;
                }
            }
        }
        Ok(())
    }

    fn render(
        &self,
        snapshot: &Snapshot,
        pour: &str,
        load: &str,
        context: (&str, u64),
        trip: &Trip,
    ) -> Result<Json, CliError> {
        let key = (pour.into(), load.into(), trip.id.clone());
        let origin =
            self.find(&key, trip, context).ok_or_else(|| invalid("trip lost its immutable admission provenance"))?;
        let current = snapshot.references.get(&key);
        let context_matches =
            snapshot.prepared.model.pours.iter().find(|value| value.id == pour).is_some_and(|value| {
                value.pump == context.0
                    && value.loads.iter().any(|value| value.id == load && value.volume_yd3 == context.1)
            });
        let mut rendered = origin.rendered.clone();
        let reference = current.map_or(Json::Null, |audit| audit.reference.clone());
        let historical = if reference == origin.reference { Json::Null } else { origin.reference.clone() };
        append(
            &mut rendered,
            vec![
                ("load_audit_ref", origin.reference.clone()),
                ("historical_load_audit_ref", historical),
                ("current_load_audit_ref", reference),
                ("current_candidate_admitted", Json::Bool(current.is_some_and(|audit| audit.admitted))),
                (
                    "current_candidate_admission_scope",
                    Json::str(if origin.returned {
                        "IndependentTicketLoadAndCustodyChecks"
                    } else {
                        "IndependentTicketAndLoadChecks"
                    }),
                ),
                (
                    "current_candidate_matches_trip",
                    Json::Bool(context_matches && snapshot.prepared.original_trips.get(&key) == Some(trip)),
                ),
            ],
        )?;
        if origin.returned {
            append(
                &mut rendered,
                vec![
                    ("return_audit_ref", origin.reference.clone()),
                    ("current_return_audit_ref", current.map_or(Json::Null, |audit| audit.reference.clone())),
                ],
            )?;
        }
        if let Some(driver) = &origin.driver {
            let current_driver = snapshot.prepared.drivers.as_ref().and_then(|value| drivers::binding(value, &key));
            append(
                &mut rendered,
                vec![
                    ("driver", Json::str(&driver.driver)),
                    ("driver_binding_ref", origin.reference.clone()),
                    ("driver_audit_ref", Json::obj(vec![("driver", Json::str(&driver.driver))])),
                    ("current_driver_binding_matches", Json::Bool(current_driver == Some(driver))),
                ],
            )?;
        }
        Ok(rendered)
    }
}

fn initial_pours(snapshot: &Snapshot, selection: &Selection, origins: &Origins) -> Result<Json, CliError> {
    let mut rows = Vec::new();
    for (pour, selected) in snapshot.prepared.model.pours.iter().zip(selection) {
        let mut fields = vec![("pour", Json::str(&pour.id)), ("pump", Json::str(&pour.pump))];
        if let Some(selected) = selected {
            fields.push(("status", Json::str("Scheduled")));
            let trips = pour
                .loads
                .iter()
                .zip(selected)
                .map(|(load, &index)| {
                    origins.render(
                        snapshot,
                        &pour.id,
                        &load.id,
                        (&pour.pump, load.volume_yd3),
                        &load.alternatives[index],
                    )
                })
                .collect::<Result<Vec<_>, _>>()?;
            fields.push(("trips", Json::Arr(trips)));
        } else {
            fields.push(("status", Json::str("Waitlisted")));
        }
        rows.push(Json::obj(fields));
    }
    Ok(Json::Arr(rows))
}

fn report(id: &str, result: &replan::Report, snapshot: &Snapshot, origins: &Origins) -> Result<Json, CliError> {
    let model = &snapshot.prepared.model;
    let mut rendered = super::report(id, result, model);
    let mut frozen = s::array(s::required(&rendered, "frozen")?, "frozen report")?.to_vec();
    for (row, fixed) in frozen.iter_mut().zip(&result.frozen) {
        replace(
            row,
            "trip",
            origins.render(snapshot, &fixed.pour, &fixed.load, (&fixed.pump, fixed.volume_yd3), &fixed.trip)?,
        )?;
    }
    replace(&mut rendered, "frozen", Json::Arr(frozen))?;
    let mut pours = s::array(s::required(&rendered, "pours")?, "pour report")?.to_vec();
    for ((row, outcome), pour) in pours.iter_mut().zip(&result.pours).zip(&model.pours) {
        if let Some(trips) = &outcome.trips {
            let trips = pour
                .loads
                .iter()
                .zip(trips)
                .map(|(load, trip)| origins.render(snapshot, &pour.id, &load.id, (&pour.pump, load.volume_yd3), trip))
                .collect::<Result<Vec<_>, _>>()?;
            replace(row, "trips", Json::Arr(trips))?;
        }
    }
    replace(&mut rendered, "pours", Json::Arr(pours))?;
    let mut changes = s::array(s::required(&rendered, "changes")?, "changes")?.to_vec();
    for (row, change) in changes.iter_mut().zip(&result.changes) {
        let pour =
            model.pours.iter().find(|pour| pour.id == change.pour).ok_or_else(|| invalid("changed pour is absent"))?;
        let load =
            pour.loads.iter().find(|load| load.id == change.load).ok_or_else(|| invalid("changed load is absent"))?;
        let context = (pour.pump.as_str(), load.volume_yd3);
        replace(row, "previous", origins.render(snapshot, &change.pour, &change.load, context, &change.previous)?)?;
        if let Some(trip) = &change.replacement {
            replace(row, "replacement", origins.render(snapshot, &change.pour, &change.load, context, trip)?)?;
        }
    }
    replace(&mut rendered, "changes", Json::Arr(changes))?;
    if let Json::Obj(fields) = &snapshot.descriptor {
        append(&mut rendered, fields.iter().map(|(key, value)| (key.as_str(), value.clone())).collect())?;
    }
    Ok(rendered)
}

pub(super) fn run(doc: &Json, digest: &str) -> Result<VerbOutput, CliError> {
    let initial_doc = s::required(doc, "initial")?;
    let revisions = s::array(s::required(doc, "revisions")?, "revisions")?;
    if revisions.is_empty() || revisions.len() > super::MAX_REVISIONS {
        return Err(CliError::usage("expected 1..=32 qualified dispatch revisions"));
    }
    let mut work = Work::default();
    let schema = string(initial_doc, "schema")?;
    work.snapshot(initial_doc, &schema)?;
    let mut ids = BTreeSet::new();
    for revision in revisions {
        s::object(revision, "revision", &["id", "scenario", "freeze_until_us", "frozen"])?;
        let id = string(revision, "id")?;
        if id.trim().is_empty() || !ids.insert(id) {
            return Err(CliError::usage("revision ids must be nonempty and unique"));
        }
        work.snapshot(s::required(revision, "scenario")?, &schema)?;
    }
    let initial = Snapshot::prepare(initial_doc, digest, None, None, None, None)?;
    let selected = super::selection(s::required(doc, "selection")?, &initial.prepared.model)?;
    let mut history = replan::route_history(&initial.prepared.model, &selected)?;
    let mut driver_history = initial
        .prepared
        .drivers
        .as_ref()
        .map(|drivers| drivers::start(drivers, &initial.prepared.model, &selected))
        .transpose()?;
    let mut return_history = initial
        .prepared
        .return_state
        .as_ref()
        .map(|inventory| inventory.start(&initial.prepared.model, &selected))
        .transpose()?;
    let mut origins = Origins::default();
    origins.selected(&initial, &selected)?;
    let initial_pours = initial_pours(&initial, &selected, &origins)?;
    let mut previous: Option<replan::Report> = None;
    let mut reports = Vec::new();
    for revision in revisions {
        let id = string(revision, "id")?;
        let current = Snapshot::prepare(
            s::required(revision, "scenario")?,
            digest,
            Some(&id),
            Some(&history),
            driver_history.as_ref(),
            return_history.as_ref(),
        )?;
        let freeze_until = instant(revision, "freeze_until_us")?;
        let frozen = super::frozen(revision)?;
        let next = match (&previous, &current.prepared.drivers) {
            (None, None) => {
                replan::replan(&initial.prepared.model, &selected, &current.prepared.model, freeze_until, &frozen)?
            }
            (Some(previous), None) => replan::resume(previous, &current.prepared.model, freeze_until, &frozen)?,
            (None, Some(drivers)) => replan::replan_with_constraint(
                &initial.prepared.model,
                &selected,
                &current.prepared.model,
                freeze_until,
                &frozen,
                drivers::rolling_constraint(drivers)?,
            )?,
            (Some(previous), Some(drivers)) => replan::resume_with_constraint(
                previous,
                &current.prepared.model,
                freeze_until,
                &frozen,
                drivers::rolling_constraint(drivers)?,
            )?,
        };
        origins.revision(&current, &next)?;
        let mut rendered = report(&id, &next, &current, &origins)?;
        if let Some(drivers) = &current.prepared.drivers {
            append(&mut rendered, vec![("driver_schedule", drivers::report_audit(drivers, &next)?)])?;
            driver_history = Some(drivers::advance(drivers, &next)?);
        }
        if let Some(inventory) = &current.prepared.return_state {
            return_history = Some(inventory.advance(&next)?);
        }
        reports.push(rendered);
        history = next.route_history();
        previous = Some(next);
    }
    let mut initial_snapshot = initial.descriptor;
    if let Some(drivers) = &initial.prepared.drivers {
        append(
            &mut initial_snapshot,
            vec![("driver_schedule", drivers::selection_audit(drivers, &initial.prepared.model, &selected)?)],
        )?;
    }
    Ok(VerbOutput::DispatchReplan(JsonDocument(Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::str(digest)),
        ("input_digest_scope", Json::str("ExactContainingReplayFileBytes")),
        ("history_basis", Json::str("SuppliedQualifiedSimTimetable")),
        (
            "conduct_scope",
            Json::str(if driver_history.is_some() {
                "SuppliedRollingDriverHoursReturnCustodyTicketAndLoadChecks"
            } else if return_history.is_some() {
                "SuppliedRollingReturnCustodyTicketAndLoadChecks"
            } else {
                "SuppliedTicketAndLoadChecksAtEachSnapshot"
            }),
        ),
        ("permission_to_release", Json::Bool(false)),
        ("replay_work", work.json()),
        ("initial_as_of_us", Json::Str(initial.prepared.model.as_of.0.to_string())),
        ("initial_pours", initial_pours),
        ("initial_snapshot", initial_snapshot),
        ("revisions", Json::Arr(reports)),
        (
            "limitation",
            Json::str(
                "Supplied qualified Sim timetable and per-snapshot observations only. Historical admission is retained separately from current requalification; elapsed time cannot confirm a withheld future start. Return-qualified chains preserve the opening inventory and append-only replay; driver-qualified chains preserve the previous effective clock through each new decision and evaluate the complete retained and selected duties. Observation availability, source authenticity and legal completeness are not established. No operational dispatch or release is performed.",
            ),
        ),
    ]))))
}
