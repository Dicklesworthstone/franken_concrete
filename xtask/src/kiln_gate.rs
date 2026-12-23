//! GATE-KILN-SPECIES-01, M0 toy-ledger leg (plan P3A §14.4, §14.9; ADR-KILN-06; IR-22; GPR D05, D09, D10, R11).
//!
//! The system under test is `fconc_core::kiln`: Eq. H-3 with both nc terms (`ClinkerChemistry::h3_factor`), the molar
//! carbonate path (`carbonate_model`) and calcination with capture (`CarbonateFeed::calcine_and_capture`).
//!
//! - IR-22. Every statement of Eq. H-3 in the plan parts (P2's formula-registry entry, P3A §14.4 and App D) is parsed
//!   into an expression tree. The trees must be identical; the tree, evaluated on 10⁴ seeded clinker assays, must
//!   give `h3_factor`'s two terms and total exactly; and its constants must be the molar ratios on this module's
//!   atomic-weight table (§32.5) to three places.
//! - Fuzz. On the same assays, `carbonate_model` against this module's own molar arithmetic. 10⁴ seeded carbonate
//!   feeds, extents and capture fractions through `calcine_and_capture`: Ca, Mg, C, O and total mass close exactly,
//!   every field equals the oracle's, and capture changes nothing but the stack/storage split. Planted impossible
//!   assays and feeds must be refused 184.
//! - Known answers. KAT-KILN-03 (SRM 2686a: ncMgO and residual carbonate); KAT-KILN-04 (feeds A and B, the plan's M1
//!   KAT, computed here on kiln.rs); P3A's worked example (0.52663 codified, 0.52650 molar; Ca 40.08 gives 0.784771
//!   and fails); FX-KILN-CALC-01 and FX-KILN-CAPTURE-01 through kiln.rs; and the ledger halves of FX-KILN-CALC-01,
//!   -CAPTURE-01 and -BIAS-01, which are GATE-CONS-01's FX-CONS-CALC-01, -CAPTURE-01 and -SCALE-01 run again here.
//!
//! - Carbon records. [`carbon`] checks the `SpeciesMass` and `ElementalCarbon` records of the conservation ledger.
//!
//! Not built here: the M1 leg on the kiln kernel's reaction-extent ledger (ADR-KILN-09).

pub mod carbon;

use std::collections::BTreeMap;

use fconc_core::kiln::{Calcination, CarbonateFeed, CarbonateModel, ClinkerChemistry, H3Factor, OxidePartition};
use fconc_core::units::Rational;

use super::cons_gate::{fixed, kiln_ledger_fixtures};
use super::units_gate::Rng;
use super::{CheckRun, violation};

const FORMULA: (&str, &str, i32) = ("GATE-KILN-SPECIES-01", "H3FormulaDiverges", 8);
const DIFFERS: (&str, &str, i32) = ("GATE-KILN-SPECIES-01", "KilnDiffersFromOracle", 8);
const CLOSURE: (&str, &str, i32) = ("GATE-KILN-SPECIES-01", "ElementBalanceBroken", 8);
const REFUSED: (&str, &str, i32) = ("GATE-KILN-SPECIES-01", "ValidInputRefused", 8);
const ACCEPTED: (&str, &str, i32) = ("GATE-KILN-SPECIES-01", "InvalidInputAccepted", 8);
const CODE: (&str, &str, i32) = ("GATE-KILN-SPECIES-01", "WrongRefusalCode", 8);
const KNOWN: (&str, &str, i32) = ("GATE-KILN-SPECIES-01", "KnownAnswerMismatch", 8);
/// ProcessCo2Identity, the refusal kiln.rs gives an impossible assay or feed; compared by number.
const IDENTITY: u16 = 184;

/// The pass rule's seeded assays, and as many seeded feeds.
pub const DRAWS: u32 = 10_000;
/// The fixed seed of the fuzz, so a rerun writes the same record.
pub const SEED: u64 = 0x6B11_0001_5EED_0001;
/// The plan parts that state Eq. H-3: P2's formula-registry entry, P3A §14.4 and App D.
pub const FORMULA_SOURCES: [&str; 3] =
    ["planning/plan_parts/P2.md", "planning/plan_parts/P3A.md", "planning/plan_parts/APP_D_lead.md"];
/// The code and text whose behaviour this gate checks; the record lists these files among its inputs.
pub const SOURCES: [&str; 11] = [
    "crates/fconc-core/src/kiln.rs",
    "crates/fconc-core/src/units/measure.rs",
    "crates/fconc-core/src/units/rational.rs",
    "crates/fconc-ledger/src/conservation.rs",
    "crates/fconc-ledger/src/conservation/carbon.rs",
    "crates/fconc-ledger/src/conservation/checks.rs",
    "crates/fconc-ledger/src/conservation/observations.rs",
    FORMULA_SOURCES[0],
    FORMULA_SOURCES[1],
    FORMULA_SOURCES[2],
    carbon::RECORDS,
];

// §32.5 atomic weights in 10⁻⁴ g/mol (IR-22), written here independently of kiln.rs.
const C: i128 = 120_107;
const CA: i128 = 400_780;
const MG: i128 = 243_050;
const O: i128 = 159_994;
const CO2: i128 = C + 2 * O;
const CAO: i128 = CA + O;
const MGO: i128 = MG + O;
const CALCITE: i128 = CAO + CO2;
const MAGNESITE: i128 = MGO + CO2;
/// Reference reaction heats at 298 K in 10⁻⁴ kJ/mol: calcite 178.321 (P3A §14.4), magnesite 100.591 (P5A §32.5).
const CALCITE_HEAT: i128 = 1_783_210;
const MAGNESITE_HEAT: i128 = 1_005_910;

fn x<T>(v: fconc_core::units::Result<T>) -> Result<T, String> {
    v.map_err(|e| format!("refused {}: {}", e.code.number(), e.detail))
}

fn r(n: i128, d: i128) -> Result<Rational, String> {
    x(Rational::new(n, d))
}

fn add(a: Rational, b: Rational) -> Result<Rational, String> {
    x(a.checked_add(b))
}

fn sub(a: Rational, b: Rational) -> Result<Rational, String> {
    x(a.checked_sub(b))
}

fn mul(a: Rational, b: Rational) -> Result<Rational, String> {
    x(a.checked_mul(b))
}

/// `v` times `n/d`.
fn scale(v: Rational, n: i128, d: i128) -> Result<Rational, String> {
    mul(v, r(n, d)?)
}

/// A nonnegative rational in the fewest decimal places (up to 9) that show it exactly.
fn decimal(v: Rational) -> String {
    (0..=9_u32).find(|p| 10_i128.pow(*p) % v.den() == 0).map_or_else(|| format!("{v:?}"), |p| fixed(v, p))
}

/// A signed rational rounded half away from zero to `places`.
fn signed(v: Rational, places: u32) -> String {
    if v < Rational::ZERO {
        format!("−{}", fixed(Rational::ZERO.checked_sub(v).unwrap_or(Rational::ZERO), places))
    } else {
        fixed(v, places)
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The kiln calls under test.

/// `ClinkerChemistry::h3_factor` in the gate; a sabotaged route in a planted record.
pub type H3<'a> = &'a dyn Fn(ClinkerChemistry) -> fconc_core::units::Result<H3Factor>;
/// `ClinkerChemistry::carbonate_model` in the gate.
pub type Model<'a> = &'a dyn Fn(ClinkerChemistry) -> fconc_core::units::Result<CarbonateModel>;
/// `CarbonateFeed::calcine_and_capture` in the gate: feed, calcite extent, magnesite extent, capture fraction.
pub type Calcine<'a> =
    &'a dyn Fn(CarbonateFeed, Rational, Rational, Rational) -> fconc_core::units::Result<Calcination>;

/// The three kiln calls the gate makes.
pub struct Kiln<'a> {
    /// Eq. H-3.
    pub h3: H3<'a>,
    /// The molar carbonate path.
    pub model: Model<'a>,
    /// Calcination with capture.
    pub calcine: Calcine<'a>,
}

// ---------------------------------------------------------------------------------------------------------------
// Eq. H-3 as the plan states it (IR-22).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Op {
    Add,
    Sub,
    Mul,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Ast {
    Num(Rational),
    Var(String),
    Bin(Op, Box<Ast>, Box<Ast>),
}

#[derive(Clone, Debug)]
enum Tok {
    Num(Rational),
    Id(String),
    Op(Op),
    Open,
    Close,
    Eq,
}

fn number(text: &str) -> Result<Rational, String> {
    let (whole, frac) = text.split_once('.').unwrap_or((text, ""));
    let n: i128 = format!("{whole}{frac}").parse().map_err(|_| format!("bad number {text:?}"))?;
    let places = u32::try_from(frac.len()).map_err(|_| format!("bad number {text:?}"))?;
    r(n, 10_i128.checked_pow(places).ok_or_else(|| format!("bad number {text:?}"))?)
}

fn tokens(s: &str) -> Result<Vec<Tok>, String> {
    let mut out = Vec::new();
    let mut it = s.chars().peekable();
    while let Some(&c) = it.peek() {
        let single = match c {
            '(' => Some(Tok::Open),
            ')' => Some(Tok::Close),
            '=' => Some(Tok::Eq),
            '+' => Some(Tok::Op(Op::Add)),
            '−' | '-' => Some(Tok::Op(Op::Sub)),
            '×' | '·' | '*' => Some(Tok::Op(Op::Mul)),
            _ => None,
        };
        if let Some(t) = single {
            it.next();
            out.push(t);
        } else if c.is_whitespace() {
            it.next();
        } else if c.is_ascii_digit() || c.is_alphabetic() || c == '_' {
            let digits = c.is_ascii_digit();
            let mut text = String::new();
            while let Some(&d) = it.peek() {
                let more = if digits { d.is_ascii_digit() || d == '.' } else { d.is_alphanumeric() || d == '_' };
                if !more {
                    break;
                }
                text.push(d);
                it.next();
            }
            out.push(if digits { Tok::Num(number(&text)?) } else { Tok::Id(text) });
        } else {
            return Err(format!("unexpected character {c:?}"));
        }
    }
    Ok(out)
}

struct Parser {
    toks: Vec<Tok>,
    at: usize,
}

impl Parser {
    fn next(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.at).cloned();
        self.at += 1;
        t
    }

    fn op(&self, ops: &[Op]) -> Option<Op> {
        match self.toks.get(self.at) {
            Some(Tok::Op(op)) if ops.contains(op) => Some(*op),
            _ => None,
        }
    }

    fn expr(&mut self) -> Result<Ast, String> {
        let mut left = self.term()?;
        while let Some(op) = self.op(&[Op::Add, Op::Sub]) {
            self.at += 1;
            left = Ast::Bin(op, Box::new(left), Box::new(self.term()?));
        }
        Ok(left)
    }

    fn term(&mut self) -> Result<Ast, String> {
        let mut left = self.factor()?;
        while self.op(&[Op::Mul]).is_some() {
            self.at += 1;
            left = Ast::Bin(Op::Mul, Box::new(left), Box::new(self.factor()?));
        }
        Ok(left)
    }

    fn factor(&mut self) -> Result<Ast, String> {
        match self.next() {
            Some(Tok::Num(v)) => Ok(Ast::Num(v)),
            Some(Tok::Id(name)) => Ok(Ast::Var(name)),
            Some(Tok::Open) => {
                let e = self.expr()?;
                match self.next() {
                    Some(Tok::Close) => Ok(e),
                    other => Err(format!("expected ')', found {other:?}")),
                }
            }
            other => Err(format!("expected a number, a name or '(', found {other:?}")),
        }
    }
}

/// `EF_cli = …` to the tree of its right-hand side.
fn parse(statement: &str) -> Result<Ast, String> {
    let toks = tokens(statement)?;
    let (Some(Tok::Id(lhs)), Some(Tok::Eq)) = (toks.first(), toks.get(1)) else {
        return Err("expected `EF_cli =`".to_owned());
    };
    if lhs != "EF_cli" {
        return Err(format!("the left-hand side is {lhs}, not EF_cli"));
    }
    let mut p = Parser { toks: toks[2..].to_vec(), at: 0 };
    let ast = p.expr()?;
    if p.at != p.toks.len() {
        return Err(format!("trailing tokens {:?}", &p.toks[p.at.min(p.toks.len())..]));
    }
    Ok(ast)
}

fn show(a: &Ast) -> String {
    let inner = |e: &Ast| match e {
        Ast::Bin(Op::Add | Op::Sub, ..) => format!("({})", show(e)),
        _ => show(e),
    };
    match a {
        Ast::Num(v) => decimal(*v),
        Ast::Var(n) => n.clone(),
        Ast::Bin(Op::Add, l, r) => format!("{} + {}", show(l), show(r)),
        Ast::Bin(Op::Sub, l, r) => format!("{} − {}", show(l), inner(r)),
        Ast::Bin(Op::Mul, l, r) => format!("{} × {}", inner(l), inner(r)),
    }
}

fn eval(a: &Ast, env: &BTreeMap<&str, Rational>) -> Result<Rational, String> {
    match a {
        Ast::Num(v) => Ok(*v),
        Ast::Var(n) => {
            env.get(n.as_str()).copied().ok_or_else(|| format!("Eq. H-3 names {n}, which no assay supplies"))
        }
        Ast::Bin(op, l, r) => {
            let (l, r) = (eval(l, env)?, eval(r, env)?);
            match op {
                Op::Add => add(l, r),
                Op::Sub => sub(l, r),
                Op::Mul => mul(l, r),
            }
        }
    }
}

/// Each `EF_cli = … t CO₂` statement in `text`, whitespace collapsed, with its line number.
fn statements(text: &str) -> Result<Vec<(usize, String)>, String> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = text[from..].find("EF_cli =").map(|i| i + from) {
        let tail = &text[i..];
        let end = tail.find(" t CO₂").filter(|e| *e < 240).ok_or("a statement of Eq. H-3 without its unit t CO₂")?;
        let line = text[..i].matches('\n').count() + 1;
        out.push((line, tail[..end].split_whitespace().collect::<Vec<_>>().join(" ")));
        from = i + 1;
    }
    Ok(out)
}

/// Parses every statement in `texts`; they must be identical. Returns the tree and a record line.
fn formula(texts: &[(&str, String)]) -> Result<(Ast, String), String> {
    let mut found: Vec<(String, Ast)> = Vec::new();
    for (path, text) in texts {
        let all = statements(text).map_err(|e| format!("{path}: {e}"))?;
        if all.is_empty() {
            return Err(format!("{path} states no Eq. H-3 (no `EF_cli =`)"));
        }
        for (line, s) in all {
            let at = format!("{}:{line}", path.rsplit('/').next().unwrap_or(path));
            found.push((at.clone(), parse(&s).map_err(|e| format!("{at}: {s:?}: {e}"))?));
        }
    }
    let (first_at, first) = found.first().cloned().ok_or("no statement of Eq. H-3")?;
    for (at, ast) in &found[1..] {
        if *ast != first {
            return Err(format!("{at} states EF_cli = {}; {first_at} states EF_cli = {}", show(ast), show(&first)));
        }
    }
    let places: Vec<&str> = found.iter().map(|(at, _)| at.as_str()).collect();
    let line = format!("Eq. H-3 at {} parses to one tree: EF_cli = {}", places.join(", "), show(&first));
    Ok((first, line))
}

// ---------------------------------------------------------------------------------------------------------------
// Assays and feeds.

/// Mass-% of dry clinker: (total, residual carbonate as oxide equivalent, non-carbonate input) for CaO and for MgO.
#[derive(Clone, Copy, Debug)]
struct Assay {
    cao: [Rational; 3],
    mgo: [Rational; 3],
}

/// One oxide's (total, residual, non-carbonate) mass-% as `(numerator, denominator)` pairs.
type Oxide = [(i128, i128); 3];

fn assay(cao: Oxide, mgo: Oxide) -> Result<Assay, String> {
    let p = |(n, d): (i128, i128)| r(n, d);
    Ok(Assay { cao: [p(cao[0])?, p(cao[1])?, p(cao[2])?], mgo: [p(mgo[0])?, p(mgo[1])?, p(mgo[2])?] })
}

fn chemistry(a: &Assay) -> fconc_core::units::Result<ClinkerChemistry> {
    ClinkerChemistry::new(
        OxidePartition::new(a.cao[0], a.cao[1], a.cao[2])?,
        OxidePartition::new(a.mgo[0], a.mgo[1], a.mgo[2])?,
    )
}

/// The tree's variables as fractions of dry clinker; nc is residual carbonate plus non-carbonate input (40 CFR 98.83).
fn env(a: &Assay, cao: bool, mgo: bool) -> Result<BTreeMap<&'static str, Rational>, String> {
    let pct = |v: Rational, on: bool| if on { scale(v, 1, 100) } else { Ok(Rational::ZERO) };
    Ok(BTreeMap::from([
        ("CaO", pct(a.cao[0], cao)?),
        ("ncCaO", pct(add(a.cao[1], a.cao[2])?, cao)?),
        ("MgO", pct(a.mgo[0], mgo)?),
        ("ncMgO", pct(add(a.mgo[1], a.mgo[2])?, mgo)?),
    ]))
}

/// The calcined fraction of an oxide.
fn calcined(p: &[Rational; 3]) -> Result<Rational, String> {
    scale(sub(sub(p[0], p[1])?, p[2])?, 1, 100)
}

/// The molar carbonate path from this module's own table.
fn model_oracle(a: &Assay) -> Result<[Rational; 5], String> {
    let (f, g) = (calcined(&a.cao)?, calcined(&a.mgo)?);
    let (calcite, magnesite) = (scale(f, CO2, CAO)?, scale(g, CO2, MGO)?);
    Ok([calcite, magnesite, add(calcite, magnesite)?, scale(f, CALCITE_HEAT, CAO)?, scale(g, MAGNESITE_HEAT, MGO)?])
}

fn model_fields(m: &CarbonateModel) -> [Rational; 5] {
    [m.calcite_co2, m.magnesite_co2, m.gross_co2, m.calcite_heat_gj_per_t, m.magnesite_heat_gj_per_t]
}

/// Kilograms of a species to moles (molar mass in 10⁻⁴ g/mol).
fn mol(kg: Rational, molar: i128) -> Result<Rational, String> {
    scale(kg, 10_000_000, molar)
}

/// Feed and products as `[calcite, magnesite]` and kiln.rs's fields.
#[derive(Clone, Copy, Debug)]
struct Feed {
    calcite: Rational,
    magnesite: Rational,
    extents: [Rational; 2],
    capture: Rational,
}

fn run_feed(kiln: &Kiln<'_>, f: &Feed, capture: Rational) -> fconc_core::units::Result<Calcination> {
    (kiln.calcine)(CarbonateFeed::new(f.calcite, f.magnesite)?, f.extents[0], f.extents[1], capture)
}

const FIELDS: [&str; 10] = [
    "unreacted calcite",
    "unreacted magnesite",
    "CaO",
    "MgO",
    "gross CO₂",
    "stack CO₂",
    "stored CO₂",
    "residual carbon",
    "stack carbon",
    "stored carbon",
];

fn fields(k: &Calcination) -> [Rational; 10] {
    [
        k.unreacted_calcite_kg,
        k.unreacted_magnesite_kg,
        k.cao_kg,
        k.mgo_kg,
        k.gross_co2_kg,
        k.stack_co2_kg,
        k.stored_co2_kg,
        k.residual_carbon_kg,
        k.stack_carbon_kg,
        k.stored_carbon_kg,
    ]
}

fn feed_oracle(f: &Feed) -> Result<[Rational; 10], String> {
    let (c, m) = (mul(f.calcite, f.extents[0])?, mul(f.magnesite, f.extents[1])?);
    let (uc, um) = (sub(f.calcite, c)?, sub(f.magnesite, m)?);
    let gross = add(scale(c, CO2, CALCITE)?, scale(m, CO2, MAGNESITE)?)?;
    let stored = mul(gross, f.capture)?;
    let stack = sub(gross, stored)?;
    Ok([
        uc,
        um,
        scale(c, CAO, CALCITE)?,
        scale(m, MGO, MAGNESITE)?,
        gross,
        stack,
        stored,
        add(scale(uc, C, CALCITE)?, scale(um, C, MAGNESITE)?)?,
        scale(stack, C, CO2)?,
        scale(stored, C, CO2)?,
    ])
}

/// Ca, Mg, C, O (in moles) and total mass before and after; the first that does not close.
fn closure(f: &Feed, k: &Calcination) -> Result<Option<String>, String> {
    let (fc, fm) = (mol(f.calcite, CALCITE)?, mol(f.magnesite, MAGNESITE)?);
    let (uc, um) = (mol(k.unreacted_calcite_kg, CALCITE)?, mol(k.unreacted_magnesite_kg, MAGNESITE)?);
    let (cao, mgo) = (mol(k.cao_kg, CAO)?, mol(k.mgo_kg, MGO)?);
    let co2 = add(mol(k.stack_co2_kg, CO2)?, mol(k.stored_co2_kg, CO2)?)?;
    let three = Rational::integer(3);
    let o_after = add(add(mul(three, add(uc, um)?)?, add(cao, mgo)?)?, mul(Rational::integer(2), co2)?)?;
    let all = fields(k);
    let mass_after = [0, 1, 2, 3, 5, 6].iter().try_fold(Rational::ZERO, |s, j| add(s, all[*j]));
    let carbon_kg = add(add(k.residual_carbon_kg, k.stack_carbon_kg)?, k.stored_carbon_kg)?;
    let rows = [
        ("Ca", fc, add(uc, cao)?),
        ("Mg", fm, add(um, mgo)?),
        ("C", add(fc, fm)?, add(add(uc, um)?, co2)?),
        ("O", mul(three, add(fc, fm)?)?, o_after),
        ("mass", add(f.calcite, f.magnesite)?, mass_after?),
        ("carbon kg", scale(add(fc, fm)?, C, 10_000_000)?, carbon_kg),
    ];
    Ok(rows.into_iter().find(|(_, a, b)| a != b).map(|(e, a, b)| format!("{e}: {a:?} before, {b:?} after")))
}

// ---------------------------------------------------------------------------------------------------------------
// The fuzz.

#[derive(Default)]
struct Tally {
    assays: u64,
    feeds: u64,
    /// Planted, refused 184.
    plants: BTreeMap<&'static str, [u64; 2]>,
    problems: Vec<((&'static str, &'static str, i32), String)>,
    counts: BTreeMap<&'static str, u64>,
}

impl Tally {
    fn problem(&mut self, kind: (&'static str, &'static str, i32), detail: String) {
        let n = self.counts.entry(kind.1).or_default();
        *n += 1;
        if *n <= 5 {
            self.problems.push((kind, detail));
        }
    }

    fn n(&self, kind: (&str, &str, i32)) -> u64 {
        self.counts.get(kind.1).copied().unwrap_or(0)
    }

    fn plant(&mut self, kind: &'static str, got: fconc_core::units::Result<()>) {
        let right = matches!(&got, Err(e) if e.code.number() == IDENTITY);
        let row = self.plants.entry(kind).or_default();
        row[0] += 1;
        row[1] += u64::from(right);
        match got {
            Ok(()) => self.problem(ACCEPTED, format!("planted {kind} was accepted")),
            Err(e) if !right => {
                self.problem(CODE, format!("planted {kind} was refused {} ({}), not 184", e.code.number(), e.detail));
            }
            Err(_) => {}
        }
    }
}

fn fuzz_assay(rng: &mut Rng, ast: &Ast, kiln: &Kiln<'_>, t: &mut Tally, i: u32) -> Result<(), String> {
    let ca = rng.range(5_500, 7_000);
    let mg = rng.range(0, 600);
    let mg_res = rng.range(0, mg.min(50));
    let a = assay(
        [(ca, 100), (rng.range(0, 150), 100), (rng.range(0, 1_000), 100)],
        [(mg, 100), (mg_res, 100), (rng.range(0, mg - mg_res), 100)],
    )?;
    t.assays += 1;
    let at = format!("assay {i} {a:?}");
    let chem = match chemistry(&a) {
        Ok(c) => c,
        Err(e) => {
            t.problem(REFUSED, format!("{at}: refused {}: {}", e.code.number(), e.detail));
            return Ok(());
        }
    };
    match (kiln.h3)(chem) {
        Err(e) => t.problem(REFUSED, format!("{at}: h3_factor refused {}: {}", e.code.number(), e.detail)),
        Ok(h) => {
            let want = [
                eval(ast, &env(&a, true, true)?)?,
                eval(ast, &env(&a, true, false)?)?,
                eval(ast, &env(&a, false, true)?)?,
            ];
            if [h.total, h.cao_term, h.mgo_term] != want {
                t.problem(
                    FORMULA,
                    format!(
                        "{at}: h3_factor gives total {:?}, CaO {:?}, MgO {:?}; the plan's tree {want:?}",
                        h.total, h.cao_term, h.mgo_term
                    ),
                );
            }
        }
    }
    match (kiln.model)(chem) {
        Err(e) => t.problem(REFUSED, format!("{at}: carbonate_model refused {}: {}", e.code.number(), e.detail)),
        Ok(m) => {
            let want = model_oracle(&a)?;
            if model_fields(&m) != want {
                t.problem(DIFFERS, format!("{at}: carbonate_model {m:?}; the molar oracle {want:?}"));
            }
        }
    }
    Ok(())
}

fn fuzz_feed(rng: &mut Rng, kiln: &Kiln<'_>, t: &mut Tally, i: u32) -> Result<(), String> {
    let f = Feed {
        calcite: r(rng.range(0, 2_000_000), 1_000)?,
        magnesite: r(rng.range(0, 200_000), 1_000)?,
        extents: [r(rng.range(0, 1_000), 1_000)?, r(rng.range(0, 1_000), 1_000)?],
        capture: r(rng.range(0, 1_000), 1_000)?,
    };
    t.feeds += 1;
    let at = format!("feed {i} {f:?}");
    let (k, k0) = match (run_feed(kiln, &f, f.capture), run_feed(kiln, &f, Rational::ZERO)) {
        (Ok(k), Ok(k0)) => (k, k0),
        (Err(e), _) | (_, Err(e)) => {
            t.problem(REFUSED, format!("{at}: refused {}: {}", e.code.number(), e.detail));
            return Ok(());
        }
    };
    let (got, want) = (fields(&k), feed_oracle(&f)?);
    if let Some(j) = (0..10).find(|j| got[*j] != want[*j]) {
        t.problem(DIFFERS, format!("{at}: {} is {:?} kg; the oracle {:?}", FIELDS[j], got[j], want[j]));
    }
    if let Some(why) = closure(&f, &k)? {
        t.problem(CLOSURE, format!("{at}: {why}"));
    }
    // Capture moves CO₂ from the stack to storage and changes nothing else.
    let (a, b) = (fields(&k0), got);
    let same = [0, 1, 2, 3, 4, 7].iter().all(|j| a[*j] == b[*j]);
    if !same
        || sub(k0.stack_co2_kg, k.stack_co2_kg)? != k.stored_co2_kg
        || k0.stack_carbon_kg != add(k.stack_carbon_kg, k.stored_carbon_kg)?
    {
        t.problem(
            CLOSURE,
            format!("{at}: capture {:?} changed more than the stack/storage split: {k0:?} → {k:?}", f.capture),
        );
    }
    Ok(())
}

/// The planted impossible inputs; each must be refused 184 before any number comes out.
fn plants(kiln: &Kiln<'_>, t: &mut Tally) -> Result<(), String> {
    let cases: [(&'static str, Oxide, Oxide); 5] = [
        ("CaO over 100%", [(10_001, 100), (0, 1), (0, 1)], [(0, 1), (0, 1), (0, 1)]),
        ("negative residual carbonate", [(6_409, 100), (-1, 100), (0, 1)], [(481, 100), (0, 1), (0, 1)]),
        ("non-carbonate above the total", [(6_409, 100), (0, 1), (6_410, 100)], [(481, 100), (0, 1), (0, 1)]),
        ("nc parts summing above the total", [(6_409, 100), (0, 1), (0, 1)], [(100, 100), (60, 100), (50, 100)]),
        ("oxides with retained CO₂ above 100%", [(9_500, 100), (200, 100), (0, 1)], [(450, 100), (0, 1), (0, 1)]),
    ];
    for (kind, cao, mgo) in cases {
        let a = assay(cao, mgo)?;
        t.plant(kind, chemistry(&a).and_then(|c| (kiln.h3)(c)).map(|_| ()));
    }
    let base =
        Feed { calcite: r(1000, 1)?, magnesite: r(100, 1)?, extents: [Rational::ONE; 2], capture: Rational::ZERO };
    let (over, under) = (r(1_001, 1_000)?, r(-1, 1_000)?);
    let feeds: [(&'static str, Feed); 5] = [
        ("calcite extent above 1", Feed { extents: [over, Rational::ONE], ..base }),
        ("negative magnesite extent", Feed { extents: [Rational::ONE, under], ..base }),
        ("capture above 1", Feed { capture: over, ..base }),
        ("negative capture", Feed { capture: under, ..base }),
        ("negative calcite feed", Feed { calcite: r(-1, 1)?, ..base }),
    ];
    for (kind, f) in feeds {
        t.plant(kind, run_feed(kiln, &f, f.capture).map(|_| ()));
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------
// Known answers.

fn want(what: &str, got: &[String], expected: &[&str]) -> Result<(), String> {
    if got.iter().map(String::as_str).ne(expected.iter().copied()) {
        return Err(format!("{what}: got {got:?}, want {expected:?}"));
    }
    Ok(())
}

/// t/t to kg/t.
fn kg_t(v: Rational) -> Result<Rational, String> {
    scale(v, 1000, 1)
}

/// Eq. H-3 and the molar path on one assay.
fn both(kiln: &Kiln<'_>, a: &Assay) -> Result<(H3Factor, CarbonateModel), String> {
    let chem = x(chemistry(a))?;
    Ok((x((kiln.h3)(chem))?, x((kiln.model)(chem))?))
}

fn known(ast: &Ast, kiln: &Kiln<'_>, lines: &mut Vec<String>) -> Result<(), String> {
    // The tree's constants against the molar ratios (P3A §14.4: 0.78480 and 1.09193 round to 0.785 and 1.092).
    let unit = |name: &str| {
        let mut e: BTreeMap<&str, Rational> =
            ["CaO", "ncCaO", "MgO", "ncMgO"].into_iter().map(|v| (v, Rational::ZERO)).collect();
        e.insert(name, Rational::ONE);
        eval(ast, &e)
    };
    let (k_ca, k_mg) = (unit("CaO")?, unit("MgO")?);
    let (ratio_ca, ratio_mg) = (r(CO2, CAO)?, r(CO2, MGO)?);
    let other = r(C + 2 * O, 400_800 + O)?;
    let got =
        [decimal(k_ca), decimal(k_mg), fixed(ratio_ca, 3), fixed(ratio_mg, 3), fixed(ratio_ca, 6), fixed(ratio_mg, 5)];
    want("Eq. H-3 constants and molar ratios", &got, &["0.785", "1.092", "0.785", "1.092", "0.784799", "1.09193"])?;
    if fixed(other, 6) != "0.784771" || fixed(other, 6) == got[4] {
        return Err(format!(
            "Ca 40.08 gives CO₂/CaO {}, which must be 0.784771 and differ from 0.784799",
            fixed(other, 6)
        ));
    }
    lines.push(format!(
        "Eq. H-3's constants are the molar ratios to three places: CO₂/CaO {} → {}, CO₂/MgO {} → {} (§32.5 table); \
         Ca 40.08 gives {} and fails (P5A KAT-2)",
        got[4],
        got[0],
        got[5],
        got[1],
        fixed(other, 6)
    ));

    // P3A §14.4's worked example (KA-CON-21).
    let ka = assay([(655, 10), (0, 1), (5, 10)], [(15, 10), (0, 1), (0, 1)])?;
    let (h, m) = both(kiln, &ka)?;
    let cf = [mul(h.total, r(92, 100)?)?, mul(h.total, r(83, 100)?)?];
    let got = [fixed(h.total, 5), fixed(m.gross_co2, 5), fixed(cf[0], 3), fixed(cf[1], 3)];
    want("KA-CON-21", &got, &["0.52663", "0.52650", "0.484", "0.437"])?;
    lines.push(format!(
        "KA-CON-21: CaO 65.5% (ncCaO 0.5%), MgO 1.5%: Eq. H-3 {} t/t, the molar path {} t/t; at clinker factor 0.92 \
         and 0.83 the process term is {} and {} t/t cement",
        got[0], got[1], got[2], got[3]
    ));

    // KAT-KILN-03 on SRM 2686a (CaO 64.09%, MgO 4.81%; both nc terms 0, unknown for the SRM).
    let srm = |ca_res: i128, mg_nc: i128| assay([(6_409, 100), (ca_res, 10), (0, 1)], [(481, 100), (0, 1), (mg_nc, 1)]);
    let (h0, m0) = both(kiln, &srm(0, 0)?)?;
    let (h1, m1) = both(kiln, &srm(0, 1)?)?;
    let (hr, mr) = both(kiln, &srm(3, 0)?)?;
    let ncao = assay([(6_409, 100), (0, 1), (3, 10)], [(481, 100), (0, 1), (0, 1)])?;
    let (hn, _) = both(kiln, &ncao)?;
    let d_codified = sub(h1.total, h0.total)?;
    let d_molar = sub(m1.gross_co2, m0.gross_co2)?;
    let d_physical = sub(mr.gross_co2, m0.gross_co2)?;
    let d_regulatory = sub(hr.total, h0.total)?;
    let got = [
        fixed(kg_t(h0.total)?, 2),
        fixed(kg_t(h1.total)?, 2),
        signed(d_codified, 5),
        signed(d_molar, 6),
        signed(kg_t(d_physical)?, 3),
        signed(kg_t(d_regulatory)?, 3),
    ];
    want("KAT-KILN-03", &got, &["555.63", "544.71", "−0.01092", "−0.010919", "−2.354", "−2.355"])?;
    if d_codified != r(-1_092, 100_000)? || hr != hn {
        return Err(format!(
            "KAT-KILN-03: Δ codified {d_codified:?} (want exactly −0.01092); residual carbonate {hr:?}, the same \
             0.3% as non-carbonate input {hn:?}"
        ));
    }
    lines.push(format!(
        "KAT-KILN-03: SRM 2686a Eq. H-3 {} kg/t; 1 mass-% ncMgO gives {} kg/t, Δ {} t/t codified, exactly, and {} t/t \
         molar; 0.3% CaO-equivalent residual carbonate stays in the solids: the physical path emits {} kg CO₂/t less, \
         and Eq. H-3 counts it in ncCaO ({} kg/t, the same as 0.3% non-carbonate CaO)",
        got[0],
        got[1],
        got[2],
        got[3],
        fixed(kg_t(sub(m0.gross_co2, mr.gross_co2)?)?, 3),
        got[5]
    ));

    // KAT-KILN-04 (the plan's M1 KAT, on kiln.rs): feed A takes all 64.09% CaO from calcite; feed B 10% of it from a
    // non-carbonate source, ncCaO 6.409%.
    let mut got = Vec::new();
    for nc in [0, 6_409] {
        let a = assay([(6_409, 100), (0, 1), (nc, 1_000)], [(481, 100), (0, 1), (0, 1)])?;
        let (h, m) = both(kiln, &a)?;
        got.extend([fixed(m.calcite_heat_gj_per_t, 3), fixed(m.calcite_co2, 5), fixed(h.cao_term, 5)]);
    }
    want("KAT-KILN-04", &got, &["2.038", "0.50298", "0.50311", "1.834", "0.45268", "0.45280"])?;
    lines.push(format!(
        "KAT-KILN-04: feed A {} GJ/t calcite-derived duty, {} t/t physical calcite CO₂, H-3 CaO term {}; feed B \
         (ncCaO 6.409%) {} GJ/t, {} physical, {} regulatory",
        got[0], got[1], got[2], got[3], got[4], got[5]
    ));

    // FX-KILN-CALC-01 and FX-KILN-CAPTURE-01 through kiln.rs.
    let feed =
        Feed { calcite: r(1000, 1)?, magnesite: Rational::ZERO, extents: [Rational::ONE; 2], capture: r(9, 10)? };
    let k0 = x(run_feed(kiln, &feed, Rational::ZERO))?;
    let k = x(run_feed(kiln, &feed, feed.capture))?;
    for (what, f, k) in
        [("FX-KILN-CALC-01", Feed { capture: Rational::ZERO, ..feed }, &k0), ("FX-KILN-CAPTURE-01", feed, &k)]
    {
        if let Some(why) = closure(&f, k)? {
            return Err(format!("{what}: {why}"));
        }
    }
    let carbon = add(k.stack_carbon_kg, k.stored_carbon_kg)?;
    let got = [
        fixed(k0.cao_kg, 2),
        fixed(k0.gross_co2_kg, 2),
        fixed(k0.stack_carbon_kg, 3),
        fixed(k.stored_co2_kg, 2),
        fixed(sub(k0.stack_co2_kg, k.stack_co2_kg)?, 2),
        fixed(carbon, 3),
    ];
    want("FX-KILN-CALC-01 and -CAPTURE-01", &got, &["560.29", "439.71", "120.003", "395.74", "395.74", "120.003"])?;
    lines.push(format!(
        "FX-KILN-CALC-01: kiln.rs calcines 1000 kg CaCO₃ at extent 1 to {} kg CaO + {} kg CO₂, carbon {} kg; Ca, C, O \
         and mass close exactly. FX-KILN-CAPTURE-01: capture 0.9 stores {} kg CO₂ and the stack falls by {} kg; \
         carbon stays {} kg and the elements are unchanged (no credit or CO₂e is asserted)",
        got[0], got[1], got[2], got[3], got[4], got[5]
    ));

    // The ledger halves: GATE-CONS-01's fixtures, which P3A §14.9 names for this gate too.
    let mut ledger = Vec::new();
    kiln_ledger_fixtures(&mut ledger).map_err(|e| format!("ledger half: {e}"))?;
    lines.extend(ledger.into_iter().map(|l| format!("ledger half (GATE-CONS-01's fixture, rerun): {l}")));
    lines.push(
        "FX-KILN-BIAS-01 is FX-CONS-SCALE-01 above: the +0.7% scale bias stays raw (the observation unchanged by the \
         audit) as a typed physical residual, not a refusal; the transition that books it creates 7 mol CaCO₃, \
         carbon included, from nothing and is refused 226"
            .to_owned(),
    );
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------
// The gate.

/// Runs the M0 leg on the plan texts `texts` (path, contents) against fconc_core::kiln.
#[must_use]
pub fn check_kiln(seed: u64, draws: u32, texts: &[(&str, String)]) -> CheckRun {
    let kiln = Kiln {
        h3: &ClinkerChemistry::h3_factor,
        model: &ClinkerChemistry::carbonate_model,
        calcine: &|f: CarbonateFeed, a: Rational, b: Rational, c: Rational| f.calcine_and_capture(a, b, c),
    };
    check_kiln_with(seed, draws, texts, &kiln)
}

/// [`check_kiln`] with the kiln calls made through `kiln`.
#[must_use]
pub fn check_kiln_with(seed: u64, draws: u32, texts: &[(&str, String)], kiln: &Kiln<'_>) -> CheckRun {
    let mut run = CheckRun::default();
    let paths: Vec<&str> = texts.iter().map(|(p, _)| *p).collect();
    run.steps.push(("formula".to_owned(), format!("Eq. H-3 parsed from {}", paths.join(", "))));
    let ast = match formula(texts) {
        Ok((ast, line)) => {
            run.arith.push(("formula".to_owned(), line));
            Some(ast)
        }
        Err(e) => {
            run.violations.push(violation(FORMULA, e));
            None
        }
    };
    // With the statements in disagreement, the fuzz and known answers still run on P3A §14.4's own statement.
    let ast = ast.or_else(|| {
        let p3a = texts.iter().find(|(p, _)| p.ends_with("P3A.md"))?;
        parse(&statements(&p3a.1).ok()?.first()?.1).ok()
    });
    let Some(ast) = ast else {
        run.violations.push(violation(FORMULA, "no statement of Eq. H-3 parses; nothing else was run".to_owned()));
        return run;
    };
    run.steps
        .push(("fuzz".to_owned(), format!("{draws} seeded assays and {draws} seeded feeds against fconc_core::kiln")));
    let mut t = Tally::default();
    let mut rng = Rng(seed);
    let mut failed = None;
    for i in 0..draws {
        if let Err(e) = fuzz_assay(&mut rng, &ast, kiln, &mut t, i).and_then(|()| fuzz_feed(&mut rng, kiln, &mut t, i))
        {
            failed = Some(e);
            break;
        }
    }
    if let Some(e) = failed.or_else(|| plants(kiln, &mut t).err()) {
        run.violations.push(violation(KNOWN, format!("the fuzz could not run: {e}")));
    }
    run.arith.push((
        "fuzz assays".to_owned(),
        format!(
            "{} seeded clinker assays (CaO 55–70%, MgO 0–6%, residual carbonate and non-carbonate input drawn \
             separately), seed {seed:#018x}: h3_factor's total and terms differing from the plan's tree {}, \
             carbonate_model differing from the molar oracle {}, valid assays or feeds refused {}; pass rule: all 0",
            t.assays,
            t.n(FORMULA),
            t.n(DIFFERS),
            t.n(REFUSED)
        ),
    ));
    run.arith.push((
        "fuzz feeds".to_owned(),
        format!(
            "{} seeded feeds (calcite to 2000 kg, magnesite to 200 kg, extents and capture in steps of 0.001): Ca, Mg, \
             C, O, mass or carbon not closing, or capture changing more than the stack/storage split, {}; pass rule: 0",
            t.feeds,
            t.n(CLOSURE)
        ),
    ));
    let planted: u64 = t.plants.values().map(|r| r[0]).sum();
    run.arith.push((
        "fuzz planted".to_owned(),
        format!(
            "{planted} planted impossible inputs of {} kinds: accepted {}, refused with another code {}; pass rule: \
             all 0",
            t.plants.len(),
            t.n(ACCEPTED),
            t.n(CODE)
        ),
    ));
    for (kind, row) in &t.plants {
        run.arith.push((format!("planted {kind}"), format!("{kind}: {} planted, {} refused 184", row[0], row[1])));
    }
    for (name, n) in &t.counts {
        if *n > 5 {
            run.arith.push((format!("fuzz problems {name}"), format!("{n} in all (first 5 listed)")));
        }
    }
    for (kind, detail) in t.problems {
        run.violations.push(violation(kind, detail));
    }
    let mut lines = Vec::new();
    if let Err(e) = known(&ast, kiln, &mut lines) {
        run.violations.push(violation(KNOWN, e));
    }
    run.steps.push(("known answers".to_owned(), format!("{} fixture lines", lines.len())));
    for (i, line) in lines.into_iter().enumerate() {
        run.arith.push((format!("known {}", i + 1), line));
    }
    run.arith.push((
        "not built".to_owned(),
        "the M1 leg on the kiln kernel's reaction-extent ledger (ADR-KILN-09); KAT-KILN-04 is the plan's M1 KAT, run \
         here on kiln.rs"
            .to_owned(),
    ));
    run
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parser_reads_each_written_form() {
        let a = parse("EF_cli = (CaO − ncCaO) × 0.785 + (MgO − ncMgO) × 1.092").unwrap();
        let b = parse("EF_cli = (CaO - ncCaO)·0.785 + (MgO −  ncMgO)*1.092").unwrap();
        assert_eq!(a, b);
        assert_eq!(show(&a), "(CaO − ncCaO) × 0.785 + (MgO − ncMgO) × 1.092");
        assert_ne!(a, parse("EF_cli = (CaO − ncCaO) × 0.785 + (MgO − ncMgO) × 1.0919").unwrap());
        assert_ne!(a, parse("EF_cli = CaO − ncCaO × 0.785 + (MgO − ncMgO) × 1.092").unwrap());
        assert!(parse("EF_cli = (CaO − ncCaO × 0.785").is_err());
        let found = statements("x\nEF_cli = (CaO − ncCaO)·0.785 + (MgO −\n  ncMgO)·1.092 t CO₂/t clinker.").unwrap();
        assert_eq!(found, vec![(2, "EF_cli = (CaO − ncCaO)·0.785 + (MgO − ncMgO)·1.092".to_owned())]);
    }
}
