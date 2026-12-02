//! Paired quantile scorecards for a complete, explicitly declared replay panel.
//!
//! These types check supplied labels and chronology; they do not authenticate registrations,
//! witnesses, source bytes, first-print status, or semantic quantity/support compatibility.
//! SHA-256 references retain the caller's original identities without relabelling them BLAKE3.
//! A replay report has no route to counted skill or statistical inference.
//!
//! Every expected series/period cell needs both forecasts, even when its outcome is unresolved.
//! Series are averaged within calendar periods; the panel mean exists only when every declared
//! period is complete. Time periods remain time periods, never series-expanded sample counts.

use super::{Quantile, QuantileForecast};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime, Span};
use fconc_core::units::{Rational, Result, UnitError};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// The maximum number of registered series/period pairs in one bounded replay.
pub const MAX_PAIRS: usize = 4096;
/// The maximum number of points in each registered quantile grid.
pub const MAX_QUANTILES: usize = 1024;

fn refuse(code: RefusalCode, detail: impl Into<String>) -> UnitError {
    UnitError::new(code, detail)
}

fn label(value: &str, field: &str) -> Result<()> {
    if value.is_empty() || value.len() > 512 || value.trim() != value || value.chars().any(char::is_control) {
        return Err(refuse(
            RefusalCode::ResolutionSourceMismatch,
            format!("{field} needs a nonempty, trimmed label of at most 512 bytes without controls"),
        ));
    }
    Ok(())
}

/// A supplied SHA-256 identity reference, not proof that any bytes were verified.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Sha256Ref([u8; 32]);

impl Sha256Ref {
    /// Preserve an already decoded reference without implying authentication.
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Parse exactly 64 lowercase hexadecimal digits; malformed references refuse 222.
    pub fn parse(value: &str) -> Result<Self> {
        if value.len() != 64 || !value.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) {
            return Err(refuse(RefusalCode::DigestMismatch, "expected a canonical SHA-256 reference"));
        }
        let digit = |byte: u8| if byte <= b'9' { byte - b'0' } else { byte - b'a' + 10 };
        let mut bytes = [0_u8; 32];
        for (out, pair) in bytes.iter_mut().zip(value.as_bytes().chunks_exact(2)) {
            *out = (digit(pair[0]) << 4) | digit(pair[1]);
        }
        Ok(Self(bytes))
    }

    /// The original reference in canonical lowercase hexadecimal.
    pub fn to_hex(self) -> String {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut out = String::with_capacity(64);
        for byte in self.0 {
            out.push(char::from(HEX[usize::from(byte >> 4)]));
            out.push(char::from(HEX[usize::from(byte & 15)]));
        }
        out
    }
}

/// The declared calendar aggregation frequency; no independence assumption is attached.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum PeriodFrequency {
    /// One declared calendar month.
    Month,
    /// One declared calendar quarter.
    Quarter,
}

/// A canonical replay period label, not an authenticated publisher calendar.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Period {
    year: u16,
    slot: u8,
    frequency: PeriodFrequency,
}

impl Period {
    /// Parse YYYY-MM or YYYY-QN, years 0001 through 9999; invalid labels refuse 216.
    pub fn parse(value: &str) -> Result<Self> {
        let bad = || refuse(RefusalCode::ResolutionSourceMismatch, "period requires YYYY-MM or YYYY-QN");
        let bytes = value.as_bytes();
        if bytes.len() != 7 || bytes[4] != b'-' || !bytes[..4].iter().all(u8::is_ascii_digit) {
            return Err(bad());
        }
        let year = value[..4].parse::<u16>().map_err(|_| bad())?;
        if year == 0 {
            return Err(bad());
        }
        let (frequency, slot) = if bytes[5] == b'Q' && (b'1'..=b'4').contains(&bytes[6]) {
            (PeriodFrequency::Quarter, bytes[6] - b'0')
        } else if bytes[5..].iter().all(u8::is_ascii_digit) {
            let month = (bytes[5] - b'0') * 10 + bytes[6] - b'0';
            if !(1..=12).contains(&month) {
                return Err(bad());
            }
            (PeriodFrequency::Month, month)
        } else {
            return Err(bad());
        };
        Ok(Self { year, slot, frequency })
    }

    /// Calendar frequency used for within-period grouping.
    pub const fn frequency(self) -> PeriodFrequency {
        self.frequency
    }
}

impl fmt::Display for Period {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.frequency {
            PeriodFrequency::Month => write!(f, "{:04}-{:02}", self.year, self.slot),
            PeriodFrequency::Quarter => write!(f, "{:04}-Q{}", self.year, self.slot),
        }
    }
}

/// Target labels supplied by a replay scenario.
///
/// Exact equality prevents accidental substitution. It does not certify physical dimensions,
/// publisher identity, civil-calendar rules or the real-world equivalence of named supports.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Target {
    /// Declared resolution lane.
    pub lane: String,
    /// Declared series identifier.
    pub series: String,
    /// Declared forecast period.
    pub period: Period,
    /// Declared measurand label.
    pub measurand: String,
    /// Declared score unit label; this is not a unit-conversion request.
    pub unit: String,
    /// Declared support label.
    pub support: String,
    /// Declared publisher/source label.
    pub source: String,
    /// Exact declared resolution vintage.
    pub vintage: String,
}

impl Target {
    fn validate(&self) -> Result<()> {
        for (field, value) in [
            ("lane", &self.lane),
            ("series", &self.series),
            ("measurand", &self.measurand),
            ("unit", &self.unit),
            ("support", &self.support),
            ("source", &self.source),
            ("vintage", &self.vintage),
        ] {
            label(value, field)?;
        }
        Ok(())
    }

    fn same_series_definition(&self, other: &Self) -> bool {
        self.lane == other.lane
            && self.series == other.series
            && self.measurand == other.measurand
            && self.unit == other.unit
            && self.support == other.support
            && self.source == other.source
    }
}

/// Original registration metadata supplied for replay, before validation and freezing.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RegistrationMetadata {
    /// Original registration SHA-256 reference, never replaced by the replay digest.
    pub registration_sha256: Sha256Ref,
    /// Original declared forecast author.
    pub author: String,
    /// Protocol identity; builds may change without renaming the protocol.
    pub protocol: String,
    /// Original implementation-build identity reference.
    pub build_sha256: Sha256Ref,
    /// Exact target labels.
    pub target: Target,
    /// Declared registration time.
    pub recorded_at: ConcreteTime,
    /// Declared information cutoff, strictly after registration.
    pub information_cutoff: ConcreteTime,
    /// Latest declared availability among forecast inputs.
    pub input_available_at: ConcreteTime,
    /// Declared nonnegative forecast horizon.
    pub horizon: Span,
}

/// An immutable, internally consistent supplied registration and complete quantile grid.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RegisteredQuantiles {
    metadata: RegistrationMetadata,
    forecast: QuantileForecast,
}

impl RegisteredQuantiles {
    /// Check labels, chronology and the full score grid, then freeze both.
    ///
    /// Refuses 214 for input unavailable at registration, registration at/after cutoff or
    /// negative horizon; 244 for an invalid/oversized grid; 216 for malformed target labels.
    pub fn new(metadata: RegistrationMetadata, quantiles: Vec<Quantile>) -> Result<Self> {
        metadata.target.validate()?;
        label(&metadata.author, "author")?;
        label(&metadata.protocol, "protocol")?;
        if metadata.input_available_at > metadata.recorded_at
            || metadata.recorded_at >= metadata.information_cutoff
            || metadata.horizon.micros() < 0
        {
            return Err(refuse(
                RefusalCode::UnregisteredOrLateResolution,
                "inputs must be available by registration, registration precedes cutoff, and horizon is nonnegative",
            ));
        }
        if quantiles.len() > MAX_QUANTILES {
            return Err(refuse(RefusalCode::ImproperScore, "quantile grid exceeds the replay limit"));
        }
        Ok(Self { metadata, forecast: QuantileForecast::new(quantiles)? })
    }

    /// Preserved original metadata.
    pub fn metadata(&self) -> &RegistrationMetadata {
        &self.metadata
    }

    /// Complete registered score grid, including unnormalized weights.
    pub fn forecast(&self) -> &QuantileForecast {
        &self.forecast
    }
}

/// Declared release status. Neither variant authenticates a publisher's archive.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VintageKind {
    /// Caller labels this release the first print.
    FirstPrint,
    /// Caller labels this release a later revision.
    Revised,
}

/// Caller-supplied resolution record before validation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolutionSpec {
    /// Exact outcome target labels.
    pub target: Target,
    /// Original source snapshot SHA-256 reference.
    pub snapshot_sha256: Sha256Ref,
    /// Declared first-print/revision status.
    pub vintage_kind: VintageKind,
    /// Declared source publication time.
    pub published_at: ConcreteTime,
    /// Declared archive capture time.
    pub captured_at: ConcreteTime,
    /// Exact outcome in the target's declared unit.
    pub outcome: Rational,
}

/// An immutable supplied outcome with internally ordered publication/capture times.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Resolution {
    spec: ResolutionSpec,
}

impl Resolution {
    /// Freeze a supplied resolution; capture before publication refuses 214.
    pub fn new(spec: ResolutionSpec) -> Result<Self> {
        spec.target.validate()?;
        if spec.captured_at < spec.published_at {
            return Err(refuse(
                RefusalCode::UnregisteredOrLateResolution,
                "a source capture cannot precede its declared publication",
            ));
        }
        Ok(Self { spec })
    }

    /// Preserved outcome and source metadata.
    pub fn spec(&self) -> &ResolutionSpec {
        &self.spec
    }
}

fn same_score(a: &QuantileForecast, b: &QuantileForecast) -> bool {
    a.quantiles().len() == b.quantiles().len()
        && a.quantiles().iter().zip(b.quantiles()).all(|(a, b)| a.level == b.level && a.weight == b.weight)
}

/// An immutable candidate/baseline pair and optional matching first-print resolution.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ForecastPair {
    candidate: RegisteredQuantiles,
    baseline: RegisteredQuantiles,
    resolution: Option<Resolution>,
}

impl ForecastPair {
    /// Pair forecasts under one target, cutoff, horizon and complete scoring specification.
    ///
    /// Refuses source/target/revised-vintage mismatch with 216, chronology mismatch with 214,
    /// identical protocol identities with 245 and different score levels/weights with 244.
    pub fn new(
        candidate: RegisteredQuantiles,
        baseline: RegisteredQuantiles,
        resolution: Option<Resolution>,
    ) -> Result<Self> {
        let (a, b) = (&candidate.metadata, &baseline.metadata);
        if a.protocol == b.protocol {
            return Err(refuse(
                RefusalCode::UnregisteredLearningChange,
                "candidate and baseline need distinct protocols",
            ));
        }
        if a.target != b.target {
            return Err(refuse(RefusalCode::ResolutionSourceMismatch, "paired forecasts must have identical targets"));
        }
        if a.information_cutoff != b.information_cutoff || a.horizon != b.horizon {
            return Err(refuse(RefusalCode::UnregisteredOrLateResolution, "paired cutoffs and horizons must match"));
        }
        if !same_score(&candidate.forecast, &baseline.forecast) {
            return Err(refuse(RefusalCode::ImproperScore, "paired quantile levels and weights must match exactly"));
        }
        if let Some(resolution) = &resolution {
            let spec = &resolution.spec;
            if spec.target != a.target || spec.vintage_kind != VintageKind::FirstPrint {
                return Err(refuse(
                    RefusalCode::ResolutionSourceMismatch,
                    "resolution must match every target label and declare the first print",
                ));
            }
            if spec.published_at < a.information_cutoff {
                return Err(refuse(
                    RefusalCode::UnregisteredOrLateResolution,
                    "resolution predates the registered cutoff",
                ));
            }
        }
        Ok(Self { candidate, baseline, resolution })
    }

    /// Immutable candidate registration.
    pub fn candidate(&self) -> &RegisteredQuantiles {
        &self.candidate
    }

    /// Immutable baseline registration.
    pub fn baseline(&self) -> &RegisteredQuantiles {
        &self.baseline
    }

    /// Matching outcome, or an explicit unresolved cell.
    pub fn resolution(&self) -> Option<&Resolution> {
        self.resolution.as_ref()
    }
}

/// The complete declared panel, with one pair required for every series/period combination.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PanelDesign {
    /// One declared resolution lane.
    pub lane: String,
    /// Candidate protocol shared by every row.
    pub candidate_protocol: String,
    /// Baseline protocol shared by every row.
    pub baseline_protocol: String,
    /// Complete series set; duplicates are refused.
    pub expected_series: Vec<String>,
    /// Complete period set; duplicates and mixed frequencies are refused.
    pub expected_periods: Vec<Period>,
}

/// Exact paired losses; positive differential means the candidate's loss is smaller.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PairedScores {
    /// Candidate proper-score loss.
    pub candidate_loss: Rational,
    /// Baseline proper-score loss.
    pub baseline_loss: Rational,
    /// Baseline loss minus candidate loss, with no statistical interpretation.
    pub baseline_minus_candidate: Rational,
}

impl PairedScores {
    fn new(candidate_loss: Rational, baseline_loss: Rational) -> Result<Self> {
        Ok(Self { candidate_loss, baseline_loss, baseline_minus_candidate: baseline_loss.checked_sub(candidate_loss)? })
    }
}

/// A complete original pair, preserved even when unresolved.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScorecardRow {
    /// Original immutable registrations and optional source record.
    pub pair: ForecastPair,
    /// Exact losses only when a matching outcome exists.
    pub scores: Option<PairedScores>,
}

/// Aggregation of series inside one calendar period.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PeriodSummary {
    /// Declared calendar label.
    pub period: Period,
    /// Full registered denominator, including unresolved series.
    pub expected_pairs: usize,
    /// Number of series with outcomes.
    pub resolved_pairs: usize,
    /// Explicit missing outcomes, in stable series order.
    pub unresolved_series: Vec<String>,
    /// Mean of observed series only; partial coverage is never a complete period.
    pub resolved_subset_mean: Option<PairedScores>,
    /// Mean across the entire registered series set, only for a complete period.
    pub complete_period_mean: Option<PairedScores>,
}

/// Read-only replay arithmetic; its contents confer no verified provenance or counted skill.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReplayReport {
    /// Validated design, with canonical period and series ordering.
    pub design: PanelDesign,
    /// Every expected cell, ordered by period then series.
    pub rows: Vec<ScorecardRow>,
    /// Every expected period, including wholly unresolved periods.
    pub periods: Vec<PeriodSummary>,
    /// Exact mean of complete period means, present only if the entire panel is resolved.
    pub complete_panel_mean: Option<PairedScores>,
}

impl ReplayReport {
    /// Registered pairs, including every unresolved pair.
    pub fn expected_pairs(&self) -> usize {
        self.rows.len()
    }

    /// Pairs with matching outcomes.
    pub fn resolved_pairs(&self) -> usize {
        self.rows.iter().filter(|row| row.scores.is_some()).count()
    }

    /// Calendar periods with outcomes for every registered series.
    pub fn complete_periods(&self) -> usize {
        self.periods.iter().filter(|period| period.complete_period_mean.is_some()).count()
    }

    /// Calendar grouping frequency, never a claim that periods are independent.
    pub fn frequency(&self) -> PeriodFrequency {
        self.design.expected_periods[0].frequency()
    }
}

fn mean(scores: &[PairedScores]) -> Result<Option<PairedScores>> {
    if scores.is_empty() {
        return Ok(None);
    }
    let count = i128::try_from(scores.len())
        .map_err(|_| refuse(RefusalCode::QuantityOverflow, "score count exceeds the exact size budget"))?;
    let divisor = Rational::integer(count);
    let candidate = mean_loss(scores, divisor, |score| score.candidate_loss)?;
    let baseline = mean_loss(scores, divisor, |score| score.baseline_loss)?;
    PairedScores::new(candidate, baseline).map(Some)
}

fn mean_loss(
    scores: &[PairedScores],
    divisor: Rational,
    loss: fn(&PairedScores) -> Rational,
) -> Result<Rational> {
    // Sum first so tiny fractions can cancel the divisor without enlarging their denominators.
    // If the sum exceeds the size budget, nonnegative losses can instead be divided first.
    match scores.iter().try_fold(Rational::ZERO, |sum, score| sum.checked_add(loss(score))) {
        Ok(sum) => sum.checked_div(divisor),
        Err(error) if error.code == RefusalCode::QuantityOverflow => scores.iter().try_fold(
            Rational::ZERO,
            |sum, score| sum.checked_add(loss(score).checked_div(divisor)?),
        ),
        Err(error) => Err(error),
    }
}

/// Validate the full matrix and score every resolved pair without changing any original input.
///
/// No missing registration is interpreted as an unresolved forecast: absent cells refuse 214.
/// Duplicate registration identities/cells refuse 222; unregistered cells refuse 216. Mixed
/// lanes/frequencies refuse 217; duplicate panel declarations refuse 218; protocol changes refuse
/// 245. All rows must share one score specification, measurand label and unit label. A series
/// cannot change its declared source/support mid-panel. Any arithmetic failure refuses the
/// entire report. No p-values, independence estimates or skill claims are produced.
pub fn evaluate(mut design: PanelDesign, pairs: Vec<ForecastPair>) -> Result<ReplayReport> {
    label(&design.lane, "lane")?;
    label(&design.candidate_protocol, "candidate_protocol")?;
    label(&design.baseline_protocol, "baseline_protocol")?;
    if design.candidate_protocol == design.baseline_protocol {
        return Err(refuse(RefusalCode::UnregisteredLearningChange, "panel protocols must differ"));
    }
    if design.expected_series.is_empty() || design.expected_periods.is_empty() {
        return Err(refuse(RefusalCode::UnregisteredOrLateResolution, "a replay needs explicit series and periods"));
    }
    let expected = design
        .expected_series
        .len()
        .checked_mul(design.expected_periods.len())
        .filter(|count| *count <= MAX_PAIRS)
        .ok_or_else(|| refuse(RefusalCode::UnregisteredOrLateResolution, "replay exceeds 4096 expected pairs"))?;
    if pairs.len() > MAX_PAIRS {
        return Err(refuse(RefusalCode::UnregisteredOrLateResolution, "replay exceeds 4096 supplied pairs"));
    }
    for series in &design.expected_series {
        label(series, "expected_series")?;
    }
    design.expected_series.sort();
    design.expected_periods.sort();
    if design.expected_series.windows(2).any(|values| values[0] == values[1])
        || design.expected_periods.windows(2).any(|values| values[0] == values[1])
    {
        return Err(refuse(RefusalCode::SegmentPoolUnregistered, "series and periods must each be unique"));
    }
    let frequency = design.expected_periods[0].frequency();
    if design.expected_periods.iter().any(|period| period.frequency() != frequency) {
        return Err(refuse(RefusalCode::PooledNonIndependent, "one panel cannot mix calendar frequencies"));
    }

    let mut indexed = BTreeMap::new();
    let mut identities = BTreeSet::new();
    let mut series_definitions: BTreeMap<String, Target> = BTreeMap::new();
    let mut common: Option<(Target, QuantileForecast)> = None;
    for pair in pairs {
        let a = pair.candidate.metadata();
        let b = pair.baseline.metadata();
        let target = &a.target;
        if target.lane != design.lane {
            return Err(refuse(RefusalCode::PooledNonIndependent, "one replay cannot pool resolution lanes"));
        }
        if a.protocol != design.candidate_protocol || b.protocol != design.baseline_protocol {
            return Err(refuse(RefusalCode::UnregisteredLearningChange, "row protocol differs from the panel design"));
        }
        if design.expected_series.binary_search(&target.series).is_err()
            || design.expected_periods.binary_search(&target.period).is_err()
        {
            return Err(refuse(
                RefusalCode::ResolutionSourceMismatch,
                "row is outside the declared series/period panel",
            ));
        }
        if let Some((first, score)) = &common {
            if target.measurand != first.measurand || target.unit != first.unit {
                return Err(refuse(
                    RefusalCode::ResolutionSourceMismatch,
                    "panel measurand and unit labels must match",
                ));
            }
            if !same_score(score, pair.candidate.forecast()) {
                return Err(refuse(RefusalCode::ImproperScore, "panel score levels and weights must remain fixed"));
            }
        } else {
            common = Some((target.clone(), pair.candidate.forecast().clone()));
        }
        if let Some(first) = series_definitions.get(&target.series) {
            if !target.same_series_definition(first) {
                return Err(refuse(
                    RefusalCode::ResolutionSourceMismatch,
                    "series source or support changed within the panel",
                ));
            }
        } else {
            series_definitions.insert(target.series.clone(), target.clone());
        }
        if !identities.insert(a.registration_sha256) || !identities.insert(b.registration_sha256) {
            return Err(refuse(RefusalCode::DigestMismatch, "registration identities cannot be reused"));
        }
        let key = (target.period, target.series.clone());
        if indexed.insert(key, pair).is_some() {
            return Err(refuse(RefusalCode::DigestMismatch, "duplicate series/period pair"));
        }
    }
    if indexed.len() != expected {
        return Err(refuse(
            RefusalCode::UnregisteredOrLateResolution,
            "every declared series/period needs both registrations; use an explicit unresolved outcome",
        ));
    }

    let mut rows = Vec::with_capacity(expected);
    let mut periods = Vec::with_capacity(design.expected_periods.len());
    let mut complete_means = Vec::new();
    for &period in &design.expected_periods {
        let mut resolved = Vec::new();
        let mut unresolved_series = Vec::new();
        for series in &design.expected_series {
            let pair = indexed
                .remove(&(period, series.clone()))
                .ok_or_else(|| refuse(RefusalCode::UnregisteredOrLateResolution, "missing registered panel cell"))?;
            let scores = pair
                .resolution()
                .map(|resolution| {
                    let outcome = resolution.spec().outcome;
                    PairedScores::new(
                        pair.candidate.forecast().score(outcome)?,
                        pair.baseline.forecast().score(outcome)?,
                    )
                })
                .transpose()?;
            if let Some(scores) = scores {
                resolved.push(scores);
            } else {
                unresolved_series.push(series.clone());
            }
            rows.push(ScorecardRow { pair, scores });
        }
        let resolved_subset_mean = mean(&resolved)?;
        let complete_period_mean = if unresolved_series.is_empty() { resolved_subset_mean } else { None };
        if let Some(scores) = complete_period_mean {
            complete_means.push(scores);
        }
        periods.push(PeriodSummary {
            period,
            expected_pairs: design.expected_series.len(),
            resolved_pairs: resolved.len(),
            unresolved_series,
            resolved_subset_mean,
            complete_period_mean,
        });
    }
    let complete_panel_mean = if complete_means.len() == periods.len() { mean(&complete_means)? } else { None };
    Ok(ReplayReport { design, rows, periods, complete_panel_mean })
}
