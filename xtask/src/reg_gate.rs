//! GATE-REG-05, M0 toy (plan P3C.md:833, §23.3 ADR-REG-02, §23.5 INV-REG-3/4; GPR R09): three-valued regulatory
//! applicability in `fconc_core::status`.
//!
//! - Kleene tables. xtask writes No, Indeterminate and Yes as 0, 1 and 2, so AND is the minimum and OR the maximum.
//!   `and3` and `or3` must agree on all 9 pairs of values, and an Indeterminate result must carry the first
//!   Indeterminate operand's reason.
//! - The exhaustive table: every assignment of Yes, No or Indeterminate to 3 paths × 3 conditions (3⁹ = 19,683), and
//!   every smaller shape (1–3 paths of 1–3 conditions each), through `binds_of` against xtask's reference evaluator:
//!   the maximum over paths of the minimum over each path's conditions.
//! - FX-REG-TRI-01: five cases, each at two valid dates (2026-01-15 and 2026-09-15) and two record times (2026-02-01
//!   and 2026-12-01), through `Obligation::binding_at`, against expected values derived from ADR-REG-02:
//!   - (a) a repealed primary and a vacated alternate give No;
//!   - (b) one live path among them gives Yes, and a proposed repeal of it enters `watch` without changing `binds`;
//!   - (c) one potentially live path with no approved verification plan, the rest false, gives Indeterminate
//!     (`missing_facts`);
//!   - (d) a repeal effective 2026-07-01, recorded 2026-03-01, with a savings clause for the duty accrued before it,
//!     gives Yes for the accrued period and No after it once the repeal is recorded (Yes before it is recorded);
//!   - (e) an enforcement pause from 2026-05-01, recorded 2026-05-01, leaves `binds` as in (b) and sets `enforcement =
//!     Paused` where the pause is known and in effect.
//!
//! Not built here: the registry rows (M1), the bitemporal fact store and instrument registry, jurisdiction claims,
//! obligation classes and `EvidenceState`.

use fconc_core::blake3::ContentHash;
use fconc_core::ids::{IdMint, SourceId};
use fconc_core::status::{
    Absent, CondInput, Condition, DependencyPath, Enforcement, IndeterminateReason, InstrumentRef, Known, LegalStage,
    Obligation, PathKind, Pause, Tri, and3, or3,
};
use fconc_core::time::{CalendarRef, CivilDate, ConcreteTime};

use super::{CheckRun, violation};

const TABLE: (&str, &str, i32) = ("GATE-REG-05", "KleeneTableMismatch", 8);
const CASE: (&str, &str, i32) = ("GATE-REG-05", "FixtureMismatch", 8);

/// The code whose behaviour this gate checks.
pub const SOURCES: [&str; 1] = ["crates/fconc-core/src/status.rs"];

/// The `binds` evaluator under test, from conditions' values grouped by path.
pub type BindsFn = dyn Fn(&[Vec<Tri>]) -> Tri;

/// One FX-REG-TRI-01 case: its name, its obligation, and the expected binds and enforcement at the four points.
type Case = (&'static str, Obligation, [(Tri, Enforcement); 4]);

const R1: IndeterminateReason = IndeterminateReason::MissingFacts;
const R2: IndeterminateReason = IndeterminateReason::StayScopeUnverified;

fn rank(t: Tri) -> u8 {
    match t {
        Tri::No => 0,
        Tri::Indeterminate(_) => 1,
        Tri::Yes => 2,
    }
}

fn value(r: u8) -> Tri {
    match r {
        0 => Tri::No,
        1 => Tri::Indeterminate(R1),
        _ => Tri::Yes,
    }
}

/// The Kleene tables and reason propagation. Returns (pairs checked, mismatches).
fn tables(problems: &mut Vec<String>) -> u32 {
    let mut n = 0;
    for a in 0..3 {
        for b in 0..3 {
            let (x, y) = (value(a), if b == 1 { Tri::Indeterminate(R2) } else { value(b) });
            for (name, got, want) in [("and3", and3(x, y), a.min(b)), ("or3", or3(x, y), a.max(b))] {
                n += 1;
                let reason_ok = match got {
                    // The first Indeterminate operand's reason.
                    Tri::Indeterminate(r) => r == if a == 1 { R1 } else { R2 },
                    _ => true,
                };
                if rank(got) != want || !reason_ok {
                    problems.push(format!("{name}({x:?}, {y:?}) = {got:?}; Kleene gives rank {want}"));
                }
            }
        }
    }
    n
}

/// Every assignment over every shape of 1–3 paths with 1–3 conditions. Returns (assignments, of which 3×3,
/// mismatches); the first five mismatches are kept as details.
fn exhaustive(binds: &BindsFn, problems: &mut Vec<String>) -> (u64, u64, u64) {
    let (mut all, mut full, mut bad) = (0_u64, 0_u64, 0_u64);
    let mut shapes: Vec<Vec<usize>> = Vec::new();
    for p in 1..=3_usize {
        let mut shape = vec![1; p];
        loop {
            shapes.push(shape.clone());
            let Some(i) = shape.iter().position(|c| *c < 3) else { break };
            shape[i] += 1;
            for c in &mut shape[..i] {
                *c = 1;
            }
        }
    }
    for shape in shapes {
        let cells: usize = shape.iter().sum();
        for code in 0..3_u32.pow(cells as u32) {
            let mut digits = (0..cells).scan(code, |c, _| {
                let d = (*c % 3) as u8;
                *c /= 3;
                Some(d)
            });
            let grid: Vec<Vec<u8>> = shape.iter().map(|&k| (&mut digits).take(k).collect()).collect();
            let want = grid.iter().map(|path| *path.iter().min().unwrap_or(&1)).max().unwrap_or(1);
            let tri: Vec<Vec<Tri>> = grid.iter().map(|path| path.iter().map(|d| value(*d)).collect()).collect();
            let got = binds(&tri);
            all += 1;
            if shape == [3, 3, 3] {
                full += 1;
            }
            if rank(got) != want {
                bad += 1;
                if problems.len() < 5 {
                    problems
                        .push(format!("shape {shape:?}, assignment {grid:?}: binds {got:?}, reference rank {want}"));
                }
            }
        }
    }
    (all, full, bad)
}

fn date(y: i32, m: u8, d: u8, cal: CalendarRef) -> CivilDate {
    CivilDate::new(y, m, d, cal).expect("a valid date")
}

/// Microseconds at 00:00Z on a date (for record times).
fn at(y: i64, m: i64, d: i64) -> ConcreteTime {
    // Days from 1970-01-01 by the civil-from-days inverse (Hinnant).
    let (y, m) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * m + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    ConcreteTime((era * 146_097 + doe - 719_468) * 86_400_000_000)
}

fn instrument(n: u8) -> InstrumentRef {
    InstrumentRef(ContentHash([n; 32]))
}

fn known(input: CondInput, recorded: ConcreteTime) -> Known {
    Known { input, recorded }
}

/// FX-REG-TRI-01. Returns the number of (case, valid date, record time) evaluations.
fn fixtures(problems: &mut Vec<String>) -> u32 {
    let source: SourceId = IdMint::new(0x7E9).and_then(|mut m| m.mint()).expect("a fresh id");
    let cal = CalendarRef::Publisher(source);
    let d = |y, m, dd| date(y, m, dd, cal);
    let early = at(2019, 6, 1);
    let effective = |n, y| Condition {
        instrument: instrument(n),
        inputs: vec![known(CondInput::Stage { stage: LegalStage::Effective, from: d(y, 1, 1) }, early)],
    };
    let with = |mut c: Condition, extra: Known| {
        c.inputs.push(extra);
        c
    };
    let path = |kind, conditions| DependencyPath { kind, conditions };
    let repealed = path(
        PathKind::Primary,
        vec![with(effective(1, 2020), known(CondInput::Repeal { effective: d(2025, 6, 1) }, at(2025, 5, 1)))],
    );
    let vacated = path(
        PathKind::AlternateVerification(instrument(2)),
        vec![with(effective(2, 2021), known(CondInput::Vacatur { effective: d(2025, 3, 1) }, at(2025, 3, 2)))],
    );
    let live = path(
        PathKind::IncorporatedPermitTerm(instrument(3)),
        vec![with(
            effective(3, 2020),
            known(CondInput::Stage { stage: LegalStage::Proposed, from: d(2026, 1, 1) }, early),
        )],
    );
    let unverified = path(
        PathKind::AlternateVerification(instrument(4)),
        vec![with(effective(4, 2020), known(CondInput::EvidenceAbsent(Absent::NoVerificationPlan), early))],
    );
    let primary_e = path(
        PathKind::Primary,
        vec![with(effective(5, 2020), known(CondInput::Repeal { effective: d(2026, 7, 1) }, at(2026, 3, 1)))],
    );
    let savings = path(
        PathKind::AccruedDuty { from: d(2020, 1, 1), to: d(2026, 7, 1) },
        vec![Condition {
            instrument: instrument(6),
            inputs: vec![known(CondInput::Stage { stage: LegalStage::Effective, from: d(2020, 1, 1) }, at(2026, 3, 1))],
        }],
    );
    let ob = |paths: Vec<DependencyPath>, pauses: Vec<Pause>| Obligation { paths, pauses };
    let pause = Pause { source: instrument(7), from: d(2026, 5, 1), recorded: at(2026, 5, 1) };
    let (yes, no, ind) = (Tri::Yes, Tri::No, Tri::Indeterminate(IndeterminateReason::MissingFacts));
    let (active, paused) = (Enforcement::Active, Enforcement::Paused(instrument(7)));
    // Each case: the obligation, then for (V1, R1), (V2, R1), (V1, R2), (V2, R2): binds and enforcement.
    let cases: [Case; 5] = [
        ("(a) every path inactive", ob(vec![repealed.clone(), vacated.clone()], vec![]), [(no, active); 4]),
        ("(b) one live path", ob(vec![repealed.clone(), vacated.clone(), live.clone()], vec![]), [(yes, active); 4]),
        (
            "(c) a missing verification plan",
            ob(vec![repealed.clone(), vacated.clone(), unverified], vec![]),
            [(ind, active); 4],
        ),
        (
            "(d) a repeal with a savings clause",
            ob(vec![primary_e, savings], vec![]),
            [(yes, active), (yes, active), (yes, active), (no, active)],
        ),
        (
            "(e) an enforcement pause",
            ob(vec![repealed, vacated, live], vec![pause]),
            [(yes, active), (yes, active), (yes, active), (yes, paused)],
        ),
    ];
    let points = [
        (d(2026, 1, 15), at(2026, 2, 1)),
        (d(2026, 9, 15), at(2026, 2, 1)),
        (d(2026, 1, 15), at(2026, 12, 1)),
        (d(2026, 9, 15), at(2026, 12, 1)),
    ];
    let mut n = 0;
    for (what, ob, want) in &cases {
        for ((valid, record), (binds, enforcement)) in points.iter().zip(want) {
            n += 1;
            let b = ob.binding_at(valid, *record);
            if b.binds != *binds || b.enforcement != *enforcement {
                problems.push(format!(
                    "FX-REG-TRI-01 {what} at {} recorded {}: binds {:?}, enforcement {:?}; expected {binds:?}, \
                     {enforcement:?}",
                    valid.iso_date(),
                    record.0,
                    b.binds,
                    b.enforcement
                ));
            }
            // (b): the proposed repeal of the live path's instrument is watched and changes nothing.
            if what.starts_with("(b)") && !b.watch.contains(&instrument(3)) {
                problems.push(format!("FX-REG-TRI-01 {what}: the proposed repeal is not in watch"));
            }
        }
    }
    n
}

/// GATE-REG-05's M0 toy leg on `fconc_core::status`.
#[must_use]
pub fn check_reg_tri() -> CheckRun {
    check_reg_tri_with(&fconc_core::status::binds_of)
}

/// [`check_reg_tri`] with the exhaustive table evaluated through `binds`.
#[must_use]
pub fn check_reg_tri_with(binds: &BindsFn) -> CheckRun {
    let mut run = CheckRun::default();
    let (mut t, mut e, mut f) = (Vec::new(), Vec::new(), Vec::new());
    let pairs = tables(&mut t);
    let (all, full, bad) = exhaustive(binds, &mut e);
    let evaluations = fixtures(&mut f);
    run.steps.push(("kleene".to_owned(), "and3, or3 and binds_of against a min/max Kleene model".to_owned()));
    run.arith.push((
        "tables".to_owned(),
        format!(
            "and3 and or3 on all {} value pairs against min and max, reasons included: mismatches {}; pass rule: 0",
            pairs / 2,
            t.len()
        ),
    ));
    run.arith.push((
        "exhaustive".to_owned(),
        format!(
            "binds_of on {all} assignments over every shape of 1–3 paths × 1–3 conditions, {full} of them the 3 × 3 \
             table (3⁹), against the maximum over paths of the minimum over conditions: mismatches {bad}; pass rule: 0"
        ),
    ));
    run.arith.push((
        "fixtures".to_owned(),
        format!(
            "FX-REG-TRI-01: 5 cases × 2 valid dates × 2 record times = {evaluations} bindings against ADR-REG-02's \
             expected values: mismatches {}; pass rule: 0",
            f.len()
        ),
    ));
    for d in t.into_iter().chain(e).take(5) {
        run.violations.push(violation(TABLE, d));
    }
    for d in f.into_iter().take(5) {
        run.violations.push(violation(CASE, d));
    }
    run
}
