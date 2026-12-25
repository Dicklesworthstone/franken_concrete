//! The refusal registry (`registries/refusals.toml`; ADR-GUARD-04), the generator of `fconc-core::refusal`
//! (`gen-refusals`), and GATE-REF-01's registry leg (`check-refusals`).

use crate::toml::{self, Value, get};
use crate::{CheckRun, violation};

/// One exit class (plan App. H.7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExitClass {
    /// The exit code.
    pub code: i64,
    /// What it means.
    pub meaning: String,
}

/// One owner block (App. I.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    /// First code in the block.
    pub first: i64,
    /// Last code in the block.
    pub last: i64,
    /// What the block covers.
    pub meaning: String,
}

/// One refusal row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The number of `FCONC-REF-nnn`.
    pub number: u16,
    /// Its CamelCase name, if the registry has one.
    pub name: Option<String>,
    /// What it means.
    pub meaning: String,
    /// Its owning section.
    pub section: String,
    /// Whether it is active (else retired: never emitted, reserved against reuse).
    pub active: bool,
    /// Its exit class.
    pub exit: Option<i64>,
    /// Its effect state.
    pub effect_state: Option<String>,
    /// Its `fconc` fix command template.
    pub fix_cmd: Option<String>,
    /// Its prose fix.
    pub fix_hint: Option<String>,
    /// The single crate that owns and originates it, once one does.
    pub krate: Option<String>,
    /// Downstream crates explicitly allowed to forward it through a normal path dependency on its owner.
    pub forwarded_by: Vec<String>,
}

/// The whole registry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Registry {
    /// The exit table.
    pub exits: Vec<ExitClass>,
    /// The effect-state table: `(name, wire name)`.
    pub states: Vec<(String, String)>,
    /// The owner blocks.
    pub blocks: Vec<Block>,
    /// The codes, in file order.
    pub entries: Vec<Entry>,
}

fn s(keys: &[(String, Value)], k: &str) -> Option<String> {
    match get(keys, k) {
        Some(Value::Str(x)) => Some(x.clone()),
        _ => None,
    }
}

fn i(keys: &[(String, Value)], k: &str) -> Option<i64> {
    match get(keys, k) {
        Some(Value::Int(x)) => Some(*x),
        _ => None,
    }
}

impl Registry {
    /// Parses `registries/refusals.toml`.
    ///
    /// # Errors
    /// A line outside the TOML subset, an unknown table, or a row without its required fields.
    pub fn parse(text: &str) -> Result<Self, String> {
        let doc = toml::parse(text)?;
        let mut reg = Self::default();
        for (table, keys) in &doc.tables {
            let need = |k: &str| s(keys, k).ok_or(format!("refusals: [[{table}]] row without string `{k}`"));
            let need_i = |k: &str| i(keys, k).ok_or(format!("refusals: [[{table}]] row without integer `{k}`"));
            match table.as_str() {
                "exit" => reg.exits.push(ExitClass { code: need_i("code")?, meaning: need("meaning")? }),
                "effect_state" => reg.states.push((need("name")?, need("wire")?)),
                "block" => {
                    reg.blocks.push(Block { first: need_i("first")?, last: need_i("last")?, meaning: need("meaning")? })
                }
                "refusal" => {
                    let code = need("code")?;
                    let number = code
                        .strip_prefix("FCONC-REF-")
                        .filter(|d| d.len() == 3 && d.bytes().all(|b| b.is_ascii_digit()))
                        .and_then(|d| d.parse::<u16>().ok())
                        .ok_or(format!("refusals: bad code {code:?}"))?;
                    let active = match need("status")?.as_str() {
                        "active" => true,
                        "retired" => false,
                        other => return Err(format!("refusals: {code}: unknown status {other:?}")),
                    };
                    let forwarded_by = match get(keys, "forwarded_by") {
                        None => Vec::new(),
                        Some(Value::Arr(names)) => names.clone(),
                        _ => return Err(format!("refusals: {code}: `forwarded_by` must be an array of strings")),
                    };
                    reg.entries.push(Entry {
                        number,
                        name: s(keys, "name"),
                        meaning: need("meaning")?,
                        section: need("section")?,
                        active,
                        exit: i(keys, "exit"),
                        effect_state: s(keys, "effect_state"),
                        fix_cmd: s(keys, "fix_cmd"),
                        fix_hint: s(keys, "fix_hint"),
                        krate: s(keys, "crate"),
                        forwarded_by,
                    });
                }
                other => return Err(format!("refusals: unknown table [[{other}]]")),
            }
        }
        Ok(reg)
    }

    /// The row for `number`.
    #[must_use]
    pub fn entry(&self, number: u16) -> Option<&Entry> {
        self.entries.iter().find(|e| e.number == number)
    }
}

/// The variant name of an active entry: its name, or `CodeNNN` while the registry has none.
fn variant(e: &Entry) -> String {
    e.name.clone().unwrap_or_else(|| format!("Code{:03}", e.number))
}

/// Text for a doc comment or string literal that cannot be mistaken for a code being emitted here: the
/// `FCONC-REF-` prefix is written without its hyphen-digit tail, so `check-contracts` sees codes only where a
/// crate names one.
fn doc(t: &str) -> String {
    t.replace("FCONC-REF-", "REF ")
}

fn lit(t: &str) -> String {
    let mut out = String::from("\"");
    for c in t.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            _ => out.push(c),
        }
    }
    out.push('"');
    out.replace("FCONC-REF-", "FCONC-REF\\u{2d}")
}

fn opt(o: Option<&String>) -> String {
    o.map_or_else(|| "None".to_owned(), |t| format!("Some({})", lit(t)))
}

/// One generated accessor: its doc line, its signature, and the expression each variant's arm returns.
type Column<'a> = (&'a str, &'a str, &'a dyn Fn(&Entry) -> String);

/// Path of the generated module, relative to the workspace root.
pub const GENERATED: &str = "crates/fconc-core/src/refusal.rs";

/// Generates `fconc-core::refusal` from the registry. The output is a pure function of the registry.
#[must_use]
pub fn generate(reg: &Registry) -> String {
    let active: Vec<&Entry> = reg.entries.iter().filter(|e| e.active).collect();
    let retired: Vec<u16> = reg.entries.iter().filter(|e| !e.active).map(|e| e.number).collect();
    let mut o = String::new();
    let mut w = |l: &str| {
        o.push_str(l);
        o.push('\n');
    };
    w("//! Refusal codes (ADR-GUARD-04; plan §11.6–§11.7, App. I), generated from `registries/refusals.toml`.");
    w("//!");
    w("//! @generated by `cargo run -p xtask -- gen-refusals`. Do not edit: change the registry and regenerate.");
    w("//! `cargo run -p xtask -- check-refusals` (GATE-REF-01, registry leg) fails when this file is stale.");
    w("");
    w(
        "/// The effect state of a refused command (§11.3; wire names §11.4). Exit 9 occurs exactly for `EffectUnknown`.",
    );
    w("#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]");
    w("pub enum EffectState {");
    for (name, wire) in &reg.states {
        w(&format!("    /// Wire name `{wire}`."));
        w(&format!("    {name},"));
    }
    w("}");
    w("");
    w("impl EffectState {");
    w("    /// Its wire name.");
    w("    #[must_use]");
    w("    pub const fn wire(self) -> &'static str {");
    w("        match self {");
    for (name, wire) in &reg.states {
        w(&format!("            Self::{name} => {},", lit(wire)));
    }
    w("        }");
    w("    }");
    w("}");
    w("");
    w("/// Every active refusal code. A variant named `CodeNNN` has no name in the registry yet.");
    w("#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]");
    w("pub enum RefusalCode {");
    for e in &active {
        w(&format!("    /// {:03} ({}): {}", e.number, e.section, doc(&e.meaning)));
        w(&format!("    {},", variant(e)));
    }
    w("}");
    w("");
    w("impl RefusalCode {");
    w("    /// Every active code, in number order.");
    w(&format!("    pub const ALL: [Self; {}] = [", active.len()));
    for e in &active {
        w(&format!("        Self::{},", variant(e)));
    }
    w("    ];");
    let arms = |w: &mut dyn FnMut(&str), f: &dyn Fn(&Entry) -> String| {
        w("        match self {");
        for e in &active {
            w(&format!("            Self::{} => {},", variant(e), f(e)));
        }
        w("        }");
    };
    let fns: [Column<'_>; 8] = [
        ("The number of `FCONC-REF-nnn`.", "number(self) -> u16", &|e: &Entry| e.number.to_string()),
        ("The registered name; empty while the registry has none.", "name(self) -> &'static str", &|e: &Entry| {
            lit(e.name.as_deref().unwrap_or(""))
        }),
        ("When the code is refused, in the registry's words.", "meaning(self) -> &'static str", &|e: &Entry| {
            lit(&e.meaning)
        }),
        ("The exit class (App. H.7).", "exit(self) -> u8", &|e: &Entry| e.exit.unwrap_or(0).to_string()),
        ("The effect state.", "effect_state(self) -> EffectState", &|e: &Entry| {
            format!("EffectState::{}", e.effect_state.as_deref().unwrap_or("NoEffect"))
        }),
        (
            "The `fconc` fix command template, where the registry has one.",
            "fix_cmd(self) -> Option<&'static str>",
            &|e: &Entry| opt(e.fix_cmd.as_ref()),
        ),
        ("The prose fix, where the registry has one.", "fix_hint(self) -> Option<&'static str>", &|e: &Entry| {
            opt(e.fix_hint.as_ref())
        }),
        ("The owning section of the plan.", "section(self) -> &'static str", &|e: &Entry| lit(&e.section)),
    ];
    for (d, sig, f) in fns {
        w("");
        w(&format!("    /// {d}"));
        w("    #[must_use]");
        w(&format!("    pub const fn {sig} {{"));
        arms(&mut w, f);
        w("    }");
    }
    w("");
    w("    /// The active code with this number, if any.");
    w("    #[must_use]");
    w("    pub const fn from_number(n: u16) -> Option<Self> {");
    w("        match n {");
    for e in &active {
        w(&format!("            {} => Some(Self::{}),", e.number, variant(e)));
    }
    w("            _ => None,");
    w("        }");
    w("    }");
    w("}");
    w("");
    w("impl core::fmt::Display for RefusalCode {");
    w("    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {");
    w("        write!(f, \"FCONC-REF-{:03}\", self.number())");
    w("    }");
    w("}");
    w("");
    w("/// Retired or withdrawn codes: never emitted, reserved against reuse.");
    w(&format!(
        "pub const RETIRED: [u16; {}] = [{}];",
        retired.len(),
        retired.iter().map(u16::to_string).collect::<Vec<_>>().join(", ")
    ));
    o
}

/// Whether a meaning says when a code is refused. An exit number says nothing about that, and the row has its own.
fn tells(meaning: &str) -> bool {
    let names_exit = meaning.split("exit ").skip(1).any(|rest| rest.starts_with(|c: char| c.is_ascii_digit()));
    !meaning.trim().is_empty() && !names_exit
}

/// The registry leg's failures are gate failures, not registered refusals: exit 8, verification failure.
const DISAGREES: (&str, &str, i32) = ("GATE-REF-01", "RegistryDisagreement", 8);

/// GATE-REF-01, registry leg: the registry, its exit and effect-state tables and the generated enum agree, and
/// every active code has one exit, one effect state, an owner block, a name, a meaning and a fix. `on_disk` is the
/// generated module as committed, or `None` when it is missing.
#[must_use]
pub fn check_refusals(reg: &Registry, on_disk: Option<&str>) -> CheckRun {
    let mut run = CheckRun::default();
    let mut bad = |what: String| run.violations.push(violation(DISAGREES, what));
    let exit_codes: Vec<i64> = reg.exits.iter().map(|x| x.code).collect();
    if exit_codes.contains(&1) {
        bad("the exit table lists exit 1, which is never emitted (App. H.7)".to_owned());
    }
    let wires: Vec<(&str, &str)> = reg.states.iter().map(|(n, w)| (n.as_str(), w.as_str())).collect();
    if wires != [("NoEffect", "none"), ("PartialRecoverable", "partial_recoverable"), ("EffectUnknown", "unknown")] {
        bad(format!("the effect-state table is {wires:?}, not the three states of §11.3 with §11.4's wire names"));
    }
    let (mut no_name, mut no_meaning, mut no_fix, mut active) = (Vec::new(), Vec::new(), Vec::new(), 0usize);
    let mut seen: Vec<u16> = Vec::new();
    let mut names: Vec<&str> = Vec::new();
    for e in &reg.entries {
        let c = format!("{:03}", e.number);
        if seen.contains(&e.number) {
            bad(format!("{c} is listed twice"));
        }
        seen.push(e.number);
        let blocks =
            reg.blocks.iter().filter(|b| b.first <= i64::from(e.number) && i64::from(e.number) <= b.last).count();
        if blocks != 1 {
            bad(format!("{c} lies in {blocks} owner blocks, not exactly one"));
        }
        if !e.active {
            if e.exit.is_some() || e.effect_state.is_some() || e.krate.is_some() {
                bad(format!("{c} is retired but carries an exit, an effect state or an emitting crate"));
            }
            if !e.forwarded_by.is_empty() {
                bad(format!("{c} is retired but declares forwarding crates"));
            }
            continue;
        }
        if !e.forwarded_by.is_empty() && e.krate.is_none() {
            bad(format!("{c} declares forwarding crates without an owning crate"));
        }
        for (index, forwarder) in e.forwarded_by.iter().enumerate() {
            if forwarder.is_empty() {
                bad(format!("{c} names an empty forwarding crate"));
            } else if e.krate.as_deref() == Some(forwarder.as_str()) {
                bad(format!("{c}: owner {forwarder} cannot also be a forwarding crate"));
            } else if e.forwarded_by[..index].contains(forwarder) {
                bad(format!("{c} lists forwarding crate {forwarder} twice"));
            }
        }
        active += 1;
        match e.exit {
            None => bad(format!("{c} has no exit")),
            Some(x) if x == 0 || x == 1 || !exit_codes.contains(&x) => {
                bad(format!("{c} has exit {x}, which is not a refusal exit in the exit table"));
            }
            Some(_) => {}
        }
        let st = e.effect_state.as_deref();
        if !st.is_some_and(|st| reg.states.iter().any(|(n, _)| n == st)) {
            bad(format!("{c} has effect state {st:?}, which is not in the effect-state table"));
        }
        if (e.exit == Some(9)) != (st == Some("EffectUnknown")) {
            bad(format!(
                "{c}: exit {:?} with effect state {st:?}; exit 9 must occur exactly for EffectUnknown",
                e.exit
            ));
        }
        match e.name.as_deref() {
            None => no_name.push(c.clone()),
            Some(n)
                if !n.starts_with(|ch: char| ch.is_ascii_uppercase())
                    || !n.chars().all(|ch| ch.is_ascii_alphanumeric()) =>
            {
                bad(format!("{c} has name {n:?}, not a CamelCase identifier"));
            }
            Some(n) if names.contains(&n) => bad(format!("{c} reuses the name {n}")),
            Some(n) => names.push(n),
        }
        if !tells(&e.meaning) {
            no_meaning.push(c.clone());
        }
        if e.fix_cmd.as_deref().is_some_and(|f| !f.starts_with("fconc ")) {
            bad(format!("{c} has a fix_cmd that is not a `fconc` command"));
        }
        if e.fix_cmd.is_none() && e.fix_hint.as_deref().is_none_or(str::is_empty) {
            no_fix.push(c.clone());
        }
    }
    if !no_name.is_empty() {
        bad(format!("{} active codes have no name: {}", no_name.len(), no_name.join(" ")));
    }
    if !no_meaning.is_empty() {
        bad(format!(
            "{} active codes do not say when they are refused, or name an exit there: {}",
            no_meaning.len(),
            no_meaning.join(" ")
        ));
    }
    if !no_fix.is_empty() {
        bad(format!("{} active codes have neither fix_cmd nor fix_hint: {}", no_fix.len(), no_fix.join(" ")));
    }
    let want = generate(reg);
    let fresh = on_disk == Some(want.as_str());
    if !fresh {
        bad(format!(
            "{GENERATED} {}; run `cargo run -p xtask -- gen-refusals`",
            if on_disk.is_some() { "differs from the registry" } else { "is missing" }
        ));
    }
    let count = |x: i64| reg.entries.iter().filter(|e| e.active && e.exit == Some(x)).count();
    let by_exit: Vec<String> =
        exit_codes.iter().filter(|x| count(**x) > 0).map(|x| format!("{x}:{}", count(*x))).collect();
    let unknown = reg.entries.iter().filter(|e| e.effect_state.as_deref() == Some("EffectUnknown")).count();
    run.step(
        "registry",
        format!("{} codes: {active} active, {} retired", reg.entries.len(), reg.entries.len() - active),
    );
    run.step(
        "generated",
        if fresh { format!("{GENERATED} matches the registry") } else { format!("{GENERATED} is stale") },
    );
    run.arith.push(("exits".to_owned(), format!("active codes by exit: {}", by_exit.join(" "))));
    run.arith.push((
        "effect".to_owned(),
        format!("{unknown} EffectUnknown codes; {} exit-9 codes; equal by rule", count(9)),
    ));
    run.arith.push((
        "names".to_owned(),
        format!("{} of {active} active codes named; pass rule: all", active - no_name.len()),
    ));
    run.arith.push((
        "meanings".to_owned(),
        format!("{} of {active} active codes say when they are refused; pass rule: all", active - no_meaning.len()),
    ));
    run.arith.push((
        "fixes".to_owned(),
        format!("{} of {active} active codes have a fix; pass rule: all", active - no_fix.len()),
    ));
    run
}
