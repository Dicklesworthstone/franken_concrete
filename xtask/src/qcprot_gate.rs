//! GATE-QC-PROT-01, M0 toy algebra (plan P3B.md:1808, §20.7, §20.14; IR-18, IR-27 F05; GPR D02): the protocol
//! run-out in `fconc_core::acceptance`. The season end is a parameter of the toy protocol algebra,
//! `AcceptanceProtocol::report_horizon(last_contact, season_end)`.
//!
//! - FX-QC-AGE-01: a 90-day high-SCM mix committed on 2026-11-30, the last day of a Quality season that ends
//!   2026-12-01, is broken at 90 days and reported within its registered lag. It resolves: its test assembles and
//!   the criterion evaluates it, after the season end and inside the run-out horizon.
//! - For each registered age (7, 28, 56 and 90 days), seeded commit dates in the 120 days before a season end, with
//!   seeded tolerances and lags, are run through the protocol. The latest break the assembler accepts, plus the
//!   registered lag, is the exposure's end; one microsecond past the tolerance the assembler refuses 132. The horizon
//!   must cover that end and the season end, and equal the later of the two: the run-out comes from the protocol,
//!   not from the season or a fixed age.
//! - FX-QC-AGE-02: a 28-day cylinder offered against a 56-day contract refuses 132, at assignment and at break.
//! - FX-QC-AGE-03: re-pinning a protocol from 28 to 56 days after a failing 28-day result refuses 860, both when the
//!   failing test is evaluated under the new pin and when its sample is registered again under it. Under the
//!   original protocol the deficiency still fires.
//!
//! Not built: the M1 leg on `fconc-gym::{season, runout}` (FX-QC-AGE-01 on a Quality season, 10³ fuzzed commit
//! dates in the gym), and the cash-settlement and investigation clocks that follow a report, which
//! `report_horizon` does not claim. Every case runs in `CalculationMode::Sim`.

use std::fmt::Debug;

use fconc_core::acceptance::{
    AcceptanceError, AcceptanceProtocol, CalculationMode, Cure, InvalidationReason, ProtocolSpec, Psi, QualityTrigger,
    SeriesKey, SpecimenAssignment, SpecimenDisposition, SpecimenPopulation, SpecimenResult, SpecimenRole, SpecimenSize,
    StrengthTest, TestPlan, TestPlanSpec, evaluate_criterion,
};
use fconc_core::ids::{
    ExternalDetermination, GraphEdition, IdMint, Lab, Mix, Project, Protocol, RuleEdition, Sample, Specimen, Test,
};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime, Span};

use super::determ_gate::day;
use super::units_gate::Rng;
use super::{CheckRun, violation};

type Kind = (&'static str, &'static str, i32);
type Problems = Vec<(Kind, String)>;

const TRUNCATED: Kind = ("GATE-QC-PROT-01", "ExposureTruncated", 8);
const NOT_FROM_PROTOCOL: Kind = ("GATE-QC-PROT-01", "HorizonNotFromProtocol", 8);
const AGE: Kind = ("GATE-QC-PROT-01", "AgeFixtureFailed", 8);
// Refusals compared by number, with their exits.
const NOT_PROTOCOL_AGE: (u16, u8) = (132, 3);
const RETROACTIVE: (u16, u8) = (860, 3);
/// The registered test ages, in days.
const AGES: [i64; 4] = [7, 28, 56, 90];
const DAY: i64 = 86_400_000_000;
/// Details kept per violation kind; the rest are counted.
const SHOWN: usize = 4;

/// The code whose behaviour this gate checks.
pub const SOURCES: [&str; 2] = ["crates/fconc-core/src/acceptance.rs", "crates/fconc-core/src/acceptance/protocol.rs"];
/// The fixed seed of the run-out sweep.
pub const SEED: u64 = 0x0C9A_0001_5EED_0001;
/// Seeded commit dates per registered age.
pub const DATES: u32 = 1_000;

/// The run-out horizon under test: the protocol, the last cement-water contact and the season end.
pub type HorizonFn = dyn Fn(&AcceptanceProtocol, ConcreteTime, ConcreteTime) -> Result<ConcreteTime, RefusalCode>;

/// Why a fixture produced no value: a typed refusal, or a failure in building the fixture itself.
#[derive(Debug)]
enum Fail {
    Refused(u16, u8),
    Setup(String),
}

impl From<AcceptanceError> for Fail {
    fn from(e: AcceptanceError) -> Self {
        let c = e.refusal_code();
        Self::Refused(c.number(), c.exit())
    }
}

fn setup<E: Debug>(e: E) -> Fail {
    Fail::Setup(format!("{e:?}"))
}

fn refused<T>(r: Result<T, Fail>, code: (u16, u8)) -> bool {
    matches!(r, Err(Fail::Refused(n, x)) if (n, x) == code)
}

/// YYYY-MM-DD of a time, for the record (Howard Hinnant's civil-from-days).
fn date(t: ConcreteTime) -> String {
    let z = t.0.div_euclid(DAY) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

fn days(n: i64) -> Result<Span, Fail> {
    Span::from_days(n).map_err(setup)
}

fn plus(t: ConcreteTime, s: Span) -> Result<ConcreteTime, Fail> {
    t.checked_add(s).map_err(setup)
}

/// A 4,000 psi, 6×12 standard-cured protocol of the given age, tolerance and lag, pinned at `pinned_at`.
fn protocol(
    mint: &mut IdMint,
    age: i64,
    tolerance: Span,
    lag: Span,
    pinned_at: ConcreteTime,
) -> Result<AcceptanceProtocol, Fail> {
    let spec = ProtocolSpec {
        id: mint.mint::<Protocol>().map_err(setup)?,
        version: 1,
        criterion: mint.mint::<RuleEdition>().map_err(setup)?,
        graph: mint.mint::<GraphEdition>().map_err(setup)?,
        approval: mint.mint::<ExternalDetermination>().map_err(setup)?,
        series: SeriesKey {
            project: mint.mint::<Project>().map_err(setup)?,
            family: mint.mint::<Mix>().map_err(setup)?,
            specified_strength: Psi::from_integer(4_000)?,
        },
        test_age: days(age)?,
        age_tolerance: tolerance,
        reporting_lag: lag,
        population: SpecimenPopulation {
            size: SpecimenSize::Cyl6x12,
            cure: Cure::StandardCured,
            lab: mint.mint::<Lab>().map_err(setup)?,
            method: mint.mint::<RuleEdition>().map_err(setup)?,
        },
        invalidation_reasons: vec![InvalidationReason::DamagedSpecimen],
        pinned_at,
    };
    Ok(AcceptanceProtocol::pin(spec, CalculationMode::Sim)?)
}

/// Two acceptance cylinders of one sample cast at `cast`, assigned the given age.
fn plan_spec(mint: &mut IdMint, p: &AcceptanceProtocol, cast: ConcreteTime, age: Span) -> Result<TestPlanSpec, Fail> {
    let mut assignments = Vec::with_capacity(2);
    for _ in 0..2 {
        assignments.push(SpecimenAssignment {
            specimen: mint.mint::<Specimen>().map_err(setup)?,
            age,
            role: SpecimenRole::Acceptance,
            population: p.spec().population,
        });
    }
    Ok(TestPlanSpec {
        test: mint.mint::<Test>().map_err(setup)?,
        sample: mint.mint::<Sample>().map_err(setup)?,
        first_contact_at: cast,
        sampled_at: cast,
        registered_at: cast,
        assignments,
    })
}

/// Every assigned cylinder broken at `broken`, reported `lag` later, at `strength` psi.
fn assemble(plan: &TestPlan, broken: ConcreteTime, lag: Span, strength: i128) -> Result<StrengthTest, Fail> {
    let mut results = Vec::with_capacity(plan.spec().assignments.len());
    for a in &plan.spec().assignments {
        results.push(SpecimenResult {
            specimen: a.specimen,
            broken_at: broken,
            reported_at: plus(broken, lag)?,
            disposition: SpecimenDisposition::Measured(Psi::from_integer(strength)?),
        });
    }
    Ok(plan.assemble(results)?)
}

/// One commit through the protocol: (exposure end, horizon). The exposure end is the latest report the protocol
/// accepts; a break one microsecond later than the latest accepted one must refuse 132.
struct Runout {
    end: ConcreteTime,
    horizon: ConcreteTime,
    edge_refused: bool,
}

fn runout(
    mint: &mut IdMint,
    h: &HorizonFn,
    age: i64,
    (tolerance, lag): (Span, Span),
    commit: ConcreteTime,
    season_end: ConcreteTime,
) -> Result<Runout, Fail> {
    let p = protocol(mint, age, tolerance, lag, ConcreteTime(commit.0 - DAY))?;
    let horizon = h(&p, commit, season_end).map_err(|c| Fail::Refused(c.number(), c.exit()))?;
    let plan = TestPlan::register(&p, plan_spec(mint, &p, commit, p.spec().test_age)?)?;
    let latest = plus(plus(commit, p.spec().test_age)?, tolerance)?;
    let test = assemble(&plan, latest, lag, 4_500)?;
    let end = test.specimen_results().iter().map(|r| r.reported_at).max().unwrap_or(latest);
    let edge_refused = refused(assemble(&plan, ConcreteTime(latest.0 + 1), lag, 4_500), NOT_PROTOCOL_AGE);
    Ok(Runout { end, horizon, edge_refused })
}

/// Judges one run-out: the horizon must be the later of the exposure's end and the season end.
fn judge(r: &Runout, season_end: ConcreteTime, what: &str, problems: &mut Problems) {
    let want = r.end.max(season_end);
    let kind = if r.horizon < want {
        TRUNCATED
    } else if r.horizon > want {
        NOT_FROM_PROTOCOL
    } else {
        return;
    };
    let detail = format!(
        "{what}: horizon {} against the protocol's latest report {} and season end {}",
        date(r.horizon),
        date(r.end),
        date(season_end)
    );
    problems.push((kind, detail));
}

fn tally(problems: &Problems, kind: Kind) -> usize {
    problems.iter().filter(|(k, _)| *k == kind).count()
}

/// Runs the gate on `fconc_core`'s own horizon.
#[must_use]
pub fn check_qc_prot(seed: u64, dates: u32) -> CheckRun {
    let own = |p: &AcceptanceProtocol, c: ConcreteTime, s: ConcreteTime| {
        p.report_horizon(c, s).map_err(AcceptanceError::refusal_code)
    };
    check_qc_prot_with(seed, dates, &own)
}

/// Runs the gate on a given horizon; the age fixtures always run on `fconc_core` itself.
#[must_use]
pub fn check_qc_prot_with(seed: u64, dates: u32, h: &HorizonFn) -> CheckRun {
    let mut run = CheckRun::default();
    let mut problems = Problems::new();
    let r = |s: &str| s.to_owned();
    match fixtures(seed, dates, h, &mut problems) {
        Ok(lines) => {
            run.steps.push((r("age-01"), r("FX-QC-AGE-01 and each registered age on the season's last day")));
            run.steps.push((r("runout"), format!("{dates} seeded commit dates per registered age")));
            run.steps.push((r("age-02-03"), r("FX-QC-AGE-02 and FX-QC-AGE-03")));
            run.arith.extend(lines);
        }
        Err(Fail::Refused(n, x)) => problems.push((AGE, format!("a fixture was refused {n} (exit {x})"))),
        Err(Fail::Setup(e)) => problems.push((AGE, format!("a fixture could not be built: {e}"))),
    }
    run.arith.push((r("known"), format!("mismatches {}; pass rule: 0", problems.len())));
    // Every mismatch is counted; the record keeps the first few details of each kind.
    for kind in [TRUNCATED, NOT_FROM_PROTOCOL, AGE] {
        let n = tally(&problems, kind);
        for (_, detail) in problems.iter().filter(|(k, _)| *k == kind).take(SHOWN) {
            run.violations.push(violation(kind, detail.clone()));
        }
        if n > SHOWN {
            run.violations.push(violation(kind, format!("{} more of this kind not shown", n - SHOWN)));
        }
    }
    run
}

fn fixtures(seed: u64, dates: u32, h: &HorizonFn, problems: &mut Problems) -> Result<Vec<(String, String)>, Fail> {
    let mut mint = IdMint::new(seed).map_err(setup)?;
    let mut lines = Vec::new();
    let season_end = day(2026, 12, 1);
    let last_day = day(2026, 11, 30);
    let r = |s: &str| s.to_owned();

    // FX-QC-AGE-01: the 90-day mix committed on the season's last day, tolerance 0 and a 2-day lag.
    let lag = days(2)?;
    let p = protocol(&mut mint, 90, Span::from_micros(0), lag, day(2026, 11, 29))?;
    let horizon = h(&p, last_day, season_end).map_err(|c| Fail::Refused(c.number(), c.exit()))?;
    let plan = TestPlan::register(&p, plan_spec(&mut mint, &p, last_day, p.spec().test_age)?)?;
    let broken = plus(last_day, p.spec().test_age)?;
    let test = assemble(&plan, broken, lag, 4_500)?;
    let reported = plus(broken, lag)?;
    let evaluated = evaluate_criterion(&p, std::slice::from_ref(&test))?;
    let resolves = evaluated.len() == 1
        && evaluated[0].single_ok
        && evaluated[0].triggers.is_empty()
        && reported > season_end
        && reported <= horizon;
    if !resolves {
        problems.push((
            TRUNCATED,
            format!(
                "FX-QC-AGE-01: reported {} against horizon {}; evaluated {}",
                date(reported),
                date(horizon),
                evaluated.len()
            ),
        ));
    }
    lines.push((
        r("age-01"),
        format!(
            "FX-QC-AGE-01: a 90-day mix committed {}, the last day of a Quality season ending {}, tolerance 0 and lag \
             2 d: broken {}, reported {}, horizon {}; the test assembles and the criterion evaluates it (single_ok, no \
             trigger) after the season end and inside the horizon: {resolves}",
            date(last_day),
            date(season_end),
            date(broken),
            date(reported),
            date(horizon)
        ),
    ));

    // Each registered age committed on the season's last day.
    let mut by_age = Vec::new();
    for age in AGES {
        let ro = runout(&mut mint, h, age, (Span::from_micros(0), lag), last_day, season_end)?;
        judge(&ro, season_end, &format!("{age}-day protocol committed on the season's last day"), problems);
        by_age.push(format!("{age} d {}", date(ro.horizon)));
    }
    lines.push((
        r("ages"),
        format!(
            "committed on the season's last day with lag 2 d, horizons by age: {} (season end {})",
            by_age.join(", "),
            date(season_end)
        ),
    ));

    // The seeded sweep.
    let mut rng = Rng(seed);
    let (truncated, overlong) = (tally(problems, TRUNCATED), tally(problems, NOT_FROM_PROTOCOL));
    let (mut points, mut edges, mut past_season) = (0u32, 0u32, 0u32);
    for age in AGES {
        let max_tolerance = (age - 1).min(3) * DAY;
        for _ in 0..dates {
            let back = i64::try_from(rng.range(0, i128::from(120 * DAY))).map_err(setup)?;
            let tolerance = Span::from_micros(i64::try_from(rng.range(0, i128::from(max_tolerance))).map_err(setup)?);
            let lag = Span::from_micros(i64::try_from(rng.range(0, i128::from(14 * DAY))).map_err(setup)?);
            let commit = ConcreteTime(season_end.0 - back);
            let ro = runout(&mut mint, h, age, (tolerance, lag), commit, season_end)?;
            points += 1;
            edges += u32::from(ro.edge_refused);
            past_season += u32::from(ro.end > season_end);
            judge(&ro, season_end, &format!("{age}-day protocol committed {}", date(commit)), problems);
        }
    }
    if edges != points {
        problems
            .push((AGE, format!("a break past the tolerance was accepted at {} of {points} points", points - edges)));
    }
    lines.push((
        r("runout"),
        format!(
            "{dates} seeded commit dates per age (7, 28, 56, 90 d) in the 120 days before a season end, seed \
             {seed:#018x}, tolerances 0-3 d below the age, lags 0-14 d: {points} run-outs, {past_season} of them past \
             the season end; exposures truncated {}; horizons other than the later of the protocol's latest report \
             and the season end {}; the latest break accepted and 1 µs later refused 132 (exit 3): {edges}/{points}",
            tally(problems, TRUNCATED) - truncated,
            tally(problems, NOT_FROM_PROTOCOL) - overlong
        ),
    ));

    // FX-QC-AGE-02: a 28-day cylinder against a 56-day contract.
    let cast = day(2026, 6, 1);
    let p56 = protocol(&mut mint, 56, Span::from_micros(0), days(2)?, day(2026, 5, 31))?;
    let at_assignment = refused(
        TestPlan::register(&p56, plan_spec(&mut mint, &p56, cast, days(28)?)?).map_err(Fail::from),
        NOT_PROTOCOL_AGE,
    );
    let plan = TestPlan::register(&p56, plan_spec(&mut mint, &p56, cast, p56.spec().test_age)?)?;
    let at_break = refused(assemble(&plan, plus(cast, days(28)?)?, days(2)?, 4_500), NOT_PROTOCOL_AGE);
    if !(at_assignment && at_break) {
        problems.push((AGE, format!("FX-QC-AGE-02: refused 132 at assignment {at_assignment}, at break {at_break}")));
    }
    lines.push((
        r("age-02"),
        format!(
            "FX-QC-AGE-02: a 28-day cylinder offered against a 56-day contract refused 132 (exit 3): at assignment \
             {at_assignment}, at break {at_break}"
        ),
    ));

    // FX-QC-AGE-03: re-pinning from 28 to 56 days after a failing 28-day result.
    let p28 = protocol(&mut mint, 28, Span::from_micros(0), days(2)?, day(2026, 5, 31))?;
    let plan = TestPlan::register(&p28, plan_spec(&mut mint, &p28, cast, p28.spec().test_age)?)?;
    let failing = assemble(&plan, plus(cast, days(28)?)?, days(2)?, 3_499)?;
    let deficient = |p: &AcceptanceProtocol| -> Result<bool, Fail> {
        let out = evaluate_criterion(p, std::slice::from_ref(&failing))?;
        Ok(out.len() == 1
            && !out[0].single_ok
            && out[0].triggers.iter().any(|t| matches!(t, QualityTrigger::IndividualTestDeficiency { .. })))
    };
    let failed_first = deficient(&p28)?;
    let mut changed = p28.spec().clone();
    changed.version += 1;
    changed.test_age = days(56)?;
    changed.pinned_at = day(2026, 7, 5);
    let p56b = AcceptanceProtocol::pin(changed, CalculationMode::Sim)?;
    let evaluated = refused(deficient(&p56b), RETROACTIVE);
    let registered = refused(TestPlan::register(&p56b, plan.spec().clone()).map_err(Fail::from), RETROACTIVE);
    let still = deficient(&p28)?;
    if !(failed_first && evaluated && registered && still) {
        problems.push((
            AGE,
            format!(
                "FX-QC-AGE-03: failed first {failed_first}, 860 when evaluated {evaluated}, 860 when registered \
                 {registered}, deficiency kept {still}"
            ),
        ));
    }
    lines.push((
        r("age-03"),
        format!(
            "FX-QC-AGE-03: a 3,499 psi 28-day result on f'c 4,000 fires IndividualTestDeficiency: {failed_first}; \
             re-pinned to 56 days on {} it refuses 860 (exit 3) when the failing test is evaluated under the new pin \
             {evaluated} and when its sample is registered again under it {registered}; under the original protocol \
             the deficiency still fires: {still}",
            date(day(2026, 7, 5))
        ),
    ));
    Ok(lines)
}
