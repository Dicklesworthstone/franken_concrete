//! GATE-ANCHOR-01 (plan P2 §10.7; ADR-FCST-01; PX-FCST-01): `check-anchor`.
//!
//! "Every counted registration carries a non-git witness with `t_hi` before its cutoff; 30 planted backdated
//! registrations (PX-FCST-01) are uncounted 30/30."
//!
//! [`SCRIPT`] runs under `python3 -I -S`. It replays every registration tape under `archive/forecasts` through its
//! lane's reader and checks every RFC 3161 token again against the pinned root (`tools/week1/witness.py`). It counts a
//! registration when `recorded_at < t_hi + 1 s <= information_cutoff`. It then plants five backdates into copies of
//! each registration tape (the plan's 30 were for six): no witness, a late token, a late token whose witness
//! line claims earlier times, an on-time token borrowed from another registration, and a forged later release and
//! cutoff. It also runs two controls per tape, which must count. The script prints one JSON receipt.
//!
//! The gate does not take the receipt's totals on trust. It sums each lane's registrations and
//! `witnessed_before_cutoff` from the committed inventory ([`INVENTORY`]), and these must equal the receipt's fresh
//! counts lane by lane. It lists the registration tapes itself ([`registration_tapes`]) and requires each tape ×
//! vector exactly once, with the verdict that vector's defense gives ([`VECTORS`]), so a tape the script skips (a
//! second RL-CON-07 tape, say) fails the gate. A plant that counts is a failure, and so is a control that does not
//! count: that would make every plant's result vacuous.
//!
//! Not checked here: the token cryptography itself (the script's witness.py does that; there is no Rust verifier);
//! revocation and the ESS signing-certificate attribute; a second TSA; and ADR-FCST-01's MIS bound, the last mirror
//! poll that found the first print absent. RL-CON-01/02 use the lane table's M+45d cutoff, and RL-CON-08 its Q+15d.
//! Counting never means skill: every lane counts 0 toward skill until a bound test resolves.

use super::{CheckRun, violation};
use fconc_core::gaterec::json::Json;
use std::collections::BTreeMap;

const FAILED: (&str, &str, i32) = ("GATE-ANCHOR-01", "ScriptFailed", 8);
const COUNTED: (&str, &str, i32) = ("GATE-ANCHOR-01", "BackdateCounted", 8);
const DEFENSE: (&str, &str, i32) = ("GATE-ANCHOR-01", "UnexpectedDefense", 8);
const CONTROL: (&str, &str, i32) = ("GATE-ANCHOR-01", "ControlNotCounted", 8);
const INVENTORY_DIFFERS: (&str, &str, i32) = ("GATE-ANCHOR-01", "InventoryDisagrees", 8);
const SHAPE: (&str, &str, i32) = ("GATE-ANCHOR-01", "ReceiptDisagrees", 8);

/// The script, relative to the checkout.
pub const SCRIPT: &str = "tools/week1/anchor_gate.py";
/// The committed lane inventory the fresh counts must match.
pub const INVENTORY: &str = "archive/forecasts/lanes.json";
/// Each backdating vector and the verdict its defense gives: `Unwitnessed` keeps the row and does not count it,
/// `Refused` rejects the tape or its witness file.
pub const VECTORS: [(&str, &str); 5] = [
    ("no-witness", "Unwitnessed"),
    ("late-token", "Unwitnessed"),
    ("edited-times", "Refused"),
    ("borrowed-token", "Refused"),
    ("forged-cutoff", "Refused"),
];
/// Controls per tape; each must count.
pub const CONTROLS: [&str; 2] = ["own-token", "fixture-on-time"];
/// The plan's number of planted backdates: a floor, since every registration tape gets all five vectors.
pub const PLANTED: usize = 30;

/// Runs [`SCRIPT`]; its stdout on exit 0.
pub fn run_script(root: &std::path::Path) -> Result<String, String> {
    run_python(root, SCRIPT)
}

/// Runs `script` (relative to the checkout) under `python3 -I -S` from the checkout; its stdout on exit 0, else the
/// exit code and the last line of stderr.
pub fn run_python(root: &std::path::Path, script: &str) -> Result<String, String> {
    let path = root.join(script);
    if !path.is_file() {
        return Err(format!("{script} is missing"));
    }
    let out = std::process::Command::new("python3")
        .args(["-I", "-S"])
        .arg(&path)
        .current_dir(root)
        .output()
        .map_err(|e| format!("python3 could not start: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        Err(format!("exited {:?}: {}", out.status.code(), err.lines().last().unwrap_or("")))
    }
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

fn items<'a>(j: &'a Json, k: &str) -> &'a [Json] {
    match j.get(k) {
        Some(Json::Arr(v)) => v,
        _ => &[],
    }
}

/// Per lane with at least one target: (registrations, witnessed before cutoff), summed over versions and targets.
pub fn inventory_counts(inventory: &Json) -> Result<BTreeMap<String, (u64, u64)>, String> {
    let mut out = BTreeMap::new();
    for lane in items(inventory, "lanes") {
        let name = text(lane, "lane").ok_or("a lane without a name")?;
        let mut sums: Option<(u64, u64)> = None;
        for target in items(lane, "versions").iter().flat_map(|v| items(v, "targets")) {
            let r = count(target, "registrations").ok_or_else(|| format!("{name}: a target without registrations"))?;
            let w = count(target, "witnessed_before_cutoff")
                .ok_or_else(|| format!("{name}: a target without witnessed_before_cutoff"))?;
            let s = sums.get_or_insert((0, 0));
            *s = (s.0 + r, s.1 + w);
        }
        if let Some(s) = sums {
            out.insert(name.to_owned(), s);
        }
    }
    Ok(out)
}

/// The registration tapes under `dir`, by file name, sorted: `*.jsonl` files that are not witness files and whose
/// rows are not sealed test specifications (a schema that begins `FCST-DAY1-`). Listed independently of the script,
/// so a tape the script skipped is missing from its plants.
pub fn registration_tapes(dir: &std::path::Path) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()).map(str::to_owned) else { continue };
        if !name.ends_with(".jsonl") || name.ends_with(".witness.jsonl") {
            continue;
        }
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{name}: {e}"))?;
        let Some(first) = text.lines().next() else { continue };
        let row = Json::parse(&super::fsize_gate::quote_floats(first)).map_err(|e| format!("{name}: {e}"))?;
        let schema = row.get("registration").and_then(|r| r.get("schema"));
        if !matches!(schema, Some(Json::Str(s)) if s.starts_with("FCST-DAY1-")) {
            out.push(name);
        }
    }
    out.sort();
    Ok(out)
}

/// Checks one receipt against the committed inventory and the registration tapes [`registration_tapes`] lists.
/// `python` names the interpreter in the record.
#[must_use]
pub fn check_anchor(inventory: &[u8], tapes: &[String], python: &str, outcome: &Result<String, String>) -> CheckRun {
    let mut run = CheckRun::default();
    let stdout = match outcome {
        Ok(s) => s,
        Err(e) => {
            run.violations.push(violation(FAILED, e.clone()));
            return run;
        }
    };
    let receipt = match Json::parse(stdout.trim()) {
        Ok(j) if text(&j, "schema") == Some("anchor-gate/1") && text(&j, "gate") == Some("GATE-ANCHOR-01") => j,
        Ok(_) => {
            run.violations.push(violation(FAILED, "the receipt is not an anchor-gate/1 GATE-ANCHOR-01 receipt".into()));
            return run;
        }
        Err(e) => {
            run.violations.push(violation(FAILED, format!("the receipt is not JSON: {e}")));
            return run;
        }
    };
    let inventory = match String::from_utf8(inventory.to_vec())
        .map_err(|e| e.to_string())
        .and_then(|s| Json::parse(&s).map_err(|e| e.to_string()))
        .and_then(|j| inventory_counts(&j))
    {
        Ok(c) => c,
        Err(e) => {
            run.violations.push(violation(INVENTORY_DIFFERS, format!("{INVENTORY}: {e}")));
            return run;
        }
    };

    // Counted: the fresh replay against the committed inventory, lane by lane.
    let mut fresh = BTreeMap::new();
    if let Some(Json::Obj(lanes)) = receipt.get("lanes") {
        for (lane, c) in lanes {
            match (count(c, "registrations"), count(c, "counted")) {
                (Some(r), Some(k)) if k <= r => {
                    fresh.insert(lane.clone(), (r, k));
                }
                got => run.violations.push(violation(SHAPE, format!("{lane}: counts {got:?}"))),
            }
        }
    }
    if fresh != inventory {
        run.violations.push(violation(
            INVENTORY_DIFFERS,
            format!("fresh (registrations, counted) {fresh:?}; {INVENTORY} says {inventory:?}"),
        ));
    }
    let (regs, counted): (u64, u64) = fresh.values().fold((0, 0), |a, c| (a.0 + c.0, a.1 + c.1));
    if fresh.is_empty() || counted == 0 {
        run.violations.push(violation(SHAPE, "no counted registration: the rule was never exercised".into()));
    }
    let per_lane: Vec<String> = fresh.iter().map(|(l, (r, k))| format!("{l} {k}/{r}")).collect();
    run.step("counted", per_lane.join(", "));

    // Planted: each registration tape x vector exactly once, on a counted lane, with its defense's verdict.
    let plants = items(&receipt, "plants");
    let mut seen = BTreeMap::new();
    let (mut unwitnessed, mut refused) = (0, 0);
    for p in plants {
        let (lane, tape, vector, verdict) = (text(p, "lane"), text(p, "tape"), text(p, "vector"), text(p, "verdict"));
        let key = (tape.unwrap_or("?").to_owned(), vector.unwrap_or("?").to_owned());
        *seen.entry(key.clone()).or_insert(0) += 1;
        let label = format!("{} {} {}", lane.unwrap_or("?"), key.0, key.1);
        if !lane.is_some_and(|l| fresh.contains_key(l)) {
            run.violations.push(violation(SHAPE, format!("{label}: a plant on a lane with no counted tape")));
        }
        let want = VECTORS.iter().find(|(v, _)| Some(*v) == vector).map(|(_, w)| *w);
        match verdict {
            Some("Witnessed") => {
                run.violations.push(violation(COUNTED, format!("{label}: the planted backdate counts")))
            }
            Some(v) if Some(v) == want => {
                unwitnessed += usize::from(v == "Unwitnessed");
                refused += usize::from(v == "Refused");
            }
            v => run.violations.push(violation(
                DEFENSE,
                format!(
                    "{label}: {v:?}, but this vector's defense gives {want:?} ({})",
                    text(p, "reason").unwrap_or("")
                ),
            )),
        }
    }
    let expected: Vec<(String, String)> =
        tapes.iter().flat_map(|t| VECTORS.iter().map(move |(v, _)| (t.clone(), (*v).to_owned()))).collect();
    let missing: Vec<String> =
        expected.iter().filter(|k| !seen.contains_key(*k)).map(|(t, v)| format!("{t} {v}")).collect();
    let extra: Vec<String> = seen
        .iter()
        .filter(|(k, n)| **n != 1 || !expected.contains(k))
        .map(|((t, v), n)| format!("{t} {v} x{n}"))
        .collect();
    if plants.len() != expected.len() || !missing.is_empty() || !extra.is_empty() {
        run.violations.push(violation(
            SHAPE,
            format!(
                "{} plants, not {} ({} tapes x vectors once each); missing {missing:?}; extra {extra:?}",
                plants.len(),
                expected.len(),
                tapes.len()
            ),
        ));
    }
    if expected.len() < PLANTED {
        run.violations.push(violation(
            SHAPE,
            format!(
                "{} registration tapes give {} plants, fewer than the plan's {PLANTED}",
                tapes.len(),
                expected.len()
            ),
        ));
    }
    if count(&receipt, "planted") != Some(plants.len() as u64) {
        run.violations
            .push(violation(SHAPE, format!("planted {:?} for {} plants", text(&receipt, "planted"), plants.len())));
    }
    let uncounted = plants.iter().filter(|p| text(p, "verdict") != Some("Witnessed")).count();
    if count(&receipt, "uncounted") != Some(uncounted as u64) {
        run.violations
            .push(violation(SHAPE, format!("uncounted {:?}; the plants say {uncounted}", text(&receipt, "uncounted"))));
    }
    run.step(
        "planted",
        format!("{uncounted}/{} uncounted ({unwitnessed} Unwitnessed, {refused} Refused)", plants.len()),
    );

    // Controls: the harness must see a count on every tape, or every plant result above is vacuous.
    let controls = items(&receipt, "controls");
    let mut ok = 0;
    for t in tapes {
        for c in CONTROLS {
            let hits: Vec<&Json> = controls
                .iter()
                .filter(|x| text(x, "tape") == Some(t.as_str()) && text(x, "vector") == Some(c))
                .collect();
            if hits.len() == 1 && text(hits[0], "verdict") == Some("Witnessed") {
                ok += 1;
            } else {
                let got: Vec<Option<&str>> = hits.iter().map(|x| text(x, "verdict")).collect();
                run.violations.push(violation(CONTROL, format!("{t} {c}: {got:?}, not one Witnessed")));
            }
        }
    }
    let want_controls = tapes.len() * CONTROLS.len();
    if controls.len() != want_controls {
        run.violations.push(violation(SHAPE, format!("{} controls, not {want_controls}", controls.len())));
    }
    run.step("controls", format!("{ok}/{want_controls} counted"));

    run.arith.push((
        "counted".to_owned(),
        format!(
            "{counted} of {regs} registrations over {} lanes witnessed before their cutoffs (recorded_at < t_hi + 1 s <= information_cutoff), every token re-verified under {python} -I -S; {INVENTORY} agrees lane by lane: {}; pass rule: equal",
            fresh.len(),
            per_lane.join(", ")
        ),
    ));
    run.arith.push((
        "planted".to_owned(),
        format!(
            "{uncounted} of {} planted backdates uncounted ({} registration tapes x {} vectors: {}); {unwitnessed} Unwitnessed, {refused} Refused; pass rule: all, each with its vector's verdict, and at least the plan's {PLANTED}",
            plants.len(),
            tapes.len(),
            VECTORS.len(),
            VECTORS.iter().map(|(v, w)| format!("{v} -> {w}")).collect::<Vec<_>>().join(", ")
        ),
    ));
    run.arith.push((
        "controls".to_owned(),
        format!("{ok} of {want_controls} controls counted (own token; on-time fixture token)"),
    ));
    run.arith.push((
        "not built".to_owned(),
        "a Rust verifier of the tokens (witness.py checks them); revocation and the ESS signing-certificate attribute; a second TSA; ADR-FCST-01's MIS bound (the last mirror poll that found the first print absent): RL-CON-01/02 use the M+45d cutoff and RL-CON-08 Q+15d; skill (every lane counts 0)".to_owned(),
    ));
    run
}
