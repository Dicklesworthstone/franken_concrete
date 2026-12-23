//! GATE-CONS-01, M0 leg: types and toy ledger (plan P2 §12.2, §12.5, §8.3, §8.5; ADR-CONS-01..03; INV-CONS-1..3).
//!
//! The system under test is `fconc_ledger::conservation` (the conserved Sim ledger and its observation audit), with
//! `fconc_core::kiln` for masses and `fconc_core::water` for the water fixtures.
//!
//! Fuzz. Seeded commits run against a `ConservedLedger`. Each commit is built balanced; about half are then broken
//! one way: a closing moved by a nonzero amount, part of a closing parked in a plug stock, a plug transfer out of an
//! empty compartment, a dropped or duplicated closing, or a reaction product left at its opening. Some balanced builds
//! overdraw a stock. This module keeps its own inventory in integer ticks of 1/2520 mol, so its oracle shares no
//! arithmetic with the ledger. The oracle refuses a commit unless its closings cover exactly the touched stocks, once
//! each, and each closing equals opening + in − out + Σ coefficient × extent and is nonnegative. For each accepted
//! commit it recomputes every species and element balance and compares them with the ledger's audit. Pass: 0
//! unbalanced commits accepted, 0 balanced commits refused, every refusal 226, inventory unchanged after each refusal
//! and 0 audit differences.
//!
//! Known answers: FX-CONS-CALC-01, and a second atomic-weight table that fails it; FX-CONS-CAPTURE-01 with its planted
//! deletion; FX-CONS-SCALE-01 with its mass-from-nothing transition; the planted plug-account commits;
//! FX-CONS-WATERDIM-01; FX-WATER-01..03; and FX-QTY-ALLOC-01 and FX-QTY-MOIST-01 through the observation audit (no
//! physical residual, and 227 when a receipt is left unlinked).
//!
//! FX-CONS-WATERDIM-01 has two halves. The gate computes `W_admitted ≤ r_max × M_cm`. That the old row, a mass compared
//! with a ratio, is no program at all is shown by the two examples below, which the tests of this crate compile. They
//! differ in the last argument only:
//!
//! ```
//! use fconc_core::units::{Mass, Quantity, Rational};
//! fn row(water: &Quantity<Mass>, cementitious: &Quantity<Mass>, _r_max: &Rational) -> bool {
//!     water.try_cmp(cementitious).is_ok()
//! }
//! ```
//!
//! ```compile_fail
//! use fconc_core::units::{Mass, Quantity, Rational};
//! fn row(water: &Quantity<Mass>, _cementitious: &Quantity<Mass>, r_max: &Rational) -> bool {
//!     water.try_cmp(r_max).is_ok()
//! }
//! ```
//!
//! Not built here: the M1 kernel leg (BD-085).

use std::collections::{BTreeMap, BTreeSet};

use fconc_core::blake3::ContentHash;
use fconc_core::kiln::CarbonateFeed;
use fconc_core::units::balance::Element;
use fconc_core::units::exact::{self, apportion, verify_allocation};
use fconc_core::units::measure::{Co2Denominator, Co2Origin, ProcessCarbon, WaterDosage};
use fconc_core::units::rational::{Resolution, quantize_half_even};
use fconc_core::units::{Mass, MassBasis, Material, MoistureState, Quantity, Rational, Spatial, Support, Temporal};
use fconc_core::water::{AggregateMoisture, BatchWaterInput, UptakeTiming, WaterBatch, WaterTransfer};
use fconc_ledger::conservation::carbon::{Accounts, CarbonState, report};
use fconc_ledger::conservation::{
    BoundaryFlow, Chemistry, ConservedLedger, Direction, Observation, Quantization, Reaction, ReactionExtent, Reading,
    Species, Stock, StockKey, Transfer, Transition, TransitionAudit, audit,
};

use super::units_gate::Rng;
use super::{CheckRun, violation};

const UNBALANCED: (&str, &str, i32) = ("GATE-CONS-01", "UnbalancedCommitAccepted", 8);
const REFUSED: (&str, &str, i32) = ("GATE-CONS-01", "BalancedCommitRefused", 8);
const CODE: (&str, &str, i32) = ("GATE-CONS-01", "RefusalNot226", 8);
const ATOMIC: (&str, &str, i32) = ("GATE-CONS-01", "RefusalChangedInventory", 8);
const AUDIT: (&str, &str, i32) = ("GATE-CONS-01", "AuditDisagrees", 8);
const KNOWN: (&str, &str, i32) = ("GATE-CONS-01", "KnownAnswerMismatch", 8);
const PLANTED: (&str, &str, i32) = ("GATE-CONS-01", "PlantedCommitAccepted", 8);
// The refusals the ledger must give, compared by number: this gate checks them and emits none of them.
/// ConservationViolation.
const CONSERVATION: u16 = 226;
/// NonIdentifiable (an attribution without a separating measurement).
const NON_IDENTIFIABLE: u16 = 213;
/// QuantizationAsPhysicalResidual.
const ROUNDING_AS_PHYSICAL: u16 = 227;

/// The pass rule's number of fuzzed commits.
pub const COMMITS: u32 = 1_000_000;
/// The fixed seed of the fuzz, so a rerun writes the same record.
pub const SEED: u64 = 0xC0A5_0001_5EED_0001;
/// The code whose behaviour this gate checks; the record lists these files among its inputs.
pub const SOURCES: [&str; 11] = [
    "crates/fconc-ledger/src/conservation.rs",
    "crates/fconc-ledger/src/conservation/carbon.rs",
    "crates/fconc-ledger/src/conservation/checks.rs",
    "crates/fconc-ledger/src/conservation/chemistry.rs",
    "crates/fconc-ledger/src/conservation/model.rs",
    "crates/fconc-ledger/src/conservation/observations.rs",
    "crates/fconc-ledger/src/conservation/replay.rs",
    "crates/fconc-core/src/kiln.rs",
    "crates/fconc-core/src/water.rs",
    "crates/fconc-core/src/units/measure.rs",
    "crates/fconc-core/src/units/rational.rs",
];

/// The fuzz registry: species formulas.
const SPECIES: [(&str, &[(Element, u32)]); 7] = [
    ("CaCO3", &[(Element::Ca, 1), (Element::C, 1), (Element::O, 3)]),
    ("CaO", &[(Element::Ca, 1), (Element::O, 1)]),
    ("CO2", &[(Element::C, 1), (Element::O, 2)]),
    ("MgCO3", &[(Element::Mg, 1), (Element::C, 1), (Element::O, 3)]),
    ("MgO", &[(Element::Mg, 1), (Element::O, 1)]),
    ("H2O", &[(Element::H, 2), (Element::O, 1)]),
    ("CaOH2", &[(Element::Ca, 1), (Element::O, 2), (Element::H, 2)]),
];
/// The fuzz registry: reactions as `(id, [(species index, coefficient)])`; each closes every element.
const REACTIONS: [(&str, &[(usize, i32)]); 4] = [
    ("calcination", &[(0, -1), (1, 1), (2, 1)]),
    ("magnesite", &[(3, -1), (4, 1), (2, 1)]),
    ("slaking", &[(1, -1), (5, -1), (6, 1)]),
    ("carbonation", &[(6, -1), (2, -1), (0, 1), (5, 1)]),
];
/// Compartments. The last one is the plug: no generated flow ever fills it.
const COMPARTMENTS: [&str; 5] = ["kiln", "Gas", "Captured", "Stored", "plug"];
const PLUG: usize = 4;
/// Oracle amounts are integer ticks of 1/TICK mol.
const TICK: i128 = 2520;
/// A fresh ledger after this many accepted commits (the ledger caps one scenario at 4096 events).
const PER_LEDGER: u32 = 200;
/// Plan atomic weights in 10⁻⁴ g/mol (IR-22: Ca 40.078, C 12.0107, O 15.9994), and the second table that must fail.
const WEIGHTS: (i128, i128, i128) = (400_780, 120_107, 159_994);
const OTHER_WEIGHTS: (i128, i128, i128) = (400_780, 120_110, 159_990);
const AT_PLANT: Support = Support { spatial: Spatial::Plant, temporal: Temporal::Period };

type Outcome = Result<(), String>;
/// A stock as (compartment, species) indices into the fuzz registry.
pub(crate) type Key = (usize, usize);
/// A commit's closing stocks, in ticks.
pub(crate) type Closing = Vec<(Key, i128)>;

fn x<T>(v: fconc_core::units::Result<T>) -> Result<T, String> {
    v.map_err(|e| format!("refused {}: {}", e.code.number(), e.detail))
}

fn r(n: i128, d: i128) -> Result<Rational, String> {
    x(Rational::new(n, d))
}

fn hash(tag: u8, n: u64) -> ContentHash {
    let mut b = [0_u8; 32];
    b[0] = tag;
    b[1..9].copy_from_slice(&n.to_be_bytes());
    ContentHash(b)
}

fn key(compartment: &str, species: &str) -> StockKey {
    StockKey { compartment: compartment.to_owned(), species: species.to_owned() }
}

fn stock(compartment: &str, species: &str, moles: Rational) -> Stock {
    Stock { key: key(compartment, species), moles }
}

fn event(cause: ContentHash) -> Transition {
    Transition {
        cause,
        flows: vec![],
        transfers: vec![],
        reactions: vec![],
        closing: vec![],
        energy: vec![],
        deliveries: vec![],
        journals: vec![],
    }
}

fn transfer(species: &str, from: &str, to: &str, moles: Rational) -> Transfer {
    Transfer { species: species.to_owned(), from: from.to_owned(), to: to.to_owned(), moles }
}

fn flow(compartment: &str, species: &str, direction: Direction, moles: Rational) -> BoundaryFlow {
    BoundaryFlow {
        key: key(compartment, species),
        boundary: "plant-gate".to_owned(),
        direction,
        moles,
        evidence: hash(0xF1, 1),
    }
}

/// The fuzz chemistry (also the calcination and capture fixtures' registry).
fn chemistry() -> Result<Chemistry, String> {
    let (species, reactions) = registry();
    x(Chemistry::new(species, reactions))
}

/// The fuzz registry's species and reactions, also GATE-LEDGER-01's persisted opening.
pub(crate) fn registry() -> (Vec<Species>, Vec<Reaction>) {
    let species = SPECIES
        .iter()
        .map(|(id, atoms)| Species { id: (*id).to_owned(), atoms: atoms.iter().copied().collect() })
        .collect();
    let reactions = REACTIONS
        .iter()
        .map(|(id, rows)| Reaction {
            id: (*id).to_owned(),
            stoichiometry: rows.iter().map(|&(s, c)| (SPECIES[s].0.to_owned(), c)).collect(),
            enthalpy_claim: hash(0xE0, 1),
        })
        .collect();
    (species, reactions)
}

/// A rational rounded half-up to `places` decimals (the value must be nonnegative).
pub(crate) fn fixed(v: Rational, places: u32) -> String {
    let scale = 10_i128.pow(places);
    let q = (v.num() * scale * 2 + v.den()) / (2 * v.den());
    let (whole, frac) = (q / scale, q % scale);
    if places == 0 { whole.to_string() } else { format!("{whole}.{frac:0width$}", width = places as usize) }
}

// ---------------------------------------------------------------------------------------------------------------
// The fuzz.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Class {
    Balanced,
    Overdrawn,
    Moved,
    Parked,
    PlugTransfer,
    Dropped,
    Duplicated,
    ProductKept,
}

#[derive(Clone, Copy, Debug)]
enum Op {
    In(Key, i128),
    Out(Key, i128),
    Move(usize, usize, usize, i128),
    React(usize, usize, i128),
}

type Moves = BTreeMap<Key, [i128; 3]>;

fn movements(ops: &[Op]) -> Moves {
    let mut m = Moves::new();
    for op in ops {
        match *op {
            Op::In(k, a) => m.entry(k).or_default()[0] += a,
            Op::Out(k, a) => m.entry(k).or_default()[1] += a,
            Op::Move(s, from, to, a) => {
                m.entry((from, s)).or_default()[1] += a;
                m.entry((to, s)).or_default()[0] += a;
            }
            Op::React(rx, c, a) => {
                for &(s, coef) in REACTIONS[rx].1 {
                    m.entry((c, s)).or_default()[2] += i128::from(coef) * a;
                }
            }
        }
    }
    m
}

fn amount(rng: &mut Rng, available: i128) -> i128 {
    // Mostly within what is there; one in ten draws ignores the stock and may overdraw it.
    if available > 0 && rng.range(0, 9) > 0 { rng.range(1, available) } else { rng.range(1, 5000) }
}

fn ops(rng: &mut Rng, inv: &BTreeMap<Key, i128>) -> Vec<Op> {
    let held = |k: Key| inv.get(&k).copied().unwrap_or(0);
    let mut ops = Vec::new();
    for _ in 0..rng.range(1, 3) {
        let (c, s) = (rng.range(0, 3) as usize, rng.range(0, 6) as usize);
        ops.push(match rng.range(0, 3) {
            0 => Op::In((c, s), rng.range(1, 5000)),
            1 => Op::Out((c, s), amount(rng, held((c, s)))),
            2 => {
                let to = (c + rng.range(1, 3) as usize) % 4;
                Op::Move(s, c, to, amount(rng, held((c, s))))
            }
            _ => {
                let rx = rng.range(0, 3) as usize;
                let limit = REACTIONS[rx]
                    .1
                    .iter()
                    .filter(|(_, coef)| *coef < 0)
                    .map(|&(sp, coef)| held((c, sp)) / i128::from(-coef))
                    .min()
                    .unwrap_or(0);
                Op::React(rx, c, amount(rng, limit))
            }
        });
    }
    ops
}

/// One commit: its operations, its asserted closings and how it was built.
fn commit(rng: &mut Rng, inv: &BTreeMap<Key, i128>) -> (Vec<Op>, Vec<(Key, i128)>, Class) {
    let mut ops = ops(rng, inv);
    let m = movements(&ops);
    let held = |k: &Key| inv.get(k).copied().unwrap_or(0);
    let mut closing: Vec<(Key, i128)> = m.iter().map(|(k, v)| (*k, held(k) + v[0] - v[1] + v[2])).collect();
    let mut class = if closing.iter().any(|(_, v)| *v < 0) { Class::Overdrawn } else { Class::Balanced };
    let i = rng.range(0, closing.len() as i128 - 1) as usize;
    match rng.range(0, 11) {
        0 | 1 => {
            let d = rng.range(1, 500);
            closing[i].1 += if closing[i].1 >= d && rng.range(0, 1) == 0 { -d } else { d };
            class = Class::Moved;
        }
        2 if closing[i].1 > 0 => {
            let d = rng.range(1, closing[i].1);
            closing[i].1 -= d;
            closing.push(((PLUG, closing[i].0.1), d));
            class = Class::Parked;
        }
        3 => {
            let ((c, s), d) = (closing[i].0, rng.range(1, 500));
            ops.push(Op::Move(s, PLUG, c, d));
            closing[i].1 += d;
            closing.push(((PLUG, s), 0));
            class = Class::PlugTransfer;
        }
        4 => {
            closing.remove(i);
            class = Class::Dropped;
        }
        5 => {
            closing.push(closing[i]);
            class = Class::Duplicated;
        }
        6 => {
            if let Some(&Op::React(rx, c, _)) = ops.iter().find(|op| matches!(op, Op::React(..))) {
                let (s, _) = *REACTIONS[rx].1.iter().find(|(_, coef)| *coef > 0).unwrap_or(&(0, 1));
                if let Some(slot) = closing.iter_mut().find(|(k, _)| *k == (c, s)) {
                    let v = m[&(c, s)];
                    slot.1 = held(&(c, s)) + v[0] - v[1];
                    class = Class::ProductKept;
                }
            }
        }
        _ => {}
    }
    // Closing order carries no meaning.
    for j in (1..closing.len()).rev() {
        closing.swap(j, rng.range(0, j as i128) as usize);
    }
    (ops, closing, class)
}

/// The oracle: why the commit must be refused, or `None` when it balances.
fn oracle(inv: &BTreeMap<Key, i128>, m: &Moves, closing: &[(Key, i128)]) -> Option<&'static str> {
    let mut seen = BTreeMap::new();
    for (k, v) in closing {
        if *v < 0 {
            return Some("negative closing");
        }
        if seen.insert(*k, *v).is_some() {
            return Some("two closings for one stock");
        }
    }
    if !seen.keys().eq(m.keys()) {
        return Some("closings do not cover exactly the touched stocks");
    }
    for (k, v) in m {
        if inv.get(k).copied().unwrap_or(0) + v[0] - v[1] + v[2] != seen[k] {
            return Some("a stock does not close");
        }
    }
    None
}

fn mol(ticks: i128) -> Result<Rational, String> {
    r(ticks, TICK)
}

fn ticks(v: Rational) -> Option<i128> {
    let n = v.num().checked_mul(TICK)?;
    (n % v.den() == 0).then(|| n / v.den())
}

fn transition(cause: ContentHash, ops: &[Op], closing: &[(Key, i128)]) -> Result<Transition, String> {
    let mut t = event(cause);
    let name = |(c, s): Key| (COMPARTMENTS[c], SPECIES[s].0);
    for op in ops {
        match *op {
            Op::In(k, a) => t.flows.push(flow(name(k).0, name(k).1, Direction::Input, mol(a)?)),
            Op::Out(k, a) => t.flows.push(flow(name(k).0, name(k).1, Direction::Output, mol(a)?)),
            Op::Move(s, from, to, a) => {
                t.transfers.push(transfer(SPECIES[s].0, COMPARTMENTS[from], COMPARTMENTS[to], mol(a)?))
            }
            Op::React(rx, c, a) => t.reactions.push(ReactionExtent {
                reaction: REACTIONS[rx].0.to_owned(),
                compartment: COMPARTMENTS[c].to_owned(),
                moles: mol(a)?,
            }),
        }
    }
    for &(k, v) in closing {
        t.closing.push(stock(name(k).0, name(k).1, mol(v)?));
    }
    Ok(t)
}

fn index(k: &StockKey) -> Option<Key> {
    let c = COMPARTMENTS.iter().position(|c| *c == k.compartment)?;
    let s = SPECIES.iter().position(|(id, _)| *id == k.species)?;
    Some((c, s))
}

/// Differences between the ledger's audit of an accepted commit and the oracle's own balances.
fn compare(inv: &BTreeMap<Key, i128>, after: &BTreeMap<Key, i128>, m: &Moves, got: &TransitionAudit) -> Option<String> {
    let mut species = BTreeMap::new();
    for b in &got.species {
        let row = [b.opening, b.input, b.output, b.reaction_net, b.closing].map(ticks);
        species.insert(index(&b.key), row);
    }
    for (k, v) in m {
        let opening = inv.get(k).copied().unwrap_or(0);
        let want = [opening, v[0], v[1], v[2], after.get(k).copied().unwrap_or(0)].map(Some);
        if species.remove(&Some(*k)) != Some(want) {
            return Some(format!("species {:?}: ledger and oracle differ", (COMPARTMENTS[k.0], SPECIES[k.1].0)));
        }
    }
    if !species.is_empty() {
        return Some(format!("{} species rows the oracle did not touch", species.len()));
    }
    // Elements: opening and closing over every species in each touched compartment, flows in and out.
    let touched: BTreeSet<usize> = m.keys().map(|k| k.0).collect();
    let mut want: BTreeMap<(usize, Element), [i128; 4]> = BTreeMap::new();
    let mut add = |c: usize, s: usize, lane: usize, n: i128| {
        for &(e, atoms) in SPECIES[s].1 {
            want.entry((c, e)).or_default()[lane] += n * i128::from(atoms);
        }
    };
    for (lane, stocks) in [(0, inv), (3, after)] {
        for (&(c, s), &n) in stocks {
            if touched.contains(&c) {
                add(c, s, lane, n);
            }
        }
    }
    for (&(c, s), v) in m {
        add(c, s, 1, v[0]);
        add(c, s, 2, v[1]);
    }
    for ((c, e), v) in &want {
        if v[0] + v[1] - v[2] != v[3] {
            return Some(format!("the oracle's own element {} in {} does not close", e.symbol(), COMPARTMENTS[*c]));
        }
    }
    let mut seen = BTreeSet::new();
    for b in &got.elements {
        let c = COMPARTMENTS.iter().position(|c| *c == b.compartment);
        let row = [b.opening, b.input, b.output, b.closing].map(ticks);
        let w = c.and_then(|c| want.get(&(c, b.element))).copied().unwrap_or_default().map(Some);
        if row != w {
            return Some(format!("element {} in {}: ledger and oracle differ", b.element.symbol(), b.compartment));
        }
        seen.insert((c, b.element));
    }
    for ((c, e), v) in &want {
        if v.iter().any(|n| *n != 0) && !seen.contains(&(Some(*c), *e)) {
            return Some(format!("element {} in {} missing from the audit", e.symbol(), COMPARTMENTS[*c]));
        }
    }
    None
}

/// A ledger's nonzero stocks in ticks by key, or `None` off the tick grid or outside the registry.
pub(crate) fn nonzero(stocks: &[Stock]) -> Option<BTreeMap<Key, i128>> {
    let mut out = BTreeMap::new();
    for s in stocks {
        let n = ticks(s.moles)?;
        if n != 0 {
            out.insert(index(&s.key)?, n);
        }
    }
    Some(out)
}

#[derive(Default)]
struct Tally {
    rows: BTreeMap<Class, [u32; 3]>,
    oracle_balanced: u32,
    oracle_unbalanced: u32,
    ledgers: u32,
    problems: Vec<((&'static str, &'static str, i32), String)>,
    counts: BTreeMap<&'static str, u32>,
}

impl Tally {
    fn problem(&mut self, kind: (&'static str, &'static str, i32), detail: String) {
        let n = self.counts.entry(kind.1).or_default();
        *n += 1;
        if *n <= 5 {
            self.problems.push((kind, detail));
        }
    }
}

fn fresh(rng: &mut Rng, chem: &Chemistry) -> Result<(ConservedLedger, BTreeMap<Key, i128>), String> {
    let (stocks, inv) = opening(rng)?;
    Ok((x(ConservedLedger::new(chem.clone(), stocks))?, inv))
}

/// A seeded opening inventory, drawn as the fuzz draws it, with its nonzero stocks by key.
pub(crate) fn opening(rng: &mut Rng) -> Result<(Vec<Stock>, BTreeMap<Key, i128>), String> {
    let mut inv = BTreeMap::new();
    let mut opening = Vec::new();
    for (c, compartment) in COMPARTMENTS.iter().enumerate().take(PLUG) {
        for (s, (id, _)) in SPECIES.iter().enumerate() {
            if rng.range(0, 2) == 0 {
                let n = rng.range(0, 20_000);
                opening.push(stock(compartment, id, mol(n)?));
                if n != 0 {
                    inv.insert((c, s), n);
                }
            }
        }
    }
    Ok((opening, inv))
}

/// One seeded commit as the fuzz draws it, balanced or not, with its closing stocks; `n` names its cause.
pub(crate) fn seeded(rng: &mut Rng, inv: &BTreeMap<Key, i128>, n: u64) -> Result<(Transition, Closing), String> {
    let (ops, closing, _) = commit(rng, inv);
    Ok((transition(hash(0xC0, n + 1), &ops, &closing)?, closing))
}

/// The fuzz runs as this many fixed chunks, one thread each, so the record does not depend on the core count.
const CHUNKS: u32 = 16;

fn fuzz(seed: u64, commits: u32, apply: Apply<'_>) -> Result<Tally, String> {
    let per = commits.div_ceil(CHUNKS);
    let chunks: Vec<Result<Tally, String>> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..CHUNKS)
            .map(|k| {
                let (lo, hi) = ((k * per).min(commits), ((k + 1) * per).min(commits));
                // Each chunk has its own SplitMix stream, seeded from the gate's seed and the chunk index.
                let chunk_seed = Rng(seed ^ u64::from(k).wrapping_mul(0xD1B5_4A32_D192_ED03)).next_u64();
                scope.spawn(move || fuzz_chunk(chunk_seed, lo, hi, apply))
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap_or_else(|_| Err("a fuzz thread panicked".to_owned()))).collect()
    });
    let mut total = Tally::default();
    for chunk in chunks {
        let t = chunk?;
        for (class, row) in t.rows {
            for (sum, n) in total.rows.entry(class).or_default().iter_mut().zip(row) {
                *sum += n;
            }
        }
        total.oracle_balanced += t.oracle_balanced;
        total.oracle_unbalanced += t.oracle_unbalanced;
        total.ledgers += t.ledgers;
        for (kind, detail) in t.problems {
            if total.problems.iter().filter(|(k, _)| k.1 == kind.1).count() < 5 {
                total.problems.push((kind, detail));
            }
        }
        for (name, n) in t.counts {
            *total.counts.entry(name).or_default() += n;
        }
    }
    Ok(total)
}

/// Commits `lo..hi` of the fuzz, on fresh ledgers from `seed`.
fn fuzz_chunk(seed: u64, lo: u32, hi: u32, apply: Apply<'_>) -> Result<Tally, String> {
    let chem = chemistry()?;
    let mut rng = Rng(seed);
    let mut tally = Tally::default();
    if lo >= hi {
        return Ok(tally);
    }
    let (mut ledger, mut inv) = fresh(&mut rng, &chem)?;
    let mut accepted_here = 0;
    for n in lo..hi {
        if accepted_here >= PER_LEDGER {
            (ledger, inv) = fresh(&mut rng, &chem)?;
            tally.ledgers += 1;
            accepted_here = 0;
        }
        let (ops, closing, class) = commit(&mut rng, &inv);
        let m = movements(&ops);
        let verdict = oracle(&inv, &m, &closing);
        let row = tally.rows.entry(class).or_default();
        row[0] += 1;
        let t = transition(hash(0xC0, u64::from(n) + 1), &ops, &closing)?;
        match (apply(&mut ledger, &t), verdict) {
            (Ok(got), None) => {
                row[1] += 1;
                tally.oracle_balanced += 1;
                accepted_here += 1;
                let mut after = inv.clone();
                for &(k, v) in &closing {
                    if v == 0 {
                        after.remove(&k);
                    } else {
                        after.insert(k, v);
                    }
                }
                if let Some(why) = compare(&inv, &after, &m, &got) {
                    tally.problem(AUDIT, format!("commit {n} ({class:?}): {why}"));
                }
                inv = after;
            }
            (Ok(_), Some(why)) => {
                row[1] += 1;
                tally.oracle_unbalanced += 1;
                tally.problem(UNBALANCED, format!("commit {n} ({class:?}) was accepted, but {why}"));
                (ledger, inv) = fresh(&mut rng, &chem)?;
                tally.ledgers += 1;
                accepted_here = 0;
            }
            (Err(e), None) => {
                row[2] += 1;
                tally.oracle_balanced += 1;
                tally.problem(
                    REFUSED,
                    format!("commit {n} ({class:?}) balances but was refused {}: {}", e.code.number(), e.detail),
                );
            }
            (Err(e), Some(_)) => {
                row[2] += 1;
                tally.oracle_unbalanced += 1;
                if e.code.number() != CONSERVATION {
                    tally.problem(
                        CODE,
                        format!("commit {n} ({class:?}) refused {} ({}), not 226", e.code.number(), e.detail),
                    );
                }
                if nonzero(&ledger.inventory()).as_ref() != Some(&inv) {
                    tally.problem(ATOMIC, format!("commit {n} ({class:?}) was refused but the inventory moved"));
                    (ledger, inv) = fresh(&mut rng, &chem)?;
                    tally.ledgers += 1;
                    accepted_here = 0;
                }
            }
        }
    }
    tally.ledgers += 1;
    Ok(tally)
}

// ---------------------------------------------------------------------------------------------------------------
// Known answers and plants.

fn refused_226(ledger: &mut ConservedLedger, t: &Transition, what: &str) -> Outcome {
    let before = ledger.clone();
    match ledger.apply(t) {
        Ok(_) => Err(format!("{what} was accepted")),
        Err(e) if e.code.number() != CONSERVATION => {
            Err(format!("{what} refused {} ({}), not 226", e.code.number(), e.detail))
        }
        Err(_) if *ledger != before => Err(format!("{what} was refused but changed the ledger")),
        Err(_) => Ok(()),
    }
}

fn kg(moles: Rational, molar: i128) -> Result<Rational, String> {
    // g/mol in 10⁻⁴ units: kg = moles × molar / 10⁷.
    x(moles.checked_mul(r(molar, 10_000_000)?))
}

fn carbon_moles(ledger: &ConservedLedger) -> Result<Rational, String> {
    let mut total = Rational::ZERO;
    for s in ledger.inventory() {
        let atoms = SPECIES.iter().find(|(id, _)| *id == s.key.species).map_or(&[][..], |(_, a)| *a);
        if let Some(&(_, n)) = atoms.iter().find(|(e, _)| *e == Element::C) {
            total = x(total.checked_add(x(s.moles.checked_mul(Rational::integer(i128::from(n))))?))?;
        }
    }
    Ok(total)
}

fn closes(got: &TransitionAudit) -> Outcome {
    for b in &got.elements {
        if x(x(b.opening.checked_add(b.input))?.checked_sub(b.output))? != b.closing {
            return Err(format!("element {} in {} does not close in the audit", b.element.symbol(), b.compartment));
        }
    }
    Ok(())
}

/// The ledger halves of GATE-KILN-SPECIES-01's FX-KILN-CALC-01, -CAPTURE-01 and -BIAS-01: P3A §14.9 names the same
/// fixtures as FX-CONS-CALC-01, -CAPTURE-01 and -SCALE-01, so the kiln gate runs them again through this.
pub(crate) fn kiln_ledger_fixtures(lines: &mut Vec<String>) -> Outcome {
    let state = calc_01(lines)?;
    capture_01(&state, lines)?;
    scale_01(lines)
}

/// The calcination state shared by CALC, CAPTURE and the plug plants: 1,000 kg CaCO₃ calcined in the kiln.
struct Calcined {
    ledger: ConservedLedger,
    n: Rational,
}

/// All of `n` mol CaCO₃ in the kiln becomes CaO and CO₂.
fn calcination(n: Rational) -> Transition {
    let mut t = event(hash(0xCA, 1));
    t.reactions.push(ReactionExtent { reaction: "calcination".to_owned(), compartment: "kiln".to_owned(), moles: n });
    t.closing = vec![stock("kiln", "CaCO3", Rational::ZERO), stock("kiln", "CaO", n), stock("kiln", "CO2", n)];
    t
}

/// The plan's `ElementalCarbon` after `events`, as kilograms by state.
fn carbon_states(n: Rational, events: &[Transition]) -> Result<Vec<(CarbonState, Rational)>, String> {
    let origin = Co2Origin::Process { source: ProcessCarbon::RawCarbonate };
    let accounts = Accounts {
        period: "FX-CONS-CAPTURE-01".to_owned(),
        denominator: Co2Denominator::FacilityYear,
        origins: BTreeMap::from([("calcination".to_owned(), origin)]),
        states: BTreeMap::from([
            (key("kiln", "CaCO3"), CarbonState::Feed),
            (key("kiln", "CO2"), CarbonState::Gas),
            (key("Gas", "CO2"), CarbonState::Gas),
            (key("Captured", "CO2"), CarbonState::Captured),
            (key("Stored", "CO2"), CarbonState::Stored),
        ]),
    };
    let opening = [stock("kiln", "CaCO3", n)];
    let told = x(report(&chemistry()?, &opening, events, &accounts, hash(0xCF, 1)))?;
    Ok(told.states.into_iter().map(|row| (row.state, row.mass)).collect())
}

fn calcined(lines: &mut Vec<String>) -> Result<Calcined, String> {
    let (ca, c, o) = WEIGHTS;
    let n = r(10_000_000_000, ca + c + 3 * o)?; // 10⁶ g ÷ 100.0869 g/mol
    let mut ledger = x(ConservedLedger::new(chemistry()?, vec![stock("kiln", "CaCO3", n)]))?;
    let got = x(ledger.apply(&calcination(n)))?;
    closes(&got)?;
    let row = |e: Element| {
        got.elements.iter().find(|b| b.element == e && b.compartment == "kiln").map(|b| (b.opening, b.closing))
    };
    let three = x(n.checked_mul(Rational::integer(3)))?;
    if row(Element::C) != Some((n, n)) || row(Element::Ca) != Some((n, n)) || row(Element::O) != Some((three, three)) {
        return Err(format!(
            "calcination element rows: C {:?}, Ca {:?}, O {:?}",
            row(Element::C),
            row(Element::Ca),
            row(Element::O)
        ));
    }
    lines.push(format!("{} mol CaCO₃ calcined at extent 1: C, Ca and O close in the ledger's audit", fixed(n, 3)));
    Ok(Calcined { ledger, n })
}

/// FX-CONS-CALC-01: 1,000 kg CaCO₃ → 560.29 kg CaO + 439.71 kg CO₂, carbon 120.003 kg before and after; CO₂/CaO
/// 0.784799 (0.785, Eq. H-3); the ledger's moles at the plan's weights equal `fconc_core::kiln`'s masses exactly; a
/// second table (C 12.011, O 15.999) gives 120.007 kg and fails.
fn calc_01(lines: &mut Vec<String>) -> Result<Calcined, String> {
    let state = calcined(lines)?;
    let (ca, c, o) = WEIGHTS;
    let n = state.n;
    let (cao, co2, carbon) = (kg(n, ca + o)?, kg(n, c + 2 * o)?, kg(n, c)?);
    let kiln = x(x(CarbonateFeed::new(Rational::integer(1000), Rational::ZERO))?.calcine_and_capture(
        Rational::ONE,
        Rational::ZERO,
        Rational::ZERO,
    ))?;
    if (kiln.cao_kg, kiln.gross_co2_kg, kiln.stack_carbon_kg) != (cao, co2, carbon) {
        return Err(format!(
            "ledger moles × plan weights give CaO {cao:?}, CO₂ {co2:?}, C {carbon:?}; kiln.rs gives {:?}, {:?}, {:?}",
            kiln.cao_kg, kiln.gross_co2_kg, kiln.stack_carbon_kg
        ));
    }
    let ratio = x(co2.checked_div(cao))?;
    let got = [fixed(cao, 2), fixed(co2, 2), fixed(carbon, 3), fixed(ratio, 6), fixed(ratio, 3)];
    if got != ["560.29", "439.71", "120.003", "0.784799", "0.785"] {
        return Err(format!("CaO, CO₂, C, CO₂/CaO (6 and 3 places): {got:?}"));
    }
    let (oca, oc, oo) = OTHER_WEIGHTS;
    let other = fixed(r(1000 * oc, oca + oc + 3 * oo)?, 3);
    if other == got[2] {
        return Err(format!(
            "the second atomic-weight table also gives {other} kg carbon; the fixture cannot tell them apart"
        ));
    }
    lines.push(format!(
        "FX-CONS-CALC-01: {} kg CaO + {} kg CO₂ = 1000 kg; carbon {} kg before and after; CO₂/CaO {}, {} to three \
         places as in Eq. H-3; kiln.rs agrees exactly; the second table gives {other} kg carbon and fails",
        got[0], got[1], got[2], got[3], got[4]
    ));
    Ok(state)
}

/// FX-CONS-CAPTURE-01: CO₂ moves kiln → Gas → Captured → Stored; carbon is n mol after every step; stack CO₂ falls by
/// the captured mass (kiln.rs, capture 0.8); a planted transfer whose captured CO₂ vanishes refuses 226.
fn capture_01(state: &Calcined, lines: &mut Vec<String>) -> Outcome {
    let (_, c, o) = WEIGHTS;
    let n = state.n;
    let captured = x(n.checked_mul(r(4, 5)?))?;
    let stack = x(n.checked_sub(captured))?;
    let mut ledger = state.ledger.clone();
    let steps = [
        ("kiln", "Gas", n, (Rational::ZERO, n)),
        ("Gas", "Captured", captured, (stack, captured)),
        ("Captured", "Stored", captured, (Rational::ZERO, captured)),
    ];
    let mut events = vec![calcination(n)];
    let mut states = vec![carbon_states(n, &events)?];
    for (i, (from, to, moles, (left, arrived))) in steps.into_iter().enumerate() {
        if (from, to) == ("Gas", "Captured") {
            let mut deleted = event(hash(0xDE, 1));
            deleted.transfers.push(transfer("CO2", from, to, moles));
            deleted.closing = vec![stock(from, "CO2", left), stock(to, "CO2", Rational::ZERO)];
            refused_226(&mut ledger, &deleted, "the planted capture that deletes CO₂")?;
        }
        let mut t = event(hash(0xCC, i as u64 + 1));
        t.transfers.push(transfer("CO2", from, to, moles));
        t.closing = vec![stock(from, "CO2", left), stock(to, "CO2", arrived)];
        closes(&x(ledger.apply(&t))?)?;
        if carbon_moles(&ledger)? != n {
            return Err(format!("carbon is {:?} mol after {from} → {to}, not {n:?}", carbon_moles(&ledger)?));
        }
        events.push(t);
        states.push(carbon_states(n, &events)?);
    }
    // `ElementalCarbon` moves Gas → Captured → Stored (P2 §12.5).
    let (all, up, away) = (kg(n, c)?, kg(stack, c)?, kg(captured, c)?);
    let want = [
        vec![(CarbonState::Gas, all)],
        vec![(CarbonState::Gas, all)],
        vec![(CarbonState::Gas, up), (CarbonState::Captured, away)],
        vec![(CarbonState::Gas, up), (CarbonState::Stored, away)],
    ];
    if states != want {
        return Err(format!("ElementalCarbon by step {states:?}, not {want:?}"));
    }
    let gas = ledger.inventory().into_iter().find(|s| s.key == key("Gas", "CO2")).map(|s| s.moles);
    let stored = ledger.inventory().into_iter().find(|s| s.key == key("Stored", "CO2")).map(|s| s.moles);
    let kiln = x(x(CarbonateFeed::new(Rational::integer(1000), Rational::ZERO))?.calcine_and_capture(
        Rational::ONE,
        Rational::ZERO,
        r(4, 5)?,
    ))?;
    let (stack_kg, stored_kg) = (kg(stack, c + 2 * o)?, kg(captured, c + 2 * o)?);
    if gas != Some(stack)
        || stored != Some(captured)
        || (kiln.stack_co2_kg, kiln.stored_co2_kg) != (stack_kg, stored_kg)
    {
        return Err(format!(
            "Gas {gas:?} mol, Stored {stored:?} mol; kiln.rs stack {:?} kg, stored {:?} kg",
            kiln.stack_co2_kg, kiln.stored_co2_kg
        ));
    }
    if x(kiln.gross_co2_kg.checked_sub(kiln.stack_co2_kg))? != kiln.stored_co2_kg
        || x(kiln.stack_carbon_kg.checked_add(kiln.stored_carbon_kg))? != kg(n, c)?
    {
        return Err("kiln.rs: stack CO₂ does not fall by the stored mass, or carbon is not conserved".to_owned());
    }
    lines.push(format!(
        "FX-CONS-CAPTURE-01: kiln → Gas → Captured → Stored, carbon {} mol at every step; stack {} kg + stored {} kg \
         CO₂ (capture 0.8, kiln.rs exact); ElementalCarbon {} kg in the gas, then {} kg of it captured, then stored; \
         planted deletion refused 226",
        fixed(n, 3),
        fixed(stack_kg, 2),
        fixed(stored_kg, 2),
        fixed(all, 3),
        fixed(away, 3)
    ));
    Ok(())
}

/// The planted plug-account commits: a residual parked in a plug stock, and a plug transfer out of an empty plug.
fn plugs(state: &Calcined, lines: &mut Vec<String>) -> Outcome {
    let n = state.n;
    let residual = r(7, 1)?;
    let mut ledger = state.ledger.clone();
    let mut parked = event(hash(0x91, 1));
    parked.transfers.push(transfer("CO2", "kiln", "Gas", n));
    parked.closing = vec![
        stock("kiln", "CO2", Rational::ZERO),
        stock("Gas", "CO2", x(n.checked_sub(residual))?),
        stock("plug", "CO2", residual),
    ];
    refused_226(&mut ledger, &parked, "the commit that parks 7 mol CO₂ in a plug account")?;
    let mut drawn = event(hash(0x91, 2));
    drawn.transfers.push(transfer("CO2", "kiln", "Gas", n));
    drawn.transfers.push(transfer("CO2", "plug", "Gas", residual));
    drawn.closing = vec![
        stock("kiln", "CO2", Rational::ZERO),
        stock("Gas", "CO2", x(n.checked_add(residual))?),
        stock("plug", "CO2", Rational::ZERO),
    ];
    refused_226(&mut ledger, &drawn, "the commit that draws 7 mol CO₂ from an empty plug account")?;
    lines.push(
        "plug account: a residual parked in a plug stock and a draw on an empty plug both refused 226".to_owned(),
    );
    Ok(())
}

fn raw(v: Rational) -> Reading {
    Reading { raw: v, quantization: None }
}

fn observation(
    id: &str,
    unit: &str,
    opening: Rational,
    inputs: Vec<Reading>,
    outputs: Vec<Reading>,
    closing: Rational,
) -> Observation {
    Observation {
        id: id.to_owned(),
        support: "plant/month-1".to_owned(),
        unit: unit.to_owned(),
        evidence: hash(0x0B, 1),
        opening: raw(opening),
        inputs,
        outputs,
        closing: raw(closing),
        attribution: None,
    }
}

/// FX-CONS-SCALE-01: a +0.7% scale bias stays raw and yields a 7-unit physical residual (not a refusal); asking for its
/// cause refuses 213; a model transition that books the biased reading creates mass from nothing and refuses 226.
fn scale_01(lines: &mut Vec<String>) -> Outcome {
    let obs = observation(
        "FX-CONS-SCALE-01",
        "ug",
        Rational::ZERO,
        vec![raw(r(1007, 1)?)],
        vec![raw(r(1000, 1)?)],
        Rational::ZERO,
    );
    let got = x(audit(chemistry()?, vec![], &[], &[], std::slice::from_ref(&obs)))?;
    let res = got.observations.first().ok_or("no observation in the audit")?;
    let seven = r(7, 1)?;
    if res.observation != obs || res.raw_residual != seven || res.physical_residual != seven {
        return Err(format!(
            "raw kept {}, raw {:?}, physical {:?}",
            res.observation == obs,
            res.raw_residual,
            res.physical_residual
        ));
    }
    let mut guessed = obs;
    guessed.attribution = Some("scale drift".to_owned());
    match audit(chemistry()?, vec![], &[], &[], &[guessed]) {
        Err(e) if e.code.number() == NON_IDENTIFIABLE => {}
        other => return Err(format!("attributing the residual: {:?}", other.map(|_| ()).map_err(|e| e.code.number()))),
    }
    let mut ledger = x(ConservedLedger::new(chemistry()?, vec![]))?;
    let mut booked = event(hash(0x5C, 1));
    booked.flows.push(flow("kiln", "CaCO3", Direction::Input, r(1000, 1)?));
    booked.closing = vec![stock("kiln", "CaCO3", r(1007, 1)?)];
    refused_226(&mut ledger, &booked, "the transition that closes 1007 mol on a 1000 mol receipt")?;
    lines.push(
        "FX-CONS-SCALE-01: 1007 in, 1000 out kept raw, physical residual 7 (0.7%), attribution refused 213; the same \
         bias booked as a transition refused 226"
            .to_owned(),
    );
    Ok(())
}

fn batch(input: BatchWaterInput) -> Result<WaterBatch, String> {
    x(WaterBatch::new(input, UptakeTiming::Immediate))
}

fn sources() -> Result<BatchWaterInput, String> {
    Ok(BatchWaterInput {
        cementitious_kg: Rational::integer(400),
        metered_kg: Some(Rational::integer(150)),
        ice_kg: Some(Rational::ZERO),
        admixture_water_kg: Some(Rational::ZERO),
        wash_water_kg: Some(Rational::ZERO),
        wash_solids_kg: Some(Rational::ZERO),
        aggregates: vec![AggregateMoisture {
            oven_dry_kg: Rational::integer(1500),
            moisture: r(2, 100)?,
            absorption: r(2, 100)?,
        }],
    })
}

/// Custody of one batch's water as an observation: no physical residual (227 never opens).
fn no_residual(id: &str, before: Rational, after: Rational) -> Outcome {
    let obs = observation(id, "kg", before, vec![], vec![], after);
    let got = x(audit(chemistry()?, vec![], &[], &[], &[obs]))?;
    match got.observations.first() {
        Some(o) if o.physical_residual == Rational::ZERO => Ok(()),
        o => Err(format!("{id}: physical residual {:?}", o.map(|o| o.physical_residual))),
    }
}

/// FX-WATER-01..03 (§8.5) and the runtime half of FX-CONS-WATERDIM-01.
fn water(lines: &mut Vec<String>) -> Outcome {
    // 01: drying lowers the free-water ratio; the dosage does not improve.
    let mut dry = batch(sources()?)?;
    let (dose, total, free) = (x(dry.dosage_wcm())?, dry.total_water_kg(), dry.phases().mobile_kg);
    x(dry.transfer(WaterTransfer::Evaporate, Rational::integer(20)))?;
    if dry.phases().mobile_kg >= free || x(dry.dosage_wcm())? != dose || x(dry.phases().total_water_kg())? != total {
        return Err(format!(
            "FX-WATER-01: free {:?} → {:?}, dosage {dose:?} → {:?}",
            free,
            dry.phases().mobile_kg,
            dry.dosage_wcm()
        ));
    }
    no_residual("FX-WATER-01", total, x(dry.phases().total_water_kg())?)?;
    // 02: binding 10 kg leaves total water unchanged to the µg.
    let mut bound = batch(sources()?)?;
    x(bound.transfer(WaterTransfer::Bind, Rational::integer(10)))?;
    let after = x(bound.phases().total_water_kg())?;
    if after != total || bound.phases().bound_kg != Rational::integer(10) {
        return Err(format!("FX-WATER-02: total {total:?} → {after:?}, bound {:?}", bound.phases().bound_kg));
    }
    no_residual("FX-WATER-02", total, after)?;
    // 03: two 150 kg metered batches, one with 2% recycled-water solids, one with a dry lightweight lot.
    let mut solids = sources()?;
    solids.wash_solids_kg = Some(Rational::integer(3));
    let mut light = sources()?;
    light.aggregates.push(AggregateMoisture {
        oven_dry_kg: Rational::integer(200),
        moisture: Rational::ZERO,
        absorption: r(10, 100)?,
    });
    let (a, b) = (batch(solids)?, batch(light)?);
    if a.dosage_wcm() == b.dosage_wcm() || a.phases() == b.phases() {
        return Err(format!(
            "FX-WATER-03: dosage {:?} vs {:?}; states equal {}",
            a.dosage_wcm(),
            b.dosage_wcm(),
            a.phases() == b.phases()
        ));
    }
    no_residual("FX-WATER-03", a.total_water_kg(), x(a.phases().total_water_kg())?)?;
    no_residual("FX-WATER-03", b.total_water_kg(), x(b.phases().total_water_kg())?)?;
    // WATERDIM, runtime half: W_admitted ≤ r_max × M_cm in mass.
    let mass = |n: i128, m: Material, s: MoistureState| -> Result<Quantity<Mass>, String> {
        x(Quantity::from_units(n, "kg", x(MassBasis::new(m, s, AT_PLANT))?))
    };
    let dosage = WaterDosage {
        water: mass(150, Material::Water, MoistureState::AsBatched)?,
        cementitious: mass(400, Material::Cement, MoistureState::OvenDry)?,
    };
    let (at, under) = (x(dosage.within(r(375, 1000)?))?, x(dosage.within(r(37, 100)?))?);
    if (at, under) != (true, false) {
        return Err(format!("FX-CONS-WATERDIM-01: 150 kg ≤ 0.375 × 400 kg is {at}; ≤ 0.37 × 400 kg is {under}"));
    }
    lines.push(format!(
        "FX-WATER-01..03: drying lowers free water {} → {} kg at dosage {}; binding 10 kg keeps {} kg; recycled solids \
         and a dry lightweight lot give dosages {} and {}; no physical residual in any; FX-CONS-WATERDIM-01 runtime: \
         150 kg ≤ 0.375 × 400 kg true, ≤ 0.37 × 400 kg false",
        fixed(free, 0),
        fixed(dry.phases().mobile_kg, 0),
        fixed(dose, 3),
        fixed(total, 0),
        fixed(x(a.dosage_wcm())?, 3),
        fixed(x(b.dosage_wcm())?, 3)
    ));
    Ok(())
}

/// FX-QTY-ALLOC-01 and FX-QTY-MOIST-01 through the observation audit: the parts and the receipted conversions close
/// with no physical residual, and the moisture audit with one receipt left unlinked refuses 227.
fn qty(lines: &mut Vec<String>) -> Outcome {
    let third = exact::Rational::new(1, 3).map_err(|e| format!("{e:?}"))?;
    let weights: Vec<(String, exact::Rational)> = ["a", "b", "c"].iter().map(|k| ((*k).to_owned(), third)).collect();
    let parts = apportion(1, &weights, "FX-QTY-ALLOC-01").map_err(|e| format!("{e:?}"))?;
    verify_allocation(1, &weights, "FX-QTY-ALLOC-01", &parts).map_err(|e| format!("{e:?}"))?;
    let outs: Vec<Reading> = parts.iter().map(|p| raw(Rational::integer(p.event.output))).collect();
    let alloc = observation("FX-QTY-ALLOC-01", "ug", Rational::ZERO, vec![raw(Rational::ONE)], outs, Rational::ZERO);
    let got = x(audit(chemistry()?, vec![], &[], &[], &[alloc]))?;
    if got.observations.first().map(|o| o.physical_residual) != Some(Rational::ZERO) {
        return Err(format!(
            "FX-QTY-ALLOC-01: physical residual {:?}",
            got.observations.first().map(|o| o.physical_residual)
        ));
    }
    let wet = Rational::integer(1_000_000_000_000);
    let dry = x(wet.checked_mul(r(100, 106)?))?;
    let water = x(wet.checked_sub(dry))?;
    let receipt = |op: &str, input: Rational| -> Result<Quantization, String> {
        let q = x(quantize_half_even(input, Resolution { quantum: 1 }))?;
        Ok(Quantization {
            operation: op.to_owned(),
            cause: hash(0x0A, 1),
            unit: "ug".to_owned(),
            input,
            quantum: 1,
            output: q.output,
            residual: x(Rational::integer(q.output).checked_sub(input))?,
        })
    };
    let (d, w) = (receipt("FX-QTY-MOIST-01:dry", dry)?, receipt("FX-QTY-MOIST-01:water", water)?);
    if (d.output, d.residual, w.residual) != (943_396_226_415, r(-5, 53)?, r(5, 53)?) {
        return Err(format!("FX-QTY-MOIST-01: dry {} µg, residuals {:?} and {:?}", d.output, d.residual, w.residual));
    }
    let linked = |op: &str, out: i128| Reading { raw: Rational::integer(out), quantization: Some(op.to_owned()) };
    let mut moist = observation(
        "FX-QTY-MOIST-01",
        "ug",
        Rational::ZERO,
        vec![raw(wet)],
        vec![linked(&d.operation, d.output), linked(&w.operation, w.output)],
        Rational::ZERO,
    );
    let receipts = [d.clone(), w.clone()];
    let got = x(audit(chemistry()?, vec![], &[], &receipts, std::slice::from_ref(&moist)))?;
    match got.observations.first() {
        Some(o) if o.physical_residual == Rational::ZERO && o.quantization_contribution == Rational::ZERO => {}
        o => return Err(format!("FX-QTY-MOIST-01: {:?}", o.map(|o| (o.raw_residual, o.physical_residual)))),
    }
    moist.outputs[1].quantization = None;
    match audit(chemistry()?, vec![], &[], &receipts, &[moist]) {
        Err(e) if e.code.number() == ROUNDING_AS_PHYSICAL => {}
        other => {
            return Err(format!(
                "FX-QTY-MOIST-01 with the water receipt unlinked: {:?}",
                other.map(|_| ()).map_err(|e| e.code.number())
            ));
        }
    }
    lines.push(format!(
        "FX-QTY-ALLOC-01 parts {:?} close with no physical residual; FX-QTY-MOIST-01 dry {} µg (−5/53) + water {} µg \
         (+5/53) = 10¹² µg, no physical residual; the water receipt unlinked refuses 227",
        parts.iter().map(|p| p.event.output).collect::<Vec<_>>(),
        d.output,
        w.output
    ));
    Ok(())
}

/// How the fuzz applies a commit: `ConservedLedger::apply` in the gate, a sabotaged ledger in the planted record.
pub type Apply<'a> =
    &'a (dyn Fn(&mut ConservedLedger, &Transition) -> fconc_core::units::Result<TransitionAudit> + Sync);

/// Runs the M0 leg: the fuzz over `commits` seeded commits, then the known answers and plants. Every failure is a
/// violation in the run.
#[must_use]
pub fn check_cons(seed: u64, commits: u32) -> CheckRun {
    check_cons_with(seed, commits, &|ledger, t| ledger.apply(t))
}

/// [`check_cons`] with the fuzz's commits applied by `apply` (the known answers always use the real ledger).
#[must_use]
pub fn check_cons_with(seed: u64, commits: u32, apply: Apply<'_>) -> CheckRun {
    let mut run = CheckRun::default();
    run.steps.push((
        "fuzz".to_owned(),
        format!("{commits} seeded commits against fconc_ledger::conservation::ConservedLedger"),
    ));
    match fuzz(seed, commits, apply) {
        Err(e) => run.violations.push(violation(KNOWN, format!("the fuzz could not run: {e}"))),
        Ok(t) => {
            let refused = |c: Class| t.rows.get(&c).map_or(0, |r| r[2]);
            let accepted = |c: Class| t.rows.get(&c).map_or(0, |r| r[1]);
            let unbalanced_accepted = t.counts.get(UNBALANCED.1).copied().unwrap_or(0);
            let balanced_refused = t.counts.get(REFUSED.1).copied().unwrap_or(0);
            run.arith.push((
                "fuzz".to_owned(),
                format!(
                    "{commits} commits, seed {seed:#018x}, {} ledgers: the oracle finds {} balanced, {} not; \
                     unbalanced accepted {unbalanced_accepted}, balanced refused {balanced_refused}; pass rule: 0 and \
                     0, every refusal 226, inventory unchanged after each refusal, 0 audit differences",
                    t.ledgers, t.oracle_balanced, t.oracle_unbalanced
                ),
            ));
            for (class, row) in &t.rows {
                run.arith.push((
                    format!("fuzz {class:?}"),
                    format!("{class:?}: built {}, accepted {}, refused {}", row[0], accepted(*class), refused(*class)),
                ));
            }
            for (kind, detail) in t.problems {
                run.violations.push(violation(kind, detail));
            }
            for (name, n) in &t.counts {
                if *n > 5 {
                    run.arith.push((format!("fuzz problems {name}"), format!("{n} in all (first 5 listed)")));
                }
            }
        }
    }
    let mut lines = Vec::new();
    match calc_01(&mut lines) {
        Err(e) => run.violations.push(violation(KNOWN, format!("FX-CONS-CALC-01: {e}"))),
        Ok(state) => {
            if let Err(e) = capture_01(&state, &mut lines) {
                let kind = if e.contains("planted") { PLANTED } else { KNOWN };
                run.violations.push(violation(kind, format!("FX-CONS-CAPTURE-01: {e}")));
            }
            if let Err(e) = plugs(&state, &mut lines) {
                run.violations.push(violation(PLANTED, e));
            }
        }
    }
    if let Err(e) = scale_01(&mut lines) {
        let kind = if e.contains("transition") { PLANTED } else { KNOWN };
        run.violations.push(violation(kind, format!("FX-CONS-SCALE-01: {e}")));
    }
    if let Err(e) = water(&mut lines) {
        run.violations.push(violation(KNOWN, e));
    }
    if let Err(e) = qty(&mut lines) {
        run.violations.push(violation(KNOWN, e));
    }
    run.steps.push(("known answers".to_owned(), format!("{} fixture lines", lines.len())));
    for (i, line) in lines.into_iter().enumerate() {
        run.arith.push((format!("known {}", i + 1), line));
    }
    run.arith.push((
        "not built".to_owned(),
        "the M1 kernel leg (BD-085). FX-CONS-WATERDIM-01's compile-time half is a pair of doc tests of \
         xtask/src/cons_gate.rs, not part of this record"
            .to_owned(),
    ));
    run
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_oracle_and_the_ledger_agree_on_a_short_fuzz() {
        let t = fuzz(SEED, 3000, &|ledger, t| ledger.apply(t)).unwrap();
        assert!(t.problems.is_empty(), "{:?}", t.problems);
        assert!(
            t.oracle_balanced > 600 && t.oracle_unbalanced > 600,
            "{} / {}",
            t.oracle_balanced,
            t.oracle_unbalanced
        );
        for class in
            [Class::Moved, Class::Parked, Class::PlugTransfer, Class::Dropped, Class::Duplicated, Class::ProductKept]
        {
            assert!(t.rows.get(&class).is_some_and(|r| r[2] > 0), "{class:?} never refused");
        }
    }

    #[test]
    fn fixed_rounds_half_up() {
        assert_eq!(fixed(Rational::new(560_774_000, 1_000_869).unwrap(), 2), "560.29");
        assert_eq!(fixed(Rational::new(1, 8).unwrap(), 2), "0.13");
        assert_eq!(fixed(Rational::new(7, 1).unwrap(), 0), "7");
        assert_eq!(fixed(Rational::new(1, 1000).unwrap(), 3), "0.001");
    }
}
