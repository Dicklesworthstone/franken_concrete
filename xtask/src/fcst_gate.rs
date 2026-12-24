//! GATE-FCST-01 (plan P2 §10.7; IR-27 F17; IR-28 G09): `check-fcst`.
//!
//! "Three primary lanes plus RL-CON-08 are registered with baselines and witnesses; 0 late. Each lane's Day-1
//! registration fixes its efficacy test before any of its resolutions exist: the covariance-aware `TestSpec`
//! (ADR-FCST-04), the `TestFamily` with its analysis month (Month 24 by default), α_i (ADR-FCST-05) and the futility
//! and equivalence bound δ_min, together with the predeclared nuisance re-estimation procedure and its dates (Month 12
//! and Month 18). It also fixes the interim futility rule, if any (ADR-FCST-06), and carries the lane's FX-INF-NULL-01
//! size receipt, run before the registration seals (GATE-FCST-SIZE-01)."
//!
//! [`SCRIPT`] runs under `python3 -I -S`. It replays every registration tape and re-verifies every RFC 3161 token
//! (`anchor_gate.counted`, the GATE-ANCHOR-01 count). It rebuilds each Day-1 record from the tape prefix and size
//! receipt it binds, re-runs each receipt from its seed, and checks each Day-1 token. It prints one receipt and
//! decides nothing. This check holds the pass rule:
//! - Registered: [`LANES`], each with the role `lanes.json` gives it. Every registration is counted, none was
//!   recorded at or after its cutoff, and every series pairs one forecaster with one NULL-0 baseline.
//! - Day-1, primary lanes: a one-sided DM-HAC test on calendar months, `FixedSingleLook` at [`ANALYSIS_MONTH`], a
//!   positive δ_min, a declared futility rule (`null` declares none), and nuisance re-estimation at [`REESTIMATION`]
//!   with its procedure. The record's protocols must be the lane's own. α_i sits at ledger index 1, and the
//!   family's α_i sum to exactly [`FWER`]. Each size receipt's SHA-256 is recomputed here from the file the record
//!   names. Its fields must agree with the record, and its fresh null rejections must be within the exact-binomial
//!   band, recomputed here. Each receipt must have re-run from its seed.
//! - Day-1, RL-CON-BID-01, an experimental lane (IW-11): the same test and receipt, in a family of its own. Its α_i is
//!   exactly [`SHARE`], one of three equal parts, although the other two lanes are not registered.
//! - Day-1, RL-CON-01-WX and RL-CON-02-WX, later rules for the outcomes of RL-CON-01 and -02: the same test and
//!   receipt. Each spends exactly [`SECOND`] at ledger index 2 of the first lane's own claim, and its family names that
//!   lane.
//! - Day-1, RL-CON-08: `NoSkillClaim`, with no α and no receipt.
//! - Every Day-1 record and amendment is witnessed with `t_hi` + 1 s ≤ its information cutoff, which must be the
//!   lane's earliest. So each test was fixed before any of its resolutions could exist.
//!
//! Not checked here: the import into `fconc-ledger` (BD-009), so the Week-1 pre-ledger is the counting authority;
//! GATE-FCST-03 and every skill claim (skill counts 0); and the token cryptography itself (`witness.py`).

use super::fsize_gate::{band, quote_floats};
use super::lifts::hex;
use super::sha256::sha256;
use super::{CheckRun, violation};
use fconc_core::gaterec::json::Json;
pub use fconc_core::source_registry::micros;
use std::collections::BTreeMap;

const FAILED: (&str, &str, i32) = ("GATE-FCST-01", "ScriptFailed", 8);
const LANE: (&str, &str, i32) = ("GATE-FCST-01", "LaneNotRegistered", 8);
const UNCOUNTED: (&str, &str, i32) = ("GATE-FCST-01", "RegistrationUncounted", 8);
const LATE: (&str, &str, i32) = ("GATE-FCST-01", "LateRegistration", 8);
const BASELINE: (&str, &str, i32) = ("GATE-FCST-01", "NoBaseline", 8);
const SPEC: (&str, &str, i32) = ("GATE-FCST-01", "TestSpecIncomplete", 8);
const ALPHA: (&str, &str, i32) = ("GATE-FCST-01", "AlphaFamilyBroken", 8);
const SIZE: (&str, &str, i32) = ("GATE-FCST-01", "SizeReceiptDisagrees", 8);
const DAY1: (&str, &str, i32) = ("GATE-FCST-01", "Day1NotWitnessedInTime", 8);

/// The script, relative to the checkout.
pub const SCRIPT: &str = "tools/week1/fcst_gate.py";
/// The committed lane inventory, which gives each lane its role.
pub const INVENTORY: &str = "archive/forecasts/lanes.json";
/// The lanes GATE-FCST-01 names (P2 §10.7), with the role the inventory must give each: the three primary lanes,
/// which each register a skill test, and RL-CON-08, which registers with baselines and witnesses but makes no claim.
/// RL-CON-BID-01 and the second registrations on RL-CON-01 and -02 came later; their tests must be fixed in the same
/// way.
pub const LANES: [(&str, &str); 7] = [
    ("RL-CON-01", "primary"),
    ("RL-CON-02", "primary"),
    ("RL-CON-03", "primary"),
    ("RL-CON-08", "activity_covariate"),
    ("RL-CON-BID-01", "experimental"),
    ("RL-CON-01-WX", "second_registration"),
    ("RL-CON-02-WX", "second_registration"),
];
/// The primary family's FWER, which Bonferroni splits across its lanes (ADR-FCST-05): 0.025 = 1/40.
pub const FWER: (u128, u128) = (1, 40);
/// What each of the three IW-11 lanes may spend of their own family's 0.025 (ADR-FCST-05).
pub const SHARE: (u128, u128) = (1, 120);
/// What a lane's second registration spends of its claim's own error: a third of the first (ADR-FCST-05).
pub const SECOND: (u128, u128) = (1, 360);
/// The analysis month of each primary lane's fixed single look (P2 §10.7: Month 24 by default).
pub const ANALYSIS_MONTH: i128 = 24;
/// The nuisance re-estimation months (P2 §10.7).
pub const REESTIMATION: [i128; 2] = [12, 18];
/// RFC 3161 states genTime to whole seconds or finer, so a token was made before t_hi + 1 s.
const GEN_RESOLUTION_US: i64 = 1_000_000;

/// Runs [`SCRIPT`]; its stdout on exit 0.
pub fn run_script(root: &std::path::Path) -> Result<String, String> {
    super::anchor_gate::run_python(root, SCRIPT)
}

fn text<'a>(j: &'a Json, k: &str) -> Option<&'a str> {
    match j.get(k) {
        Some(Json::Str(s)) => Some(s),
        _ => None,
    }
}

fn count(j: &Json, k: &str) -> Option<u64> {
    text(j, k).and_then(|s| s.parse().ok())
}

fn int(j: &Json, k: &str) -> Option<i128> {
    match j.get(k) {
        Some(Json::Int(n)) => Some(*n),
        _ => None,
    }
}

fn ints(j: &Json, k: &str) -> Option<Vec<i128>> {
    match j.get(k) {
        Some(Json::Arr(v)) => v.iter().map(|x| if let Json::Int(n) = x { Some(*n) } else { None }).collect(),
        _ => None,
    }
}

/// `a/b` with positive integers, as a reduced fraction.
fn fraction(s: &str) -> Option<(u128, u128)> {
    let (a, b) = s.split_once('/')?;
    let (a, b): (u128, u128) = (a.parse().ok()?, b.parse().ok()?);
    if a == 0 || b == 0 {
        return None;
    }
    let g = gcd(a, b);
    Some((a / g, b / g))
}

fn gcd(a: u128, b: u128) -> u128 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// Lane → role, from the inventory.
fn roles(inventory: &[u8]) -> Result<BTreeMap<String, String>, String> {
    let raw = String::from_utf8(inventory.to_vec()).map_err(|e| e.to_string())?;
    let j = Json::parse(&quote_floats(&raw)).map_err(|e| e.to_string())?;
    let Some(Json::Arr(lanes)) = j.get("lanes") else { return Err("no lanes".into()) };
    Ok(lanes.iter().filter_map(|l| Some((text(l, "lane")?.to_owned(), text(l, "role")?.to_owned()))).collect())
}

/// Whether a lane of this role registers a skill test.
fn tested(role: &str) -> bool {
    role != "activity_covariate"
}

/// One tested lane's size receipt against its TestSpec; the receipt's maximum fresh null rejections and band.
fn check_receipt(
    run: &mut CheckRun,
    lane: &str,
    spec: &Json,
    series: u64,
    read: &dyn Fn(&str) -> Option<Vec<u8>>,
) -> Option<(u64, u64, bool)> {
    let bound = spec.get("size_receipt");
    let path = bound.and_then(|b| text(b, "path"));
    let Some(bytes) = path.and_then(read) else {
        run.violations.push(violation(SIZE, format!("{lane}: the size receipt {path:?} cannot be read")));
        return None;
    };
    let digest = hex(&sha256(&bytes));
    if bound.and_then(|b| text(b, "sha256")) != Some(digest.as_str()) {
        let path = path.unwrap_or("");
        run.violations.push(violation(SIZE, format!("{lane}: {path} hashes to {digest}, not the sealed digest")));
    }
    let receipt = match String::from_utf8(bytes)
        .map_err(|e| e.to_string())
        .and_then(|s| Json::parse(&quote_floats(&s)).map_err(|e| e.to_string()))
    {
        Ok(j) => j,
        Err(e) => {
            run.violations.push(violation(SIZE, format!("{lane}: the size receipt is not JSON: {e}")));
            return None;
        }
    };
    let alpha = text(spec, "alpha_i").unwrap_or("");
    let denom = fraction(alpha).and_then(|(_, b)| u64::try_from(b).ok()).unwrap_or(0);
    let agree: [(&str, Option<String>, Option<String>); 9] = [
        ("fixture", text(&receipt, "fixture").map(str::to_owned), Some("FX-INF-NULL-01".to_owned())),
        ("alpha", text(&receipt, "alpha").map(str::to_owned), Some(alpha.to_owned())),
        (
            "months",
            int(&receipt, "months").map(|n| n.to_string()),
            int(spec, "time_units_at_analysis").map(|n| n.to_string()),
        ),
        ("districts_per_month", int(&receipt, "districts_per_month").map(|n| n.to_string()), Some(series.to_string())),
        ("hac_lag", int(&receipt, "hac_lag").map(|n| n.to_string()), int(spec, "hac_lag").map(|n| n.to_string())),
        ("sample_unit", text(&receipt, "sample_unit").map(str::to_owned), text(spec, "sample_unit").map(str::to_owned)),
        ("critical", text(&receipt, "critical").map(str::to_owned), text(spec, "critical_value").map(str::to_owned)),
        (
            "alternative_shift_sd",
            text(&receipt, "alternative_shift_sd").map(str::to_owned),
            text(spec, "delta_min").map(str::to_owned),
        ),
        (
            "script_sha256",
            text(&receipt, "script_sha256").map(str::to_owned),
            bound.and_then(|b| text(b, "script_sha256")).map(str::to_owned),
        ),
    ];
    for (field, got, want) in agree {
        if got.is_none() || got != want {
            run.violations
                .push(violation(SIZE, format!("{lane}: receipt {field} {got:?}, the TestSpec says {want:?}")));
        }
    }
    if int(spec, "series_per_time_unit") != Some(i128::from(series)) {
        run.violations.push(violation(
            SIZE,
            format!("{lane}: series_per_time_unit {:?}, the tape has {series}", int(spec, "series_per_time_unit")),
        ));
    }
    // The band is recomputed here from the replication count and α_i, not read from the receipt.
    let reps = int(&receipt, "replications_per_phase_per_regime").and_then(|n| u64::try_from(n).ok()).unwrap_or(0);
    let k = if reps > 0 && denom > 0 { band(reps, denom) } else { 0 };
    let Some(Json::Obj(regimes)) = receipt.get("regimes") else {
        run.violations.push(violation(SIZE, format!("{lane}: the receipt has no regimes")));
        return None;
    };
    let (mut worst, mut shortfall) = (0, false);
    for (name, r) in regimes {
        let fresh = int(r, "fresh_null_rejections").and_then(|n| u64::try_from(n).ok());
        match fresh {
            Some(n) if n <= k => worst = worst.max(n),
            got => run.violations.push(violation(
                SIZE,
                format!("{lane} {name}: {got:?} fresh null rejections in {reps}, band K = {k} at alpha {alpha}"),
            )),
        }
        shortfall |= matches!(r.get("power_shortfall"), Some(Json::Bool(true)));
    }
    if regimes.is_empty() || receipt.get("fresh_null_within_band") != Some(&Json::Bool(true)) {
        run.violations.push(violation(SIZE, format!("{lane}: the receipt does not state its fresh null within band")));
    }
    if spec.get("power_shortfall") != Some(&Json::Bool(shortfall)) {
        run.violations.push(violation(
            SIZE,
            format!("{lane}: power_shortfall {:?}, the receipt's regimes say {shortfall}", spec.get("power_shortfall")),
        ));
    }
    Some((worst, k, shortfall))
}

/// One tested lane's TestSpec, apart from α and its receipt.
fn check_spec(run: &mut CheckRun, lane: &str, spec: &Json, protocols: &[&str]) {
    let family = spec.get("test_family").and_then(|f| f.get("FixedSingleLook"));
    let procedure = spec.get("nuisance_reestimation_procedure");
    let delta = text(spec, "delta_min").and_then(|s| s.parse::<f64>().ok());
    let checks: [(&str, bool); 9] = [
        ("claim SkillTest", text(spec, "claim") == Some("SkillTest")),
        ("test DM-HAC", text(spec, "test") == Some("DM-HAC")),
        ("one-sided", text(spec, "sided").is_some_and(|s| s.starts_with("one-sided"))),
        ("sample unit calendar_month", text(spec, "sample_unit") == Some("calendar_month")),
        (
            "FixedSingleLook at the analysis month",
            family.and_then(|f| int(f, "analysis_month")) == Some(ANALYSIS_MONTH),
        ),
        ("time units at analysis", int(spec, "time_units_at_analysis") == Some(ANALYSIS_MONTH)),
        ("delta_min > 0", delta.is_some_and(|d| d > 0.0) && text(spec, "delta_min_unit").is_some()),
        ("futility declared (null: no interim rule)", matches!(spec.get("futility"), Some(Json::Null | Json::Obj(_)))),
        (
            "nuisance re-estimation months and procedure",
            ints(spec, "nuisance_reestimation_months").as_deref() == Some(&REESTIMATION[..])
                && procedure.and_then(|p| ints(p, "months")).as_deref() == Some(&REESTIMATION[..])
                && ["estimates", "data", "use"]
                    .iter()
                    .all(|k| procedure.and_then(|p| text(p, k)).is_some_and(|s| !s.is_empty())),
        ),
    ];
    for (what, ok) in checks {
        if !ok {
            run.violations.push(violation(SPEC, format!("{lane}: the Day-1 TestSpec fails: {what}")));
        }
    }
    let baseline = protocols.iter().find(|p| p.contains("-null0-")).copied();
    let forecaster = protocols.iter().find(|p| !p.contains("-null0-")).copied();
    if text(spec, "baseline_protocol") != baseline || text(spec, "forecaster_protocol") != forecaster {
        run.violations.push(violation(
            BASELINE,
            format!(
                "{lane}: the TestSpec compares {:?} with {:?}; the tape registers {forecaster:?} beside {baseline:?}",
                text(spec, "forecaster_protocol"),
                text(spec, "baseline_protocol")
            ),
        ));
    }
}

/// Checks one receipt. `read` returns a file's bytes by checkout-relative path (the size receipts); `python` names
/// the interpreter in the record.
#[must_use]
pub fn check_fcst(
    inventory: &[u8],
    read: &dyn Fn(&str) -> Option<Vec<u8>>,
    python: &str,
    outcome: &Result<String, String>,
) -> CheckRun {
    let mut run = CheckRun::default();
    let stdout = match outcome {
        Ok(s) => s,
        Err(e) => {
            run.violations.push(violation(FAILED, e.clone()));
            return run;
        }
    };
    let receipt = match Json::parse(&quote_floats(stdout.trim())) {
        Ok(j) if text(&j, "schema") == Some("fcst-gate/1") && text(&j, "gate") == Some("GATE-FCST-01") => j,
        Ok(_) => {
            run.violations.push(violation(FAILED, "the receipt is not a fcst-gate/1 GATE-FCST-01 receipt".into()));
            return run;
        }
        Err(e) => {
            run.violations.push(violation(FAILED, format!("the receipt is not JSON: {e}")));
            return run;
        }
    };
    let roles = match roles(inventory) {
        Ok(r) => r,
        Err(e) => {
            run.violations.push(violation(LANE, format!("{INVENTORY}: {e}")));
            return run;
        }
    };

    // Registered: each named lane, with its role, all counted, none late, every series beside a NULL-0 baseline.
    let (mut lanes_ok, mut regs_all, mut series_all) = (0, 0, 0);
    let mut per_lane = Vec::new();
    let mut facts: BTreeMap<&str, (u64, Vec<&str>, String)> = BTreeMap::new();
    for (lane, role) in LANES {
        if roles.get(lane).map(String::as_str) != Some(role) {
            run.violations
                .push(violation(LANE, format!("{lane}: {INVENTORY} gives role {:?}, not {role}", roles.get(lane))));
        }
        let Some(l) = receipt.get("lanes").and_then(|ls| ls.get(lane)) else {
            run.violations.push(violation(LANE, format!("{lane}: no registration tape replayed")));
            continue;
        };
        let (regs, counted, late) = (count(l, "registrations"), count(l, "counted"), count(l, "late"));
        let (series, paired) = (count(l, "series"), count(l, "series_with_two_protocols"));
        let Some(regs @ 1..) = regs else {
            run.violations.push(violation(LANE, format!("{lane}: registrations {regs:?}")));
            continue;
        };
        let mut ok = true;
        if counted != Some(regs) {
            ok = false;
            run.violations.push(violation(UNCOUNTED, format!("{lane}: {counted:?} of {regs} counted")));
        }
        if late != Some(0) {
            ok = false;
            run.violations.push(violation(LATE, format!("{lane}: {late:?} recorded at or after their cutoff")));
        }
        let protocols: Vec<(&str, Option<u64>)> = match l.get("protocols") {
            Some(Json::Obj(ps)) => {
                ps.iter().map(|(p, n)| (p.as_str(), if let Json::Str(s) = n { s.parse().ok() } else { None })).collect()
            }
            _ => Vec::new(),
        };
        let baselines = protocols.iter().filter(|(p, _)| p.contains("-null0-")).count();
        let all = series.filter(|s| *s > 0);
        if all.is_none()
            || paired != all
            || protocols.len() != 2
            || baselines != 1
            || protocols.iter().any(|(_, n)| *n != all)
        {
            ok = false;
            run.violations.push(violation(
                BASELINE,
                format!("{lane}: {series:?} series, {paired:?} with two protocols; protocols {protocols:?}"),
            ));
        }
        let series = all.unwrap_or(0);
        let names: Vec<&str> = protocols.iter().map(|(p, _)| *p).collect();
        let cutoff = text(l, "earliest_cutoff").unwrap_or("").to_owned();
        facts.insert(lane, (series, names.clone(), cutoff));
        lanes_ok += usize::from(ok);
        regs_all += regs;
        series_all += series;
        per_lane.push(format!("{lane} {}/{regs}", counted.unwrap_or(0)));
        run.step(
            lane,
            format!("{}/{regs} counted, {} late, {series} series: {names:?}", counted.unwrap_or(0), late.unwrap_or(0)),
        );
    }

    // Day-1: each lane's record (and a tested lane's amendment), witnessed before the lane's earliest cutoff.
    let (mut alphas, mut shares, mut seconds) = (Vec::new(), 0, 0);
    let (mut rows_ok, mut rows_all, mut records, mut amendments) = (0, 0, 0, 0);
    let (mut receipts_ok, mut shortfalls) = (0, 0);
    let mut bands: BTreeMap<u64, u64> = BTreeMap::new(); // band K -> the most fresh null rejections against it
    let mut earliest: Option<(i64, String)> = None;
    for (lane, role) in LANES {
        let Some(entry) = receipt.get("day1").and_then(|d| d.get(lane)) else {
            run.violations.push(violation(SPEC, format!("{lane}: no Day-1 record")));
            continue;
        };
        let Some(spec) = entry.get("testspec") else {
            run.violations.push(violation(SPEC, format!("{lane}: no TestSpec")));
            continue;
        };
        let (series, protocols, cutoff) = facts.get(lane).cloned().unwrap_or_default();
        let rows: &[Json] = match entry.get("rows") {
            Some(Json::Arr(v)) => v,
            _ => &[],
        };
        let kinds: Vec<&str> = rows.iter().filter_map(|r| text(r, "kind")).collect();
        let want: &[&str] = if tested(role) { &["record", "amendment"] } else { &["record"] };
        if kinds != want {
            run.violations.push(violation(DAY1, format!("{lane}: Day-1 rows {kinds:?}, not {want:?}")));
        }
        for r in rows {
            rows_all += 1;
            records += usize::from(text(r, "kind") == Some("record"));
            amendments += usize::from(text(r, "kind") == Some("amendment"));
            let (state, t_hi, cut) = (text(r, "witness"), text(r, "t_hi"), text(r, "information_cutoff"));
            let in_time = match (t_hi.and_then(micros), cut.and_then(micros)) {
                (Some(t), Some(c)) => t + GEN_RESOLUTION_US <= c,
                _ => false,
            };
            if state == Some("Witnessed")
                && in_time
                && r.get("before_cutoff") == Some(&Json::Bool(true))
                && cut == Some(cutoff.as_str())
            {
                rows_ok += 1;
                if let Some(c) = cut.and_then(micros)
                    && earliest.as_ref().is_none_or(|(e, _)| c < *e)
                {
                    earliest = Some((c, format!("{lane} {}", cut.unwrap_or(""))));
                }
            } else {
                run.violations.push(violation(
                    DAY1,
                    format!(
                        "{lane} {:?}: {state:?}, t_hi {t_hi:?}, cutoff {cut:?} (the lane's earliest is {cutoff})",
                        text(r, "kind")
                    ),
                ));
            }
        }
        if tested(role) {
            check_spec(&mut run, lane, spec, &protocols);
            // A second registration names the lane on whose claim it spends.
            let claim = lane.strip_suffix("-WX").unwrap_or("");
            if text(spec, "alpha_family").is_none_or(|family| !family.contains(role) || !family.contains(claim)) {
                let family = text(spec, "alpha_family");
                run.violations.push(violation(ALPHA, format!("{lane}: {family:?} is not the {role} lanes' family")));
            }
            match (text(spec, "alpha_i").and_then(fraction), int(spec, "alpha_ledger_index")) {
                (Some(a), Some(1)) if role == "primary" => alphas.push(a),
                (Some(SHARE), Some(1)) if role == "experimental" => shares += 1,
                (Some(SECOND), Some(2)) if role == "second_registration" => seconds += 1,
                got => run.violations.push(violation(ALPHA, format!("{lane}: alpha_i and ledger index {got:?}"))),
            }
            if let Some((w, k, short)) = check_receipt(&mut run, lane, spec, series, read) {
                receipts_ok += 1;
                let worst = bands.entry(k).or_default();
                *worst = w.max(*worst);
                shortfalls += usize::from(short);
            }
        } else if text(spec, "claim") != Some("NoSkillClaim")
            || spec.get("alpha_i").is_some()
            || spec.get("size_receipt").is_some()
        {
            run.violations.push(violation(
                SPEC,
                format!("{lane}: an activity covariate lane must claim nothing and spend no alpha"),
            ));
        }
    }
    let primaries = LANES.iter().filter(|(_, r)| *r == "primary").count();
    let tests = LANES.iter().filter(|(_, r)| tested(r)).count();
    let sum = alphas.iter().fold((0u128, 1u128), |(n, d), (a, b)| {
        let (n, d) = (n * b + a * d, d * b);
        let g = gcd(n, d);
        (n / g, d / g)
    });
    if alphas.len() != primaries || sum != FWER {
        run.violations.push(violation(
            ALPHA,
            format!(
                "{} primary alpha_i summing to {}/{}, not {}/{} (FWER 0.025)",
                alphas.len(),
                sum.0,
                sum.1,
                FWER.0,
                FWER.1
            ),
        ));
    }
    let reran = count(&receipt, "receipts_rerun");
    if reran != Some(tests as u64) {
        run.violations.push(violation(SIZE, format!("{reran:?} size receipts re-run from their seeds, not {tests}")));
    }
    run.step("day1", format!("{rows_ok}/{rows_all} rows witnessed in time; {receipts_ok}/{tests} receipts"));

    let alpha_terms: Vec<String> = alphas.iter().map(|(a, b)| format!("{a}/{b}")).collect();
    run.arith.push((
        "registered".to_owned(),
        format!(
            "{lanes_ok} of {} lanes registered with baselines and witnesses (RL-CON-01/02/03 primary, RL-CON-08 activity covariate, RL-CON-BID-01 experimental, RL-CON-01-WX/02-WX second registrations): {} counted (recorded_at < t_hi + 1 s <= information_cutoff, every token re-verified under {python} -I -S); 0 late; {series_all} series, each one forecaster beside one NULL-0 baseline; {regs_all} registrations; pass rule: all counted, 0 late, every series with its baseline",
            LANES.len(),
            per_lane.join(", ")
        ),
    ));
    run.arith.push((
        "alpha".to_owned(),
        format!(
            "sum of alpha_i over the primary lanes = {} = {}/{} = FWER 0.025 (Bonferroni, ADR-FCST-05), each at ledger index 1; pass rule: exactly {}/{}; {shares} experimental lane spends {}/{}, its third of the IW-11 family's own 0.025; {seconds} second registrations spend {}/{} each at ledger index 2 of their lane's claim",
            alpha_terms.join(" + "),
            sum.0,
            sum.1,
            FWER.0,
            FWER.1,
            SHARE.0,
            SHARE.1,
            SECOND.0,
            SECOND.1
        ),
    ));
    run.arith.push((
        "testspec".to_owned(),
        format!(
            "{} of {tests} Day-1 TestSpecs fix a one-sided DM-HAC test on calendar months, FixedSingleLook at month {ANALYSIS_MONTH}, delta_min > 0, the futility rule (none), and nuisance re-estimation at months {} and {} with its procedure; RL-CON-08: NoSkillClaim, no alpha spent",
            alphas.len() + shares + seconds,
            REESTIMATION[0],
            REESTIMATION[1]
        ),
    ));
    let bands: Vec<String> = bands.iter().rev().map(|(k, worst)| format!("{worst} against K = {k}")).collect();
    run.arith.push((
        "size".to_owned(),
        format!(
            "{receipts_ok} of {tests} size receipts hash to their records (SHA-256 recomputed here) and agree with them; fresh null rejections at most {} (exact-binomial bands, recomputed here); {} re-run from their seeds; power shortfall labelled on {shortfalls} of {tests}",
            bands.join(", "),
            reran.unwrap_or(0)
        ),
    ));
    run.arith.push((
        "witness".to_owned(),
        format!(
            "{rows_ok} of {rows_all} Day-1 rows ({records} records, {amendments} amendments) witnessed with t_hi + 1 s <= their lane's earliest information cutoff (earliest: {}), so each test was fixed before any of its resolutions could exist",
            earliest.map_or_else(String::new, |(_, s)| s)
        ),
    ));
    run.arith.push((
        "not built".to_owned(),
        "GATE-FCST-03 and every skill claim (skill counts 0). `fconc forecast import-preledger` keeps the tapes in a ledger cell and GATE-ANCHOR-01 checks their tokens with it, but here the scripts under tools/week1 count".to_owned(),
    ));
    run
}

#[cfg(test)]
mod tests {
    use super::{fraction, micros};

    #[test]
    fn stamps_and_fractions() {
        assert_eq!(micros("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(micros("1970-01-01T00:00:01.5Z"), Some(1_500_000));
        assert_eq!(micros("2000-03-01T00:00:00.000000Z"), Some(951_868_800_000_000));
        assert_eq!(micros("2026-12-13T13:30:00.000000Z"), Some(1_797_168_600_000_000));
        assert_eq!(micros("2026-12-13T13:30:00"), None);
        assert_eq!(micros("2026-13-01T00:00:00Z"), None);
        assert_eq!(fraction("3/120"), Some((1, 40)));
        assert_eq!(fraction("0/5"), None);
        assert_eq!(fraction("1/0"), None);
    }
}
