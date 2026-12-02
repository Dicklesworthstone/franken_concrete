//! GATE-CLAIM-01, M0 leg in part (plan P2 §7, §11.5; ADR-CLAIM-03, ADR-CLAIM-09; GPR EM-05, EM-06; IR-15): the
//! no-laundering rules that `fconc_core::claim` implements.
//!
//! - The ADR-CLAIM-03 order (P2.md:51). xtask writes it as an explicit relation (Assertion < Assumed <
//!   {ModelledUncalibrated, Transferred, Elicited} < ModelledCalibrated < Derived < Measured, the middle three
//!   incomparable) and checks
//!   `meet` against the greatest lower bound found by search and `at_least` against the relation, on all 64 pairs,
//!   with commutativity, associativity (512 triples) and idempotence.
//! - NL-1 and NL-2 on 10⁵ generated provenance DAGs. Leaves carry seeded classes, origins, availability and validity
//!   supports; each derived node applies a seeded transform to 1–3 earlier nodes. Against xtask's own propagation:
//!   class = glb(ceiling(transform), glb(inputs)), with the ceilings of the §7.4 table (P2.md:221); origins are the
//!   union; availability is the latest; a support point is in support exactly when every inherited and own constraint
//!   contains it and no input lacks its support. Every stored label is checked: at or below the computed class it
//!   passes, otherwise it refuses 201. A model, bridge or transfer without its own support refuses 208; a derivation
//!   posing as an observation refuses 201.
//! - NL-9 and admission. Each DAG's last node is admitted for a seeded use (mode, purpose, target origin, cutoff,
//!   support point). xtask predicts the set of rules the use breaks: outside support (208), synthetic ancestry for an
//!   observed target (407, NL-9), a counterfactual outside Sim or for an observed target (404), evidence after the
//!   cutoff (206), an assertion as a decision input (202). The module must accept exactly when the set is empty and
//!   otherwise refuse with a code in it.
//! - Known answers: FX-EVID-NL1-01 and -02; FX-EVID-NL1-03's copy half; FX-EVID-NL1-04's class half; FX-ORIGIN-01,
//!   -02 and -03 in one run.
//!
//! Not built here: NL-3 and FX-VERIFY-01..03 (no attestation, `AdoptForDecision` or `VerifyAgainstSource` code
//! exists), so FX-EVID-NL1-03's signature half too; FX-EVID-NL1-04's lineage (evidence carries no observation id or
//! derivation edges); FMT-CLAIM-1 golden bytes (not frozen); the planted `metric_key: String` build failure (no
//! `Claim<T>` type; it needs a compile-fail harness); and NL-4..NL-8 and NL-10..NL-14, which this gate does not
//! check.

use std::collections::{BTreeMap, BTreeSet};

use fconc_core::blake3::ContentHash;
use fconc_core::claim::{
    ClaimError, Evidence, EvidenceClassKind, EvidenceOrigin, EvidencePurpose, EvidenceUse, ExecutionMode, SupportAxis,
    SupportId, SupportPoint, SupportRange, TransformKind, ValiditySupport, derive_class,
};
use fconc_core::time::ConcreteTime;
use fconc_core::units::exact::Rational;

use super::units_gate::Rng;
use super::{CheckRun, violation};

const ORDER: (&str, &str, i32) = ("GATE-CLAIM-01", "ClassOrderBroken", 8);
const CLASS: (&str, &str, i32) = ("GATE-CLAIM-01", "DerivationDiffersFromOracle", 8);
const DECLARED: (&str, &str, i32) = ("GATE-CLAIM-01", "DeclaredLabelMisjudged", 8);
const ADMIT: (&str, &str, i32) = ("GATE-CLAIM-01", "AdmissionDiffersFromOracle", 8);
const REFUSED: (&str, &str, i32) = ("GATE-CLAIM-01", "ValidDerivationRefused", 8);
const ACCEPTED: (&str, &str, i32) = ("GATE-CLAIM-01", "InvalidDerivationAccepted", 8);
const CODE: (&str, &str, i32) = ("GATE-CLAIM-01", "WrongRefusalCode", 8);
const KNOWN: (&str, &str, i32) = ("GATE-CLAIM-01", "KnownAnswerMismatch", 8);
// Refusals compared by number.
const MISSING: u16 = 200;
const ABOVE_CEILING: u16 = 201;
const ASSERTION_LEAF: u16 = 202;
const AFTER_CUTOFF: u16 = 206;
const OUTSIDE_SUPPORT: u16 = 208;
const COUNTERFACTUAL: u16 = 404;
const SYNTHETIC: u16 = 407;

/// The pass rule's generated provenance DAGs.
pub const DAGS: u32 = 100_000;
/// The fixed seed of the fuzz, so a rerun writes the same record.
pub const SEED: u64 = 0xC1A1_0001_5EED_0001;
/// The code whose behaviour this gate checks; the record lists these files among its inputs.
pub const SOURCES: [&str; 2] = ["crates/fconc-core/src/claim.rs", "crates/fconc-core/src/refusal.rs"];

const DAY: i64 = 86_400_000_000;
const ANCHOR: i64 = 1_767_225_600_000_000;

type Class = EvidenceClassKind;

/// `Evidence::derive`'s shape.
pub type DeriveFn =
    dyn Fn(TransformKind, &[&Evidence], ConcreteTime, Option<ValiditySupport>) -> Result<Evidence, ClaimError>;

/// The claim calls the gate makes: the module's own in the gate, sabotaged ones in a planted record.
pub struct Claims<'a> {
    /// `Evidence::derive`.
    pub derive: &'a DeriveFn,
    /// `Evidence::admit`.
    pub admit: &'a dyn Fn(&Evidence, &EvidenceUse<'_>) -> Result<(), ClaimError>,
}

fn day(d: i128) -> ConcreteTime {
    ConcreteTime::from_micros(ANCHOR + DAY * i64::try_from(d).unwrap_or(0))
}

fn hash(tag: u8, n: u64) -> ContentHash {
    let mut b = [0_u8; 32];
    b[0] = tag;
    b[1..9].copy_from_slice(&n.to_be_bytes());
    ContentHash(b)
}

fn code(e: ClaimError) -> u16 {
    e.refusal_code().number()
}

// ---------------------------------------------------------------------------------------------------------------
// The ADR-CLAIM-03 order, written as a relation.

/// The covering relation: each class and the classes directly above it.
fn covers(c: Class) -> &'static [Class] {
    use EvidenceClassKind as K;
    match c {
        K::Assertion => &[K::Assumed],
        K::Assumed => &[K::ModelledUncalibrated, K::Transferred, K::Elicited],
        K::ModelledUncalibrated | K::Transferred | K::Elicited => &[K::ModelledCalibrated],
        K::ModelledCalibrated => &[K::Derived],
        K::Derived => &[K::Measured],
        K::Measured => &[],
    }
}

/// `a ≤ b`: b is reachable from a by covering steps.
fn below(a: Class, b: Class) -> bool {
    let mut seen = vec![a];
    let mut at = 0;
    while let Some(&c) = seen.get(at) {
        if c == b {
            return true;
        }
        for &up in covers(c) {
            if !seen.contains(&up) {
                seen.push(up);
            }
        }
        at += 1;
    }
    false
}

/// The greatest lower bound by search; `None` if there is none or it is not unique.
fn glb(a: Class, b: Class) -> Option<Class> {
    let lower: Vec<Class> = Class::ALL.into_iter().filter(|c| below(*c, a) && below(*c, b)).collect();
    let greatest: Vec<Class> = lower.iter().copied().filter(|c| lower.iter().all(|d| below(*d, *c))).collect();
    (greatest.len() == 1).then(|| greatest[0])
}

fn glb_all(cs: &[Class]) -> Option<Class> {
    let (first, rest) = cs.split_first()?;
    rest.iter().try_fold(*first, |m, c| glb(m, *c))
}

fn ceiling(t: TransformKind) -> Class {
    use EvidenceClassKind as K;
    match t {
        TransformKind::Observation { class } => class,
        TransformKind::Copy | TransformKind::ExactConversion => K::Measured,
        TransformKind::Arithmetic
        | TransformKind::Aggregation
        | TransformKind::RegulatoryFormula
        | TransformKind::EstimatedBridge => K::Derived,
        TransformKind::Model { validated: true } => K::ModelledCalibrated,
        TransformKind::Model { validated: false } => K::ModelledUncalibrated,
        TransformKind::Transfer => K::Transferred,
        TransformKind::Elicitation => K::Elicited,
        TransformKind::Assumption => K::Assumed,
        TransformKind::Extraction => K::Assertion,
    }
}

fn order_laws() -> Vec<String> {
    let mut bad = Vec::new();
    let all = Class::ALL;
    for a in all {
        if a.meet(a) != a {
            bad.push(format!("meet({a}, {a}) is {}", a.meet(a)));
        }
        for b in all {
            if Some(a.meet(b)) != glb(a, b) {
                bad.push(format!("meet({a}, {b}) is {}; the greatest lower bound is {:?}", a.meet(b), glb(a, b)));
            }
            if a.meet(b) != b.meet(a) {
                bad.push(format!("meet({a}, {b}) ≠ meet({b}, {a})"));
            }
            if a.at_least(b) != below(b, a) {
                bad.push(format!("{a}.at_least({b}) is {}; the order says {}", a.at_least(b), below(b, a)));
            }
            for c in all {
                if a.meet(b).meet(c) != a.meet(b.meet(c)) {
                    bad.push(format!("meet is not associative on {a}, {b}, {c}"));
                }
            }
        }
    }
    bad
}

// ---------------------------------------------------------------------------------------------------------------
// Generated DAGs and xtask's propagation.

const AXES: [SupportAxis; 2] = [SupportAxis::CuringTemperatureCelsius, SupportAxis::SpecimenAgeDays];

/// A support constraint as xtask keeps it: scope and per-axis integer ranges.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Constraint {
    scope: u64,
    ranges: Vec<(usize, i128, i128)>,
}

impl Constraint {
    fn build(&self) -> Option<ValiditySupport> {
        let ranges: Vec<(SupportAxis, SupportRange)> = self
            .ranges
            .iter()
            .map(|(a, lo, hi)| {
                Some((AXES[*a], SupportRange::new(Rational::from_integer(*lo), Rational::from_integer(*hi)).ok()?))
            })
            .collect::<Option<_>>()?;
        ValiditySupport::new(SupportId::from_digest(hash(0x5A, self.scope)), &ranges).ok()
    }

    fn contains(&self, p: &Point) -> bool {
        self.scope == p.scope
            && self.ranges.iter().all(|(a, lo, hi)| p.coords.get(a).is_some_and(|v| lo <= v && v <= hi))
    }
}

#[derive(Clone, Debug)]
struct Point {
    scope: u64,
    coords: BTreeMap<usize, i128>,
}

impl Point {
    fn build(&self) -> Option<SupportPoint> {
        let coords: Vec<(SupportAxis, Rational)> =
            self.coords.iter().map(|(a, v)| (AXES[*a], Rational::from_integer(*v))).collect();
        SupportPoint::new(SupportId::from_digest(hash(0x5A, self.scope)), &coords).ok()
    }
}

/// xtask's record of one node.
#[derive(Clone, Debug)]
struct Node {
    class: Class,
    origins: BTreeSet<EvidenceOrigin>,
    available: i128,
    constraints: Vec<Constraint>,
    missing: bool,
}

impl Node {
    fn in_support(&self, p: Option<&Point>) -> bool {
        !self.missing
            && (self.constraints.is_empty() || p.is_some_and(|p| self.constraints.iter().all(|c| c.contains(p))))
    }
}

const ORIGINS: [EvidenceOrigin; 6] = [
    EvidenceOrigin::Synthetic,
    EvidenceOrigin::ObservedPublic,
    EvidenceOrigin::ObservedTenant,
    EvidenceOrigin::Experiment,
    EvidenceOrigin::HistoricalObservation,
    EvidenceOrigin::CounterfactualInference,
];

const TRANSFORMS: [TransformKind; 12] = [
    TransformKind::Copy,
    TransformKind::ExactConversion,
    TransformKind::Arithmetic,
    TransformKind::Aggregation,
    TransformKind::RegulatoryFormula,
    TransformKind::EstimatedBridge,
    TransformKind::Model { validated: true },
    TransformKind::Model { validated: false },
    TransformKind::Transfer,
    TransformKind::Elicitation,
    TransformKind::Assumption,
    TransformKind::Extraction,
];

fn needs_support(t: TransformKind) -> bool {
    matches!(t, TransformKind::Model { validated: true } | TransformKind::EstimatedBridge | TransformKind::Transfer)
}

fn pick<T: Copy>(rng: &mut Rng, all: &[T]) -> T {
    all[usize::try_from(rng.range(0, i128::try_from(all.len()).unwrap_or(1) - 1)).unwrap_or(0)]
}

fn constraint(rng: &mut Rng) -> Constraint {
    let mut ranges = Vec::new();
    for a in 0..AXES.len() {
        if rng.range(0, 2) > 0 {
            let lo = rng.range(0, 30);
            ranges.push((a, lo, lo + rng.range(0, 20)));
        }
    }
    Constraint { scope: u64::from(rng.range(0, 9) == 0), ranges }
}

fn point(rng: &mut Rng) -> Point {
    let mut coords = BTreeMap::new();
    for a in 0..AXES.len() {
        if rng.range(0, 5) > 0 {
            coords.insert(a, rng.range(0, 50));
        }
    }
    Point { scope: u64::from(rng.range(0, 9) == 0), coords }
}

#[derive(Default)]
struct Tally {
    dags: u64,
    nodes: u64,
    labels: u64,
    admissions: [u64; 2],
    /// Uses that break exactly one rule, by its refusal: the cases where skipping that rule alone shows.
    single: BTreeMap<u16, u64>,
    plants: BTreeMap<&'static str, [u64; 2]>,
    problems: Vec<((&'static str, &'static str, i32), String)>,
    counts: BTreeMap<&'static str, u64>,
}

impl Tally {
    fn problem(&mut self, kind: (&'static str, &'static str, i32), detail: String) {
        let n = self.counts.entry(kind.1).or_default();
        *n += 1;
        if *n <= 5 {
            self.problems.push((kind, detail));
        }
    }

    fn n(&self, kind: (&str, &str, i32)) -> u64 {
        self.counts.get(kind.1).copied().unwrap_or(0)
    }

    fn plant(&mut self, kind: &'static str, got: Result<(), ClaimError>, want: u16) {
        let right = matches!(got, Err(e) if code(e) == want);
        let row = self.plants.entry(kind).or_default();
        row[0] += 1;
        row[1] += u64::from(right);
        match got {
            Ok(()) => self.problem(ACCEPTED, format!("{kind} was accepted")),
            Err(e) if !right => self.problem(CODE, format!("{kind} refused {} ({}), not {want}", code(e), e.detail())),
            Err(_) => {}
        }
    }
}

/// One DAG: its leaves, derived nodes, and one admission of the last node.
fn dag(rng: &mut Rng, c: &Claims<'_>, t: &mut Tally, n: u32) {
    let mut built: Vec<Evidence> = Vec::new();
    let mut mine: Vec<Node> = Vec::new();
    for _ in 0..rng.range(2, 5) {
        let class = pick(rng, &Class::ALL);
        // One leaf in four may be synthetic or counterfactual; the rest are observed.
        let origin = if rng.range(0, 3) == 0 { pick(rng, &ORIGINS) } else { pick(rng, &ORIGINS[1..5]) };
        let available = rng.range(0, 30);
        let validity = (rng.range(0, 4) > 0).then(|| constraint(rng));
        let missing = matches!(class, Class::ModelledCalibrated | Class::Transferred) && validity.is_none();
        let support = validity.as_ref().and_then(Constraint::build);
        built.push(Evidence::leaf(class, origin, day(available), support));
        mine.push(Node {
            class,
            origins: BTreeSet::from([origin]),
            available,
            constraints: validity.into_iter().collect(),
            missing,
        });
    }
    t.dags += 1;
    for k in 0..rng.range(1, 6) {
        let transform = pick(rng, &TRANSFORMS);
        let mut inputs: Vec<usize> = Vec::new();
        for _ in 0..rng.range(1, 3) {
            let j = usize::try_from(rng.range(0, i128::try_from(built.len()).unwrap_or(1) - 1)).unwrap_or(0);
            if !inputs.contains(&j) {
                inputs.push(j);
            }
        }
        let available = rng.range(0, 30);
        let own = if needs_support(transform) {
            (rng.range(0, 9) > 0).then(|| constraint(rng))
        } else {
            (rng.range(0, 4) == 0).then(|| constraint(rng))
        };
        let refs: Vec<&Evidence> = inputs.iter().map(|j| &built[*j]).collect();
        let at = format!("DAG {n} node {k} ({transform:?} of {inputs:?})");
        let got = (c.derive)(transform, &refs, day(available), own.as_ref().and_then(Constraint::build));
        if needs_support(transform) && own.is_none() {
            t.plant("a model, bridge or transfer without its own support", got.map(|_| ()), OUTSIDE_SUPPORT);
            continue;
        }
        let classes: Vec<Class> = inputs.iter().map(|j| mine[*j].class).collect();
        let Some(class) = glb_all(&classes).and_then(|w| glb(ceiling(transform), w)) else {
            t.problem(ORDER, format!("{at}: the order has no greatest lower bound for {classes:?}"));
            continue;
        };
        let mut node = Node { class, origins: BTreeSet::new(), available, constraints: Vec::new(), missing: false };
        for j in &inputs {
            let input = &mine[*j];
            node.origins.extend(input.origins.iter().copied());
            node.available = node.available.max(input.available);
            node.missing |= input.missing;
            for con in &input.constraints {
                if !node.constraints.contains(con) {
                    node.constraints.push(con.clone());
                }
            }
        }
        if let Some(own) = own
            && !node.constraints.contains(&own)
        {
            node.constraints.push(own);
        }
        let e = match got {
            Ok(e) => e,
            Err(e) => {
                t.problem(REFUSED, format!("{at}: refused {} ({})", code(e), e.detail()));
                continue;
            }
        };
        t.nodes += 1;
        let probe = point(rng);
        let probe_built = probe.build();
        let same = e.class() == node.class
            && *e.origins() == node.origins
            && e.available_at() == day(node.available)
            && e.in_support(probe_built.as_ref()) == node.in_support(Some(&probe))
            && e.in_support(None) == node.in_support(None);
        if !same {
            t.problem(
                CLASS,
                format!(
                    "{at}: the module has {} from {:?} at {:?}, in support {} at {probe:?}; xtask has {node:?}, {}",
                    e.class(),
                    e.origins(),
                    e.available_at(),
                    e.in_support(probe_built.as_ref()),
                    node.in_support(Some(&probe))
                ),
            );
        }
        // NL-2: every stored label at or below the computed class passes; any other refuses 201.
        if let Ok(d) = derive_class(transform, &classes) {
            for declared in Class::ALL {
                t.labels += 1;
                let ok = d.check_declared(declared);
                if ok.is_ok() != below(declared, node.class)
                    || ok.is_err_and(|e| code(e) != ABOVE_CEILING)
                    || d.ceiling() != ceiling(transform)
                {
                    t.problem(DECLARED, format!("{at}: label {declared} judged {ok:?}; computed class {}", node.class));
                }
            }
        }
        built.push(e);
        mine.push(node);
    }
    admission(rng, c, t, n, &built, &mine);
}

/// The rules a use breaks, as xtask reads NL-9, the support rule, the information set and the assertion rule.
fn broken(node: &Node, use_at: (ExecutionMode, EvidencePurpose, EvidenceOrigin, i128), p: Option<&Point>) -> Vec<u16> {
    let (mode, purpose, target, cutoff) = use_at;
    let observed = matches!(
        target,
        EvidenceOrigin::ObservedPublic
            | EvidenceOrigin::ObservedTenant
            | EvidenceOrigin::Experiment
            | EvidenceOrigin::HistoricalObservation
    );
    let mut out = Vec::new();
    if !node.in_support(p) {
        out.push(OUTSIDE_SUPPORT);
    }
    if observed && node.origins.contains(&EvidenceOrigin::Synthetic) {
        out.push(SYNTHETIC);
    }
    if node.origins.contains(&EvidenceOrigin::CounterfactualInference) && (mode != ExecutionMode::Sim || observed) {
        out.push(COUNTERFACTUAL);
    }
    if node.available > cutoff {
        out.push(AFTER_CUTOFF);
    }
    if purpose == EvidencePurpose::Decision && node.class == Class::Assertion {
        out.push(ASSERTION_LEAF);
    }
    out
}

/// A point inside every constraint of `node`, when they share a scope and their ranges intersect.
fn inside(rng: &mut Rng, node: &Node) -> Option<Point> {
    let scope = node.constraints.first().map_or(0, |c| c.scope);
    if node.constraints.iter().any(|c| c.scope != scope) {
        return None;
    }
    let mut coords = BTreeMap::new();
    for a in 0..AXES.len() {
        let (mut lo, mut hi, mut bound) = (0, 50, false);
        for (axis, l, h) in node.constraints.iter().flat_map(|c| c.ranges.iter()) {
            if *axis == a {
                (lo, hi, bound) = (lo.max(*l), hi.min(*h), true);
            }
        }
        if lo > hi {
            return None;
        }
        if bound || rng.range(0, 1) == 0 {
            coords.insert(a, rng.range(lo, hi));
        }
    }
    Some(Point { scope, coords })
}

fn admission(rng: &mut Rng, c: &Claims<'_>, t: &mut Tally, n: u32, built: &[Evidence], mine: &[Node]) {
    let (Some(e), Some(node)) = (built.last(), mine.last()) else { return };
    let modes = [ExecutionMode::Sim, ExecutionMode::Replay, ExecutionMode::Shadow, ExecutionMode::Real];
    let purposes = [EvidencePurpose::Calibration, EvidencePurpose::Resolution, EvidencePurpose::Decision];
    // Half the cutoffs sit at or just after the evidence's availability, so both sides of the boundary are drawn.
    let cutoff = if rng.range(0, 1) == 0 { node.available + rng.range(0, 1) } else { rng.range(0, 30) };
    let use_at = (pick(rng, &modes), pick(rng, &purposes), pick(rng, &ORIGINS), cutoff);
    // A third of the probes are inside every constraint when that is possible, a third anywhere, a third absent.
    let probe = match rng.range(0, 2) {
        0 => inside(rng, node).or_else(|| Some(point(rng))),
        1 => Some(point(rng)),
        _ => None,
    };
    let built_probe = probe.as_ref().and_then(Point::build);
    let request = EvidenceUse {
        mode: use_at.0,
        purpose: use_at.1,
        target_origin: use_at.2,
        information_cutoff: day(use_at.3),
        support: built_probe.as_ref(),
    };
    let want = broken(node, use_at, probe.as_ref());
    let got = (c.admit)(e, &request);
    t.admissions[usize::from(!want.is_empty())] += 1;
    if let [only] = want[..] {
        *t.single.entry(only).or_default() += 1;
    }
    let fine = match got {
        Ok(()) => want.is_empty(),
        Err(err) => want.contains(&code(err)),
    };
    if !fine {
        t.problem(ADMIT, format!("DAG {n}: admitting {node:?} for {use_at:?} at {probe:?}: {got:?}; breaks {want:?}"));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Known answers.

fn measured(origin: EvidenceOrigin, d: i128) -> Evidence {
    Evidence::leaf(Class::Measured, origin, day(d), None)
}

fn expect(what: &str, got: Result<(), ClaimError>, want: Option<u16>) -> Result<(), String> {
    match (got, want) {
        (Ok(()), None) => Ok(()),
        (Err(e), Some(w)) if code(e) == w => Ok(()),
        (got, want) => {
            Err(format!("{what}: got {got:?}, want {}", want.map_or("acceptance".to_owned(), |w| w.to_string())))
        }
    }
}

/// A Shadow decision on a tenant's real material at a support point, information cut off on day 10.
fn decide(p: &SupportPoint) -> EvidenceUse<'_> {
    EvidenceUse {
        mode: ExecutionMode::Shadow,
        purpose: EvidencePurpose::Decision,
        target_origin: EvidenceOrigin::ObservedTenant,
        information_cutoff: day(10),
        support: Some(p),
    }
}

fn known(c: &Claims<'_>, lines: &mut Vec<String>) -> Result<(), String> {
    let at = day(1);
    let lab = EvidenceOrigin::ObservedTenant;
    // FX-EVID-NL1-01: mass / density from two Measured leaves is Derived; a planted Measured label refuses 201.
    let (mass, density) = (measured(lab, 0), measured(lab, 0));
    let volume = (c.derive)(TransformKind::Arithmetic, &[&mass, &density], at, None).map_err(|e| e.to_string())?;
    let d = derive_class(TransformKind::Arithmetic, &[Class::Measured, Class::Measured]).map_err(|e| e.to_string())?;
    if volume.class() != Class::Derived {
        return Err(format!("FX-EVID-NL1-01: mass / density is {}, want Derived", volume.class()));
    }
    expect("FX-EVID-NL1-01's planted Measured label", d.check_declared(Class::Measured), Some(ABOVE_CEILING))?;
    lines.push(
        "FX-EVID-NL1-01: mass / density from two Measured leaves is Derived; a planted Measured label refuses 201"
            .to_owned(),
    );

    // FX-EVID-NL1-02: a validated maturity model on measured temperatures is ModelledCalibrated inside its support
    // (here curing at 5–35 °C) and refuses 208 at a curing temperature outside it.
    let scope = SupportId::from_digest(hash(0x3A, 1));
    let range = SupportRange::new(Rational::from_integer(5), Rational::from_integer(35)).map_err(|e| e.to_string())?;
    let support =
        ValiditySupport::new(scope, &[(SupportAxis::CuringTemperatureCelsius, range)]).map_err(|e| e.to_string())?;
    let temps = [measured(lab, 0), measured(lab, 0)];
    let model = (c.derive)(TransformKind::Model { validated: true }, &[&temps[0], &temps[1]], at, Some(support))
        .map_err(|e| e.to_string())?;
    let curing = |celsius: i128| {
        SupportPoint::new(scope, &[(SupportAxis::CuringTemperatureCelsius, Rational::from_integer(celsius))])
    };
    let (inside, outside) = (curing(20).map_err(|e| e.to_string())?, curing(40).map_err(|e| e.to_string())?);
    if model.class() != Class::ModelledCalibrated {
        return Err(format!("FX-EVID-NL1-02: the validated model's output is {}", model.class()));
    }
    expect("FX-EVID-NL1-02 at 20 °C", (c.admit)(&model, &decide(&inside)), None)?;
    expect("FX-EVID-NL1-02 at 40 °C", (c.admit)(&model, &decide(&outside)), Some(OUTSIDE_SUPPORT))?;
    lines.push(
        "FX-EVID-NL1-02: a validated maturity model on measured temperatures is ModelledCalibrated; admitted at 20 °C \
         inside its 5–35 °C support, refused 208 at 40 °C"
            .to_owned(),
    );

    // FX-EVID-NL1-03 (copy half): copying an untrusted number leaves it Assertion.
    let untrusted = Evidence::leaf(Class::Assertion, EvidenceOrigin::ObservedPublic, day(0), None);
    let copy = (c.derive)(TransformKind::Copy, &[&untrusted], at, None).map_err(|e| e.to_string())?;
    // FX-EVID-NL1-04 (class half): an exact st → µg conversion stays Measured.
    let short_tons = measured(lab, 0);
    let micrograms = (c.derive)(TransformKind::ExactConversion, &[&short_tons], at, None).map_err(|e| e.to_string())?;
    if copy.class() != Class::Assertion || micrograms.class() != Class::Measured {
        return Err(format!(
            "FX-EVID-NL1-03/04: a copied assertion is {}, an exact conversion {}",
            copy.class(),
            micrograms.class()
        ));
    }
    lines.push(
        "FX-EVID-NL1-03 (copy half): a copied assertion stays Assertion; FX-EVID-NL1-04 (class half): an exact st → µg \
         conversion of a Measured reading stays Measured, transform ExactConversion"
            .to_owned(),
    );

    // FX-ORIGIN-01..03 in one run.
    let synthetic_cylinder = measured(EvidenceOrigin::Synthetic, 0);
    let lab_result = measured(lab, 2);
    let calibrate = |cutoff: i128| EvidenceUse {
        mode: ExecutionMode::Shadow,
        purpose: EvidencePurpose::Calibration,
        target_origin: lab,
        information_cutoff: day(cutoff),
        support: None,
    };
    expect(
        "FX-ORIGIN-01 (a synthetic cylinder calibrating a real sensor)",
        (c.admit)(&synthetic_cylinder, &calibrate(10)),
        Some(SYNTHETIC),
    )?;
    expect(
        "FX-ORIGIN-02 (a real lab result, read-only in Shadow, calibrating a real model)",
        (c.admit)(&lab_result, &calibrate(10)),
        None,
    )?;
    expect(
        "FX-ORIGIN-03 (a later lab result for an earlier forecast)",
        (c.admit)(&lab_result, &calibrate(1)),
        Some(AFTER_CUTOFF),
    )?;
    lines.push(
        "FX-ORIGIN-01..03 in one run: a synthetic cylinder cannot calibrate a real sensor (407); a real lab result \
         ingested read-only in Shadow calibrates a real-material model; the same result, available on day 2, cannot \
         enter a forecast's day-1 information set (206)"
            .to_owned(),
    );
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------
// The gate.

/// Runs the M0 leg against `fconc_core::claim`.
#[must_use]
pub fn check_claim(seed: u64, dags: u32) -> CheckRun {
    check_claim_with(seed, dags, &Claims { derive: &Evidence::derive, admit: &Evidence::admit })
}

/// [`check_claim`] with the derivations and admissions made through `c`.
#[must_use]
pub fn check_claim_with(seed: u64, dags: u32, c: &Claims<'_>) -> CheckRun {
    let mut run = CheckRun::default();
    run.steps.push(("order".to_owned(), "meet and at_least on all 64 class pairs against xtask's relation".to_owned()));
    let bad = order_laws();
    run.arith.push((
        "order".to_owned(),
        format!(
            "ADR-CLAIM-03: on 8 classes, 64 pairs and 512 triples, meet equals the greatest lower bound found by \
             search, at_least equals the order, and meet is commutative, associative and idempotent: {} breaks; \
             pass rule: 0",
            bad.len()
        ),
    ));
    for b in bad.into_iter().take(5) {
        run.violations.push(violation(ORDER, b));
    }
    run.steps.push(("fuzz".to_owned(), format!("{dags} generated provenance DAGs against fconc_core::claim")));
    let mut t = Tally::default();
    let mut rng = Rng(seed);
    for n in 0..dags {
        dag(&mut rng, c, &mut t, n);
    }
    let leaf = Evidence::leaf(Class::Measured, EvidenceOrigin::ObservedTenant, day(0), None);
    t.plant(
        "a derivation posing as an observation",
        (c.derive)(TransformKind::Observation { class: Class::Measured }, &[&leaf], day(1), None).map(|_| ()),
        ABOVE_CEILING,
    );
    t.plant(
        "a derivation with no input",
        (c.derive)(TransformKind::Arithmetic, &[], day(1), None).map(|_| ()),
        MISSING,
    );
    run.arith.push((
        "fuzz".to_owned(),
        format!(
            "NL-1: {} DAGs, seed {seed:#018x}, {} derived nodes: class, origins, availability or support differing \
             from xtask's propagation {}, valid derivations refused {}; NL-2: {} stored labels judged, misjudged {}; \
             pass rule: all 0",
            t.dags,
            t.nodes,
            t.n(CLASS),
            t.n(REFUSED),
            t.labels,
            t.n(DECLARED)
        ),
    ));
    run.arith.push((
        "fuzz admission".to_owned(),
        format!(
            "NL-9 and admission: {} uses that break no rule and {} that break at least one (support 208, synthetic \
             ancestry 407, counterfactual 404, after the cutoff 206, assertion as a decision input 202): accepted or \
             refused outside the broken set {}; pass rule: 0. Uses breaking one rule alone: {}",
            t.admissions[0],
            t.admissions[1],
            t.n(ADMIT),
            [OUTSIDE_SUPPORT, SYNTHETIC, COUNTERFACTUAL, AFTER_CUTOFF, ASSERTION_LEAF]
                .iter()
                .map(|r| format!("{r} {}", t.single.get(r).copied().unwrap_or(0)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    ));
    let planted: u64 = t.plants.values().map(|r| r[0]).sum();
    run.arith.push((
        "fuzz planted".to_owned(),
        format!(
            "{planted} planted invalid derivations of {} kinds: accepted {}, refused with another code {}; pass rule: \
             all 0",
            t.plants.len(),
            t.n(ACCEPTED),
            t.n(CODE)
        ),
    ));
    for (kind, row) in &t.plants {
        run.arith
            .push((format!("planted {kind}"), format!("{kind}: {} planted, {} refused as expected", row[0], row[1])));
    }
    for (name, n) in &t.counts {
        if *n > 5 {
            run.arith.push((format!("fuzz problems {name}"), format!("{n} in all (first 5 listed)")));
        }
    }
    for (kind, detail) in t.problems {
        run.violations.push(violation(kind, detail));
    }
    let mut lines = Vec::new();
    if let Err(e) = known(c, &mut lines) {
        run.violations.push(violation(KNOWN, e));
    }
    run.steps.push(("known answers".to_owned(), format!("{} fixture lines", lines.len())));
    for (j, line) in lines.into_iter().enumerate() {
        run.arith.push((format!("known {}", j + 1), line));
    }
    run.arith.push((
        "not built".to_owned(),
        "NL-3 and FX-VERIFY-01..03 (no attestation, AdoptForDecision or VerifyAgainstSource code), so \
         FX-EVID-NL1-03's signature half; FX-EVID-NL1-04's lineage (evidence carries no observation id or derivation \
         edges); FMT-CLAIM-1 golden bytes (not frozen); the planted metric_key: String build failure (no Claim<T> \
         type; needs a compile-fail harness); NL-4..NL-8 and NL-10..NL-14, not checked by this gate"
            .to_owned(),
    ));
    run
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_relation_has_the_planned_shape() {
        use EvidenceClassKind as K;
        assert!(below(K::Assertion, K::Measured));
        assert!(!below(K::Transferred, K::Elicited) && !below(K::Elicited, K::Transferred));
        assert_eq!(glb(K::Transferred, K::Elicited), Some(K::Assumed));
        assert_eq!(glb(K::Measured, K::ModelledUncalibrated), Some(K::ModelledUncalibrated));
        assert!(order_laws().is_empty(), "{:?}", order_laws());
    }
}
