//! GATE-TWIN-CAPM-01, M0 (plan P5B §34.9; ADR-UNIT-08; GPR A06; IR-20, IR-22): P2's FX-CAP-MEAS-01 run on the twin's
//! own paths in `fconc_core::capest`, plus the registry check. 4/4 fixtures:
//!
//! - FX-TWIN-CAPM-01, ingest: a cement capacity offered for a clinker slot refuses 166 (and a permit ceiling offered
//!   as nameplate, 166); the clinker figure itself enters as a disclosed point estimate.
//! - FX-TWIN-CAPM-02, posterior export: a calendar-year total exported as an instantaneous rate with no operating
//!   calendar refuses 171; with the source's stated 8,000 operating hours, 1,000,000 t a year is exactly 125 t/h.
//! - FX-TWIN-CAPM-03, twin identify: two plants under an exact 2,000 kt clinker total identify the sum; the same
//!   total disclosed in short tons refuses 162 before the twin sees it, and so does a plant bound in short tons.
//! - FX-TWIN-CAPM-04, registry (IR-22): the field names of `CapacityMeasure` in P2 §8.7's type block equal those of
//!   `units::measure::CapacityMeasure`, in order; P5B §34.4's `CapacityEstimate` and `capest::CapacityEstimate`
//!   both carry `measure: CapacityMeasure`. Field types that differ from the plan's block are listed, not failed:
//!   `source_scope` is a `String` in the code and a `SourceScope` in P2.
//!
//! Not built: the sealed-world path and the EnSRF posterior export (no sealer world or posterior yet).

use fconc_core::blake3::ContentHash;
use fconc_core::capest::{
    CapacityDisclosure, CapacityEstimate, EmpiricalCalibration, IdentifyError, IntervalSemantics,
};
use fconc_core::refusal::RefusalCode;
use fconc_core::twin::{DataIdentifiability, Problem};
use fconc_core::units::Rational;
use fconc_core::units::measure::{
    Capacity, CapacityKind, CapacityMeasure, CapacityProduct, CapacitySource, MassRateUnit, OperatingCalendar,
    PeriodSpec, TimeUnit, TonBasis, UncertaintySemantics,
};

use super::{CheckRun, violation};

type Kind = (&'static str, &'static str, i32);
type Problems = Vec<(Kind, String)>;

const PATH: Kind = ("GATE-TWIN-CAPM-01", "CapacityMeasureNotEnforced", 8);
const REGISTRY: Kind = ("GATE-TWIN-CAPM-01", "CapacityMeasureRegistryMismatch", 8);

/// The code and plan text this gate reads.
pub const SOURCES: [&str; 5] = [
    "crates/fconc-core/src/capest.rs",
    "crates/fconc-core/src/units/measure.rs",
    "crates/fconc-core/src/twin.rs",
    "planning/plan_parts/P2.md",
    "planning/plan_parts/P5B.md",
];

/// The ingest path.
pub type IngestFn = dyn Fn(&Capacity, &CapacityMeasure, u16) -> Result<CapacityEstimate, RefusalCode>;
/// The export path.
pub type ExportFn = dyn Fn(&CapacityEstimate, &CapacityMeasure) -> Result<(Rational, Rational), RefusalCode>;
/// The identify path.
pub type IdentifyFn = dyn Fn(
    &[Capacity],
    &[CapacityDisclosure],
    &CapacityMeasure,
    &[Rational],
) -> Result<(Problem, DataIdentifiability), IdentifyError>;

/// The three twin paths under test.
pub struct Paths<'a> {
    /// A disclosed figure entering a slot.
    pub ingest: &'a IngestFn,
    /// An estimate leaving for a consumer's measure.
    pub export: &'a ExportFn,
    /// Plant bounds and disclosures entering the twin.
    pub identify: &'a IdentifyFn,
}

/// The texts the registry check reads: P2, the measure module, P5B and the capest module.
pub struct Texts<'a> {
    /// `planning/plan_parts/P2.md`.
    pub p2: &'a str,
    /// `crates/fconc-core/src/units/measure.rs`.
    pub measure: &'a str,
    /// `planning/plan_parts/P5B.md`.
    pub p5b: &'a str,
    /// `crates/fconc-core/src/capest.rs`.
    pub capest: &'a str,
}

fn q(n: i128) -> Rational {
    Rational::integer(n)
}

fn measure(
    product: CapacityProduct,
    kind: CapacityKind,
    total: bool,
    calendar: OperatingCalendar,
    ton: TonBasis,
) -> CapacityMeasure {
    CapacityMeasure {
        product,
        kind,
        reference_period: if total { PeriodSpec::PeriodTotal { days: 365 } } else { PeriodSpec::InstantRate },
        operating_calendar: calendar,
        units: MassRateUnit { ton, per: if total { TimeUnit::Year } else { TimeUnit::Hour } },
        source_scope: "plant P-1, kilns 1 and 2".to_owned(),
        uncertainty: UncertaintySemantics::Point,
        basis: CapacitySource::DisclosedAudited,
    }
}

fn clinker_slot() -> CapacityMeasure {
    measure(
        CapacityProduct::Clinker,
        CapacityKind::Nameplate,
        true,
        OperatingCalendar::HoursPerYear(8_000),
        TonBasis::Metric,
    )
}

fn code<T>(r: &Result<T, RefusalCode>) -> u16 {
    r.as_ref().err().map_or(0, |c| c.number())
}

fn id_code<T>(r: &Result<T, IdentifyError>) -> u16 {
    match r {
        Err(IdentifyError::Measure(c)) => c.number(),
        Err(IdentifyError::Twin(_)) => 1,
        Ok(_) => 0,
    }
}

fn capm_01(p: &Paths<'_>, problems: &mut Problems) -> String {
    let slot = clinker_slot();
    let clinker = Capacity { value: q(1_500_000), measure: slot.clone() };
    let mut cement = clinker.clone();
    cement.measure.product = CapacityProduct::Cement;
    let mut permit = clinker.clone();
    permit.measure.kind = CapacityKind::Permitted;
    let ok = (p.ingest)(&clinker, &slot, 2023);
    let entered = ok.as_ref().is_ok_and(|e| {
        e.lo == clinker.value && e.hi == clinker.value && e.interval_semantics == IntervalSemantics::Disclosed
    });
    let (c, k) = (code(&(p.ingest)(&cement, &slot, 2023)), code(&(p.ingest)(&permit, &slot, 2023)));
    if !entered || c != 166 || k != 166 {
        let detail = format!(
            "FX-TWIN-CAPM-01: clinker entered {entered}, cement as clinker {c}, permit as nameplate {k}; want true, \
             166, 166"
        );
        problems.push((PATH, detail));
    }
    format!(
        "FX-TWIN-CAPM-01 (ingest): a 1,500,000 t/yr clinker nameplate figure enters a clinker slot as a disclosed \
         point estimate: {entered}; the cement capacity offered for it refused {c}, a permit ceiling offered as \
         nameplate refused {k}"
    )
}

fn capm_02(p: &Paths<'_>, problems: &mut Problems) -> Result<String, String> {
    let annual = |calendar| {
        let m = measure(CapacityProduct::Clinker, CapacityKind::ObservedOutput, true, calendar, TonBasis::Metric);
        CapacityEstimate {
            measure: m,
            lo: q(1_000_000),
            hi: q(1_000_000),
            interval_semantics: IntervalSemantics::Disclosed,
            posterior_digest: None,
            identifiability: DataIdentifiability::IdentifiedFunctional,
            contraction: None,
            calibration: EmpiricalCalibration::NotAssessed,
            vintage_span: (2023, 2023),
        }
    };
    let rate =
        |calendar| measure(CapacityProduct::Clinker, CapacityKind::ObservedOutput, false, calendar, TonBasis::Metric);
    let stated = OperatingCalendar::HoursPerYear(8_000);
    let none = (p.export)(&annual(OperatingCalendar::NotStated), &rate(OperatingCalendar::NotStated));
    let with = (p.export)(&annual(stated), &rate(stated));
    let per_hour = Rational::new(125, 1).map_err(|e| format!("{e:?}"))?;
    let exact = with == Ok((per_hour, per_hour));
    let refused = code(&none);
    if refused != 171 || !exact {
        problems.push((
            PATH,
            format!("FX-TWIN-CAPM-02: no calendar {refused}, want 171; 8,000 h gives 125 t/h exactly: {exact}"),
        ));
    }
    let shown = with.map_or_else(|c| format!("refused {}", c.number()), |(lo, _)| format!("{lo} t/h"));
    Ok(format!(
        "FX-TWIN-CAPM-02 (export): 1,000,000 t of clinker output in a calendar year, exported as an instantaneous rate \
         with no operating calendar, refused {refused}; with the source's 8,000 operating hours: {shown}"
    ))
}

fn capm_03(p: &Paths<'_>, problems: &mut Problems) -> Result<String, String> {
    let slot = clinker_slot();
    let bound = |kt: i128, ton| Capacity {
        value: q(kt),
        measure: measure(
            CapacityProduct::Clinker,
            CapacityKind::Nameplate,
            true,
            OperatingCalendar::HoursPerYear(8_000),
            ton,
        ),
    };
    let plants = [bound(1_500, TonBasis::Metric), bound(1_200, TonBasis::Metric)];
    let total = |value: i128, ton| CapacityDisclosure {
        coefficients: vec![q(1), q(1)],
        figure: bound(value, ton),
        noise_var: q(0),
        cluster: ContentHash([0x7D; 32]),
    };
    let sum = [q(1), q(1)];
    let metric = (p.identify)(&plants, &[total(2_000, TonBasis::Metric)], &slot, &sum);
    let identified = matches!(metric, Ok((_, DataIdentifiability::IdentifiedFunctional)));
    // 2,000 kt is 2,204.6 thousand short tons; the figure is offered as disclosed, in short tons.
    let short = id_code(&(p.identify)(&plants, &[total(2_205, TonBasis::Short)], &slot, &sum));
    let short_plant = [bound(1_653, TonBasis::Short), bound(1_200, TonBasis::Metric)];
    let short_bound = id_code(&(p.identify)(&short_plant, &[total(2_000, TonBasis::Metric)], &slot, &sum));
    if !identified || short != 162 || short_bound != 162 {
        let detail = format!(
            "FX-TWIN-CAPM-03: metric sum identified {identified}, short-ton total {short}, short-ton plant bound \
             {short_bound}; want true, 162, 162"
        );
        problems.push((PATH, detail));
    }
    Ok(format!(
        "FX-TWIN-CAPM-03 (identify): plants A and B (1,500 and 1,200 kt) under an exact 2,000 kt clinker total: the \
         sum is IdentifiedFunctional: {identified}; the total disclosed in short tons refused {short} before the twin \
         saw it, and a plant bound in short tons refused {short_bound}"
    ))
}

/// The `pub name: Type` fields of `pub struct <name> {` in `text`, comments removed.
fn fields(text: &str, name: &str) -> Option<Vec<(String, String)>> {
    let start = text.find(&format!("pub struct {name} {{"))?;
    let body = &text[start..];
    let open = body.find('{')?;
    let mut depth = 0usize;
    let mut end = None;
    for (k, ch) in body[open..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    end = Some(open + k);
                    break;
                }
            }
            _ => {}
        }
    }
    let inner = &body[open + 1..end?];
    let mut clean = String::new();
    let mut rest = inner;
    while !rest.is_empty() {
        if let Some(r) = rest.strip_prefix("//") {
            rest = r.find('\n').map_or("", |n| &r[n..]);
        } else if let Some(r) = rest.strip_prefix("/*") {
            rest = r.find("*/").map_or("", |n| &r[n + 2..]);
        } else {
            let ch = rest.chars().next()?;
            clean.push(ch);
            rest = &rest[ch.len_utf8()..];
        }
    }
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut cur = String::new();
    for ch in clean.chars() {
        match ch {
            '<' | '(' | '[' => depth += 1,
            '>' | ')' | ']' => depth -= 1,
            _ => {}
        }
        if ch == ',' && depth == 0 {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(ch);
        }
    }
    out.push(cur);
    Some(
        out.iter()
            .filter_map(|f| {
                let f = f.trim().strip_prefix("pub ")?;
                let (n, t) = f.split_once(':')?;
                Some((n.trim().to_owned(), t.split_whitespace().collect::<Vec<_>>().join(" ")))
            })
            .collect(),
    )
}

fn capm_04(t: &Texts<'_>, problems: &mut Problems) -> String {
    let plan = fields(t.p2, "CapacityMeasure").unwrap_or_default();
    let code = fields(t.measure, "CapacityMeasure").unwrap_or_default();
    let names = |v: &[(String, String)]| v.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>();
    let same_names = !plan.is_empty() && names(&plan) == names(&code);
    let types: Vec<String> = plan
        .iter()
        .zip(&code)
        .filter(|((_, a), (_, b))| a != b)
        .map(|((n, a), (_, b))| format!("{n} ({b} in the code, {a} in P2)"))
        .collect();
    let carries = |text: &str| {
        fields(text, "CapacityEstimate")
            .is_some_and(|f| f.iter().any(|(n, ty)| n == "measure" && ty == "CapacityMeasure"))
    };
    let (in_plan, in_code) = (carries(t.p5b), carries(t.capest));
    if !same_names || !in_plan || !in_code {
        problems.push((
            REGISTRY,
            format!(
                "FX-TWIN-CAPM-04: P2 fields {:?}, code fields {:?}; P5B CapacityEstimate.measure {in_plan}, capest \
                 {in_code}",
                names(&plan),
                names(&code)
            ),
        ));
    }
    format!(
        "FX-TWIN-CAPM-04 (registry): P2 §8.7's CapacityMeasure has {} fields and the code's {}, the same names in the \
         same order: {same_names}; P5B §34.4's CapacityEstimate and capest's both carry measure: CapacityMeasure: \
         {in_plan} and {in_code}; field types differing from P2's block: {}",
        plan.len(),
        code.len(),
        if types.is_empty() { "none".to_owned() } else { types.join(", ") }
    )
}

/// Runs the gate on `fconc_core::capest`'s own paths and the repository texts.
#[must_use]
pub fn check_twin_capm(t: &Texts<'_>) -> CheckRun {
    check_twin_capm_with(
        &Paths {
            ingest: &fconc_core::capest::ingest,
            export: &CapacityEstimate::export,
            identify: &fconc_core::capest::identify,
        },
        t,
    )
}

/// Runs the gate on the given paths and texts.
#[must_use]
pub fn check_twin_capm_with(p: &Paths<'_>, t: &Texts<'_>) -> CheckRun {
    let mut run = CheckRun::default();
    let mut problems = Problems::new();
    run.steps.push(("paths".to_owned(), "ingest, export and identify in fconc_core::capest".to_owned()));
    run.steps.push(("registry".to_owned(), "P2 §8.7 and P5B §34.4 against the code".to_owned()));
    run.arith.push(("capm-01".to_owned(), capm_01(p, &mut problems)));
    for (label, r) in [("capm-02", capm_02(p, &mut problems)), ("capm-03", capm_03(p, &mut problems))] {
        match r {
            Ok(line) => run.arith.push((label.to_owned(), line)),
            Err(e) => problems.push((PATH, format!("{label} could not be built: {e}"))),
        }
    }
    run.arith.push(("capm-04".to_owned(), capm_04(t, &mut problems)));
    run.arith.push(("known".to_owned(), format!("mismatches {}; pass rule: 0", problems.len())));
    for (kind, detail) in problems {
        run.violations.push(violation(kind, detail));
    }
    run
}
