//! GATE-QUAL-FCR-01, GATE-QUAL-CRIT-01 and the M0 toy leg of GATE-QC-LB-01 (plan §20.7, §20.9, §20.14), run
//! over `fconc_core::acceptance`. The fixtures are transcribed from the plan text, not from that module's own
//! tests, so these gates check it independently. Every case runs in `CalculationMode::Sim`; none is a
//! real-lane verdict.

use std::cmp::Ordering;

use fconc_core::acceptance::{
    AcceptanceError, AcceptanceProtocol, Applicability, Branch, CalculationMode, Cure, FcrBasis, FcrBranch, FcrResult,
    InvalidationReason, ObligationNode, ObligationState, ProtocolSpec, Psi, QualityTrigger, RecordedDeterminationRef,
    SeriesKey, SpecimenAssignment, SpecimenDisposition, SpecimenPopulation, SpecimenResult, SpecimenRole,
    SpecimenSize, StrengthTest, TestPlan, TestPlanSpec, evaluate_criterion, initial_obligations,
    required_average_strength, stats, trend_episodes,
};
use fconc_core::ids::{
    Claim, ExternalDetermination, GraphEdition, IdMint, Lab, Mix, Project, Protocol, RuleEdition, Sample, Specimen,
    Test,
};
use fconc_core::time::{ConcreteTime, Span};
use fconc_core::units::exact::Rational;

use super::{CheckRun, violation};

const FCR_MISMATCH: (&str, &str, i32) = ("GATE-QUAL-FCR-01", "KnownAnswerMismatch", 8);
const PRINTED: (&str, &str, i32) = ("GATE-QUAL-FCR-01", "PrintedRowMismatch", 8);
const FOIL: (&str, &str, i32) = ("GATE-QUAL-FCR-01", "FoilNotRefused", 8);
const LEGAL: (&str, &str, i32) = ("GATE-QUAL-FCR-01", "LegalPolicyRefused", 8);
const DERIVATION: (&str, &str, i32) = ("GATE-QUAL-FCR-01", "DerivationMismatch", 8);
const CRIT: (&str, &str, i32) = ("GATE-QUAL-CRIT-01", "CriterionFixtureFailed", 8);
const LB: (&str, &str, i32) = ("GATE-QC-LB-01", "BranchFixtureFailed", 8);

/// Why a fixture did not produce a value: a typed refusal, or a setup failure in the fixture itself.
#[derive(Debug)]
enum Fail {
    Refused(u16, String),
    Setup(String),
    Mismatch(String),
}

impl From<AcceptanceError> for Fail {
    fn from(e: AcceptanceError) -> Self {
        Self::Refused(e.refusal_code().number(), e.to_string())
    }
}

impl std::fmt::Display for Fail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Refused(code, d) => write!(f, "refused {code}: {d}"),
            Self::Setup(d) => write!(f, "fixture setup failed: {d}"),
            Self::Mismatch(d) => write!(f, "{d}"),
        }
    }
}

fn setup<E: std::fmt::Debug>(e: E) -> Fail {
    Fail::Setup(format!("{e:?}"))
}

fn ratio(num: i128, den: i128) -> Result<Rational, Fail> {
    Rational::new(num, den).map_err(setup)
}

fn psi(v: i128) -> Result<Psi, Fail> {
    Ok(Psi::from_integer(v)?)
}

fn day(d: i64) -> Result<ConcreteTime, Fail> {
    Ok(ConcreteTime::from_micros(Span::from_days(d).map_err(setup)?.micros()))
}

/// An exact decimal when the value terminates within 12 places, else `num/den`.
fn dec(r: Rational) -> String {
    let (num, den) = (r.numerator(), r.denominator());
    for places in 0..=12u32 {
        let p = 10_i128.pow(places);
        if p % den == 0 {
            let v = num * (p / den);
            if places == 0 {
                return v.to_string();
            }
            let a = v.unsigned_abs();
            let pu = p.unsigned_abs();
            let sign = if v < 0 { "-" } else { "" };
            return format!("{sign}{}.{:0w$}", a / pu, a % pu, w = places as usize);
        }
    }
    format!("{num}/{den}")
}

fn abs(r: Rational) -> Result<Rational, Fail> {
    if r.numerator() < 0 { r.checked_neg().map_err(setup) } else { Ok(r) }
}

fn fcr(mint: &mut IdMint, fc: i128, s: i128, n: u16) -> Result<FcrResult, Fail> {
    let rule = mint.mint::<RuleEdition>().map_err(setup)?;
    let claim = mint.mint::<Claim>().map_err(setup)?;
    let basis = FcrBasis::documented(rule, psi(s)?, n, claim)?;
    Ok(required_average_strength(psi(fc)?, basis, CalculationMode::Sim)?)
}

fn protocol(mint: &mut IdMint, fc: i128, size: SpecimenSize) -> Result<AcceptanceProtocol, Fail> {
    let spec = ProtocolSpec {
        id: mint.mint::<Protocol>().map_err(setup)?,
        version: 1,
        criterion: mint.mint::<RuleEdition>().map_err(setup)?,
        graph: mint.mint::<GraphEdition>().map_err(setup)?,
        approval: mint.mint::<ExternalDetermination>().map_err(setup)?,
        series: SeriesKey {
            project: mint.mint::<Project>().map_err(setup)?,
            family: mint.mint::<Mix>().map_err(setup)?,
            specified_strength: psi(fc)?,
        },
        test_age: Span::from_days(28).map_err(setup)?,
        age_tolerance: Span::from_micros(0),
        reporting_lag: Span::from_days(2).map_err(setup)?,
        population: SpecimenPopulation {
            size,
            cure: Cure::StandardCured,
            lab: mint.mint::<Lab>().map_err(setup)?,
            method: mint.mint::<RuleEdition>().map_err(setup)?,
        },
        invalidation_reasons: vec![InvalidationReason::DamagedSpecimen],
        pinned_at: day(0)?,
    };
    Ok(AcceptanceProtocol::pin(spec, CalculationMode::Sim)?)
}

/// Registers `values.len()` acceptance cylinders for one sample cast on `sampled`, then assembles them broken at
/// the protocol's age with the given strengths.
fn strength_test(
    mint: &mut IdMint,
    p: &AcceptanceProtocol,
    sampled: i64,
    values: &[i128],
) -> Result<StrengthTest, Fail> {
    let mut assignments = Vec::with_capacity(values.len());
    for _ in values {
        assignments.push(SpecimenAssignment {
            specimen: mint.mint::<Specimen>().map_err(setup)?,
            age: p.spec().test_age,
            role: SpecimenRole::Acceptance,
            population: p.spec().population,
        });
    }
    let spec = TestPlanSpec {
        test: mint.mint::<Test>().map_err(setup)?,
        sample: mint.mint::<Sample>().map_err(setup)?,
        first_contact_at: day(sampled)?,
        sampled_at: day(sampled)?,
        registered_at: day(sampled)?,
        assignments,
    };
    let plan = TestPlan::register(p, spec)?;
    let mut results = Vec::with_capacity(values.len());
    for (a, v) in plan.spec().assignments.iter().zip(values) {
        let broken_at = plan.spec().first_contact_at.checked_add(a.age).map_err(setup)?;
        results.push(SpecimenResult {
            specimen: a.specimen,
            broken_at,
            reported_at: broken_at.checked_add(Span::from_days(1).map_err(setup)?).map_err(setup)?,
            disposition: SpecimenDisposition::Measured(psi(*v)?),
        });
    }
    Ok(plan.assemble(results)?)
}

/// A known f′cr (§20.7): f′c, s, n, the expected f′cr as `num/den` psi, and the governing branch.
#[derive(Clone, Copy, Debug)]
pub struct FcrCase {
    /// Fixture id.
    pub id: &'static str,
    /// f′c.
    pub fc: i128,
    /// Documented s.
    pub s: i128,
    /// Tests behind s.
    pub n: u16,
    /// Expected f′cr.
    pub fcr: (i128, i128),
    /// Expected governing branch.
    pub branch: FcrBranch,
}

/// E242/E243, the seven Snell rows (the plan's formula column), the f′c 6,000 branch values, and the branch
/// crossover either side of s = 500/0.99 ≈ 505.05 psi (§20.7 Known answer; DERIVATION).
#[must_use]
pub fn fcr_cases() -> Vec<FcrCase> {
    use FcrBranch::{IndividualTest as I, ThreeTestAverage as A};
    let c = |id, fc, s, fcr, branch| FcrCase { id, fc, s, n: 30, fcr, branch };
    vec![
        c("E242-S412", 4_000, 412, (455_208, 100), A),
        c("E242-S512", 4_000, 512, (469_296, 100), I),
        c("E242-S700", 4_000, 700, (5_131, 1), I),
        c("SNELL-S350", 4_000, 350, (4_469, 1), A),
        c("SNELL-S450", 4_000, 450, (4_603, 1), A),
        c("SNELL-S550", 4_000, 550, (47_815, 10), I),
        c("SNELL-S650", 4_000, 650, (50_145, 10), I),
        c("SNELL-S750", 4_000, 750, (52_475, 10), I),
        c("SNELL-S1200", 4_000, 1_200, (6_296, 1), I),
        c("SNELL-S1500", 4_000, 1_500, (6_995, 1), I),
        c("HIGH-S512", 6_000, 512, (668_608, 100), A),
        c("HIGH-S700", 6_000, 700, (7_031, 1), I),
        c("CROSS-S505", 4_000, 505, (46_767, 10), A),
        c("CROSS-S506", 4_000, 506, (467_898, 100), I),
    ]
}

/// Snell 2024 Table 1's printed f′cr at f′c 4,000 (via R7 §3.f): `(s, printed)`.
pub const SNELL_PRINTED: [(i128, i128); 7] =
    [(350, 4_470), (450, 4_600), (550, 4_780), (650, 5_020), (750, 5_250), (1_200, 6_300), (1_500, 7_000)];

/// The printed table's step: values are printed to 10 psi.
const PRINTED_STEP: i128 = 10;

/// The FOIL-ACC-MIN / NC-GYM-1 cells: five f′c × four s, with n cycling through the registered counts.
#[must_use]
pub fn foil_cells() -> Vec<(i128, i128, u16)> {
    let mut out = Vec::new();
    for (i, (fc, s)) in [2_500, 3_000, 4_000, 5_000, 6_000]
        .into_iter()
        .flat_map(|fc| [350, 512, 700, 1_200].into_iter().map(move |s| (fc, s)))
        .enumerate()
    {
        out.push((fc, s, [15, 20, 25, 30][i % 4]));
    }
    out
}

/// One explanatory derivation of FX-QC-SDINT-01: its label, the kernel value quantized to `places`, and the
/// plan's value as `num/den`.
fn derivations() -> Vec<(&'static str, f64, u32, (i128, i128))> {
    let (ci_lo, ci_hi) = stats::sigma_given_s(512.0, 30, 0.90);
    let (si_lo, si_hi) = stats::s_given_sigma(512.0, 30, 0.90);
    vec![
        ("90% CI for sigma given s 512, n 30: low (psi)", ci_lo, 2, (42_265, 100)),
        ("90% CI for sigma given s 512, n 30: high (psi)", ci_hi, 2, (65_521, 100)),
        ("90% sampling interval of s given sigma 512, n 30: low (psi)", si_lo, 2, (40_009, 100)),
        ("90% sampling interval of s given sigma 512, n 30: high (psi)", si_hi, 2, (62_024, 100)),
        ("2.3263/sqrt(3), explanatory only", 2.3263 / 3f64.sqrt(), 7, (13_430_899, 10_000_000)),
        ("Phi(-1.34), percent (1.34s branch)", 100.0 * stats::normal_cdf(-1.34), 4, (90_123, 10_000)),
        ("Phi(-692.96/512), percent (2.33s branch margin)", 100.0 * stats::normal_cdf(-692.96 / 512.0), 4, (87_958, 10_000)),
    ]
}

/// GATE-QUAL-FCR-01 (§20.14): every case's exact f′cr and branch; each printed Snell row within one printed step
/// of the formula; FOIL-ACC-MIN (f′cr − 0.01 psi) refused 131 and NC-GYM-1 (f′cr itself) accepted on all 20
/// cells; and FX-QC-SDINT-01's derivations to their stated places.
#[must_use]
pub fn check_fcr(cases: &[FcrCase], printed: &[(i128, i128)]) -> CheckRun {
    let mut run = CheckRun::default();
    let mut mint = match IdMint::new(0x0F_C201) {
        Ok(m) => m,
        Err(e) => {
            run.violations.push(violation(FCR_MISMATCH, format!("id mint: {e:?}")));
            return run;
        }
    };
    let mut exact = 0usize;
    let mut snell: Vec<(i128, Rational)> = Vec::new();
    for c in cases {
        let got = fcr(&mut mint, c.fc, c.s, c.n).and_then(|r| Ok((r, ratio(c.fcr.0, c.fcr.1)?)));
        match got {
            Ok((r, want)) if r.required_average().value() == want && r.branch() == c.branch => {
                exact += 1;
                run.step(c.id, format!("f′c {} s {} n {}: f′cr {} ({:?})", c.fc, c.s, c.n, dec(want), c.branch));
                if c.fc == 4_000 && c.id.starts_with("SNELL") {
                    snell.push((c.s, want));
                }
            }
            Ok((r, want)) => run.violations.push(violation(
                FCR_MISMATCH,
                format!(
                    "{}: f′cr {} ({:?}), expected {} ({:?})",
                    c.id,
                    dec(r.required_average().value()),
                    r.branch(),
                    dec(want),
                    c.branch
                ),
            )),
            Err(e) => run.violations.push(violation(FCR_MISMATCH, format!("{}: {e}", c.id))),
        }
    }
    run.arith.push(("known answers".to_owned(), format!("{exact} of {} f′cr values and branches exact; pass rule: all", cases.len())));

    let (mut within_step, mut within_half, mut outside_half) = (0usize, 0usize, Vec::new());
    for &(s, shown) in printed {
        let Some(&(_, formula)) = snell.iter().find(|(x, _)| *x == s) else {
            run.violations.push(violation(PRINTED, format!("Snell s {s}: no exact formula value to compare")));
            continue;
        };
        let dev = formula.checked_sub(Rational::from_integer(shown)).map_err(setup).and_then(abs);
        match dev {
            Ok(d) => {
                let le = |limit: Rational| d.checked_cmp(limit).map(|o| o != Ordering::Greater).unwrap_or(false);
                if le(Rational::from_integer(PRINTED_STEP)) {
                    within_step += 1;
                } else {
                    run.violations.push(violation(PRINTED, format!("Snell s {s}: formula {} vs printed {shown}", dec(formula))));
                }
                if le(Rational::from_integer(PRINTED_STEP / 2)) {
                    within_half += 1;
                } else {
                    outside_half.push(format!("s {s}: {} vs printed {shown}", dec(formula)));
                }
            }
            Err(e) => run.violations.push(violation(PRINTED, format!("Snell s {s}: {e}"))),
        }
    }
    let n = printed.len();
    run.arith.push((
        "Snell printed rows".to_owned(),
        format!(
            "{within_step} of {n} within one 10-psi printed step of the exact formula; {within_half} of {n} within half a step{}; pass rule: all within one step",
            if outside_half.is_empty() { String::new() } else { format!(" (outside half a step: {})", outside_half.join("; ")) }
        ),
    ));

    let cells = foil_cells();
    let (mut refused, mut accepted) = (0usize, 0usize);
    for &(fc, s, n) in &cells {
        let r = match fcr(&mut mint, fc, s, n) {
            Ok(r) => r,
            Err(e) => {
                run.violations.push(violation(FOIL, format!("cell f′c {fc} s {s} n {n}: {e}")));
                continue;
            }
        };
        let floor = r.required_average().value();
        let below = ratio(1, 100).and_then(|eps| floor.checked_sub(eps).map_err(setup)).and_then(|v| Ok(Psi::new(v)?));
        match below.map(|t| r.check_target(t)) {
            Ok(Err(e)) if e.refusal_code().number() == 131 => refused += 1,
            Ok(Err(e)) => run.violations.push(violation(FOIL, format!("f′c {fc} s {s} n {n}: refused {}, expected 131", e.refusal_code().number()))),
            Ok(Ok(())) => run.violations.push(violation(FOIL, format!("f′c {fc} s {s} n {n}: f′cr − 0.01 accepted"))),
            Err(e) => run.violations.push(violation(FOIL, format!("f′c {fc} s {s} n {n}: {e}"))),
        }
        match r.check_target(r.required_average()) {
            Ok(()) => accepted += 1,
            Err(e) => run.violations.push(violation(LEGAL, format!("f′c {fc} s {s} n {n}: the legal f′cr refused: {e}"))),
        }
    }
    run.arith.push((
        "foils".to_owned(),
        format!(
            "FOIL-ACC-MIN (f′cr − 0.01 psi) refused 131 in {refused} of {}; NC-GYM-1 (f′cr) accepted in {accepted} of {}; pass rule: 20 of 20 each",
            cells.len(),
            cells.len()
        ),
    ));

    let ds = derivations();
    let mut matched = 0usize;
    for (label, x, places, (num, den)) in &ds {
        let got = stats::quantize(*x, *places, &format!("FX-QC-SDINT-01:{label}")).and_then(|e| {
            e.verify()?;
            Rational::new(e.output, 10_i128.pow(*places))
        });
        let want = Rational::new(*num, *den);
        match (got, want) {
            (Ok(g), Ok(w)) if g == w => {
                matched += 1;
                run.step("FX-QC-SDINT-01", format!("{label}: {x:.9} -> {} (receipted)", dec(g)));
            }
            (g, w) => run.violations.push(violation(DERIVATION, format!("{label}: kernel {x:.9} quantized {g:?}, plan {w:?}"))),
        }
    }
    run.arith.push((
        "FX-QC-SDINT-01".to_owned(),
        format!(
            "{matched} of {} derivations equal the plan's value at its stated places (f64 kernel, converted exactly and quantized half-even under a QuantizationEvent; chi-square by bisection on the regularized incomplete gamma); the calculator keeps the published 1.34 (E242-S412 is exact); pass rule: all",
            ds.len()
        ),
    ));
    run
}

/// A series under one protocol: each test is a 6×12 pair; `expect` lists `(test index, trigger kind)`.
#[derive(Clone, Debug)]
pub struct SeriesCase {
    /// Fixture id.
    pub id: &'static str,
    /// f′c.
    pub fc: i128,
    /// Each test's two cylinder strengths.
    pub tests: Vec<[i128; 2]>,
    /// The triggers expected, by test index and kind.
    pub expect: Vec<(usize, &'static str)>,
}

/// GATE-QUAL-CRIT-01's E241 series fixtures (§20.7, §20.14).
#[must_use]
pub fn series_cases() -> Vec<SeriesCase> {
    const T: &str = "StrengthTrendNonconformance";
    const D: &str = "IndividualTestDeficiency";
    let c = |id, fc, tests: &[[i128; 2]], expect: &[(usize, &'static str)]| SeriesCase {
        id,
        fc,
        tests: tests.to_vec(),
        expect: expect.to_vec(),
    };
    vec![
        c("BOUNDARY-500-EXACT", 4_000, &[[4_500; 2], [4_500; 2], [3_500; 2]], &[]),
        c("BOUNDARY-500-MINUS-1", 4_000, &[[4_500; 2], [4_500; 2], [3_499; 2]], &[(2, D)]),
        c("BOUNDARY-500-HALF-PSI", 4_000, &[[4_500; 2], [4_500; 2], [3_499, 3_500]], &[(2, D)]),
        c("BOUNDARY-090-EXACT", 6_000, &[[6_500; 2], [6_500; 2], [5_400; 2]], &[]),
        c("BOUNDARY-090-MINUS-1", 6_000, &[[6_500; 2], [6_500; 2], [5_399; 2]], &[(2, D)]),
        c("AVERAGE-AT-FC", 4_000, &[[4_000; 2], [4_000; 2], [4_000; 2]], &[]),
        c("FX-QC-BRANCH-01", 4_000, &[[3_950; 2], [3_950; 2], [3_950; 2]], &[(2, T)]),
        c("FX-QC-BRANCH-02", 4_000, &[[3_499; 2]], &[(0, D)]),
    ]
}

fn kind(t: &QualityTrigger) -> &'static str {
    match t {
        QualityTrigger::StrengthTrendNonconformance { .. } => "StrengthTrendNonconformance",
        QualityTrigger::IndividualTestDeficiency { .. } => "IndividualTestDeficiency",
        QualityTrigger::FieldCureDeficiency { .. } => "FieldCureDeficiency",
        QualityTrigger::TestValidityConcern { .. } => "TestValidityConcern",
        QualityTrigger::ContractSpecificTrigger { .. } => "ContractSpecificTrigger",
    }
}

/// The obligations a trigger must carry (§20.9): a trend gets mandatory process correction and nothing else; a
/// single low test gets a mandatory validity review, and cores are never mandatory at the start.
fn obligations_ok(kind: &str, nodes: &[ObligationNode]) -> Result<(), String> {
    let has = |b: Branch| nodes.iter().find(|n| n.branch() == b);
    match kind {
        "StrengthTrendNonconformance" => {
            if nodes.iter().any(|n| n.branch() == Branch::ProcessCorrection && n.applicability() == Applicability::Mandatory)
                && !nodes.iter().any(|n| matches!(n.branch(), Branch::ValidityReview | Branch::Cores | Branch::Remediation))
            {
                Ok(())
            } else {
                Err(format!("trend obligations {:?}", nodes.iter().map(ObligationNode::branch).collect::<Vec<_>>()))
            }
        }
        _ => match (has(Branch::ValidityReview), has(Branch::Cores)) {
            (Some(v), cores) if v.applicability() == Applicability::Mandatory
                && cores.is_none_or(|c| c.applicability() != Applicability::Mandatory) => Ok(()),
            _ => Err("deficiency without a mandatory validity review, or with mandatory cores".to_owned()),
        },
    }
}

fn run_series(mint: &mut IdMint, c: &SeriesCase) -> Result<(), String> {
    let p = protocol(mint, c.fc, SpecimenSize::Cyl6x12).map_err(|e| e.to_string())?;
    let mut tests = Vec::with_capacity(c.tests.len());
    for (i, values) in c.tests.iter().enumerate() {
        let sampled = i64::try_from(i).map_err(|e| e.to_string())? + 1;
        tests.push(strength_test(mint, &p, sampled, values).map_err(|e| format!("test {i}: {e}"))?);
    }
    let results = evaluate_criterion(&p, &tests).map_err(|e| e.to_string())?;
    let mut got = Vec::new();
    for (i, r) in results.iter().enumerate() {
        for t in &r.triggers {
            got.push((i, kind(t)));
            obligations_ok(kind(t), &initial_obligations(p.spec().id, t)).map_err(|e| format!("test {i}: {e}"))?;
        }
        let first = r.obligations.iter().map(ObligationNode::branch).collect::<Vec<_>>();
        if r.triggers.is_empty() && !first.is_empty() {
            return Err(format!("test {i}: obligations {first:?} without a trigger"));
        }
    }
    if got == c.expect { Ok(()) } else { Err(format!("triggers {got:?}, expected {:?}", c.expect)) }
}

/// GATE-QUAL-CRIT-01 (§20.14): a 4×8 pair refuses 130 and a 4×8 trio assembles; every series case yields exactly
/// its expected triggers, each with its obligations.
#[must_use]
pub fn check_criterion(cases: &[SeriesCase]) -> CheckRun {
    let mut run = CheckRun::default();
    let mut mint = match IdMint::new(0x0C_2101) {
        Ok(m) => m,
        Err(e) => {
            run.violations.push(violation(CRIT, format!("id mint: {e:?}")));
            return run;
        }
    };
    let mut assembly = 0usize;
    for (id, size, n, want) in [
        ("ASSEMBLY-4X8-PAIR", SpecimenSize::Cyl4x8, 2usize, Some(130u16)),
        ("ASSEMBLY-4X8-TRIO", SpecimenSize::Cyl4x8, 3, None),
        ("ASSEMBLY-6X12-SINGLE", SpecimenSize::Cyl6x12, 1, Some(130)),
        ("ASSEMBLY-6X12-PAIR", SpecimenSize::Cyl6x12, 2, None),
    ] {
        let got = protocol(&mut mint, 4_000, size).and_then(|p| strength_test(&mut mint, &p, 1, &vec![4_000; n]));
        match (got, want) {
            (Err(Fail::Refused(code, _)), Some(w)) if code == w => {
                assembly += 1;
                run.step(id, format!("refused {code}"));
            }
            (Ok(t), None) => {
                assembly += 1;
                run.step(id, format!("assembled, mean {}", dec(t.mean().value())));
            }
            (Ok(_), Some(w)) => run.violations.push(violation(CRIT, format!("{id}: assembled, expected refusal {w}"))),
            (Err(e), _) => run.violations.push(violation(CRIT, format!("{id}: {e}"))),
        }
    }
    let mut passed = 0usize;
    for c in cases {
        match run_series(&mut mint, c) {
            Ok(()) => {
                passed += 1;
                run.step(c.id, format!("f′c {}: triggers {:?}", c.fc, c.expect));
            }
            Err(e) => run.violations.push(violation(CRIT, format!("{}: {e}", c.id))),
        }
    }
    run.arith.push(("test assembly".to_owned(), format!("{assembly} of 4 assembly cases as expected (4x8 pair and 6x12 single refuse 130); pass rule: all")));
    run.arith.push((
        "criterion".to_owned(),
        format!("{passed} of {} series give exactly the expected triggers and obligations (−500 psi and 0.90f′c boundaries inclusive; FX-QC-BRANCH-01, -02); pass rule: all", cases.len()),
    ));
    run
}

fn determination(mint: &mut IdMint, protocol: fconc_core::ids::ProtocolId, branch: Branch) -> Result<RecordedDeterminationRef, Fail> {
    Ok(RecordedDeterminationRef { record: mint.mint::<ExternalDetermination>().map_err(setup)?, protocol, branch })
}

/// FX-QC-BRANCH-02, with 116 and 871: the investigation's validity review cannot be skipped or resolved bare.
/// What GATE-QC-LB-01's M0 fixtures expect: the refusals on skipping and on bare-resolving a mandatory
/// validity review (FX-QC-BRANCH-02), and the tests in FX-QC-BRANCH-04's one episode.
#[derive(Clone, Copy, Debug)]
pub struct LbExpect {
    /// Refusal on skipping a mandatory obligation.
    pub skip: u16,
    /// Refusal on resolving a branch without a recorded determination.
    pub bare: u16,
    /// Tests in the single trend episode of FX-QC-BRANCH-04.
    pub episode_tests: usize,
}

/// The plan's values (§20.14): 116, 871, and five tests.
pub const LB_PLAN: LbExpect = LbExpect { skip: 116, bare: 871, episode_tests: 5 };

fn fx02(mint: &mut IdMint, want: &LbExpect) -> Result<String, Fail> {
    let p = mint.mint::<Protocol>().map_err(setup)?;
    let test = mint.mint::<Test>().map_err(setup)?;
    let mut nodes = initial_obligations(p, &QualityTrigger::IndividualTestDeficiency { test });
    let v = nodes
        .iter_mut()
        .find(|n| n.branch() == Branch::ValidityReview)
        .ok_or_else(|| Fail::Setup("no validity review".to_owned()))?;
    if v.applicability() != Applicability::Mandatory {
        return Err(Fail::Setup(format!("validity review is {:?}, not mandatory", v.applicability())));
    }
    let skip = v.skip().err().map(|e| e.refusal_code().number());
    let bare = v.resolve(None).err().map(|e| e.refusal_code().number());
    if (skip, bare) == (Some(want.skip), Some(want.bare)) {
        Ok(format!("mandatory validity review; skip refused {}; resolve without a determination refused {}", want.skip, want.bare))
    } else {
        Err(Fail::Mismatch(format!("skip {skip:?}, bare resolve {bare:?}; expected {} and {}", want.skip, want.bare)))
    }
}

/// FX-QC-BRANCH-03: a calculation-supported determination closes the investigation with no core taken.
fn fx03(mint: &mut IdMint) -> Result<String, Fail> {
    let p = mint.mint::<Protocol>().map_err(setup)?;
    let test = mint.mint::<Test>().map_err(setup)?;
    let mut nodes = initial_obligations(p, &QualityTrigger::IndividualTestDeficiency { test });
    for n in &mut nodes {
        match n.branch() {
            Branch::ValidityReview | Branch::StructuralCalc | Branch::Closure => {
                let d = determination(mint, p, n.branch())?;
                n.resolve(Some(d))?;
            }
            _ => n.skip()?,
        }
    }
    let cores = nodes.iter().find(|n| n.branch() == Branch::Cores).map(ObligationNode::state);
    let pending = nodes.iter().filter(|n| n.state() == ObligationState::Pending).count();
    let closed = nodes.iter().any(|n| n.branch() == Branch::Closure && n.state() == ObligationState::Resolved);
    if closed && pending == 0 && cores != Some(ObligationState::Resolved) {
        Ok(format!("closed on validity, calculation and closure determinations; cores {cores:?}; 0 pending"))
    } else {
        Err(Fail::Setup(format!("closed {closed}, pending {pending}, cores {cores:?}")))
    }
}

/// FX-QC-BRANCH-04: overlapping windows from one low period are one episode, never one per window.
fn fx04(mint: &mut IdMint, want: &LbExpect) -> Result<String, Fail> {
    let p = protocol(mint, 4_000, SpecimenSize::Cyl6x12)?;
    let mut tests = Vec::new();
    for sampled in 1..=5 {
        tests.push(strength_test(mint, &p, sampled, &[3_900; 2])?);
    }
    let results = evaluate_criterion(&p, &tests)?;
    let windows: usize = results.iter().map(|r| r.triggers.len()).sum();
    let episodes = trend_episodes(&results);
    match episodes.as_slice() {
        [e] if windows == 3 && e.tests().len() == want.episode_tests && e.windows().len() == 3 => {
            Ok(format!("3 failing windows over {} tests -> 1 trend episode", want.episode_tests))
        }
        _ => Err(Fail::Mismatch(format!(
            "{windows} windows -> {} episodes of {:?} tests; expected 3 windows -> 1 episode of {} tests",
            episodes.len(),
            episodes.iter().map(|e| e.tests().len()).collect::<Vec<_>>(),
            want.episode_tests
        ))),
    }
}

fn lb_fixtures(mint: &mut IdMint, want: &LbExpect) -> Vec<(&'static str, Result<String, String>)> {
    let fx01 = series_cases().into_iter().find(|c| c.id == "FX-QC-BRANCH-01").map_or_else(
        || Err("FX-QC-BRANCH-01 is missing from the series cases".to_owned()),
        |c| run_series(mint, &c).map(|()| "one trend trigger; process correction only; no investigation or cores".to_owned()),
    );
    vec![
        ("FX-QC-BRANCH-01", fx01),
        ("FX-QC-BRANCH-02", fx02(mint, want).map_err(|e| e.to_string())),
        ("FX-QC-BRANCH-03", fx03(mint).map_err(|e| e.to_string())),
        ("FX-QC-BRANCH-04", fx04(mint, want).map_err(|e| e.to_string())),
    ]
}

/// GATE-QC-LB-01's M0 toy leg (§20.14): FX-QC-BRANCH-01…04 on the evaluator and the obligation algebra, with
/// 116 and 871 firing. The M1 leg (20 planted cases across five trigger types) is not built.
#[must_use]
pub fn check_obligations(want: &LbExpect) -> CheckRun {
    let mut run = CheckRun::default();
    let mut mint = match IdMint::new(0x0B_1601) {
        Ok(m) => m,
        Err(e) => {
            run.violations.push(violation(LB, format!("id mint: {e:?}")));
            return run;
        }
    };
    let fixtures = lb_fixtures(&mut mint, want);
    let mut passed = 0usize;
    for (id, r) in &fixtures {
        match r {
            Ok(d) => {
                passed += 1;
                run.step(id, d.clone());
            }
            Err(e) => run.violations.push(violation(LB, format!("{id}: {e}"))),
        }
    }
    run.arith.push(("branch fixtures".to_owned(), format!("{passed} of {} M0 fixtures (FX-QC-BRANCH-01..04) pass; pass rule: all", fixtures.len())));
    run
}
