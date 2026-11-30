//! The lift registry (`registries/lifts.toml`; plan P-7, INV-SUB-7) and GATE-LIFT-01 (`check-lifts`).
//!
//! The design follows franken_mining's `crates/xtask/src/lifts.rs`, but none of its code is lifted: that file reads
//! franken_mining's own registry crate and a frankensim-only row schema. P-7's row adds `source_repo` and
//! `licence_sha256`.
//!
//! The upstream bytes come from one of two places. `--upstream DIR` uses `git show` in an upstream checkout. The
//! default is a lift proof: the raw git objects from the commit down to the file, committed under
//! `registries/lift-proofs/<source_repo>/<id>`. Each object is re-hashed to its id ([`blob_from_proof`]), so the
//! bytes are bound to the row's commit id without a checkout.

use crate::sha1::git_object_id;
use crate::sha256::sha256;
use crate::toml::{self, Value, get};
use crate::{CheckRun, violation};

/// FCONC-REF-516: the lifted file and its record disagree (an upstream or licence SHA-256 that differs from the
/// row, a header that does not match it, or a provenance header with no row).
const LIFT_DRIFT: (&str, &str, i32) = ("FCONC-REF-516", "LiftDrift", 8);
/// FCONC-REF-517: a lift row with a field of the wrong form, or a guard test that does not exist.
const ROW_INCOMPLETE: (&str, &str, i32) = ("FCONC-REF-517", "DependencyRowIncomplete", 8);

/// One `[[lift]]` row (P-7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lift {
    /// The sibling repository the file comes from (its origin; one hop).
    pub source_repo: String,
    /// The file's path in that repository.
    pub path: String,
    /// The upstream commit lifted from (40 lower-case hex digits).
    pub commit: String,
    /// SHA-256 of the upstream file at `commit`.
    pub sha256_at_lift: String,
    /// The upstream licence.
    pub licence: String,
    /// SHA-256 of the upstream `LICENSE` at `commit`.
    pub licence_sha256: String,
    /// The lifted file, relative to the workspace root.
    pub target: String,
    /// What was changed on the way in.
    pub changes: String,
    /// Test files that pin the lifted code's behaviour, relative to the workspace root.
    pub guard_tests: Vec<String>,
}

/// Parses `registries/lifts.toml`.
///
/// # Errors
/// A line outside the TOML subset, an unknown table, a missing field, or two rows with one target.
pub fn parse_lifts(text: &str) -> Result<Vec<Lift>, String> {
    let doc = toml::parse(text)?;
    let mut rows: Vec<Lift> = Vec::new();
    for (table, keys) in &doc.tables {
        if table != "lift" {
            return Err(format!("lifts: unknown table [[{table}]]"));
        }
        let s = |k: &str| match get(keys, k) {
            Some(Value::Str(x)) => Ok(x.clone()),
            _ => Err(format!("lifts: a [[lift]] row without string `{k}`")),
        };
        let guard_tests = match get(keys, "guard_tests") {
            Some(Value::Arr(v)) => v.clone(),
            _ => return Err("lifts: a [[lift]] row without array `guard_tests`".to_owned()),
        };
        let row = Lift {
            source_repo: s("source_repo")?,
            path: s("path")?,
            commit: s("commit")?,
            sha256_at_lift: s("sha256_at_lift")?,
            licence: s("licence")?,
            licence_sha256: s("licence_sha256")?,
            target: s("target")?,
            changes: s("changes")?,
            guard_tests,
        };
        if rows.iter().any(|r| r.target == row.target) {
            return Err(format!("lifts: {} has two rows", row.target));
        }
        rows.push(row);
    }
    Ok(rows)
}

/// The first line a lifted file must carry.
#[must_use]
pub fn header(l: &Lift) -> String {
    format!("//! Provenance: {} {} @ {}; licence {};", l.source_repo, l.path, l.commit, l.licence)
}

/// Lower-case hex of a digest.
#[must_use]
pub fn hex(d: &[u8; 32]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}

fn is_hex(s: &str, len: usize) -> bool {
    s.len() == len && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Reads one upstream blob: `(repository, commit, path)` to its bytes.
pub type Upstream<'a> = &'a dyn Fn(&str, &str, &str) -> Result<Vec<u8>, String>;

/// GATE-LIFT-01: every lifted file has its provenance header and a well-formed row, its guard tests exist, and the
/// SHA-256 of the upstream file and licence at the row's commit equal the row's. `sources` are the workspace's
/// source files as `(path relative to the root, text)`; `read` reads a file by that relative path.
///
/// # Errors
/// An upstream blob that cannot be read (exit 5 in the binary): the check never passes without the comparison.
pub fn check_lifts(
    lifts: &[Lift],
    sources: &[(String, String)],
    read: &dyn Fn(&str) -> Option<String>,
    upstream: Upstream<'_>,
) -> Result<CheckRun, String> {
    let mut run = CheckRun::default();
    let (mut headers, mut guards, mut shas, mut licences) = (0usize, 0usize, 0usize, 0usize);
    for l in lifts {
        let t = &l.target;
        let mut fields_ok = true;
        for (k, v, n) in [
            ("commit", &l.commit, 40),
            ("sha256_at_lift", &l.sha256_at_lift, 64),
            ("licence_sha256", &l.licence_sha256, 64),
        ] {
            if !is_hex(v, n) {
                fields_ok = false;
                run.violations.push(violation(ROW_INCOMPLETE, format!("{t}: `{k}` is not {n} lower-case hex digits")));
            }
        }
        if l.guard_tests.is_empty() {
            run.violations.push(violation(ROW_INCOMPLETE, format!("{t}: the row names no guard test")));
        }
        let mut all_guards = !l.guard_tests.is_empty();
        for g in &l.guard_tests {
            if !read(g).is_some_and(|x| x.contains("#[test]")) {
                all_guards = false;
                run.violations
                    .push(violation(ROW_INCOMPLETE, format!("{t}: guard test {g} is missing or has no #[test]")));
            }
        }
        guards += usize::from(all_guards);
        match read(t) {
            None => run.violations.push(violation(LIFT_DRIFT, format!("{t}: the lifted file is missing"))),
            Some(text) if text.lines().next() != Some(header(l).as_str()) => run.violations.push(violation(
                LIFT_DRIFT,
                format!("{t}: the first line is not the provenance header `{}`", header(l)),
            )),
            Some(_) => headers += 1,
        }
        if !fields_ok {
            continue;
        }
        let got = hex(&sha256(&upstream(&l.source_repo, &l.commit, &l.path)?));
        if got == l.sha256_at_lift {
            shas += 1;
        } else {
            run.violations.push(violation(
                LIFT_DRIFT,
                format!(
                    "{t}: {} {} @ {} has SHA-256 {got}; the row records {}",
                    l.source_repo, l.path, l.commit, l.sha256_at_lift
                ),
            ));
        }
        let lic = hex(&sha256(&upstream(&l.source_repo, &l.commit, "LICENSE")?));
        if lic == l.licence_sha256 {
            licences += 1;
        } else {
            run.violations.push(violation(
                LIFT_DRIFT,
                format!(
                    "{t}: {} LICENSE @ {} has SHA-256 {lic}; the row records {}",
                    l.source_repo, l.commit, l.licence_sha256
                ),
            ));
        }
    }
    let mut unrecorded = 0usize;
    for (p, text) in sources {
        if text.starts_with("//! Provenance:") && !lifts.iter().any(|l| &l.target == p) {
            unrecorded += 1;
            run.violations.push(violation(LIFT_DRIFT, format!("{p}: has a provenance header but no lifts.toml row")));
        }
    }
    let n = lifts.len();
    for l in lifts {
        run.step(
            "lift",
            format!("{} <- {} {} @ {}", l.target, l.source_repo, l.path, &l.commit[..l.commit.len().min(12)]),
        );
    }
    run.arith.push((
        "headers".to_owned(),
        format!("{headers} of {n} lifted files carry their row's header; pass rule: all"),
    ));
    run.arith.push(("guards".to_owned(), format!("{guards} of {n} rows name guard tests that exist; pass rule: all")));
    run.arith.push((
        "upstream".to_owned(),
        format!("{shas} of {n} upstream SHA-256 equal the row at its commit; pass rule: all"),
    ));
    run.arith.push(("licence".to_owned(), format!("{licences} of {n} licence SHA-256 equal the row; pass rule: all")));
    run.arith.push((
        "unrecorded".to_owned(),
        format!("{unrecorded} of {} source files carry a provenance header without a row; pass rule: 0", sources.len()),
    ));
    Ok(run)
}

/// Directory of the lift proofs, relative to the workspace root.
pub const PROOFS: &str = "registries/lift-proofs";

fn tree_entry(tree: &[u8], name: &str) -> Result<Option<(String, String)>, String> {
    let mut rest = tree;
    while !rest.is_empty() {
        let sp = rest.iter().position(|&b| b == b' ').ok_or("a tree entry without a mode")?;
        let nul = rest.iter().position(|&b| b == 0).ok_or("a tree entry without a name")?;
        if nul < sp || rest.len() < nul + 21 {
            return Err("a truncated tree entry".to_owned());
        }
        let (mode, entry) = (&rest[..sp], &rest[sp + 1..nul]);
        let id: String = rest[nul + 1..nul + 21].iter().map(|b| format!("{b:02x}")).collect();
        if entry == name.as_bytes() {
            return Ok(Some((String::from_utf8_lossy(mode).into_owned(), id)));
        }
        rest = &rest[nul + 21..];
    }
    Ok(None)
}

/// Reads `path` at `commit` from a lift proof. `object` returns the stored body of the object with an id. The
/// commit, each tree on the path and the blob must each hash to the id that reached it.
///
/// # Errors
/// A missing object, an object that does not hash to its id, a commit without a tree, or a path that is not a
/// file in that tree.
pub fn blob_from_proof(object: &dyn Fn(&str) -> Option<Vec<u8>>, commit: &str, path: &str) -> Result<Vec<u8>, String> {
    let load = |kind: &str, id: &str| -> Result<Vec<u8>, String> {
        let body = object(id).ok_or(format!("the proof has no object {id}"))?;
        let got = git_object_id(kind, &body);
        if got != id {
            return Err(format!("proof object {id} hashes to {got} as a {kind}"));
        }
        Ok(body)
    };
    let c = load("commit", commit)?;
    let mut id = std::str::from_utf8(&c)
        .ok()
        .and_then(|t| t.lines().next())
        .and_then(|l| l.strip_prefix("tree "))
        .filter(|t| is_hex(t, 40))
        .ok_or(format!("commit {commit} does not open with its tree"))?
        .to_owned();
    let parts: Vec<&str> = path.split('/').collect();
    for (k, part) in parts.iter().enumerate() {
        let tree = load("tree", &id)?;
        let (mode, next) = tree_entry(&tree, part)
            .map_err(|e| format!("tree {id}: {e}"))?
            .ok_or(format!("{path} @ {commit}: no entry {part:?}"))?;
        let file = k + 1 == parts.len();
        if file != (mode == "100644" || mode == "100755") || (!file && mode != "40000") {
            return Err(format!("{path} @ {commit}: {part:?} has mode {mode}"));
        }
        id = next;
    }
    load("blob", &id)
}
