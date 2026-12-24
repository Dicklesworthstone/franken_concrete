//! GATE-DATA-RHO-01, M0 in part (plan P2 §10.7; P5B §33.4, OPEN-DATA-RHO; App. D.2; IR-19): `check-data-rho`, a report
//! gate (§36.2 rule 8). It passes when each primary lane's archive availability, covariance scenarios, n_req and
//! planning label are recorded to the specification in [`RECORD`]. The label is the record's planning verdict on a
//! lane, never this gate's, and it cannot change the lane's Day-1 test (GATE-FCST-01).
//!
//! For RL-CON-01, -02 and -03 it re-derives everything from the lane's own Day-1 record in [`LANES`]:
//! - k (series per month), alpha_i, delta_min, the analysis month and its time units equal the Day-1 record's;
//! - the two scenarios are the stress ones (rho_d 0.30 and 0.35, phi 0.30, 12 targets a year; rho_basis Stress), or,
//!   with rho_basis AuthenticVintages, those of the replay named under `estimated_from`: the estimates and their upper
//!   bounds, and the share of months in which the lane's rule had a usable report;
//! - n_req = ceil(((z_{1-alpha_i} + z_0.8) / delta_min)^2);
//! - n_eff per year (App. D.2: targets k / (1 + (k - 1) rho_d) (1 - phi) / (1 + phi), one measurand) and at the
//!   analysis month, at three places, and the horizon at the conservative bound (the second scenario);
//! - the label: SkillCandidate only when the conservative plan reaches n_req by the analysis month, else
//!   DescriptiveOnly{InsufficientEvidence}.
//!
//! Each audited source's availability is built through `fconc_core::source_availability::ArchiveAvailability`
//! (coverage bounded by the audit, explicit gaps inside it; refusal 278 otherwise), from reporting months, and its
//! evidence file must exist with the recorded sha256. A source recorded as Pending is counted and named with its
//! blocker, so this leg is M0 in part until every source is audited.
//!
//! The replay itself is `tools/data_rho/mis_replay.py` on the USGS reports as issued; its own test recomputes it. This
//! gate takes its file by digest and prints how the lane's sealed test fared on past spans.
//!
//! Not built: vintage estimates for RL-CON-03, and the Month-12 and Month-18 re-estimations.

use fconc_core::blake3::hash_bytes;
use fconc_core::gaterec::json::Json;
use fconc_core::source_availability::{ArchiveAvailability, ArchiveKind, TimeWindow};
use fconc_core::time::ConcreteTime;

use super::determ_gate::day;
use super::lifts::hex;
use super::sha256::sha256;
use super::{CheckRun, violation};

type Kind = (&'static str, &'static str, i32);

const MISMATCH: Kind = ("GATE-DATA-RHO-01", "LanePlanMismatch", 8);
const MISSING: Kind = ("GATE-DATA-RHO-01", "LanePlanMissing", 8);
const ARCHIVE: Kind = ("GATE-DATA-RHO-01", "ArchiveAvailabilityInvalid", 8);
const EVIDENCE: Kind = ("GATE-DATA-RHO-01", "ArchiveEvidenceMismatch", 8);

/// The planning record.
pub const RECORD: &str = "archive/forecasts/data_rho/lane_plans.json";
/// The lanes' Day-1 records.
pub const LANES: &str = "archive/forecasts/lanes.json";
/// The primary lanes the record must cover.
pub const PRIMARY: [&str; 3] = ["RL-CON-01", "RL-CON-02", "RL-CON-03"];
/// The stress scenarios (P5B OPEN-DATA-RHO), as recorded: rho_d, phi, and targets a year.
pub const STRESS: ([&str; 2], [&str; 2], &str) = (["0.3", "0.35"], ["0.3", "0.3"], "12");

/// The standard normal quantile (Acklam's rational approximation; relative error about 1.15e-9).
#[must_use]
pub fn normal_quantile(p: f64) -> f64 {
    const A: [f64; 6] = [
        -3.969_683_028_665_376e1,
        2.209_460_984_245_205e2,
        -2.759_285_104_469_687e2,
        1.383_577_518_672_69e2,
        -3.066_479_806_614_716e1,
        2.506_628_277_459_239,
    ];
    const B: [f64; 5] = [
        -5.447_609_879_822_406e1,
        1.615_858_368_580_409e2,
        -1.556_989_798_598_866e2,
        6.680_131_188_771_972e1,
        -1.328_068_155_288_572e1,
    ];
    const C: [f64; 6] = [
        -7.784_894_002_430_293e-3,
        -3.223_964_580_411_365e-1,
        -2.400_758_277_161_838,
        -2.549_732_539_343_734,
        4.374_664_141_464_968,
        2.938_163_982_698_783,
    ];
    const D: [f64; 4] =
        [7.784_695_709_041_462e-3, 3.224_671_290_700_398e-1, 2.445_134_137_142_996, 3.754_408_661_907_416];
    let tail = |q: f64| {
        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    };
    let low = 0.024_25;
    if p < low {
        tail((-2.0 * p.ln()).sqrt())
    } else if p <= 1.0 - low {
        let q = p - 0.5;
        let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    } else {
        -tail((-2.0 * (1.0 - p).ln()).sqrt())
    }
}

/// n_eff per year (App. D.2) for k series at so many targets a year, cross-sectional correlation rho and lag-1
/// autocorrelation phi.
#[must_use]
pub fn n_eff_per_year(targets: f64, k: f64, rho: f64, phi: f64) -> f64 {
    targets * k / (1.0 + (k - 1.0) * rho) * (1.0 - phi) / (1.0 + phi)
}

/// Two scenarios as texts: rho_d, phi, and targets a year.
type Scenarios = ([String; 2], [String; 2], String);

fn pair(j: &Json, key: &str) -> Option<[String; 2]> {
    match arr(j, key) {
        [Json::Str(a), Json::Str(b)] => Some([a.clone(), b.clone()]),
        _ => None,
    }
}

/// The scenarios a row records.
fn recorded(row: &Json) -> Option<Scenarios> {
    let plan = row.get("scenarios")?;
    Some((pair(plan, "rho_d")?, pair(plan, "phi")?, s(plan, "targets_per_year")?.to_owned()))
}

/// The scenarios a row must record, and what the replay found with the lane's sealed test; or what is wrong.
fn required(
    row: &Json,
    lane: &str,
    read: &dyn Fn(&str) -> Option<Vec<u8>>,
) -> Result<(Scenarios, Option<String>), (Kind, String)> {
    let two = |[a, b]: [&str; 2]| [a.to_owned(), b.to_owned()];
    match s(row, "rho_basis") {
        Some("Stress") => return Ok(((two(STRESS.0), two(STRESS.1), STRESS.2.to_owned()), None)),
        Some("AuthenticVintages") => {}
        other => return Err((MISMATCH, format!("rho_basis {other:?}"))),
    }
    let from = row.get("estimated_from").ok_or((EVIDENCE, "an estimate without its replay".to_owned()))?;
    let path = s(from, "path").ok_or((EVIDENCE, "the replay has no path".to_owned()))?;
    let bytes = read(path).ok_or((EVIDENCE, format!("the replay {path} is missing")))?;
    let digest = hex(&sha256(&bytes));
    if s(from, "sha256") != Some(digest.as_str()) {
        return Err((EVIDENCE, format!("the replay {path} has sha256 {digest}, not the recorded one")));
    }
    let unread = || (EVIDENCE, format!("the replay {path} has no readable row for the lane"));
    let replay = Json::parse(&String::from_utf8_lossy(&bytes)).map_err(|_| unread())?;
    let found = arr(&replay, "lanes").iter().find(|r| s(r, "lane") == Some(lane)).ok_or_else(unread)?;
    let (d, targets) = (found.get("dependence").ok_or_else(unread)?, found.get("targets").ok_or_else(unread)?);
    let text = |key: &str| s(d, key).map(str::to_owned).ok_or_else(unread);
    let (had, of) = (int(targets, "forecast").ok_or_else(unread)?, int(targets, "of").ok_or_else(unread)?);
    if had < 1 || of < had {
        return Err(unread());
    }
    let a_year = format!("{:.3}", 12.0 * had as f64 / of as f64);
    let test = found.get("sealed_test_on_past_spans").and_then(|t| t.get("against")).ok_or_else(unread)?;
    let count = |name: &str| {
        let row = test.get(name)?;
        Some(format!("{} of {}", int(row, "passed")?, int(row, "spans")?))
    };
    let past = format!(
        "on past spans the sealed test finds the rule better than a point in {}, and better than the last three years' \
         range in {}",
        count("point").ok_or_else(unread)?,
        count("climate").ok_or_else(unread)?
    );
    let plan = ([text("rho_d")?, text("rho_d_upper")?], [text("phi")?, text("phi_upper")?], a_year);
    Ok((plan, Some(past)))
}

fn s<'a>(j: &'a Json, key: &str) -> Option<&'a str> {
    match j.get(key) {
        Some(Json::Str(v)) => Some(v.as_str()),
        _ => None,
    }
}

fn int(j: &Json, key: &str) -> Option<i128> {
    match j.get(key) {
        Some(Json::Int(v)) => Some(*v),
        _ => None,
    }
}

fn arr<'a>(j: &'a Json, key: &str) -> &'a [Json] {
    match j.get(key) {
        Some(Json::Arr(v)) => v.as_slice(),
        _ => &[],
    }
}

/// A fraction `"n/d"` or a decimal `"0.3"`, as f64.
fn number(text: &str) -> Option<f64> {
    match text.split_once('/') {
        Some((n, d)) => Some(n.trim().parse::<f64>().ok()? / d.trim().parse::<f64>().ok()?),
        None => text.trim().parse().ok(),
    }
}

/// The first instant of reporting month `YYYY-MM`, and of the month after it.
fn month_window(month: &str) -> Option<(ConcreteTime, ConcreteTime)> {
    let (y, m) = month.split_once('-')?;
    let (y, m): (i64, i64) = (y.parse().ok()?, m.parse().ok()?);
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    Some((day(y, m, 1), day(ny, nm, 1)))
}

/// `YYYY-MM-DDTHH:MM:SSZ` as an instant.
fn instant(text: &str) -> Option<ConcreteTime> {
    let (date, time) = text.strip_suffix('Z')?.split_once('T')?;
    let mut d = date.split('-').map(str::parse::<i64>);
    let (y, m, dd) = (d.next()?.ok()?, d.next()?.ok()?, d.next()?.ok()?);
    let mut t = time.split(':').map(str::parse::<i64>);
    let (h, mi, sec) = (t.next()?.ok()?, t.next()?.ok()?, t.next()?.ok()?);
    Some(ConcreteTime(day(y, m, dd).0 + ((h * 60 + mi) * 60 + sec) * 1_000_000))
}

/// One source's recorded archive: `Ok(None)` when Pending (its blocker), `Ok(Some(..))` when audited and valid.
fn archive(src: &Json, read: &dyn Fn(&str) -> Option<Vec<u8>>) -> Result<Option<String>, (Kind, String)> {
    let name = s(src, "source").unwrap_or("?");
    let a = src.get("archive").ok_or((ARCHIVE, format!("{name}: no archive entry")))?;
    let kind = s(a, "kind").unwrap_or("");
    if kind == "Pending" {
        let blocker = s(a, "blocker").filter(|b| !b.is_empty());
        return blocker.map(|_| None).ok_or((ARCHIVE, format!("{name}: Pending without a blocker")));
    }
    let bad = |what: &str| (ARCHIVE, format!("{name}: {what}"));
    let cov = a.get("coverage").ok_or_else(|| bad("no coverage"))?;
    let (from, _) = s(cov, "from_month").and_then(month_window).ok_or_else(|| bad("coverage start unreadable"))?;
    let (_, to) = s(cov, "to_month").and_then(month_window).ok_or_else(|| bad("coverage end unreadable"))?;
    let coverage = TimeWindow::new(from, to).map_err(|e| bad(&e.detail))?;
    let audited = s(a, "audited_at").and_then(instant).ok_or_else(|| bad("audited_at unreadable"))?;
    let gaps: Vec<TimeWindow> = arr(a, "gaps")
        .iter()
        .map(|g| match g {
            Json::Str(m) => month_window(m).and_then(|(lo, hi)| TimeWindow::new(lo, hi).ok()),
            _ => None,
        })
        .collect::<Option<_>>()
        .ok_or_else(|| bad("a gap is not a reporting month"))?;
    let ev = a.get("evidence").ok_or_else(|| bad("no evidence"))?;
    let path = s(ev, "path").ok_or_else(|| bad("no evidence path"))?;
    let bytes = read(path).ok_or((EVIDENCE, format!("{name}: evidence {path} is missing")))?;
    let digest = hex(&sha256(&bytes));
    if s(ev, "sha256") != Some(digest.as_str()) {
        return Err((EVIDENCE, format!("{name}: evidence {path} has sha256 {digest}, not the recorded one")));
    }
    let k = match kind {
        "AuthenticVintages" if gaps.is_empty() => ArchiveKind::AuthenticVintages { coverage },
        "Partial" => ArchiveKind::Partial { coverage, gaps: gaps.clone() },
        other => return Err(bad(&format!("kind {other:?} with {} gaps", gaps.len()))),
    };
    ArchiveAvailability::new(k, audited, hash_bytes(&bytes))
        .map_err(|e| bad(&format!("refused {}: {}", e.code.number(), e.detail)))?;
    Ok(Some(format!(
        "{kind} {}..{}, {} gaps",
        s(cov, "from_month").unwrap_or(""),
        s(cov, "to_month").unwrap_or(""),
        gaps.len()
    )))
}

/// The evidence paths the record names, in first-seen order, without duplicates.
#[must_use]
pub fn evidence_paths(record: &str) -> Vec<String> {
    let Ok(rec) = Json::parse(record) else { return Vec::new() };
    let mut out: Vec<String> = Vec::new();
    for row in arr(&rec, "lanes") {
        let sources = arr(row, "sources").iter().filter_map(|src| src.get("archive")?.get("evidence"));
        for named in sources.chain(row.get("estimated_from")) {
            if let Some(p) = s(named, "path")
                && !out.iter().any(|x| x == p)
            {
                out.push(p.to_owned());
            }
        }
    }
    out
}

/// Judges the record against the lanes' Day-1 records; `read` returns a checkout file's bytes (evidence files).
#[must_use]
pub fn check_data_rho(record: &str, lanes: &str, read: &dyn Fn(&str) -> Option<Vec<u8>>) -> CheckRun {
    let mut run = CheckRun::default();
    run.steps.push(("record".to_owned(), format!("{RECORD} against the Day-1 records in {LANES}")));
    let (rec, day1) = match (Json::parse(record), Json::parse(lanes)) {
        (Ok(r), Ok(l)) => (r, l),
        (r, l) => {
            let detail = format!("unreadable: record {:?}, lanes {:?}", r.err(), l.err());
            run.violations.push(violation(MISSING, detail));
            return run;
        }
    };
    let (mut pending, mut audited, mut lines) = (Vec::new(), 0usize, Vec::new());
    for lane in PRIMARY {
        let Some(row) = arr(&rec, "lanes").iter().find(|r| s(r, "lane") == Some(lane)) else {
            run.violations.push(violation(MISSING, format!("{lane}: no planning row")));
            continue;
        };
        let Some(reg) = arr(&day1, "lanes")
            .iter()
            .find(|l| s(l, "lane") == Some(lane))
            .and_then(|l| l.get("day1")?.get("record"))
            .map(|r| r.get("registration").unwrap_or(r))
        else {
            run.violations.push(violation(MISSING, format!("{lane}: no Day-1 record")));
            continue;
        };
        let mut wrong = |what: String| run.violations.push(violation(MISMATCH, format!("{lane}: {what}")));
        let k = int(reg, "series_per_time_unit");
        let months = int(reg, "time_units_at_analysis");
        let analysis =
            reg.get("test_family").and_then(|t| t.get("FixedSingleLook")).and_then(|f| int(f, "analysis_month"));
        for (field, want, got) in [
            ("k", k, int(row, "k")),
            ("analysis_month", analysis, int(row, "analysis_month")),
            ("months", months, row.get("n_eff_at_analysis").and_then(|n| int(n, "months"))),
        ] {
            if want.is_none() || want != got {
                wrong(format!("{field} {got:?}, Day-1 {want:?}"));
            }
        }
        for field in ["alpha_i", "delta_min"] {
            if s(reg, field).is_none() || s(reg, field) != s(row, field) {
                wrong(format!("{field} {:?}, Day-1 {:?}", s(row, field), s(reg, field)));
            }
        }
        let (plan, past) = match required(row, lane, read) {
            Ok(found) => found,
            Err((kind, detail)) => {
                run.violations.push(violation(kind, format!("{lane}: {detail}")));
                continue;
            }
        };
        let mut wrong = |what: String| run.violations.push(violation(MISMATCH, format!("{lane}: {what}")));
        let given = recorded(row);
        if given.as_ref() != Some(&plan) {
            wrong(format!("scenarios {given:?}, but their basis gives {plan:?}"));
        }
        let numbers: Option<Vec<f64>> =
            plan.0.iter().chain(&plan.1).chain(std::iter::once(&plan.2)).map(|text| number(text)).collect();
        let (Some(k), Some(months), Some(analysis), Some(alpha), Some(delta), Some(numbers)) =
            (k, months, analysis, s(reg, "alpha_i").and_then(number), s(reg, "delta_min").and_then(number), numbers)
        else {
            continue;
        };
        let z = normal_quantile(1.0 - alpha) + normal_quantile(0.8);
        #[allow(clippy::cast_possible_truncation)]
        let n_req = ((z / delta).powi(2)).ceil() as i128;
        let (kf, mf) = (k as f64, months as f64);
        let lower = n_eff_per_year(numbers[4], kf, numbers[1], numbers[3]);
        let upper = n_eff_per_year(numbers[4], kf, numbers[0], numbers[2]);
        #[allow(clippy::cast_possible_truncation)]
        let horizon = (n_req as f64 / (lower / 12.0)).ceil() as i128;
        let reached = lower * mf / 12.0 >= n_req as f64;
        let label = if reached { "SkillCandidate" } else { "DescriptiveOnly{InsufficientEvidence}" };
        let three = |x: f64| format!("{x:.3}");
        let checks = [
            ("n_req", Some(n_req.to_string()), int(row, "n_req").map(|v| v.to_string())),
            ("horizon", Some(horizon.to_string()), int(row, "horizon_months_at_lower").map(|v| v.to_string())),
            (
                "n_eff/yr lower",
                Some(three(lower)),
                row.get("n_eff_per_year").and_then(|n| s(n, "lower")).map(str::to_owned),
            ),
            (
                "n_eff/yr upper",
                Some(three(upper)),
                row.get("n_eff_per_year").and_then(|n| s(n, "upper")).map(str::to_owned),
            ),
            (
                "n_eff lower at analysis",
                Some(three(lower * mf / 12.0)),
                row.get("n_eff_at_analysis").and_then(|n| s(n, "lower")).map(str::to_owned),
            ),
            (
                "n_eff upper at analysis",
                Some(three(upper * mf / 12.0)),
                row.get("n_eff_at_analysis").and_then(|n| s(n, "upper")).map(str::to_owned),
            ),
            ("label", Some(label.to_owned()), s(row, "label").map(str::to_owned)),
        ];
        for (field, want, got) in checks {
            if want != got {
                wrong(format!("{field} {got:?}, recomputed {want:?}"));
            }
        }
        let mut kinds = Vec::new();
        for src in arr(row, "sources") {
            match archive(src, read) {
                Ok(None) => pending.push(format!("{lane}: {}", s(src, "source").unwrap_or("?"))),
                Ok(Some(text)) => {
                    audited += 1;
                    kinds.push(text);
                }
                Err((kind, detail)) => run.violations.push(violation(kind, format!("{lane}: {detail}"))),
            }
        }
        if arr(row, "sources").is_empty() {
            run.violations.push(violation(ARCHIVE, format!("{lane}: no source recorded")));
        }
        lines.push((
            lane.to_owned(),
            format!(
                "{lane}: k {k}, n_req {n_req}, n_eff at month {analysis} {}-{}, horizon {horizon} months at the \
                 conservative bound, {label}; archive: {}",
                three(lower * mf / 12.0),
                three(upper * mf / 12.0),
                if kinds.is_empty() { "pending".to_owned() } else { kinds.join("; ") }
            ),
        ));
        if let Some(past) = past {
            lines.push((format!("{lane} replay"), format!("{lane}: {past}")));
        }
    }
    run.arith.extend(lines);
    run.arith.push((
        "archive".to_owned(),
        format!(
            "sources audited {audited}; pending (M0 in part) {}: {}",
            pending.len(),
            if pending.is_empty() { "none".to_owned() } else { pending.join("; ") }
        ),
    ));
    let n = run.violations.len();
    run.arith.push(("known".to_owned(), format!("mismatches {n}; pass rule: 0")));
    run
}
