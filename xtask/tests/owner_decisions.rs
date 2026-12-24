//! BD-001's recorded owner decisions (`registries/owner_decisions.toml`): every Week-1 owner question of plan §41.1
//! has a dated row holding the owner's answer or its fail-closed default. So have the two margins of §27.23 that the
//! plan wants on record before anyone runs a pilot.

use std::path::PathBuf;

use xtask::toml::{self, Value, get};

/// The owner questions §41.1 asks in Week 1.
const WEEK1: [&str; 4] = ["OPEN-FCST-1", "OPEN-FENCE-01", "LOSS-ORDERING", "WEDGE"];

/// The margins §27.23 wants registered at M0, before GATE-GYM-POWER-01.
const MARGINS: [&str; 2] = ["OPEN-GYM-12", "OPEN-GYM-13"];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

/// The ids with a well-formed row, or the first problem found.
fn ruled_ids(text: &str) -> Result<Vec<String>, String> {
    let doc = toml::parse(text)?;
    let mut ids = Vec::new();
    for (table, keys) in &doc.tables {
        if table != "decision" {
            return Err(format!("unknown table [[{table}]]"));
        }
        let s = |k: &str| match get(keys, k) {
            Some(Value::Str(x)) if !x.trim().is_empty() => Ok(x.clone()),
            _ => Err(format!("a [[decision]] row without string `{k}`")),
        };
        let id = s("id")?;
        for k in ["section", "question", "blocks"] {
            s(k)?;
        }
        let (default, answer, ruled, date) = (s("default")?, s("answer")?, s("ruled")?, s("date")?);
        let d = date.as_bytes();
        let iso = d.len() == 10
            && d[4] == b'-'
            && d[7] == b'-'
            && d.iter().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit());
        if !iso {
            return Err(format!("{id}: date {date:?} is not YYYY-MM-DD"));
        }
        match ruled.as_str() {
            "owner" => {}
            "default" if answer == default => {}
            "default" => return Err(format!("{id}: ruled by default, but the answer is not the default")),
            other => return Err(format!("{id}: ruled {other:?}, not \"owner\" or \"default\"")),
        }
        ids.push(id);
    }
    Ok(ids)
}

#[test]
fn every_owner_question_that_is_due_has_a_dated_ruling() {
    let text = std::fs::read_to_string(root().join("registries/owner_decisions.toml")).unwrap();
    let ids = ruled_ids(&text).unwrap();
    for q in WEEK1.into_iter().chain(MARGINS) {
        assert!(ids.iter().any(|id| id == q), "{q} has no row in registries/owner_decisions.toml");
    }

    // Planted: a row without its date, a malformed date, a "default" row whose answer differs, an unknown ruler,
    // and a question with no row.
    let undated = text.replacen("date = \"2026-12-01\"\n", "", 1);
    assert_eq!(ruled_ids(&undated), Err("a [[decision]] row without string `date`".to_owned()));
    let malformed = text.replacen("date = \"2026-12-01\"", "date = \"12/01/2026\"", 1);
    assert_eq!(ruled_ids(&malformed), Err("OPEN-FCST-1: date \"12/01/2026\" is not YYYY-MM-DD".to_owned()));
    let by_default = text.replacen("ruled = \"owner\"", "ruled = \"default\"", 1);
    assert_eq!(
        ruled_ids(&by_default),
        Err("OPEN-FCST-1: ruled by default, but the answer is not the default".to_owned())
    );
    let agent = text.replacen("ruled = \"owner\"", "ruled = \"agent\"", 1);
    assert_eq!(ruled_ids(&agent), Err("OPEN-FCST-1: ruled \"agent\", not \"owner\" or \"default\"".to_owned()));
    let dropped = ruled_ids(&text.replacen("id = \"WEDGE\"", "id = \"WEDGE-RENAMED\"", 1)).unwrap();
    assert!(!dropped.iter().any(|id| id == "WEDGE"));
}
