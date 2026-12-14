//! Report-time replay of a complete supplied acceptance-test roster.
//!
//! The roster fixes the sampling sequence before outcomes are read. Missing reports never make their
//! neighbours consecutive, and a season boundary never hides an outstanding test. The replay preserves
//! trend-case identity while later windows extend or merge episodes. It records initial obligations only;
//! no branch is resolved, economic loss valued, or production acceptance issued by this module.

use super::{
    AcceptanceError, AcceptanceProtocol, CalculationMode, CriterionResult, Cure, InvalidationReason, ObligationNode,
    QualityTrigger, SpecimenSize, StrengthTest, TestPlan, evaluate_criterion, initial_obligations,
};
use crate::blake3::{ContentHash, hash_domain};
use crate::ids::{ProtocolId, TestId};
use crate::refusal::RefusalCode;
use crate::time::ConcreteTime;
use std::collections::{BTreeMap, BTreeSet};

/// Maximum size of the complete, immutable sampling roster.
pub const MAX_SEASON_TESTS: usize = 512;
/// Maximum number of assigned specimens across that roster, including reserves and companions.
pub const MAX_SEASON_SPECIMENS: usize = 8192;

/// A supplied Sim season, including the whole test roster and any complete reports supplied so far.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeasonRequest {
    /// One immutable protocol for the continuing project/family/strength series.
    pub protocol: AcceptanceProtocol,
    /// Inclusive first-contact and sampling boundary.
    pub season_start: ConcreteTime,
    /// Exclusive first-contact and sampling boundary; it does not truncate reporting.
    pub season_end: ConcreteTime,
    /// Inclusive observation cutoff. No later report value enters a result or case.
    pub as_of: ConcreteTime,
    /// Complete supplied plan roster, including tests whose reports have not arrived.
    pub roster: Vec<TestPlan>,
    /// Immutable complete test reports. A future report is retained as an input but not exposed as observed.
    pub reports: Vec<StrengthTest>,
}

/// Availability relative to the protocol's test age, tolerance and reporting lag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReportStatus {
    /// No complete report is visible; the latest protocol report instant has not passed.
    Pending,
    /// No complete report is visible after the latest protocol report instant. Its outcome remains unknown.
    Overdue,
    /// Every retained observation in this complete report has arrived.
    Reported {
        /// Last arrival among the report's retained specimen observations.
        available_at: ConcreteTime,
        /// The actual complete report arrived after the protocol's stated lag bound.
        beyond_lag: bool,
    },
}

/// Why a test's rolling criterion is absent, or the exact registered window it evaluates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RollingWindowStatus {
    /// Fewer than three tests precede or include this position in the complete registered series.
    NotApplicable,
    /// At least one of these three consecutive registered tests has no visible complete report.
    Pending {
        /// The original consecutive registered window, in sampling order.
        window: [TestId; 3],
        /// Window members whose reports have not arrived by the cutoff, in sampling order.
        missing: Vec<TestId>,
    },
    /// The rolling part of `criterion` was calculated from exactly these three reports.
    Evaluated {
        /// Consecutive registered window, in sampling order.
        window: [TestId; 3],
    },
}

/// One roster position, retaining its plan even while its result is absent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestState {
    /// Immutable supplied plan; output positions are ordered by sampling time then test identity.
    pub plan: TestPlan,
    /// Latest protocol test/report instant for this test, without a season-end truncation.
    pub report_horizon: ConcreteTime,
    /// Actual visibility, independently of whether the test passed a mathematical criterion.
    pub report_status: ReportStatus,
    /// Complete observed report, absent until all of its retained specimen observations have arrived.
    pub report: Option<StrengthTest>,
    /// Individual result when observed; rolling fields remain absent until its complete window is visible.
    pub criterion: Option<CriterionResult>,
    /// Explicit distinction between an early series position and an unresolved rolling window.
    pub rolling: RollingWindowStatus,
}

/// Kind of case actually derived by this standard-cured criterion replay.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CaseKind {
    /// A deficient individual test, separate from any overlapping trend episode.
    IndividualTestDeficiency,
    /// Connected failing three-test windows sharing at least one registered test.
    StrengthTrendNonconformance,
}

/// Deterministic identity of a case's first observed trigger, independent of input vector order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CaseId(ContentHash);

impl CaseId {
    /// Domain-separated identity digest. Later extensions preserve it; mergers retain an explicit alias.
    #[must_use]
    pub const fn content_hash(self) -> ContentHash {
        self.0
    }
}

/// One current case. These are initial obligations, never completed investigations or acceptance decisions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QualityCase {
    /// Original surviving identity; not recomputed from the later expanded test set.
    pub id: CaseId,
    /// Trigger family; process correction is never turned into an individual investigation.
    pub kind: CaseKind,
    /// Pinned protocol identity.
    pub protocol: ProtocolId,
    /// Instant when the first complete trigger became observable.
    pub opened_at: ConcreteTime,
    /// Latest instant when an observed window extended or merged the case.
    pub updated_at: ConcreteTime,
    /// Unique participating tests in canonical identity order.
    pub tests: Vec<TestId>,
    /// Unique failing windows in canonical order; each window retains its original sampling order.
    pub windows: Vec<[TestId; 3]>,
    /// One initial obligation set for this case, not a fresh obligation for every overlapping window.
    pub obligations: Vec<ObligationNode>,
}

/// A retired case identity remains resolvable after a later window connects two episodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CaseAlias {
    /// Earlier identity that was merged, never reused for another case.
    pub retired: CaseId,
    /// Surviving identity at this merge. It may itself have a later alias.
    pub survivor: CaseId,
    /// First instant at which the connecting window was observable.
    pub at: ConcreteTime,
}

/// One causally ordered case transition, with its actual mathematical trigger retained.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CaseChange {
    /// A first observed trigger opened a new case.
    Opened {
        /// New case identity.
        case: CaseId,
        /// Trigger that opened it; low trends and individual deficiencies remain distinct.
        trigger: QualityTrigger,
    },
    /// Another failing window overlaps exactly one existing trend case.
    Extended {
        /// Unchanged case identity.
        case: CaseId,
        /// Newly observed consecutive failing window.
        window: [TestId; 3],
    },
    /// A newly observed failing window connects previously separate trend cases.
    Merged {
        /// Oldest case, breaking equal opening times by its canonical identity.
        survivor: CaseId,
        /// Retired identities in canonical order, all preserved by aliases.
        retired: Vec<CaseId>,
        /// Newly observed connecting window.
        window: [TestId; 3],
    },
}

/// A transition becomes observable only after every specimen report needed for its trigger is available.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaseEvent {
    /// Actual report-availability instant, including reporting beyond the season or stated lag bound.
    pub at: ConcreteTime,
    /// Committed deterministic change.
    pub change: CaseChange,
}

/// Reporting progress only. Even `ReportsComplete` leaves all emitted procedural obligations unresolved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeasonStatus {
    /// The sampling season has not ended and at least one registered report is outstanding.
    InSeason,
    /// The sampling season has ended but one or more registered reports are still outstanding.
    ReportRunOut,
    /// All registered reports are visible; this does not close their cases or settle economic consequences.
    ReportsComplete,
}

/// Bounded supplied-report replay. Missing tests and case aliases are never silently discarded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeasonReport {
    /// Original inclusive first-contact and sampling boundary.
    pub season_start: ConcreteTime,
    /// Original exclusive first-contact and sampling boundary.
    pub season_end: ConcreteTime,
    /// Inclusive observation cutoff.
    pub as_of: ConcreteTime,
    /// Maximum of season end and every roster member's protocol report horizon; not a forced stop.
    pub report_horizon: ConcreteTime,
    /// Reporting progress, independently of mathematical outcomes and follow-up obligations.
    pub status: SeasonStatus,
    /// Complete original sampling sequence, with observed and unresolved results distinguished.
    pub tests: Vec<TestState>,
    /// Current cases in opening-time/identity order, including separate individual investigations.
    pub cases: Vec<QualityCase>,
    /// Chronological immutable merge edges, preserving every retired identity.
    pub aliases: Vec<CaseAlias>,
    /// Chronological case tape; same-time transitions use deterministic trigger order.
    pub events: Vec<CaseEvent>,
}

impl SeasonReport {
    /// Resolve a current or historical identity to its current case. Unrelated identities return `None`.
    #[must_use]
    pub fn resolve_case(&self, mut id: CaseId) -> Option<&QualityCase> {
        for _ in 0..=self.aliases.len() {
            if let Some(alias) = self.aliases.iter().find(|alias| alias.retired == id) {
                id = alias.survivor;
            } else {
                return self.cases.iter().find(|case| case.id == id);
            }
        }
        None
    }
}

fn invalid(detail: &'static str) -> AcceptanceError {
    AcceptanceError::new(RefusalCode::AcceptanceSeriesBroken, detail)
}

fn case_id(protocol: &AcceptanceProtocol, kind: CaseKind, tests: &[TestId]) -> CaseId {
    let spec = protocol.spec();
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&spec.id.to_le_bytes());
    bytes.extend_from_slice(&spec.version.to_le_bytes());
    bytes.extend_from_slice(&spec.graph.to_le_bytes());
    bytes.extend_from_slice(&spec.criterion.to_le_bytes());
    bytes.extend_from_slice(&spec.series.project.to_le_bytes());
    bytes.extend_from_slice(&spec.series.family.to_le_bytes());
    bytes.extend_from_slice(&spec.series.specified_strength.value().numerator().to_le_bytes());
    bytes.extend_from_slice(&spec.series.specified_strength.value().denominator().to_le_bytes());
    bytes.extend_from_slice(&spec.approval.to_le_bytes());
    bytes.extend_from_slice(&spec.test_age.micros().to_le_bytes());
    bytes.extend_from_slice(&spec.age_tolerance.micros().to_le_bytes());
    bytes.extend_from_slice(&spec.reporting_lag.micros().to_le_bytes());
    bytes.extend_from_slice(&spec.pinned_at.to_le_bytes());
    bytes.extend_from_slice(&spec.population.lab.to_le_bytes());
    bytes.extend_from_slice(&spec.population.method.to_le_bytes());
    bytes.push(match spec.population.size {
        SpecimenSize::Cyl6x12 => 0,
        SpecimenSize::Cyl4x8 => 1,
    });
    bytes.push(match spec.population.cure {
        Cure::StandardCured => 0,
        Cure::FieldCured => 1,
    });
    // There are three possible reasons, and pin() already forbids duplicates. Sort their semantic tags
    // so the identity does not depend on a caller's ordering of this allowed-reason set.
    let mut reasons: Vec<u8> = spec
        .invalidation_reasons
        .iter()
        .map(|reason| match reason {
            InvalidationReason::DamagedSpecimen => 0,
            InvalidationReason::MalformedSpecimen => 1,
            InvalidationReason::ProcedureDeviation => 2,
        })
        .collect();
    reasons.sort_unstable();
    bytes.push(u8::try_from(reasons.len()).expect("a pinned protocol has at most three invalidation reasons"));
    bytes.extend_from_slice(&reasons);
    bytes.push(match kind {
        CaseKind::IndividualTestDeficiency => 0,
        CaseKind::StrengthTrendNonconformance => 1,
    });
    for test in tests {
        bytes.extend_from_slice(&test.to_le_bytes());
    }
    CaseId(hash_domain("fconc-quality-season-case-v1", &bytes))
}

fn new_case(protocol: &AcceptanceProtocol, at: ConcreteTime, trigger: QualityTrigger) -> (QualityCase, CaseEvent) {
    let (kind, tests, windows) = match trigger {
        QualityTrigger::IndividualTestDeficiency { test } => {
            (CaseKind::IndividualTestDeficiency, vec![test], Vec::new())
        }
        QualityTrigger::StrengthTrendNonconformance { window } => {
            (CaseKind::StrengthTrendNonconformance, window.to_vec(), vec![window])
        }
        _ => unreachable!("the standard-cured criterion emits only individual and trend triggers"),
    };
    let id = case_id(protocol, kind, &tests);
    let mut case = QualityCase {
        id,
        kind,
        protocol: protocol.spec().id,
        opened_at: at,
        updated_at: at,
        tests,
        windows,
        obligations: initial_obligations(protocol.spec().id, &trigger),
    };
    case.tests.sort_unstable();
    (case, CaseEvent { at, change: CaseChange::Opened { case: id, trigger } })
}

fn observe_window(report: &mut SeasonReport, protocol: &AcceptanceProtocol, at: ConcreteTime, window: [TestId; 3]) {
    let mut matching: Vec<usize> = report
        .cases
        .iter()
        .enumerate()
        .filter_map(|(index, case)| {
            (case.kind == CaseKind::StrengthTrendNonconformance && case.tests.iter().any(|test| window.contains(test)))
                .then_some(index)
        })
        .collect();
    if matching.is_empty() {
        let (case, event) = new_case(protocol, at, QualityTrigger::StrengthTrendNonconformance { window });
        report.cases.push(case);
        report.events.push(event);
        return;
    }
    matching.sort_by_key(|&index| (report.cases[index].opened_at, report.cases[index].id));
    let survivor = report.cases[matching[0]].id;
    let mut retired = Vec::new();
    let mut tests = window.to_vec();
    let mut windows = vec![window];
    for &index in &matching {
        let case = &report.cases[index];
        tests.extend_from_slice(&case.tests);
        windows.extend_from_slice(&case.windows);
        if case.id != survivor {
            retired.push(case.id);
        }
    }
    tests.sort_unstable();
    tests.dedup();
    windows.sort_unstable();
    windows.dedup();
    retired.sort_unstable();
    report.cases.retain(|case| !retired.contains(&case.id));
    let case = report.cases.iter_mut().find(|case| case.id == survivor).expect("surviving case was retained");
    case.tests = tests;
    case.windows = windows;
    case.updated_at = at;
    let change = if retired.is_empty() {
        CaseChange::Extended { case: survivor, window }
    } else {
        report.aliases.extend(retired.iter().map(|&retired| CaseAlias { retired, survivor, at }));
        CaseChange::Merged { survivor, retired, window }
    };
    report.events.push(CaseEvent { at, change });
}

/// Replay complete report arrivals through `as_of`, deriving only actually observable criterion cases.
///
/// The complete roster is bounded and immutable. Reports must match it byte-for-typed-value, and no two
/// plans may reuse a test, sample or specimen. Input vectors may be reordered without changing output.
/// Same-time triggers sort by family and original sampling position. Refused inputs publish no partial report.
pub fn replay(request: &SeasonRequest, mode: CalculationMode) -> Result<SeasonReport, AcceptanceError> {
    mode.require_sim()?;
    if request.season_start >= request.season_end || request.as_of < request.season_start {
        return Err(invalid("a season needs start < end and an observation cutoff at or after its start"));
    }
    if request.roster.is_empty()
        || request.roster.len() > MAX_SEASON_TESTS
        || request.reports.len() > request.roster.len()
    {
        return Err(invalid("a season needs 1..=512 registered tests and at most one report per test"));
    }
    if request.protocol.spec().population.cure != Cure::StandardCured {
        return Err(AcceptanceError::new(
            RefusalCode::MeasurandMismatch,
            "the standard-cured season criterion cannot pool or substitute field-cured specimens",
        ));
    }
    let mut roster: Vec<&TestPlan> = request.roster.iter().collect();
    roster.sort_by_key(|plan| (plan.spec().sampled_at, plan.spec().test));
    let mut by_test = BTreeMap::new();
    let mut samples = BTreeSet::new();
    let mut specimens = BTreeSet::new();
    for &plan in &roster {
        let spec = plan.spec();
        if spec.assignments.len() > MAX_SEASON_SPECIMENS - specimens.len() {
            return Err(invalid("the complete season roster exceeds 8192 assigned specimens"));
        }
        if spec.first_contact_at < request.season_start
            || spec.sampled_at >= request.season_end
            || !samples.insert(spec.sample)
            || by_test.insert(spec.test, plan).is_some()
        {
            return Err(invalid("season roster is outside its half-open support or reuses a test/sample identity"));
        }
        if TestPlan::register(&request.protocol, spec.clone())? != *plan {
            return Err(AcceptanceError::new(
                RefusalCode::AcceptanceProtocolRetroactive,
                "a roster plan cannot be reinterpreted under a different pinned protocol",
            ));
        }
        for assignment in &spec.assignments {
            if !specimens.insert(assignment.specimen) {
                return Err(AcceptanceError::new(
                    RefusalCode::SpecimenSelectionPostHoc,
                    "a season cannot reuse a specimen across tests, samples or assigned roles",
                ));
            }
        }
    }
    let mut supplied = BTreeMap::new();
    for test in &request.reports {
        let plan = by_test.get(&test.id()).ok_or(invalid("a supplied report has no registered roster position"))?;
        if test.plan() != *plan {
            return Err(AcceptanceError::new(
                RefusalCode::AcceptanceProtocolRetroactive,
                "a report changed its original protocol or complete specimen assignment",
            ));
        }
        if supplied.insert(test.id(), test).is_some() {
            return Err(invalid("a season cannot replace or duplicate a complete test report"));
        }
    }
    let mut report = SeasonReport {
        season_start: request.season_start,
        season_end: request.season_end,
        as_of: request.as_of,
        report_horizon: request.season_end,
        status: SeasonStatus::InSeason,
        tests: Vec::with_capacity(roster.len()),
        cases: Vec::new(),
        aliases: Vec::new(),
        events: Vec::new(),
    };
    let mut visible = Vec::with_capacity(roster.len());
    let mut arrivals = Vec::with_capacity(roster.len());
    for &plan in &roster {
        let contact = plan.spec().first_contact_at;
        let report_horizon = request.protocol.report_horizon(contact, contact)?;
        report.report_horizon = report.report_horizon.max(report_horizon);
        let candidate = supplied.get(&plan.spec().test).copied();
        let available =
            candidate.and_then(|test| test.specimen_results().iter().map(|result| result.reported_at).max());
        let observed = available.is_some_and(|at| at <= request.as_of);
        let test = if observed { candidate } else { None };
        let criterion =
            test.map(|test| evaluate_criterion(&request.protocol, std::slice::from_ref(test))).transpose()?;
        report.tests.push(TestState {
            plan: plan.clone(),
            report_horizon,
            report_status: if observed {
                let available_at = available.expect("an observed test has a complete arrival instant");
                ReportStatus::Reported { available_at, beyond_lag: available_at > report_horizon }
            } else if request.as_of > report_horizon {
                ReportStatus::Overdue
            } else {
                ReportStatus::Pending
            },
            report: test.cloned(),
            criterion: criterion.map(|mut values| values.remove(0)),
            rolling: RollingWindowStatus::NotApplicable,
        });
        visible.push(test);
        arrivals.push(if observed { available } else { None });
    }
    // A private ordinal addresses the complete registered sequence, never the report-arrival order.
    let mut triggers: Vec<(ConcreteTime, CaseKind, usize, QualityTrigger)> = Vec::new();
    for index in 0..roster.len() {
        if let Some(criterion) = &report.tests[index].criterion
            && !criterion.single_ok
        {
            triggers.push((
                arrivals[index].expect("an evaluated test is visible"),
                CaseKind::IndividualTestDeficiency,
                index,
                QualityTrigger::IndividualTestDeficiency { test: criterion.test },
            ));
        }
        if index < 2 {
            continue;
        }
        let window = [roster[index - 2].spec().test, roster[index - 1].spec().test, roster[index].spec().test];
        let missing: Vec<TestId> = (index - 2..=index)
            .filter(|&position| visible[position].is_none())
            .map(|position| roster[position].spec().test)
            .collect();
        if !missing.is_empty() {
            report.tests[index].rolling = RollingWindowStatus::Pending { window, missing };
            continue;
        }
        let tests: Vec<StrengthTest> = (index - 2..=index)
            .map(|position| visible[position].expect("complete window was checked").clone())
            .collect();
        let criterion = evaluate_criterion(&request.protocol, &tests)?.remove(2);
        if criterion.avg_ok == Some(false) {
            let at = (index - 2..=index)
                .map(|position| arrivals[position].expect("complete window was checked"))
                .max()
                .expect("a rolling window has three members");
            triggers.push((
                at,
                CaseKind::StrengthTrendNonconformance,
                index,
                QualityTrigger::StrengthTrendNonconformance { window },
            ));
        }
        report.tests[index].criterion = Some(criterion);
        report.tests[index].rolling = RollingWindowStatus::Evaluated { window };
    }
    triggers.sort_by_key(|(at, kind, index, _)| (*at, *kind, *index));
    for (at, _, _, trigger) in triggers {
        match trigger {
            QualityTrigger::IndividualTestDeficiency { .. } => {
                let (case, event) = new_case(&request.protocol, at, trigger);
                report.cases.push(case);
                report.events.push(event);
            }
            QualityTrigger::StrengthTrendNonconformance { window } => {
                observe_window(&mut report, &request.protocol, at, window);
            }
            _ => unreachable!("this replay derives only standard-cured criterion triggers"),
        }
    }
    report.cases.sort_by_key(|case| (case.opened_at, case.id));
    report.status = if visible.iter().all(Option::is_some) {
        SeasonStatus::ReportsComplete
    } else if request.as_of >= request.season_end {
        SeasonStatus::ReportRunOut
    } else {
        SeasonStatus::InSeason
    };
    Ok(report)
}
