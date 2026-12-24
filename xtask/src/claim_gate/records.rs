//! The part of GATE-CLAIM-01 about records (`fconc_core::claim_record`; plan P2 §7.3 ADR-CLAIM-10, §7.4, §11.5).
//!
//! **Cement plants.** [`TABLE`] holds the ids of five claims for each plant that reported kiln CO2 for 2023: three gases
//! from EPA's interface, their sum at the rule's weights, and an assessment that reads EPA's workbook. A Python script
//! computed them with its own canonical bytes and its own BLAKE3. The gate reads EPA's answer again, rebuilds every
//! claim, and requires the same ids. On each plant it then tries what must not work: a signature that raises a class
//! (NL-3; FX-EVID-NL1-03, FX-VERIFY-01), a verification with a field missing (NL-12), an agent's word taken as a
//! measurement, and one report counted twice (NL-14). A newer source makes the assessment stale and changes nothing in
//! it (FX-VERIFY-03).
//!
//! **Graphs.** On generated graphs of claims the gate keeps its own books of what each claim was made from, which
//! disclosures lie under it and who may read it (NL-7, FX-EVID-NL1-04), and compares.
//!
//! **Names.** No source file may give a measurand as text (INV-CLAIM-3). [`TEXT_ALLOWED`] names the one that does.

use std::collections::{BTreeMap, BTreeSet};

use fconc_core::claim::{EvidenceClassKind, EvidenceOrigin, ExecutionMode, KnowledgeState, TransformKind};
use fconc_core::claim_record::{
    Adoption, Claim, Measurand, Method, Place, Principal, Reading, Statement, Subject, Value, independent,
};
use fconc_core::conf::{Compartment, ConfLabel, FirmRef, RestrictionTag, TenantRef};
use fconc_core::gaterec::json::Json;
use fconc_core::identity::ClusterId;
use fconc_core::refusal::RefusalCode;
use fconc_core::sha256::sha256;
use fconc_core::time::ConcreteTime;
use fconc_core::units::rational::Rational;

use super::{ABOVE_CEILING, ceiling, day, glb, hash};
use crate::units_gate::Rng;
use crate::{CheckRun, violation};

const RECORD: (&str, &str, i32) = ("GATE-CLAIM-01", "RecordDiffersFromReference", 8);
const ACT: (&str, &str, i32) = ("GATE-CLAIM-01", "ActMisjudged", 8);
const GRAPH: (&str, &str, i32) = ("GATE-CLAIM-01", "LineageDiffersFromOracle", 8);
const TEXT: (&str, &str, i32) = ("GATE-CLAIM-01", "MeasurandIsText", 8);

// Refusals compared by number.
const WRONG_KIND: u16 = 160;
const ATTESTED: u16 = 203;
const INCOMPLETE: u16 = 232;
const COUNTED_TWICE: u16 = 243;

/// The ids that the Python script computed.
pub const TABLE: &str = "archive/twin/kiln_claims.json";
/// EPA's answer, which both read.
pub const ANSWER: &str = "archive/first-print/2026-11-30/EPA-09/H_SUBPART_LEVEL_INFORMATION_RY2023.json";
/// The code under test.
pub const SOURCE: &str = "crates/fconc-core/src/claim/record.rs";
/// A file that gives a measurand as text, and why it may.
pub const TEXT_ALLOWED: [(&str, &str); 1] = [(
    "crates/fconc-ledger/src/forecast_registry/scorecard.rs",
    "a forecast lane's own registered wording, compared letter by letter with the outcome's",
)];

/// `Claim::may_be_called`'s shape.
pub type CallFn = dyn Fn(&Claim, EvidenceClassKind, &[Adoption]) -> Result<(), RefusalCode>;

/// What the gate calls: the module's own acts, or sabotaged ones in a planted record.
pub struct Acts<'a> {
    /// `Claim::verify_against_source`.
    pub verify: &'a dyn Fn(&Claim, Reading) -> Result<Claim, RefusalCode>,
    /// `Claim::may_be_called`.
    pub may_be_called: &'a CallFn,
    /// `independent`.
    pub independent: &'a dyn Fn(&[&Claim]) -> Result<(), RefusalCode>,
}

impl Acts<'_> {
    /// The module's own.
    pub const REAL: Acts<'static> =
        Acts { verify: &Claim::verify_against_source, may_be_called: &Claim::may_be_called, independent: &independent };
}

type Found<T> = Result<T, String>;

/// The number of the refusal, or `None` for success.
fn refused<T>(result: Result<T, RefusalCode>) -> Option<u16> {
    result.err().map(RefusalCode::number)
}

fn text<'a>(value: &'a Json, key: &str) -> Found<&'a str> {
    match value.get(key) {
        Some(Json::Str(text)) => Ok(text),
        other => Err(format!("{key} is {other:?}, not text")),
    }
}

fn list<'a>(value: &'a Json, key: &str) -> Found<&'a [Json]> {
    match value.get(key) {
        Some(Json::Arr(items)) => Ok(items),
        _ => Err(format!("{key} is no list")),
    }
}

fn words(value: &Json, key: &str) -> Found<Vec<String>> {
    let word =
        |item: &Json| if let Json::Str(word) = item { Ok(word.clone()) } else { Err(format!("{key}: {item:?}")) };
    list(value, key)?.iter().map(word).collect()
}

fn whole<T: std::str::FromStr>(text: &str) -> Found<T> {
    text.parse().map_err(|_| format!("{text:?} is no number of the kind that belongs there"))
}

/// Tonnes in decimal digits as whole micrograms.
fn micrograms(tonnes: &str) -> Found<i128> {
    Rational::parse_decimal(tonnes)
        .and_then(|value| value.checked_mul(Rational::integer(1_000_000_000_000)))
        .and_then(Rational::exact_integer)
        .map_err(|error| format!("{tonnes} t: {error:?}"))
}

fn digest(hex: &str) -> Found<[u8; 32]> {
    fconc_core::blake3::ContentHash::from_hex(hex).map(|hash| hash.0).ok_or_else(|| format!("{hex:?} is no digest"))
}

/// Counts of what was tried and of what came out wrong, with the first few cases of the latter.
#[derive(Default)]
struct Tally {
    tried: BTreeMap<&'static str, [u64; 2]>,
    wrong: Vec<String>,
}

impl Tally {
    fn expect(&mut self, what: &'static str, right: bool, case: impl FnOnce() -> String) {
        let row = self.tried.entry(what).or_default();
        row[0] += 1;
        if !right {
            row[1] += 1;
            if self.wrong.len() < 5 {
                self.wrong.push(format!("{what}: {}", case()));
            }
        }
    }

    fn report(self, run: &mut CheckRun, name: &str, kind: (&'static str, &'static str, i32)) {
        for (what, [tried, wrong]) in self.tried {
            run.arith.push((format!("{name}: {what}"), format!("{tried} tried, {wrong} wrong; pass rule: 0")));
        }
        for case in self.wrong {
            run.violations.push(violation(kind, case));
        }
    }
}

/// Rebuilds the claims of every plant, and tries the acts on them.
pub fn check_kilns(run: &mut CheckRun, table: &[u8], answer: &[u8], acts: &Acts<'_>) {
    let (mut same, mut acted) = (Tally::default(), Tally::default());
    match kilns(table, answer, acts, &mut same, &mut acted) {
        Ok(plants) => run.steps.push(("kiln claims".to_owned(), format!("{plants} plants from {ANSWER} and {TABLE}"))),
        Err(why) => run.violations.push(violation(RECORD, why)),
    }
    same.report(run, "kiln claims", RECORD);
    acted.report(run, "acts", ACT);
}

fn kilns(table: &[u8], answer: &[u8], acts: &Acts<'_>, same: &mut Tally, acted: &mut Tally) -> Found<usize> {
    let parse = |bytes: &[u8], name: &str| -> Found<Json> {
        let text = std::str::from_utf8(bytes).map_err(|error| format!("{name}: {error}"))?;
        Json::parse(text).map_err(|error| format!("{name}: {error}"))
    };
    let table = parse(table, TABLE)?;
    let Json::Arr(rows) = parse(answer, ANSWER)? else { return Err(format!("{ANSWER} is no list")) };
    let sources = table.get("sources").ok_or("the table names no sources")?;
    let source = |name: &str| -> Found<([u8; 32], ConcreteTime)> {
        let row = sources.get(name).ok_or_else(|| format!("no source {name}"))?;
        Ok((digest(text(row, "sha256")?)?, ConcreteTime::from_micros(whole(text(row, "read_at_us")?)?)))
    };
    let ((api, read), (book, opened)) = (source("EPA-09")?, source("EPA-GHGRP-SUM")?);
    same.expect("EPA's answer is the archived file", api == sha256(answer), || ANSWER.to_owned());
    let weights: Vec<i128> = words(&table, "weights")?.iter().map(|weight| whole(weight)).collect::<Found<_>>()?;
    let within: u64 = whole(text(&table, "within_ug")?)?;
    let (uncertainty, caveat) = (text(&table, "uncertainty")?, text(&table, "caveat")?);
    let first = list(&table, "first")?;
    let program = "tools/twin/kiln_claims.py";
    let gases = [
        ("Carbon Dioxide", Measurand::ReportedCo2),
        ("Methane", Measurand::ReportedMethane),
        ("Nitrous Oxide", Measurand::ReportedNitrousOxide),
    ];
    if weights.len() != gases.len() {
        return Err(format!("{} weights for {} gases", weights.len(), gases.len()));
    }
    let (mut agree, mut before): (u64, Option<Claim>) = (0, None);
    let kilns = list(&table, "kilns")?;
    for (n, kiln) in kilns.iter().enumerate() {
        let plant = text(kiln, "ghgrp_id")?;
        let (tonnes, places, ids) = (words(kiln, "tonnes")?, words(kiln, "rows")?, words(kiln, "claims")?);
        if [tonnes.len(), places.len(), ids.len()] != [3, 3, 5] {
            return Err(format!("{plant} has no three gases with three rows and five claims"));
        }
        let subject = Subject::GhgrpFacility(whole(plant)?);
        let say = |measurand, ug| Statement {
            world: ExecutionMode::Replay,
            subject,
            year: Some(2023),
            measurand,
            value: Value::Micrograms(ug),
            author: Principal::Program(program.to_owned()),
        };
        let cluster = ClusterId(fconc_core::blake3::hash_domain(
            "org.frankenconcrete.disclosure.v1",
            format!("E-GGRT {plant} 2023 subpart H").as_bytes(),
        ));
        let (mut made, mut total) = (Vec::new(), 0);
        for (((gas, measurand), weight), (amount, place)) in gases.iter().zip(&weights).zip(tonnes.iter().zip(&places))
        {
            let row = rows.get(whole::<usize>(place)?).ok_or_else(|| format!("{plant}: EPA has no row {place}"))?;
            let stands = matches!(row.get("facility_id"), Some(Json::Int(id)) if id.to_string() == plant)
                && text(row, "ghg_name") == Ok(*gas)
                && text(row, "ghg_quantity") == Ok(amount.as_str());
            same.expect("the row in EPA's answer says so", stands, || format!("{plant} {gas}, row {place}"));
            let ug = micrograms(amount)?;
            total += weight * ug;
            let place = Place { sha256: api, locator: format!("row {place}, counted from 0: ghg_quantity") };
            let (class, origin) = (EvidenceClassKind::Measured, EvidenceOrigin::ObservedPublic);
            made.push(
                Claim::observe(say(*measurand, ug), class, origin, read, place, cluster, ConfLabel::public())
                    .map_err(|code| format!("{plant} {gas}: {code}"))?,
            );
        }
        let inputs: Vec<&Claim> = made.iter().collect();
        let sum = say(Measurand::ReportedCo2Equivalent, total);
        let derived = Claim::derive(sum, TransformKind::RegulatoryFormula, &inputs, read)
            .map_err(|code| format!("{plant}, the sum: {code}"))?;
        let row = text(kiln, "workbook_row")?;
        let reading = Reading {
            value: Value::Micrograms(micrograms(text(kiln, "workbook_t")?)?),
            place: Place {
                sha256: book,
                locator: format!("ghgp_data_2023.xlsx, Direct Point Emitters, row {row}: Cement Production"),
            },
            cluster,
            label: ConfLabel::public(),
            origin: EvidenceOrigin::ObservedPublic,
            method: Method::FoundByProgram(program.to_owned()),
            reviewer: Principal::Program(program.to_owned()),
            within,
            uncertainty: uncertainty.to_owned(),
            caveat: Some(caveat.to_owned()),
            read_at: opened,
        };
        let assessed = (acts.verify)(&derived, reading.clone()).map_err(|code| format!("{plant}, checked: {code}"))?;
        let agrees = assessed.assessment().is_some_and(|assessment| assessment.agrees);
        agree += u64::from(agrees);
        let said = matches!(kiln.get("agrees"), Some(Json::Bool(said)) if *said == agrees);
        same.expect("the workbook agrees or not, as the table says", said, || plant.to_owned());

        made.extend([derived, assessed]);
        for (claim, id) in made.iter().zip(&ids) {
            let mine = claim.id().digest().to_hex();
            same.expect("the id is the reference's", mine == *id, || format!("{plant}: {mine} here, {id} there"));
        }
        if n == 0 {
            let theirs: Vec<String> = first.iter().map(Json::encode).collect();
            let mine: Vec<String> = made.iter().map(|claim| claim.json().encode()).collect();
            same.expect("the first plant's bytes are the reference's", mine == theirs, || format!("{mine:?}"));
        }
        let [.., derived, assessed] = made.as_slice() else { return Err(format!("{plant}: too few claims")) };
        try_acts(acts, acted, plant, derived, assessed, &reading);
        if let Some(before) = &before {
            let apart = (acts.independent)(&[before, derived]).is_ok();
            acted.expect("two plants are two disclosures", apart, || plant.to_owned());
        }
        before = Some(derived.clone());
    }
    let counted = text(&table, "agree")?;
    same.expect("the count of plants that agree", counted == agree.to_string(), || format!("{agree}, not {counted}"));
    Ok(kilns.len())
}

/// What an adoption and a verification may and may not do to one claim.
fn try_acts(acts: &Acts<'_>, t: &mut Tally, plant: &str, claim: &Claim, assessed: &Claim, reading: &Reading) {
    use EvidenceClassKind as Class;
    let case = || plant.to_owned();
    let (human, agent) = (Principal::Human("a reviewer".to_owned()), Principal::Agent("an agent".to_owned()));
    let later = day(400);
    let id = claim.id();

    // FX-VERIFY-01 and NL-3: a signature is no evidence.
    let adoption = claim.adopt("which plants to list", human.clone(), later);
    t.expect("a person may adopt a claim", adoption.as_ref().is_ok_and(|act| act.claim() == id), case);
    let adoptions: Vec<Adoption> = adoption.into_iter().collect();
    let kept = claim.id() == id && claim.evidence().class() == Class::Derived;
    t.expect("the adopted claim keeps its id and class", kept, case);
    let raised = |adoptions: &[Adoption]| (acts.may_be_called)(claim, Class::Measured, adoptions);
    let attested = refused(raised(&adoptions)) == Some(ATTESTED);
    t.expect("an adoption that would raise the class refuses 203", attested, case);
    t.expect("a class that is too high refuses 201", refused(raised(&[])) == Some(ABOVE_CEILING), case);
    t.expect("the claim's own class passes", (acts.may_be_called)(claim, Class::Derived, &[]).is_ok(), case);
    let software = claim.adopt("which plants to list", agent.clone(), later);
    t.expect("software cannot adopt a claim", refused(software) == Some(ATTESTED), case);

    // FX-VERIFY-02 and NL-12: a second claim, with every field, that names the first.
    let named = assessed.assessment().is_some_and(|assessment| assessment.of == id) && assessed.id() != id;
    t.expect("a verification is another claim and names the first", named, case);
    t.expect("the source's own words are measured", assessed.evidence().class() == Class::Measured, case);
    let shown = |value| (acts.verify)(claim, Reading { value, ..reading.clone() });
    let Value::Micrograms(ours) = claim.statement().value else { return };
    let limit = i128::from(reading.within);
    for (off, agrees) in [(limit, true), (-limit, true), (limit + 1, false), (-limit - 1, false)] {
        let judged = shown(Value::Micrograms(ours + off));
        let right = judged.is_ok_and(|claim| claim.assessment().is_some_and(|a| a.agrees == agrees));
        t.expect("a figure agrees up to the stated limit and no further", right, || format!("{plant}, {off} µg off"));
    }
    let blank = || "  ".to_owned();
    let place = Place { locator: blank(), ..reading.place.clone() };
    for (field, reading) in [
        ("locator", Reading { place, ..reading.clone() }),
        ("reviewer", Reading { reviewer: Principal::Human(blank()), ..reading.clone() }),
        ("method", Reading { method: Method::FoundByProgram(blank()), ..reading.clone() }),
        ("uncertainty", Reading { uncertainty: blank(), ..reading.clone() }),
    ] {
        let right = refused((acts.verify)(claim, reading)) == Some(INCOMPLETE);
        t.expect("a verification with a blank field refuses 232", right, || format!("{plant}, {field}"));
    }
    let of_words = refused(shown(Value::Words("about a million".to_owned())));
    t.expect("words against a mass refuse 160", of_words == Some(WRONG_KIND), case);

    // An agent's own word stays an assertion, however it is signed; a person's reading, or a program's, does not.
    for (reviewer, method, class) in [
        (&agent, Method::ReadByReviewer, Class::Assertion),
        (&human, Method::ReadByReviewer, Class::Measured),
        (&agent, Method::FoundByProgram("a search".to_owned()), Class::Measured),
    ] {
        let read = (acts.verify)(claim, Reading { reviewer: reviewer.clone(), method, ..reading.clone() });
        let right = read.is_ok_and(|read| read.evidence().class() == class);
        t.expect("who read it, and how, decides the class", right, || format!("{plant}, {class:?}"));
    }
    let statement = Statement { author: agent, ..claim.statement().clone() };
    let (origin, cluster) = (EvidenceOrigin::ObservedPublic, reading.cluster);
    let boast =
        Claim::observe(statement, Class::Measured, origin, later, reading.place.clone(), cluster, ConfLabel::public());
    t.expect("an agent's own measurement refuses 201", refused(boast) == Some(ABOVE_CEILING), case);

    // FX-VERIFY-03: a newer file makes the assessment stale and leaves the record alone.
    let standing = [assessed.standing(&reading.place.sha256, later), assessed.standing(&[7; 32], later)];
    let right = standing == [Some(KnowledgeState::Known), Some(KnowledgeState::Stale { since: later })];
    t.expect("a newer source makes the assessment stale", right, case);
    t.expect("a claim that verifies nothing has no such standing", claim.standing(&[7; 32], later).is_none(), case);

    // NL-14: both figures come from one report.
    let twice = refused((acts.independent)(&[claim, assessed])) == Some(COUNTED_TWICE);
    t.expect("one report counted twice refuses 243", twice, case);
}

/// What the gate's own books say about a claim: small numbers in place of digests.
struct Entry {
    claim: Claim,
    class: EvidenceClassKind,
    inputs: Vec<usize>,
    disclosures: BTreeSet<u8>,
    compartments: BTreeSet<u8>,
    embargoes: BTreeSet<u8>,
}

/// NL-7, NL-14 and FX-EVID-NL1-04's lineage on `graphs` generated graphs.
pub fn check_graphs(run: &mut CheckRun, seed: u64, graphs: u32, acts: &Acts<'_>) {
    let (mut rng, mut t) = (Rng(seed ^ 0xD15C_105E), Tally::default());
    for n in 0..graphs {
        graph(&mut rng, &mut t, n, acts);
    }
    meanings(&mut t);
    run.steps.push(("claim graphs".to_owned(), format!("{graphs} generated graphs of claims")));
    t.report(run, "claim graphs", GRAPH);
}

/// What words mean stays a judgment, whoever says it and however the words were copied (ADR-CLAIM-10).
fn meanings(t: &mut Tally) {
    use EvidenceClassKind as Class;
    let place = Place { sha256: [1; 32], locator: "a clause".to_owned() };
    let (origin, cluster) = (EvidenceOrigin::ObservedPublic, ClusterId(hash(0xD0, 0)));
    let say = |measurand| Statement {
        world: ExecutionMode::Replay,
        subject: Subject::File([1; 32]),
        year: None,
        measurand,
        value: Value::Words("must monitor and report".to_owned()),
        author: Principal::Human("counsel".to_owned()),
    };
    let observe = |measurand, class| {
        Claim::observe(say(measurand), class, origin, day(1), place.clone(), cluster, ConfLabel::public())
    };
    for class in [Class::Elicited, Class::Assumed, Class::Assertion] {
        t.expect("a judgment on a meaning passes", observe(Measurand::Meaning, class).is_ok(), || format!("{class:?}"));
    }
    for class in [Class::Measured, Class::Derived, Class::ModelledUncalibrated] {
        let right = refused(observe(Measurand::Meaning, class)) == Some(ABOVE_CEILING);
        t.expect("a meaning as more than a judgment refuses 201", right, || format!("{class:?}"));
    }
    let copied = observe(Measurand::Wording, Class::Measured)
        .and_then(|words| Claim::derive(say(Measurand::Meaning), TransformKind::Copy, &[&words], day(1)));
    let right = refused(copied) == Some(ABOVE_CEILING);
    t.expect("a meaning as more than a judgment refuses 201", right, || "copied from measured words".to_owned());
}

fn some(rng: &mut Rng, of: u8) -> BTreeSet<u8> {
    (0..of).filter(|_| rng.next_u64().is_multiple_of(4)).collect()
}

fn compartment(which: u8) -> Compartment {
    if which == 0 {
        Compartment::Tenant(TenantRef(hash(0xC0, 0)))
    } else {
        Compartment::Firm(FirmRef(hash(0xC1, which.into())))
    }
}

fn restricted(compartments: &BTreeSet<u8>, embargoes: &BTreeSet<u8>) -> ConfLabel {
    let compartments = compartments.iter().map(|which| compartment(*which));
    ConfLabel::of(compartments, embargoes.iter().map(|which| embargo(*which)))
}

fn embargo(which: u8) -> RestrictionTag {
    RestrictionTag::Embargo { until: day(i128::from(which) + 900) }
}

fn graph(rng: &mut Rng, t: &mut Tally, n: u32, acts: &Acts<'_>) {
    use EvidenceClassKind as Class;
    const LEAVES: [Class; 6] = [
        Class::Measured,
        Class::Derived,
        Class::ModelledUncalibrated,
        Class::Elicited,
        Class::Assumed,
        Class::Assertion,
    ];
    const STEPS: [TransformKind; 8] = [
        TransformKind::Copy,
        TransformKind::ExactConversion,
        TransformKind::Arithmetic,
        TransformKind::Aggregation,
        TransformKind::RegulatoryFormula,
        TransformKind::Model { validated: false },
        TransformKind::Assumption,
        TransformKind::Extraction,
    ];
    let pick = |rng: &mut Rng, below: usize| usize::try_from(rng.next_u64() % below as u64).unwrap_or(0);
    let mut books: Vec<Entry> = Vec::new();
    let leaves = 2 + pick(rng, 3);
    let size = leaves + 1 + pick(rng, 2);
    for at in 0..size {
        let statement = Statement {
            world: ExecutionMode::Replay,
            subject: Subject::GhgrpFacility(n),
            year: None,
            measurand: Measurand::ReportedCo2,
            value: Value::Micrograms(at as i128),
            author: Principal::Program("xtask".to_owned()),
        };
        let entry = if at < leaves {
            let class = LEAVES[pick(rng, LEAVES.len())];
            let disclosure = u8::try_from(pick(rng, 6)).unwrap_or(0);
            let (compartments, embargoes) = (some(rng, 3), some(rng, 3));
            let label = restricted(&compartments, &embargoes);
            let place = Place { sha256: hash(0xF1, at as u64).0, locator: format!("row {at}") };
            let cluster = ClusterId(hash(0xD0, disclosure.into()));
            Claim::observe(statement, class, EvidenceOrigin::ObservedPublic, day(1), place, cluster, label).map(
                |claim| Entry {
                    claim,
                    class,
                    inputs: Vec::new(),
                    disclosures: BTreeSet::from([disclosure]),
                    compartments,
                    embargoes,
                },
            )
        } else {
            let step = STEPS[pick(rng, STEPS.len())];
            let mut inputs: Vec<usize> = (0..at).filter(|_| rng.next_u64().is_multiple_of(2)).collect();
            if inputs.is_empty() {
                inputs.push(at - 1);
            }
            let from: Vec<&Entry> = inputs.iter().map(|input| &books[*input]).collect();
            let all = |set: fn(&Entry) -> &BTreeSet<u8>| from.iter().flat_map(|entry| set(entry)).copied().collect();
            let class = from.iter().fold(ceiling(step), |class, entry| glb(class, entry.class).unwrap_or(class));
            // The first input twice: naming a claim again must add nothing.
            let claims: Vec<&Claim> = from.iter().chain(from.first()).map(|entry| &entry.claim).collect();
            Claim::derive(statement, step, &claims, day(2)).map(|claim| Entry {
                claim,
                class,
                disclosures: all(|entry| &entry.disclosures),
                compartments: all(|entry| &entry.compartments),
                embargoes: all(|entry| &entry.embargoes),
                inputs,
            })
        };
        let case = || format!("graph {n}, claim {at}");
        let entry = match entry {
            Ok(entry) => entry,
            Err(code) => {
                t.expect("a valid claim is accepted", false, || format!("{}: {code}", case()));
                return;
            }
        };
        let claim = &entry.claim;
        t.expect(
            "the class is the weakest of the ceiling and the inputs",
            claim.evidence().class() == entry.class,
            case,
        );
        let made_from: Vec<_> = entry.inputs.iter().map(|input| books[*input].claim.id()).collect();
        t.expect("a claim names what it was made from, once each", claim.inputs() == made_from, case);
        let under: BTreeSet<ClusterId> =
            entry.disclosures.iter().map(|which| ClusterId(hash(0xD0, (*which).into()))).collect();
        t.expect("every disclosure stays under it", *claim.clusters() == under, case);
        let label = restricted(&entry.compartments, &entry.embargoes);
        t.expect("every restriction on readers stays on it", *claim.label() == label, case);
        // A source with readers of its own: the check of a claim is for those who may read both.
        let (compartments, embargoes) = (some(rng, 3), some(rng, 3));
        let checked = (acts.verify)(
            claim,
            Reading {
                value: claim.statement().value.clone(),
                place: Place { sha256: [2; 32], locator: "a row".to_owned() },
                cluster: ClusterId(hash(0xD0, 9)),
                label: restricted(&compartments, &embargoes),
                origin: EvidenceOrigin::ObservedPublic,
                method: Method::FoundByProgram("xtask".to_owned()),
                reviewer: Principal::Program("xtask".to_owned()),
                within: 0,
                uncertainty: "none".to_owned(),
                caveat: None,
                read_at: day(3),
            },
        );
        let both = restricted(&(&compartments | &entry.compartments), &(&embargoes | &entry.embargoes));
        t.expect("a check is for those who may read both", checked.is_ok_and(|check| *check.label() == both), case);
        let new = books.iter().all(|other| other.claim.id() != claim.id());
        t.expect("another claim has another id", new, case);
        for other in &books {
            let apart = other.disclosures.is_disjoint(&entry.disclosures);
            let judged = (acts.independent)(&[&other.claim, claim]);
            let right = refused(judged) == (!apart).then_some(COUNTED_TWICE);
            t.expect("two claims are independent exactly when they share no disclosure", right, case);
        }
        books.push(entry);
    }
}

/// INV-CLAIM-3: every place that declares a measurand or a metric's key as text.
pub fn check_names(run: &mut CheckRun, files: &[(String, Vec<u8>)]) {
    let mut allowed = BTreeSet::new();
    for (name, bytes) in files {
        for line in text_measurands(&String::from_utf8_lossy(bytes)) {
            match TEXT_ALLOWED.iter().find(|(file, _)| name.ends_with(file)) {
                Some((file, why)) => {
                    allowed.insert(format!("{file} may: {why}"));
                }
                None => run.violations.push(violation(TEXT, format!("{name}:{line} declares a measurand as text"))),
            }
        }
    }
    if !files.iter().any(|(name, _)| name.ends_with(SOURCE)) {
        run.violations.push(violation(TEXT, format!("{SOURCE} is not among the {} files searched", files.len())));
    }
    run.arith.push((
        "measurands as text".to_owned(),
        format!("{} source files; {}", files.len(), allowed.into_iter().collect::<Vec<_>>().join("; ")),
    ));
}

/// The lines, counted from 1, on which a field or parameter called `measurand`, `metric` or `metric_key` holds text.
fn text_measurands(source: &str) -> Vec<usize> {
    let mut found = Vec::new();
    for (n, line) in source.lines().enumerate() {
        let code = line.split("//").next().unwrap_or("");
        for name in ["measurand", "metric", "metric_key"] {
            for (at, _) in code.match_indices(name) {
                let word = |c: char| c.is_alphanumeric() || c == '_';
                if code[..at].ends_with(word) {
                    continue;
                }
                let Some(kind) = code[at + name.len()..].trim_start().strip_prefix(':') else { continue };
                let kind = kind.split([',', ')', '}', '=', ';']).next().unwrap_or("");
                if !kind.starts_with(':')
                    && kind.split(|c: char| !word(c)).any(|part| part == "String" || part == "str")
                {
                    found.push(n + 1);
                }
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::text_measurands;

    #[test]
    fn a_measurand_as_text_is_seen_and_the_closed_list_is_not() {
        let source = "pub struct Claim {\n    pub metric_key: String,\n    measurand: Measurand,\n}\n\
            fn a(measurand: &'a str, b: u8) {}\n// metric: String\nfn b(metric: Option<String>) {}\n\
            let measurand = measurand::name(String::new());\npub other_metric_key: String,\n";
        assert_eq!(text_measurands(source), [2, 5, 7]);
    }
}
