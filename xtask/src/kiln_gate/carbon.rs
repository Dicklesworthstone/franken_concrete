//! The carbon records of GATE-KILN-SPECIES-01: `fconc_ledger::conservation::carbon` (plan P3A §14.4 and §14.9, P3C
//! §24.4).
//!
//! - The two records have exactly the fields that P3C §24.4 gives them, and take exactly its five directions.
//! - Seeded kilns burn limestone, coal and a part-biogenic waste fuel in two rounds, with a capture before and after the
//!   second. Every reported kilogram must equal this module's own sum. Every record must survive being written and read
//!   again, and the carbon of all states must be the carbon that went in.
//! - FX-KILN-CALC-01 and FX-KILN-CAPTURE-01 through the records must agree with `fconc_core::kiln`.
//! - Scenarios and records that name no origin, lose carbon or contradict themselves are planted and must be refused.

use std::collections::{BTreeMap, BTreeSet};

use fconc_core::blake3::ContentHash;
use fconc_core::gaterec::json::Json;
use fconc_core::kiln::CarbonateFeed;
use fconc_core::units::balance::Element;
use fconc_core::units::measure::{Co2Denominator, Co2Origin, OriginShare, ProcessCarbon};
use fconc_core::units::{Rational, UnitError};
use fconc_ledger::conservation::carbon::{Accounts, CarbonReport, CarbonState, ElementalCarbon, SpeciesMass, report};
use fconc_ledger::conservation::{
    BoundaryFlow, Chemistry, Direction, Reaction, ReactionExtent, Species, Stock, StockKey, Transfer, Transition,
};

use super::super::cons_gate::fixed;
use super::super::units_gate::Rng;
use super::super::{CheckRun, violation};
use super::{ACCEPTED, C, CALCITE, CLOSURE, CO2, CODE, DIFFERS, KNOWN, add, mul, r, scale, sub, x};

const RECORD: (&str, &str, i32) = ("GATE-KILN-SPECIES-01", "CarbonRecordDiverges", 8);
/// Where the plan defines the two records.
pub const RECORDS: &str = "planning/plan_parts/P3C.md";

/// `carbon::report` in the gate; a sabotaged one in a planted record.
pub type Report<'a> =
    &'a dyn Fn(&Chemistry, &[Stock], &[Transition], &Accounts, ContentHash) -> fconc_core::units::Result<CarbonReport>;

const REACTIONS: [(&str, &[(&str, i32)]); 3] = [
    ("calcination", &[("CaCO3", -1), ("CaO", 1), ("CO2", 1)]),
    ("burn-coal", &[("C-coal", -1), ("O2", -1), ("CO2", 1)]),
    ("burn-waste", &[("C-waste", -1), ("O2", -1), ("CO2", 1)]),
];
const ORIGINS: [&str; 3] = ["process_raw_carbonate", "fossil_fuel", "biogenic_fuel"];

fn chemistry() -> Result<Chemistry, String> {
    use Element::{C, Ca, O};
    let formulas: [(&str, &[(Element, u32)]); 6] = [
        ("CaCO3", &[(Ca, 1), (C, 1), (O, 3)]),
        ("CaO", &[(Ca, 1), (O, 1)]),
        ("CO2", &[(C, 1), (O, 2)]),
        ("C-coal", &[(C, 1)]),
        ("C-waste", &[(C, 1)]),
        ("O2", &[(O, 2)]),
    ];
    let species =
        formulas.iter().map(|(id, atoms)| Species { id: (*id).to_owned(), atoms: atoms.iter().copied().collect() });
    let reactions = REACTIONS.iter().map(|(id, row)| Reaction {
        id: (*id).to_owned(),
        stoichiometry: row.iter().map(|(name, times)| ((*name).to_owned(), *times)).collect(),
        enthalpy_claim: ContentHash([0xE7; 32]),
    });
    x(Chemistry::new(species.collect(), reactions.collect()))
}

fn key(place: &str, species: &str) -> StockKey {
    StockKey { compartment: place.to_owned(), species: species.to_owned() }
}

/// What the scenarios say about their carbon. `biogenic` is that share of the waste fuel, in thousandths.
fn accounts(biogenic: i128) -> Result<Accounts, String> {
    let waste = x(Co2Origin::mixed(vec![
        OriginShare { origin: Co2Origin::FossilFuel, share: r(1_000 - biogenic, 1_000)? },
        OriginShare { origin: Co2Origin::BiogenicFuel, share: r(biogenic, 1_000)? },
    ]))?;
    let limestone = Co2Origin::Process { source: ProcessCarbon::RawCarbonate };
    let states = [
        ("kiln", "CaCO3", CarbonState::Feed),
        ("kiln", "C-coal", CarbonState::Feed),
        ("kiln", "C-waste", CarbonState::Feed),
        ("kiln", "CO2", CarbonState::Gas),
        ("clinker", "CaCO3", CarbonState::Clinker),
        ("dust", "CaCO3", CarbonState::Product { stream: "ckd".to_owned() }),
        ("plant", "CO2", CarbonState::Captured),
        ("well", "CO2", CarbonState::Stored),
    ];
    Ok(Accounts {
        period: "one kiln run".to_owned(),
        denominator: Co2Denominator::PerTonneClinker,
        origins: [("calcination", limestone), ("burn-coal", Co2Origin::FossilFuel), ("burn-waste", waste)]
            .into_iter()
            .map(|(reaction, origin)| (reaction.to_owned(), origin))
            .collect(),
        states: states.into_iter().map(|(place, species, state)| (key(place, species), state)).collect(),
    })
}

type Move = (&'static str, &'static str, &'static str, Rational);

/// A scenario whose closing stocks this module adds up itself.
#[derive(Clone)]
struct Kiln {
    held: BTreeMap<(&'static str, &'static str), Rational>,
    opening: Vec<Stock>,
    events: Vec<Transition>,
}

impl Kiln {
    fn new(opening: &[(&'static str, Rational)]) -> Self {
        Self {
            held: opening.iter().map(|(species, moles)| (("kiln", *species), *moles)).collect(),
            opening: opening
                .iter()
                .map(|(species, moles)| Stock { key: key("kiln", species), moles: *moles })
                .collect(),
            events: Vec::new(),
        }
    }

    /// Adds an event with reactions in the kiln, transfers `(species, from, to, moles)` and CO₂ that leaves a place.
    fn event(
        &mut self,
        reactions: &[(&str, Rational)],
        moves: &[Move],
        out: &[(&'static str, Rational)],
    ) -> Result<ContentHash, String> {
        let number = u8::try_from(self.events.len() + 1).map_err(|e| e.to_string())?;
        let cause = ContentHash([number; 32]);
        let mut changes: Vec<((&'static str, &'static str), Rational)> = Vec::new();
        for (name, extent) in reactions {
            let (_, row) = REACTIONS.iter().find(|(id, _)| id == name).ok_or("no such reaction")?;
            for (species, times) in *row {
                changes.push((("kiln", *species), mul(*extent, Rational::integer(i128::from(*times)))?));
            }
        }
        for (species, from, to, moles) in moves {
            changes.push(((*from, *species), sub(Rational::ZERO, *moles)?));
            changes.push(((*to, *species), *moles));
        }
        for (place, moles) in out {
            changes.push(((*place, "CO2"), sub(Rational::ZERO, *moles)?));
        }
        let mut touched = BTreeSet::new();
        for (stock, change) in changes {
            let before = self.held.get(&stock).copied().unwrap_or(Rational::ZERO);
            self.held.insert(stock, add(before, change)?);
            touched.insert(stock);
        }
        self.events.push(Transition {
            cause,
            flows: out
                .iter()
                .map(|(place, moles)| BoundaryFlow {
                    key: key(place, "CO2"),
                    boundary: "air".to_owned(),
                    direction: Direction::Output,
                    moles: *moles,
                    evidence: cause,
                })
                .collect(),
            transfers: moves
                .iter()
                .map(|(species, from, to, moles)| Transfer {
                    species: (*species).to_owned(),
                    from: (*from).to_owned(),
                    to: (*to).to_owned(),
                    moles: *moles,
                })
                .collect(),
            reactions: reactions
                .iter()
                .map(|(name, extent)| ReactionExtent {
                    reaction: (*name).to_owned(),
                    compartment: "kiln".to_owned(),
                    moles: *extent,
                })
                .collect(),
            closing: touched
                .into_iter()
                .map(|(place, species)| Stock { key: key(place, species), moles: self.held[&(place, species)] })
                .collect(),
            energy: Vec::new(),
            deliveries: Vec::new(),
            journals: Vec::new(),
        });
        Ok(cause)
    }

    fn report(&self, by: Report<'_>, accounts: &Accounts) -> Result<fconc_core::units::Result<CarbonReport>, String> {
        Ok(by(&chemistry()?, &self.opening, &self.events, accounts, ContentHash([0xA5; 32])))
    }
}

/// Moles of CO₂ from limestone, fossil and biogenic carbon.
type Mix = [Rational; 3];

fn take(pool: &mut Mix, moles: Rational) -> Result<Mix, String> {
    let held = add(add(pool[0], pool[1])?, pool[2])?;
    let mut taken = [Rational::ZERO; 3];
    for (part, out) in pool.iter_mut().zip(&mut taken) {
        *out = x(mul(*part, moles)?.checked_div(held))?;
        *part = sub(*part, *out)?;
    }
    Ok(taken)
}

fn pour(pool: &mut Mix, more: &Mix) -> Result<(), String> {
    for (part, moles) in pool.iter_mut().zip(more) {
        *part = add(*part, *moles)?;
    }
    Ok(())
}

/// `[direction, origin, event, numerator, denominator]` of one record.
type Row = [String; 5];

/// What a scenario must report: its flows in any order, its states, and all of its carbon in kilograms.
struct Expected {
    flows: BTreeSet<Row>,
    states: BTreeMap<String, Rational>,
    total: Rational,
}

fn expect(flows: &mut BTreeSet<Row>, dir: &str, event: ContentHash, mix: &Mix) -> Result<(), String> {
    for (origin, moles) in ORIGINS.iter().zip(mix).filter(|(_, moles)| **moles != Rational::ZERO) {
        let kg = scale(*moles, CO2, 10_000_000)?;
        flows.insert([
            dir.to_owned(),
            (*origin).to_owned(),
            event.to_hex(),
            kg.num().to_string(),
            kg.den().to_string(),
        ]);
    }
    Ok(())
}

/// `v` times a seeded share strictly between 0 and 1, in thousandths.
fn part(rng: &mut Rng, v: Rational) -> Result<Rational, String> {
    scale(v, rng.range(1, 999), 1_000)
}

/// One seeded kiln run with what it must report.
fn seeded(rng: &mut Rng) -> Result<(Kiln, Accounts, Expected), String> {
    let n = Rational::integer;
    let [stone, coal, waste] = [rng.range(100, 20_000), rng.range(10, 10_000), rng.range(1, 3_000)];
    let biogenic = rng.range(1, 999);
    let first = [rng.range(1, stone / 2), rng.range(1, coal / 2)];
    let second = [rng.range(1, stone - first[0] - 2), coal - first[1]];
    let left = stone - first[0] - second[0];
    let dust = rng.range(1, left - 1);
    let mut kiln =
        Kiln::new(&[("CaCO3", n(stone)), ("C-coal", n(coal)), ("C-waste", n(waste)), ("O2", n(coal + waste))]);
    let mut flows = BTreeSet::new();
    let (mut gas, mut held) = ([n(first[0]), n(first[1]), Rational::ZERO], [Rational::ZERO; 3]);

    kiln.event(&[("calcination", n(first[0])), ("burn-coal", n(first[1]))], &[], &[])?;
    let early = part(rng, n(first[0] + first[1]))?;
    let event = kiln.event(&[], &[("CO2", "kiln", "plant", early)], &[])?;
    let taken = take(&mut gas, early)?;
    expect(&mut flows, "captured", event, &taken)?;
    pour(&mut held, &taken)?;

    let burnt = [("calcination", n(second[0])), ("burn-coal", n(second[1])), ("burn-waste", n(waste))];
    kiln.event(&burnt, &[], &[])?;
    let fossil = add(n(second[1]), r(waste * (1_000 - biogenic), 1_000)?)?;
    pour(&mut gas, &[n(second[0]), fossil, r(waste * biogenic, 1_000)?])?;

    let there = sub(n(first[0] + first[1] + second[0] + second[1] + waste), early)?;
    let late = part(rng, there)?;
    let emitted = sub(there, late)?;
    let caught = add(early, late)?;
    let stored = part(rng, caught)?;
    let leaked = part(rng, sub(caught, stored)?)?;
    let event = kiln.event(
        &[],
        &[("CO2", "kiln", "plant", late), ("CO2", "plant", "well", stored)],
        &[("kiln", emitted), ("plant", leaked)],
    )?;
    let taken = take(&mut gas, late)?;
    expect(&mut flows, "captured", event, &taken)?;
    pour(&mut held, &taken)?;
    expect(&mut flows, "stored", event, &take(&mut held, stored)?)?;
    expect(&mut flows, "emitted", event, &take(&mut gas, emitted)?)?;
    expect(&mut flows, "leaked", event, &take(&mut held, leaked)?)?;

    let solids = [("CaCO3", "kiln", "clinker", n(left - dust)), ("CaCO3", "kiln", "dust", n(dust))];
    kiln.event(&[], &solids, &[])?;
    let states = [
        ("clinker", n(left - dust)),
        ("gas", add(emitted, leaked)?),
        ("captured", sub(sub(caught, stored)?, leaked)?),
        ("stored", stored),
        ("product:ckd", n(dust)),
    ];
    let states = states
        .into_iter()
        .map(|(name, moles)| Ok((name.to_owned(), scale(moles, C, 10_000_000)?)))
        .collect::<Result<_, String>>()?;
    let total = scale(n(stone + coal + waste), C, 10_000_000)?;
    Ok((kiln, accounts(biogenic)?, Expected { flows, states, total }))
}

fn at<'a>(value: &'a Json, path: &[&str]) -> &'a str {
    let found = path.iter().try_fold(value, |inner, name| inner.get(name));
    match found {
        Some(Json::Str(text)) => text,
        _ => "",
    }
}

/// Writes a record as text and reads the text back.
fn again(record: &Json) -> Result<Json, String> {
    Json::parse(&record.encode()).map_err(|e| format!("a carbon record is not JSON: {e}"))
}

/// The first difference between a report and what it must say.
fn difference(got: &CarbonReport, want: &Expected) -> Result<Option<String>, String> {
    let mut rows = BTreeSet::new();
    for flow in &got.flows {
        let json = again(&flow.to_json())?;
        if x(SpeciesMass::from_json(&json))? != *flow {
            return Ok(Some(format!("{flow:?} is not what its own text says")));
        }
        let row = [
            at(&json, &["dir"]),
            at(&json, &["origin"]),
            at(&json, &["evidence"]),
            at(&json, &["mass", "numerator"]),
            at(&json, &["mass", "denominator"]),
        ];
        if !rows.insert(row.map(str::to_owned)) {
            return Ok(Some(format!("{row:?} is reported twice")));
        }
    }
    if let Some(row) = rows.symmetric_difference(&want.flows).next() {
        let whose = if rows.contains(row) { "reported and not expected" } else { "expected and not reported" };
        return Ok(Some(format!("{row:?} is {whose}")));
    }
    let mut states = BTreeMap::new();
    for state in &got.states {
        let json = again(&state.to_json())?;
        if x(ElementalCarbon::from_json(&json))? != *state {
            return Ok(Some(format!("{state:?} is not what its own text says")));
        }
        states.insert(at(&json, &["state"]).to_owned(), state.mass);
    }
    if states != want.states {
        return Ok(Some(format!("the carbon is in {states:?}, not {:?}", want.states)));
    }
    Ok(None)
}

/// Whether the carbon of all states is the carbon that went in.
fn closes(got: &CarbonReport, want: Rational) -> Result<bool, String> {
    let sum = got.states.iter().try_fold(Rational::ZERO, |sum, state| add(sum, state.mass))?;
    Ok(sum == want && got.total == want)
}

/// The names before the colons of a struct in the plan's text, or the variants of an enum.
fn names(plan: &str, item: &str) -> Result<Vec<String>, String> {
    let start = plan.find(&format!("{item} {{")).ok_or_else(|| format!("{RECORDS} has no `{item}`"))?;
    let mut rest = &plan[start + item.len() + 2..];
    let mut body = String::new();
    // The comments hold braces and commas of their own.
    while let (Some(open), Some(end)) = (rest.find("/*"), rest.find('}')) {
        if end < open {
            break;
        }
        body.push_str(&rest[..open]);
        rest = rest[open..].split_once("*/").ok_or("a comment in the plan does not end")?.1;
    }
    body.push_str(rest.split_once('}').ok_or_else(|| format!("`{item}` in {RECORDS} does not end"))?.0);
    let names = body.split(',').map(|field| field.split(':').next().unwrap_or("").trim().to_owned());
    Ok(names.filter(|name| !name.is_empty()).collect())
}

/// The object with another value under `key`, or without it.
fn with(record: &Json, key: &str, value: Option<Json>) -> Json {
    let Json::Obj(fields) = record else { return Json::Null };
    let mut fields: Vec<(String, Json)> = fields.iter().filter(|(name, _)| name != key).cloned().collect();
    fields.extend(value.map(|value| (key.to_owned(), value)));
    Json::Obj(fields)
}

/// The records against the plan's own text.
fn records(plan: &str, got: &CarbonReport) -> Result<String, String> {
    let (Some(flow), Some(state)) = (got.flows.first(), got.states.first()) else {
        return Err("the seeded kiln reports no carbon".to_owned());
    };
    let (flow, state) = (flow.to_json(), state.to_json());
    for (item, record) in [("pub struct SpeciesMass", &flow), ("pub struct ElementalCarbon", &state)] {
        let planned = names(plan, item)?;
        if record.keys() != planned {
            return Err(format!("{item} has the fields {planned:?} in the plan and {:?} here", record.keys()));
        }
    }
    let planned = names(plan, "pub enum FlowDir")?;
    for dir in &planned {
        x(SpeciesMass::from_json(&with(&flow, "dir", Some(Json::Str(dir.to_lowercase())))))?;
    }
    Ok(format!(
        "SpeciesMass {{{}}} and ElementalCarbon {{{}}} have the fields of P3C §24.4, and SpeciesMass takes its {} \
         directions",
        flow.keys().join(", "),
        state.keys().join(", "),
        planned.len()
    ))
}

/// FX-KILN-CALC-01 and FX-KILN-CAPTURE-01: 1,000 kg of limestone, all of it calcined and 0.9 of the CO₂ stored.
fn fixtures(by: Report<'_>) -> Result<String, String> {
    let moles = r(10_000_000_000, CALCITE)?;
    let stored = scale(moles, 9, 10)?;
    let mut kiln = Kiln::new(&[("CaCO3", moles)]);
    kiln.event(&[("calcination", moles)], &[], &[])?;
    let calcined = x(kiln.report(by, &accounts(1)?)?)?;
    kiln.event(&[], &[("CO2", "kiln", "plant", stored)], &[("kiln", sub(moles, stored)?)])?;
    kiln.event(&[], &[("CO2", "plant", "well", stored)], &[])?;
    let captured = x(kiln.report(by, &accounts(1)?)?)?;
    let feed = x(CarbonateFeed::new(Rational::integer(1_000), Rational::ZERO))?;
    let model = |share| x(feed.calcine_and_capture(Rational::ONE, Rational::ZERO, share));
    let (open, shut) = (model(Rational::ZERO)?, model(r(9, 10)?)?);
    let flow = |dir: &str| {
        let row = captured.flows.iter().find(|flow| at(&flow.to_json(), &["dir"]) == dir);
        row.map_or(Rational::ZERO, |flow| flow.mass)
    };
    let states = |report: &CarbonReport| {
        report.states.iter().map(|state| (state.state.name(), state.mass)).collect::<BTreeMap<_, _>>()
    };
    let got = (flow("emitted"), flow("captured"), flow("stored"), states(&calcined), states(&captured));
    let want = (
        shut.stack_co2_kg,
        shut.stored_co2_kg,
        shut.stored_co2_kg,
        BTreeMap::from([("gas".to_owned(), open.stack_carbon_kg)]),
        BTreeMap::from([("gas".to_owned(), shut.stack_carbon_kg), ("stored".to_owned(), shut.stored_carbon_kg)]),
    );
    if got != want {
        return Err(format!("the records give {got:?}; fconc_core::kiln {want:?}"));
    }
    if fixed(calcined.total, 3) != "120.003" || captured.total != calcined.total || !calcined.flows.is_empty() {
        return Err(format!("carbon {:?} before the capture and {:?} after it", calcined.total, captured.total));
    }
    Ok(format!(
        "FX-KILN-CALC-01 and -CAPTURE-01 as records: {} kg carbon, all in the gas after calcination; with capture 0.9, \
         {} kg CO₂ emitted and {} kg stored, each equal to fconc_core::kiln",
        fixed(calcined.total, 3),
        fixed(got.0, 2),
        fixed(got.2, 2)
    ))
}

type Plant = (&'static str, u16, fconc_core::units::Result<()>);

/// Scenarios and records that must be refused, with the number of the refusal.
fn plants(by: Report<'_>) -> Result<Vec<Plant>, String> {
    let (kiln, good, _) = seeded(&mut Rng(1))?;
    let refused = |kiln: &Kiln, accounts: &Accounts| Ok::<_, String>(kiln.report(by, accounts)?.map(|_| ()));
    let mut unnamed = good.clone();
    unnamed.origins.remove("burn-coal");
    let mut lost = good.clone();
    lost.states.remove(&key("dust", "CaCO3"));
    let mut airborne = good.clone();
    airborne.states.insert(key("kiln", "CaCO3"), CarbonState::Gas);
    let mut short = good.clone();
    let shares = [Co2Origin::FossilFuel, Co2Origin::BiogenicFuel];
    let share = r(2, 5)?;
    let shares = shares.into_iter().map(|origin| OriginShare { origin, share }).collect();
    short.origins.insert("burn-waste".to_owned(), Co2Origin::Mixed { shares });
    let mut early = kiln.clone();
    early.opening.push(Stock { key: key("kiln", "CO2"), moles: Rational::ONE });
    let mut backwards = Kiln::new(&[("CaCO3", Rational::integer(10))]);
    backwards.event(&[("calcination", Rational::integer(10))], &[], &[])?;
    let five = Rational::integer(5);
    backwards.event(&[], &[("CO2", "plant", "well", five), ("CO2", "kiln", "plant", five)], &[])?;

    let sound = x(kiln.report(&report, &good)?)?;
    let flow = sound.flows.first().ok_or("the seeded kiln moves no CO₂")?.to_json();
    let text = |value: &str| Some(Json::str(value));
    let read = |key: &str, value: Option<Json>| SpeciesMass::from_json(&with(&flow, key, value)).map(|_| ());
    let weight = |top: &str| {
        Some(Json::obj(vec![("numerator", Json::str(top)), ("denominator", Json::str("1")), ("unit", Json::str("kg"))]))
    };
    let base = with(flow.get("basis").ok_or("no basis")?, "origin", text("purchased_electricity"));
    Ok(vec![
        ("fuel without an origin", 161, refused(&kiln, &unnamed)?),
        ("a mix of 0.8", 161, refused(&kiln, &short)?),
        ("CO₂ that is there from the start", 161, refused(&early, &good)?),
        ("dust without a state", 226, refused(&kiln, &lost)?),
        ("limestone as a gas", 226, refused(&kiln, &airborne)?),
        ("CO₂ stored before it is captured", 226, refused(&backwards, &good)?),
        ("a record of unknown origin", 161, read("origin", text("unknown"))),
        ("a record whose basis has another origin", 161, read("basis", Some(base))),
        ("a record with one field more", 161, read("co2e", text("1"))),
        ("a record without its period", 161, read("period", None)),
        ("a negative mass", 226, read("mass", weight("-1"))),
        ("a mass written 01", 175, read("mass", weight("01"))),
        ("evidence of zeros", 204, read("evidence", text(&"0".repeat(64)))),
    ])
}

/// Adds the checks of the carbon records to a run. `plan` is the text of [`RECORDS`].
pub fn check_carbon(run: &mut CheckRun, seed: u64, draws: u32, plan: &str) {
    check_carbon_with(run, seed, draws, plan, &report);
}

/// [`check_carbon`] with the reports made by `by`.
pub fn check_carbon_with(run: &mut CheckRun, seed: u64, draws: u32, plan: &str, by: Report<'_>) {
    run.steps.push(("carbon".to_owned(), format!("{draws} seeded kiln runs as carbon records, against {RECORDS}")));
    let mut rng = Rng(seed);
    let [mut wrong, mut open, mut flows] = [0_u32; 3];
    let mut first = None;
    for i in 0..draws {
        let one = seeded(&mut rng).and_then(|(kiln, accounts, want)| {
            let got = x(kiln.report(by, &accounts)?)?;
            Ok((difference(&got, &want)?, closes(&got, want.total)?, got))
        });
        match one {
            Err(e) => {
                run.violations.push(violation(KNOWN, format!("carbon run {i}: {e}")));
                return;
            }
            Ok((differs, closed, got)) => {
                flows += u32::try_from(got.flows.len()).unwrap_or(u32::MAX);
                if let Some(why) = differs {
                    wrong += 1;
                    if wrong <= 5 {
                        run.violations.push(violation(DIFFERS, format!("carbon run {i}: {why}")));
                    }
                }
                if !closed {
                    open += 1;
                    if open <= 5 {
                        run.violations.push(violation(CLOSURE, format!("carbon run {i}: the states do not add up")));
                    }
                }
                first.get_or_insert(got);
            }
        }
    }
    run.arith.push((
        "carbon fuzz".to_owned(),
        format!(
            "{draws} seeded kiln runs (limestone, coal and part-biogenic waste in two rounds, captured twice, then \
             stored, emitted and leaked), {flows} flows: runs with a flow or state that differs from this gate's own \
             sum {wrong}, runs whose carbon does not add up to the carbon that went in {open}; pass rule: both 0"
        ),
    ));
    let shown = first.ok_or_else(|| "no seeded run".to_owned()).and_then(|got| records(plan, &got));
    for (name, line, kind) in [("carbon records", shown, RECORD), ("carbon fixtures", fixtures(by), KNOWN)] {
        match line {
            Ok(line) => run.arith.push((name.to_owned(), line)),
            Err(e) => run.violations.push(violation(kind, e)),
        }
    }
    match plants(by) {
        Err(e) => run.violations.push(violation(KNOWN, format!("the planted carbon could not run: {e}"))),
        Ok(rows) => {
            for (kind, code, got) in &rows {
                match got {
                    Ok(()) => run.violations.push(violation(ACCEPTED, format!("planted {kind} was accepted"))),
                    Err(UnitError { code: found, detail }) if found.number() != *code => {
                        let said = format!("planted {kind} was refused {} ({detail}), not {code}", found.number());
                        run.violations.push(violation(CODE, said));
                    }
                    Err(_) => {}
                }
            }
            let list: Vec<String> = rows.iter().map(|(kind, code, _)| format!("{kind} ({code})")).collect();
            run.arith.push(("carbon planted".to_owned(), format!("must be refused: {}", list.join(", "))));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::names;

    #[test]
    fn the_plan_text_gives_the_fields_without_its_comments() {
        let plan =
            "pub struct A { gas: Gas, basis: B /* {origin, x: y} */,\n  period: P }  // z\npub enum D { Up, Down }";
        assert_eq!(names(plan, "pub struct A").unwrap(), ["gas", "basis", "period"]);
        assert_eq!(names(plan, "pub enum D").unwrap(), ["Up", "Down"]);
        assert!(names(plan, "pub enum E").is_err());
    }
}
