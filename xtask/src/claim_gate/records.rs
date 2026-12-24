//! The part of GATE-CLAIM-01 about records (`fconc_core::claim_record`; plan P2 §7.3 ADR-CLAIM-10, §7.4, §11.5).
//!
//! **Cement plants.** [`TABLE`] holds the ids of six claims for each plant that reported kiln CO2 for 2023: three gases
//! from EPA's interface, their sum at the rule's weights, an assessment that reads EPA's workbook, and the sum again
//! with how often such a figure may have been misread. A Python script computed them with its own canonical bytes and
//! its own BLAKE3. The gate reads EPA's answer again, rebuilds every claim, and requires the same ids. On each plant it
//! then tries what must not work: a signature that raises a class (NL-3; FX-EVID-NL1-03, FX-VERIFY-01), a decision on a
//! claim that does not say what it leaves out (402, G-UU), a verification with a field missing (NL-12), an agent's word
//! taken as a measurement, and one report counted twice (NL-14). A newer source makes the assessment stale and changes
//! nothing in it (FX-VERIFY-03).
//!
//! **No report.** Each cement plant of the plant table without a report has a claim that no kiln was found there, and how
//! good the search was (G-ABS). The gate looks for the plant in EPA's answer, works out the same share, and tries to
//! make a figure of it. The table's last records are about no plant and hold what the others leave empty.
//!
//! **Graphs.** On generated graphs of claims the gate keeps its own books of what each claim was made from, which
//! disclosures lie under it, who may read it (NL-7, FX-EVID-NL1-04), where it holds and when it was known, and compares.
//!
//! **Names.** No source file may give a measurand as text (INV-CLAIM-3). [`TEXT_ALLOWED`] names the one that does.

use std::collections::{BTreeMap, BTreeSet};

use fconc_core::blake3::hash_domain;
use fconc_core::claim::{
    EvidenceClassKind, EvidenceOrigin, ExecutionMode, KnowledgeState, SupportAxis, SupportId, SupportPoint,
    SupportRange, TransformKind,
};
use fconc_core::claim_record::{
    Absence, Adoption, Claim, Measurand, Method, Place, Principal, Reading, Statement, Subject, Support, Value,
    independent,
};
use fconc_core::conf::{Compartment, ConfLabel, FirmRef, RestrictionTag, TenantRef};
use fconc_core::gaterec::json::Json;
use fconc_core::identity::ClusterId;
use fconc_core::refusal::RefusalCode;
use fconc_core::sha256::sha256;
use fconc_core::time::{ConcreteTime, QuadStamp};
use fconc_core::units::exact;
use fconc_core::units::rational::Rational;
use fconc_core::uu::{CombineRule, Key, UnmodeledRisk, UuComponent};

use super::{ABOVE_CEILING, AFTER_CUTOFF, OUTSIDE_SUPPORT, ceiling, day, glb, hash, needs_support};
use crate::units_gate::Rng;
use crate::{CheckRun, violation};

const RECORD: (&str, &str, i32) = ("GATE-CLAIM-01", "RecordDiffersFromReference", 8);
const ACT: (&str, &str, i32) = ("GATE-CLAIM-01", "ActMisjudged", 8);
const GRAPH: (&str, &str, i32) = ("GATE-CLAIM-01", "LineageDiffersFromOracle", 8);
const TEXT: (&str, &str, i32) = ("GATE-CLAIM-01", "MeasurandIsText", 8);

// Refusals compared by number.
const WRONG_KIND: u16 = 160;
const OTHER_SUBJECT: u16 = 164;
const ENDS_FIRST: u16 = 169;
const ATTESTED: u16 = 203;
const NOT_A_NUMBER: u16 = 207;
const NO_SEARCH: u16 = 209;
const INCOMPLETE: u16 = 232;
const COUNTED_TWICE: u16 = 243;
const NO_RISK: u16 = 402;

/// The ids that the Python script computed.
pub const TABLE: &str = "archive/twin/kiln_claims.json";
/// EPA's answer, which both read.
pub const ANSWER: &str = "archive/first-print/2026-11-30/EPA-09/H_SUBPART_LEVEL_INFORMATION_RY2023.json";
/// The cement plants, with and without a report.
pub const PLANTS: &str = "archive/twin/plants.json";
/// The code under test.
pub const SOURCE: &str = "crates/fconc-core/src/claim/record.rs";
/// A file that gives a measurand as text, and why it may.
pub const TEXT_ALLOWED: [(&str, &str); 1] = [(
    "crates/fconc-ledger/src/forecast_registry/scorecard.rs",
    "a forecast lane's own registered wording, compared letter by letter with the outcome's",
)];

/// `Claim::may_be_called`'s shape.
pub type CallFn = dyn Fn(&Claim, EvidenceClassKind, &[Adoption]) -> Result<(), RefusalCode>;

/// `Claim::adopt`'s shape.
pub type AdoptFn = dyn Fn(&Claim, &str, Principal, ConcreteTime) -> Result<Adoption, RefusalCode>;

/// `Claim::holds_at`'s shape.
pub type HoldsFn = dyn Fn(&Claim, Option<&SupportPoint>) -> Result<(), RefusalCode>;

/// What the gate calls: the module's own acts, or sabotaged ones in a planted record.
pub struct Acts<'a> {
    /// `Claim::adopt`.
    pub adopt: &'a AdoptFn,
    /// `Claim::verify_against_source`.
    pub verify: &'a dyn Fn(&Claim, Reading) -> Result<Claim, RefusalCode>,
    /// `Claim::may_be_called`.
    pub may_be_called: &'a CallFn,
    /// `independent`.
    pub independent: &'a dyn Fn(&[&Claim]) -> Result<(), RefusalCode>,
    /// `Claim::says_none`.
    pub says_none: &'a dyn Fn(&Claim) -> Result<exact::Rational, RefusalCode>,
    /// `Claim::holds_at`.
    pub holds_at: &'a HoldsFn,
}

impl Acts<'_> {
    /// The module's own.
    pub const REAL: Acts<'static> = Acts {
        adopt: &Claim::adopt,
        verify: &Claim::verify_against_source,
        may_be_called: &Claim::may_be_called,
        independent: &independent,
        says_none: &Claim::says_none,
        holds_at: &Claim::holds_at,
    };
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

/// A share written as `91/93`.
fn share(text: &str) -> Found<exact::Rational> {
    let (part, all) = text.split_once('/').ok_or_else(|| format!("{text:?} is no share"))?;
    exact::Rational::new(whole(part)?, whole(all)?).map_err(|error| format!("{text}: {error:?}"))
}

/// What a file says about the year 2023, which starts and ends at midnight UTC here, taken at `at`.
fn of_2023(at: ConcreteTime) -> QuadStamp {
    let [from, to] = [1_672_531_200_000_000, 1_704_067_200_000_000].map(ConcreteTime::from_micros);
    QuadStamp { valid_from: from, valid_to: to, collected: at, available: at, recorded: at }
}

fn disclosure(name: &str) -> ClusterId {
    ClusterId(hash_domain("org.frankenconcrete.disclosure.v1", name.as_bytes()))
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
pub fn check_kilns(run: &mut CheckRun, table: &[u8], answer: &[u8], plants: &[u8], acts: &Acts<'_>) {
    let (mut same, mut acted) = (Tally::default(), Tally::default());
    match kilns([table, answer, plants], acts, &mut same, &mut acted) {
        Ok(plants) => run.steps.push(("kiln claims".to_owned(), format!("{plants} plants from {ANSWER} and {TABLE}"))),
        Err(why) => run.violations.push(violation(RECORD, why)),
    }
    same.report(run, "kiln claims", RECORD);
    acted.report(run, "acts", ACT);
}

fn kilns(files: [&[u8]; 3], acts: &Acts<'_>, same: &mut Tally, acted: &mut Tally) -> Found<usize> {
    let [table, answer, plants] = files;
    let parse = |bytes: &[u8], name: &str| -> Found<Json> {
        let text = std::str::from_utf8(bytes).map_err(|error| format!("{name}: {error}"))?;
        Json::parse(text).map_err(|error| format!("{name}: {error}"))
    };
    let (table, plants) = (parse(table, TABLE)?, parse(plants, PLANTS)?);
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
    let misread = table.get("misread").ok_or("the table does not say how often a figure is misread")?;
    let eps = share(text(misread, "eps")?)?;
    let class = Key(hash_domain("org.frankenconcrete.reference-class.v1", text(misread, "class")?.as_bytes()));
    let risk = UnmodeledRisk::new(vec![UuComponent::RefClass { class, eps }], CombineRule::UnionBound)
        .map_err(|code| format!("the risk of a misread figure: {code}"))?;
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
        if [tonnes.len(), places.len(), ids.len()] != [3, 3, 6] {
            return Err(format!("{plant} has no three gases with three rows and six claims"));
        }
        let subject = Subject::GhgrpFacility(whole(plant)?);
        let say = |measurand, ug| Statement {
            world: ExecutionMode::Replay,
            subject,
            stamp: of_2023(read),
            measurand,
            value: Value::Micrograms(ug),
            author: Principal::Program(program.to_owned()),
        };
        let cluster = disclosure(&format!("E-GGRT {plant} 2023 subpart H"));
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
                Claim::observe(say(*measurand, ug), class, origin, place, cluster, ConfLabel::public(), None)
                    .map_err(|code| format!("{plant} {gas}: {code}"))?,
            );
        }
        let inputs: Vec<&Claim> = made.iter().collect();
        let sum = say(Measurand::ReportedCo2Equivalent, total);
        let derived = Claim::derive(sum, TransformKind::RegulatoryFormula, &inputs, None)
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

        let sure = derived.clone().with_risk(risk.clone()).map_err(|code| format!("{plant}, its risk: {code}"))?;
        made.extend([derived, assessed, sure]);
        for (claim, id) in made.iter().zip(&ids) {
            let mine = claim.id().digest().to_hex();
            same.expect("the id is the reference's", mine == *id, || format!("{plant}: {mine} here, {id} there"));
        }
        if n == 0 {
            let theirs: Vec<String> = first.iter().map(Json::encode).collect();
            let mine: Vec<String> = made.iter().map(|claim| claim.json().encode()).collect();
            same.expect("the first plant's bytes are the reference's", mine == theirs, || format!("{mine:?}"));
        }
        let [.., derived, assessed, sure] = made.as_slice() else { return Err(format!("{plant}: too few claims")) };
        try_acts(acts, acted, plant, [derived, assessed, sure], &reading);
        if let Some(before) = &before {
            let apart = (acts.independent)(&[before, derived]).is_ok();
            acted.expect("two plants are two disclosures", apart, || plant.to_owned());
            let taken = refused(derived.clone().replacing(before)) == Some(OTHER_SUBJECT);
            acted.expect("a claim cannot replace another plant's (164)", taken, || plant.to_owned());
        }
        before = Some(derived.clone());
    }
    let counted = text(&table, "agree")?;
    same.expect("the count of plants that agree", counted == agree.to_string(), || format!("{agree}, not {counted}"));
    let (sent, agree) = (kilns.len() as i128, i128::from(agree));
    let laplace = exact::Rational::new(sent - agree + 1, sent + 2);
    same.expect("a figure is misread as often as that count allows", laplace == Ok(eps), || format!("{laplace:?}"));
    without_report(&table, &rows, &plants, (api, read), same, acts, acted)?;
    empty_parts(&table, acts, same, acted)?;
    Ok(kilns.len())
}

/// The cement plants without a report: that EPA's answer has none, and what follows from that.
fn without_report(
    table: &Json,
    rows: &[Json],
    plants: &Json,
    (api, read): ([u8; 32], ConcreteTime),
    same: &mut Tally,
    acts: &Acts<'_>,
    acted: &mut Tally,
) -> Found<()> {
    let none = table.get("none_found").ok_or("the table has no plants without a report")?;
    let reports: BTreeSet<String> = rows
        .iter()
        .filter_map(|row| if let Some(Json::Int(id)) = row.get("facility_id") { Some(id.to_string()) } else { None })
        .collect();
    let there = text(plants.get("nation").ok_or("the plant table has no nation")?, "usgs_plants")?;
    let q = exact::Rational::new(reports.len() as i128, whole(there)?).map_err(|error| format!("{error:?}"))?;
    let said = [text(none, "found")?.to_owned(), text(none, "usgs_plants")?.to_owned(), text(none, "q")?.to_owned()];
    let mine = [reports.len().to_string(), there.to_owned(), q.to_string()];
    same.expect("the search finds the share that both counts give", said == mine, || format!("{mine:?}, not {said:?}"));

    let listed = list(none, "plants")?;
    let mut without = list(plants, "plants")?.iter().filter(|plant| plant.get("co2_2023_t") == Some(&Json::Null));
    for (n, row) in listed.iter().enumerate() {
        let Json::Arr(row) = row else { return Err(format!("{row:?} is no plant without a report")) };
        let [Json::Str(mine_id), Json::Str(id)] = row.as_slice() else { return Err(format!("{row:?} is no pair")) };
        let plant = without.next().ok_or_else(|| format!("{mine_id} is not in the plant table, or has a report"))?;
        let known = plant.get("epa").and_then(|epa| epa.get("E-GGRT")).map(|site| text(site, "id")).transpose()?;
        let right = text(plant, "msha_id")? == mine_id && !known.is_some_and(|known| reports.contains(known));
        same.expect("EPA's answer has no report of the plant", right, || mine_id.clone());
        let statement = Statement {
            world: ExecutionMode::Replay,
            subject: Subject::Mine(whole(mine_id)?),
            stamp: of_2023(read),
            measurand: Measurand::KilnCo2,
            value: Value::Absent(Absence::A2SensitiveNone { q }),
            author: Principal::Program("tools/twin/kiln_claims.py".to_owned()),
        };
        let place = Place { sha256: api, locator: "no row: facility_id".to_owned() };
        let (class, origin) = (EvidenceClassKind::Measured, EvidenceOrigin::ObservedPublic);
        let cluster = disclosure("E-GGRT 2023 subpart H");
        let claim = Claim::observe(statement, class, origin, place, cluster, ConfLabel::public(), None)
            .map_err(|code| format!("{mine_id}: {code}"))?;
        let ours = claim.id().digest().to_hex();
        same.expect("the id of a plant without a report", ours == *id, || format!("{mine_id}: {ours}, not {id}"));
        if n == 0 {
            let (ours, theirs) = (claim.json().encode(), none.get("first").map(Json::encode));
            let right = theirs.as_ref() == Some(&ours);
            same.expect("the first such plant's bytes are the reference's", right, || ours.clone());
        }
        try_none(acts, acted, &claim, q);
    }
    same.expect("no plant without a report is left out", without.next().is_none(), || {
        format!("{} listed", listed.len())
    });
    Ok(())
}

/// "None found" is worth what the search was worth, and is no figure (G-ABS).
fn try_none(acts: &Acts<'_>, t: &mut Tally, claim: &Claim, q: exact::Rational) {
    let case = || format!("{:?}", claim.statement().subject);
    t.expect("a search that finds most kilns may say that there is none", (acts.says_none)(claim) == Ok(q), case);
    let of = |value| Statement { value, ..claim.statement().clone() };
    let sum = Claim::derive(of(Value::Micrograms(0)), TransformKind::Aggregation, &[claim], None);
    t.expect("no report makes no zero (207)", refused(sum) == Some(NOT_A_NUMBER), case);
    let zero = Statement { measurand: Measurand::Wording, ..of(Value::Words("0 t".to_owned())) };
    let zero = refused(Claim::derive(zero, TransformKind::Copy, &[claim], None));
    t.expect("no report makes no words that say zero (207)", zero == Some(NOT_A_NUMBER), case);
    for (part, right) in [(q, None), (exact::Rational::from_integer(1), Some(NO_SEARCH))] {
        let search = of(Value::Absent(Absence::A2SensitiveNone { q: part }));
        let search = refused(Claim::derive(search, TransformKind::Copy, &[claim], None));
        t.expect("no step makes a search better than it was (209)", search == right, case);
    }
    let look = |value| {
        (acts.verify)(
            claim,
            Reading {
                value,
                place: Place { sha256: [3; 32], locator: "a permit".to_owned() },
                cluster: ClusterId(hash(0xD0, 8)),
                label: ConfLabel::public(),
                origin: EvidenceOrigin::ObservedPublic,
                method: Method::ReadByReviewer,
                reviewer: Principal::Human("a reviewer".to_owned()),
                within: u64::MAX,
                uncertainty: "none".to_owned(),
                caveat: None,
                read_at: day(400),
            },
        )
        .map(|look| look.assessment().is_some_and(|assessment| assessment.agrees))
    };
    t.expect("a source with a figure disagrees that there is none", look(Value::Micrograms(0)) == Ok(false), case);
    let half = exact::Rational::new(1, 2).unwrap_or(q);
    let second = look(Value::Absent(Absence::A2SensitiveNone { q: half }));
    t.expect("a second search that finds none agrees", second == Ok(true), case);
    let small = look(Value::Absent(Absence::A3SubThreshold));
    t.expect("a source that found a little disagrees that there is none", small == Ok(false), case);
    for idle in [Absence::A0NotLooked, Absence::A1Insensitive, Absence::A4UnrecordedEffort] {
        let judged = refused(look(Value::Absent(idle)));
        t.expect("a look that could not tell checks nothing (209)", judged == Some(NO_SEARCH), case);
    }
    let again = |absence| {
        let (place, cluster) = (Place { sha256: [4; 32], locator: "a list".to_owned() }, ClusterId(hash(0xD0, 7)));
        let (class, origin) = (EvidenceClassKind::Measured, EvidenceOrigin::ObservedPublic);
        Claim::observe(of(Value::Absent(absence)), class, origin, place, cluster, ConfLabel::public(), None)
    };
    for part in [-1, 0, 2] {
        let search = again(Absence::A2SensitiveNone { q: exact::Rational::from_integer(part) });
        t.expect("a search finds more than nothing and at most all (209)", refused(search) == Some(NO_SEARCH), case);
    }
}

/// The records about no plant: two supports, a replacement, and the four other ways to have found nothing.
fn empty_parts(table: &Json, acts: &Acts<'_>, same: &mut Tally, acted: &mut Tally) -> Found<()> {
    let name = |what: &[u8]| hash_domain("org.frankenconcrete.example.v1", what);
    let start = ConcreteTime::from_micros(0);
    let make = |value, class, support| {
        let statement = Statement {
            world: ExecutionMode::Sim,
            subject: Subject::Mine(1),
            stamp: of_2023(start),
            measurand: Measurand::KilnCo2,
            value,
            author: Principal::Program("tools/twin/kiln_claims.py".to_owned()),
        };
        let place = Place { sha256: name(b"file").0, locator: "nowhere".to_owned() };
        let (origin, cluster) = (EvidenceOrigin::Synthetic, ClusterId(name(b"disclosure")));
        Claim::observe(statement, class, origin, place, cluster, ConfLabel::public(), support)
    };
    let range = |low: &str, high: &str| -> Found<SupportRange> {
        SupportRange::new(share(low)?, share(high)?).map_err(|error| error.to_string())
    };
    // The axes in the wrong order, and a bound that is not in its lowest terms: neither may show in the bytes.
    let ranges = [
        (SupportAxis::WaterCementitiousRatio, range("4/10", "6/10")?),
        (SupportAxis::CuringTemperatureCelsius, range("-5/2", "35/1")?),
    ];
    let scope = SupportId::from_digest(name(b"scope"));
    let bounded = |ranges: &[(SupportAxis, SupportRange)]| Support::new(scope, ranges).map_err(|code| code.to_string());
    let twice = refused(Support::new(scope, &[ranges[0], ranges[0]])) == Some(OUTSIDE_SUPPORT);
    acted.expect("one axis bounded twice refuses 208", twice, String::new);
    let class = EvidenceClassKind::ModelledCalibrated;
    let loose = refused(make(Value::Micrograms(7), class, None)) == Some(OUTSIDE_SUPPORT);
    acted.expect("a calibrated model without a support refuses 208", loose, String::new);

    let bad = |code: RefusalCode| format!("a record about no plant: {code}");
    let first = make(Value::Micrograms(7), class, Some(bounded(&ranges)?)).map_err(bad)?;
    let next = make(Value::Micrograms(8), EvidenceClassKind::Measured, None).and_then(|next| next.replacing(&first));
    let mut made = vec![first, next.map_err(bad)?];
    for absence in [Absence::A0NotLooked, Absence::A1Insensitive, Absence::A3SubThreshold, Absence::A4UnrecordedEffort]
    {
        let claim = make(Value::Absent(absence), EvidenceClassKind::Measured, None).map_err(bad)?;
        let right = refused((acts.says_none)(&claim)) == Some(NO_SEARCH);
        acted.expect("only a search may say that there is none (209)", right, || format!("{absence:?}"));
        made.push(claim);
    }
    let theirs: Vec<String> = list(table, "forms")?.iter().map(Json::encode).collect();
    let mine: Vec<String> = made.iter().map(|claim| claim.json().encode()).collect();
    same.expect("the bytes of the records about no plant", mine == theirs, || format!("{mine:?}"));
    Ok(())
}

/// What an adoption, a verification and a replacement may and may not do to one claim. The third claim is the first with
/// its unmodeled risk.
fn try_acts(acts: &Acts<'_>, t: &mut Tally, plant: &str, claims: [&Claim; 3], reading: &Reading) {
    use EvidenceClassKind as Class;
    let case = || plant.to_owned();
    let (human, agent) = (Principal::Human("a reviewer".to_owned()), Principal::Agent("an agent".to_owned()));
    let later = day(400);
    let [claim, assessed, sure] = claims;
    let id = claim.id();

    // FX-VERIFY-01 and NL-3: a signature is no evidence. G-UU: nobody decides on a claim that hides what it leaves out.
    let decide = |claim: &Claim, who: &Principal| (acts.adopt)(claim, "which plants to list", who.clone(), later);
    let hidden = refused(decide(claim, &human)) == Some(NO_RISK);
    t.expect("a claim without its unmodeled risk cannot be adopted (402)", hidden, case);
    let adoption = decide(sure, &human);
    t.expect("a person may adopt a claim", adoption.as_ref().is_ok_and(|act| act.claim() == sure.id()), case);
    let adoptions: Vec<Adoption> = adoption.into_iter().collect();
    let kept = sure.id() != id && sure.risk().is_some() && sure.evidence() == claim.evidence();
    t.expect("the unmodeled risk makes another claim on the same grounds", kept, case);
    let raised = |adoptions: &[Adoption]| (acts.may_be_called)(sure, Class::Measured, adoptions);
    let attested = refused(raised(&adoptions)) == Some(ATTESTED);
    t.expect("an adoption that would raise the class refuses 203", attested, case);
    t.expect("a class that is too high refuses 201", refused(raised(&[])) == Some(ABOVE_CEILING), case);
    t.expect("the claim's own class passes", (acts.may_be_called)(claim, Class::Derived, &[]).is_ok(), case);
    t.expect("software cannot adopt a claim", refused(decide(sure, &agent)) == Some(ATTESTED), case);

    // INV-CLAIM-1: a correction is another claim that names the one it corrects.
    let Value::Micrograms(ours) = claim.statement().value else { return };
    let corrected = Statement { value: Value::Micrograms(ours + 1), ..claim.statement().clone() };
    let corrected = Claim::derive(corrected, TransformKind::Arithmetic, &[claim], None);
    let corrected = corrected.and_then(|corrected| corrected.replacing(claim));
    let right = corrected.is_ok_and(|corrected| corrected.replaces() == Some(id) && corrected.id() != id);
    t.expect("a correction names the claim it replaces", right && claim.replaces().is_none(), case);

    // FX-VERIFY-02 and NL-12: a second claim, with every field, that names the first.
    let named = assessed.assessment().is_some_and(|assessment| assessment.of == id) && assessed.id() != id;
    t.expect("a verification is another claim and names the first", named, case);
    t.expect("the source's own words are measured", assessed.evidence().class() == Class::Measured, case);
    let shown = |value| (acts.verify)(claim, Reading { value, ..reading.clone() });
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
        Claim::observe(statement, Class::Measured, origin, reading.place.clone(), cluster, ConfLabel::public(), None);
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
    /// Which of [`SUPPORTS`] bound it.
    supports: BTreeSet<u8>,
    /// The days of collection, availability and recording.
    days: [i128; 3],
    /// Whether it says that nothing was found.
    none: bool,
}

/// The supports of the graphs: a scope, an axis, and its bounds.
const SUPPORTS: [(u64, SupportAxis, i128, i128); 4] = [
    (0, SupportAxis::CuringTemperatureCelsius, 5, 30),
    (0, SupportAxis::CuringTemperatureCelsius, 15, 40),
    (0, SupportAxis::SpecimenAgeDays, 7, 28),
    (1, SupportAxis::RelativeHumidity, 0, 20),
];

fn support(which: u8) -> Result<Support, RefusalCode> {
    let (scope, axis, low, high) = SUPPORTS[usize::from(which)];
    let [low, high] = [low, high].map(exact::Rational::from_integer);
    let range = SupportRange::new(low, high).map_err(|error| error.refusal_code())?;
    Support::new(SupportId::from_digest(hash(0x5A, scope)), &[(axis, range)])
}

fn known([collected, available, recorded]: [i128; 3]) -> QuadStamp {
    QuadStamp {
        valid_from: day(0),
        valid_to: day(0),
        collected: day(collected),
        available: day(available),
        recorded: day(recorded),
    }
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
        stamp: known([1, 1, 1]),
        measurand,
        value: Value::Words("must monitor and report".to_owned()),
        author: Principal::Human("counsel".to_owned()),
    };
    let observe = |measurand, class| {
        Claim::observe(say(measurand), class, origin, place.clone(), cluster, ConfLabel::public(), None)
    };
    for class in [Class::Elicited, Class::Assumed, Class::Assertion] {
        t.expect("a judgment on a meaning passes", observe(Measurand::Meaning, class).is_ok(), || format!("{class:?}"));
    }
    for class in [Class::Measured, Class::Derived, Class::ModelledUncalibrated] {
        let right = refused(observe(Measurand::Meaning, class)) == Some(ABOVE_CEILING);
        t.expect("a meaning as more than a judgment refuses 201", right, || format!("{class:?}"));
    }
    let copied = observe(Measurand::Wording, Class::Measured)
        .and_then(|words| Claim::derive(say(Measurand::Meaning), TransformKind::Copy, &[&words], None));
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
    const LEAVES: [Class; 8] = [
        Class::Measured,
        Class::Derived,
        Class::ModelledCalibrated,
        Class::ModelledUncalibrated,
        Class::Transferred,
        Class::Elicited,
        Class::Assumed,
        Class::Assertion,
    ];
    const STEPS: [TransformKind; 11] = [
        TransformKind::Copy,
        TransformKind::ExactConversion,
        TransformKind::Arithmetic,
        TransformKind::Aggregation,
        TransformKind::RegulatoryFormula,
        TransformKind::EstimatedBridge,
        TransformKind::Model { validated: true },
        TransformKind::Model { validated: false },
        TransformKind::Transfer,
        TransformKind::Assumption,
        TransformKind::Extraction,
    ];
    let pick = |rng: &mut Rng, below: usize| usize::try_from(rng.next_u64() % below as u64).unwrap_or(0);
    let mut books: Vec<Entry> = Vec::new();
    let leaves = 2 + pick(rng, 3);
    let size = leaves + 1 + pick(rng, 2);
    for at in 0..size {
        let case = || format!("graph {n}, claim {at}");
        let said = |days, none| Statement {
            world: ExecutionMode::Replay,
            subject: Subject::GhgrpFacility(n),
            stamp: known(days),
            measurand: Measurand::ReportedCo2,
            // No two claims of a graph hold the same.
            value: if none {
                let q = exact::Rational::new(1, at as i128 + 1).unwrap_or(exact::Rational::from_integer(1));
                Value::Absent(Absence::A2SensitiveNone { q })
            } else {
                Value::Micrograms(at as i128)
            },
            author: Principal::Program("xtask".to_owned()),
        };
        let days = [(); 3].map(|()| i128::from(rng.next_u64() % 9));
        let own = u8::try_from(pick(rng, 2 * SUPPORTS.len())).unwrap_or(0);
        let own = (usize::from(own) < SUPPORTS.len()).then_some(own);
        let entry = if at < leaves {
            let class = LEAVES[pick(rng, LEAVES.len())];
            let disclosure = u8::try_from(pick(rng, 6)).unwrap_or(0);
            let (compartments, embargoes) = (some(rng, 3), some(rng, 3));
            let none = pick(rng, 8) == 0;
            let observe = |days, own: Option<u8>| {
                let place = Place { sha256: hash(0xF1, at as u64).0, locator: format!("row {at}") };
                let cluster = ClusterId(hash(0xD0, disclosure.into()));
                let (origin, label) = (EvidenceOrigin::ObservedPublic, restricted(&compartments, &embargoes));
                let own = own.map(support).transpose()?;
                Claim::observe(said(days, none), class, origin, place, cluster, label, own)
            };
            let bounded = matches!(class, Class::ModelledCalibrated | Class::Transferred);
            if bounded && own.is_none() {
                let right = refused(observe(days, own)) == Some(OUTSIDE_SUPPORT);
                t.expect("a class that needs a support refuses 208 without one", right, case);
            }
            let own = own.or(bounded.then_some(0));
            observe(days, own).map(|claim| Entry {
                claim,
                class,
                inputs: Vec::new(),
                disclosures: BTreeSet::from([disclosure]),
                compartments,
                embargoes,
                supports: own.into_iter().collect(),
                days,
                none,
            })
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
            let none = from.iter().any(|entry| entry.none);
            let derive =
                |own: Option<u8>, none| Claim::derive(said(days, none), step, &claims, own.map(support).transpose()?);
            if needs_support(step) && own.is_none() {
                let right = refused(derive(own, none)) == Some(OUTSIDE_SUPPORT);
                t.expect("a step that needs a support refuses 208 without one", right, case);
            }
            let own = own.or(needs_support(step).then_some(0));
            if none {
                let right = refused(derive(own, false)) == Some(NOT_A_NUMBER);
                t.expect("no figure is made from a claim that holds none (207)", right, case);
            }
            let mut supports: BTreeSet<u8> = all(|entry| &entry.supports);
            supports.extend(own);
            // The latest of its own days and of its inputs'.
            let latest = |which: usize| from.iter().map(|entry| entry.days[which]).fold(days[which], i128::max);
            derive(own, none).map(|claim| Entry {
                claim,
                class,
                disclosures: all(|entry| &entry.disclosures),
                compartments: all(|entry| &entry.compartments),
                embargoes: all(|entry| &entry.embargoes),
                supports,
                days: [latest(0), latest(1), latest(2)],
                none,
                inputs,
            })
        };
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
        placed(rng, t, &entry, acts, case);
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
                read_at: day(30),
            },
        );
        let both = restricted(&(&compartments | &entry.compartments), &(&embargoes | &entry.embargoes));
        let then = QuadStamp { collected: day(30), available: day(30), recorded: day(30), ..claim.statement().stamp };
        let dated = checked.as_ref().is_ok_and(|check| check.statement().stamp == then);
        t.expect("a check has the period of the claim and its own times", dated, case);
        let bounded = checked.as_ref().is_ok_and(|check| {
            check.supports() == claim.supports() && check.holds_at(None).is_ok() == entry.supports.is_empty()
        });
        t.expect("a check holds where the claim does", bounded, case);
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

/// Where a claim holds and when it was known, against the books.
fn placed(rng: &mut Rng, t: &mut Tally, entry: &Entry, acts: &Acts<'_>, case: impl Fn() -> String + Copy) {
    let claim = &entry.claim;
    let theirs: Vec<Support> = entry.supports.iter().filter_map(|which| support(*which).ok()).collect();
    let same = claim.supports().len() == theirs.len() && theirs.iter().all(|one| claim.supports().contains(one));
    t.expect("every support stays on it, once each", same, case);

    // A point in one scope, on some of the axes.
    let scope = rng.next_u64() % 2;
    let mut at: BTreeMap<SupportAxis, i128> = BTreeMap::new();
    for (_, axis, ..) in SUPPORTS {
        if !rng.next_u64().is_multiple_of(4) {
            at.insert(axis, i128::from(rng.next_u64() % 45));
        }
    }
    let coordinates: Vec<(SupportAxis, exact::Rational)> =
        at.iter().map(|(axis, value)| (*axis, exact::Rational::from_integer(*value))).collect();
    let inside = entry.supports.iter().all(|which| {
        let (domain, axis, low, high) = SUPPORTS[usize::from(*which)];
        domain == scope && at.get(&axis).is_some_and(|value| low <= *value && *value <= high)
    });
    let point = SupportPoint::new(SupportId::from_digest(hash(0x5A, scope)), &coordinates).ok();
    let judged = refused((acts.holds_at)(claim, point.as_ref()));
    let right = point.is_some() && judged == (!inside).then_some(OUTSIDE_SUPPORT);
    t.expect("it holds where every support under it does, and refuses 208 elsewhere", right, case);
    let anywhere = refused((acts.holds_at)(claim, None)) == (!entry.supports.is_empty()).then_some(OUTSIDE_SUPPORT);
    t.expect("a use that does not say where refuses 208 on a bounded claim", anywhere, case);

    let stamp = known(entry.days);
    t.expect("none of its times is earlier than an input's", claim.statement().stamp == stamp, case);
    let [decision, anchor] = [(); 2].map(|()| i128::from(rng.next_u64() % 9));
    let seen = entry.days[1] <= decision && entry.days[2] <= anchor;
    let judged = refused(claim.visible_as_of(day(decision), day(anchor)));
    t.expect("nobody decides on what came later (206)", judged == (!seen).then_some(AFTER_CUTOFF), case);
    let backwards = QuadStamp { valid_to: day(-1), ..stamp };
    let backwards = Statement { stamp: backwards, ..claim.statement().clone() };
    let backwards = Claim::derive(backwards, TransformKind::Copy, &[claim], None);
    t.expect("a period that ends before it starts refuses 169", refused(backwards) == Some(ENDS_FIRST), case);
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
