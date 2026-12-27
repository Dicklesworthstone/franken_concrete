//! What the claim about a cement plant's reported CO2 is worth on a day, and whether it may be used for something (plan
//! §7.8, BD-006).
//!
//! `tools/twin/kiln_claims.py` makes the claims' ids from EPA's files, and `xtask check-claim` holds them to those
//! files. This module builds the same claims again from the compiled table and asks `fconc_core::claim_day` about them.

use super::binding::{date, midnight};
use super::plants::{CLAIMS, TABLE, field, items, text};
use super::{CliError, options};
use fconc_core::blake3::{ContentHash, hash_domain};
use fconc_core::claim::{EvidenceClassKind, EvidenceOrigin, ExecutionMode, TransformKind};
use fconc_core::claim_day::{Records, Use, may_be_used};
use fconc_core::claim_record::{
    Absence, Claim, Measurand, Method, Place, Principal, Reading, Statement, Subject, Value,
};
use fconc_core::conf::ConfLabel;
use fconc_core::gaterec::json::Json;
use fconc_core::identity::ClusterId;
use fconc_core::ids::{IdMint, Source};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{CalendarRef, ConcreteTime, QuadStamp};
use fconc_core::units::exact;
use fconc_core::units::rational::Rational;
use fconc_core::uu::{CombineRule, Key, UnmodeledRisk, UuComponent};
use fconc_wire::billing::written;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const VALUED: [&str; 4] = ["plant", "as-of", "taken-for", "for"];
const PROGRAM: &str = "tools/twin/kiln_claims.py";
const DAY_US: i64 = 86_400_000_000;
/// Micrograms in a tonne.
const TONNE: i128 = 1_000_000_000_000;
/// What a claim can be taken for, in the words of the option.
const TAKEN_FOR: [(&str, Measurand, &str); 5] = [
    (
        "reported-co2e",
        Measurand::ReportedCo2Equivalent,
        "the three gases that the plant reported to EPA, together as CO2",
    ),
    ("reported-co2", Measurand::ReportedCo2, "the CO2 that the plant reported to EPA"),
    ("reported-methane", Measurand::ReportedMethane, "the methane that the plant reported to EPA"),
    ("reported-n2o", Measurand::ReportedNitrousOxide, "the nitrous oxide that the plant reported to EPA"),
    ("kiln-co2", Measurand::KilnCo2, "the CO2 that a kiln gave off"),
];
const LIMITATION: &str = "This is about evidence. It gives nobody leave to act, and it does not say that a figure is right. The plants work out what they report to EPA themselves, for the calendar year 2023. EPA's workbook repeats the same report, so its agreement shows that the figure was read correctly and is no second measurement. `Known` therefore means: this is what was reported. The one risk that the claim tells is that of a misread figure; how far a plant's own sum may be off is not in it. Three gases are added with EPA's weights of 1, 25 and 298. For a plant without a report the claim says that none was found, and how good the search was; that is no proof that the plant has no kiln. A day here ends at midnight UTC. No decision to use one of these claims is recorded in this build, so `authority` is empty.";

/// What the build holds about one plant.
struct Held {
    claim: Claim,
    /// The look into EPA's workbook that the claim was held against, if there was one by the day asked for.
    check: Option<Claim>,
    /// When the last of it could be known.
    through: ConcreteTime,
}

/// When something was read, and the digest of the file.
fn source(claims: &Json, name: &str) -> ([u8; 32], ConcreteTime) {
    let row = field(field(claims, "sources"), name);
    let digest = ContentHash::from_hex(text(field(row, "sha256"))).expect("a digest in the compiled table");
    (digest.0, ConcreteTime::from_micros(whole(field(row, "read_at_us"))))
}

fn whole<T: std::str::FromStr>(value: &Json) -> T {
    text(value).parse().unwrap_or_else(|_| panic!("the compiled table should hold a whole number here"))
}

fn micrograms(tonnes: &Json) -> i128 {
    Rational::parse_decimal(text(tonnes))
        .and_then(|tonnes| tonnes.checked_mul(Rational::integer(TONNE)))
        .and_then(Rational::exact_integer)
        .expect("a decimal number of tonnes in the compiled table")
}

/// Micrograms as tonnes in decimal digits.
fn tonnes(ug: i128) -> String {
    let digits = format!("{}.{:012}", ug / TONNE, ug % TONNE);
    digits.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn share(value: &Json) -> exact::Rational {
    let (part, all) = text(value).split_once('/').expect("a share in the compiled table");
    let part = part.parse().ok().zip(all.parse().ok()).and_then(|(part, all)| exact::Rational::new(part, all).ok());
    part.expect("a share in the compiled table")
}

/// What a file says about the year 2023, taken at `at`.
fn statement(subject: Subject, at: ConcreteTime, measurand: Measurand, value: Value) -> Statement {
    let [valid_from, valid_to] = [1_672_531_200_000_000, 1_704_067_200_000_000].map(ConcreteTime::from_micros);
    Statement {
        world: ExecutionMode::Replay,
        subject,
        stamp: QuadStamp { valid_from, valid_to, collected: at, available: at, recorded: at },
        measurand,
        value,
        author: Principal::Program(PROGRAM.to_owned()),
    }
}

fn disclosure(name: &str) -> ClusterId {
    ClusterId(hash_domain("org.frankenconcrete.disclosure.v1", name.as_bytes()))
}

fn observed(statement: Statement, place: Place, cluster: ClusterId) -> Claim {
    let (class, origin) = (EvidenceClassKind::Measured, EvidenceOrigin::ObservedPublic);
    Claim::observe(statement, class, origin, place, cluster, ConfLabel::public(), None).expect(BUILT)
}

const BUILT: &str = "xtask check-claim has built this claim before";

/// The three gases of a plant's report together, as it stood at the end of a day.
///
/// How often such a figure is misread was counted when EPA's workbook was opened. Before that moment the claim cannot
/// say it, and it has not been held against the workbook either.
fn reported(claims: &Json, kiln: &Json, day: ConcreteTime) -> Held {
    let ((api, read), (book, opened)) = (source(claims, "EPA-09"), source(claims, "EPA-GHGRP-SUM"));
    let id = text(field(kiln, "ghgrp_id"));
    let subject = Subject::GhgrpFacility(whole(field(kiln, "ghgrp_id")));
    let cluster = disclosure(&format!("E-GGRT {id} 2023 subpart H"));
    let gases = [Measurand::ReportedCo2, Measurand::ReportedMethane, Measurand::ReportedNitrousOxide];
    let rows = items(field(kiln, "tonnes")).iter().zip(items(field(kiln, "rows")));
    let (mut made, mut total) = (Vec::new(), 0);
    for ((measurand, weight), (amount, row)) in gases.into_iter().zip(items(field(claims, "weights"))).zip(rows) {
        let ug = micrograms(amount);
        total += whole::<i128>(weight) * ug;
        let place = Place { sha256: api, locator: format!("row {}, counted from 0: ghg_quantity", text(row)) };
        made.push(observed(statement(subject, read, measurand, Value::Micrograms(ug)), place, cluster));
    }
    let sum = statement(subject, read, Measurand::ReportedCo2Equivalent, Value::Micrograms(total));
    let inputs: Vec<&Claim> = made.iter().collect();
    let claim = Claim::derive(sum, TransformKind::RegulatoryFormula, &inputs, None).expect(BUILT);
    if day < opened {
        return Held { claim, check: None, through: read };
    }
    let misread = field(claims, "misread");
    let class = Key(hash_domain("org.frankenconcrete.reference-class.v1", text(field(misread, "class")).as_bytes()));
    let part = UuComponent::RefClass { class, eps: share(field(misread, "eps")) };
    let risk = UnmodeledRisk::new(vec![part], CombineRule::UnionBound).expect(BUILT);
    let claim = claim.with_risk(risk).expect(BUILT);
    let locator = format!(
        "ghgp_data_2023.xlsx, Direct Point Emitters, row {}: Cement Production",
        text(field(kiln, "workbook_row"))
    );
    let check = claim.verify_against_source(Reading {
        value: Value::Micrograms(micrograms(field(kiln, "workbook_t"))),
        place: Place { sha256: book, locator },
        cluster,
        label: ConfLabel::public(),
        origin: EvidenceOrigin::ObservedPublic,
        method: Method::FoundByProgram(PROGRAM.to_owned()),
        reviewer: Principal::Program(PROGRAM.to_owned()),
        within: whole(field(claims, "within_ug")),
        uncertainty: text(field(claims, "uncertainty")).to_owned(),
        caveat: Some(text(field(claims, "caveat")).to_owned()),
        read_at: opened,
    });
    Held { claim, check: Some(check.expect(BUILT)), through: opened }
}

/// That EPA's answer has no kiln report for 2023 from a plant.
fn none_found(claims: &Json, mine: u32) -> Held {
    let (api, read) = source(claims, "EPA-09");
    let value = Value::Absent(Absence::A2SensitiveNone { q: share(field(field(claims, "none_found"), "q")) });
    let place = Place { sha256: api, locator: "no row: facility_id".to_owned() };
    let says = statement(Subject::Mine(mine), read, Measurand::KilnCo2, value);
    Held { claim: observed(says, place, disclosure("E-GGRT 2023 subpart H")), check: None, through: read }
}

fn meant(measurand: Measurand) -> (&'static str, &'static str) {
    let row = TAKEN_FOR.iter().find(|row| row.1 == measurand).expect("the claims are about nothing else");
    (row.0, row.2)
}

/// Why a claim may not be used so, in the order of the guards.
fn why(code: RefusalCode, held: &Held, asked: Measurand, day: &str) -> String {
    let (is, wanted) = (meant(held.claim.statement().measurand).1, meant(asked).1);
    match code {
        RefusalCode::MeasurandMismatch => format!("The claim is about {is}, not about {wanted}."),
        RefusalCode::MeasurandFamilyCrossing => {
            format!("The claim is about {is}. That is something else than {wanted}: a report is no measurement.")
        }
        RefusalCode::AvailableAfterDecision => {
            let read = written(held.claim.statement().stamp.available.micros().div_euclid(DAY_US));
            format!("It could not be known on {day}: EPA's answer was read on {read}.")
        }
        RefusalCode::UuMissing => "It does not tell its risk, so nothing may be decided by it.".to_owned(),
        RefusalCode::NotObservableAsNumber => {
            "It says that nothing was found. That is no number to decide by, and not zero.".to_owned()
        }
        other => format!("{}.", other.meaning()),
    }
}

/// `fconc claim assess`: the claim about one plant's reported CO2 as it stood on a day.
pub(super) fn assess(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &VALUED, &[])?;
    let id = opts.required("plant")?;
    let (table, claims) = (Json::parse(TABLE), Json::parse(CLAIMS));
    let (table, claims) = (table.expect("compiled plants"), claims.expect("compiled claims"));
    let plant = items(field(&table, "plants")).iter().find(|plant| text(field(plant, "msha_id")) == id);
    let plant = plant.ok_or_else(|| {
        CliError::usage(format!("No plant has MSHA id {id:?}; run fconc twin plants for the ids in this build"))
    })?;
    let opened = source(&claims, "EPA-GHGRP-SUM").1;
    let last = written(opened.micros().div_euclid(DAY_US));
    let on = opts.optional("as-of").unwrap_or(&last);
    let calendar = IdMint::new(1).and_then(|mut mint| mint.mint::<Source>()).expect("one source has a number");
    let day = date(CalendarRef::Publisher(calendar), on)
        .filter(|day| day.year() >= 1970)
        .ok_or_else(|| CliError::usage(format!("--as-of {on:?} is no day since 1970; write it as {last}")))?;
    // The last moment of the day.
    let day = ConcreteTime::from_micros(midnight(&day).micros() + DAY_US - 1);
    let decide = match opts.optional("for").unwrap_or("show") {
        "show" => false,
        "decide" => true,
        other => return Err(CliError::usage(format!("--for takes show or decide, not {other:?}"))),
    };

    let report = field(plant, "epa").get("E-GGRT").map(|site| text(field(site, "id")));
    let kiln = items(field(&claims, "kilns")).iter().find(|kiln| Some(text(field(kiln, "ghgrp_id"))) == report);
    let held =
        kiln.map_or_else(|| none_found(&claims, whole(field(plant, "msha_id"))), |kiln| reported(&claims, kiln, day));
    let asked = match opts.optional("taken-for") {
        None => held.claim.statement().measurand,
        Some(name) => TAKEN_FOR.iter().find(|row| row.0 == name).map(|row| row.1).ok_or_else(|| {
            let names: Vec<&str> = TAKEN_FOR.iter().map(|row| row.0).collect();
            CliError::usage(format!("--taken-for takes one of {}, not {name:?}", names.join(", ")))
        })?,
    };
    let checks: Vec<&Claim> = held.check.iter().collect();
    let records = Records { claims: &checks, ..Records::default() };
    let readers = ConfLabel::public();
    let wanted = Use { measurand: asked, decide, observed: true, point: None, readers: &readers };
    let seen = may_be_used(&held.claim, day, &records, &wanted).map_err(|refused| {
        let codes = [refused.code()].into_iter().chain(refused.also().iter().copied());
        let what: Vec<String> = codes.map(|code| why(code, &held, asked, on)).collect();
        CliError { also: refused.also().to_vec(), ..CliError::domain(refused.code(), what.join(" ")) }
    })?;

    let amount = match &held.claim.statement().value {
        Value::Micrograms(ug) => Json::Str(tonnes(*ug)),
        _ => Json::Null,
    };
    let check = held.check.as_ref().map_or(Json::Null, Claim::json);
    let shown = |key| field(plant, key).clone();
    Ok(VerbOutput::ClaimAssess(JsonDocument(Json::obj(vec![
        ("scope", Json::str("ObservedPublic")),
        ("last_evidence_us", Json::Str(held.through.micros().to_string())),
        ("plant", Json::obj(vec![("msha_id", shown("msha_id")), ("name", shown("name")), ("state", shown("state"))])),
        ("as_of", Json::str(on)),
        ("taken_for", Json::str(meant(asked).0)),
        ("used_for", Json::str(if decide { "decide" } else { "show" })),
        ("tonnes", amount),
        ("assessment", seen.json()),
        ("digest", Json::Str(seen.digest().to_hex())),
        ("claim", held.claim.json()),
        ("check", check),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
