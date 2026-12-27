//! Which approvals on file cover a use of a mix, a material source or a product on a day, by what was known on a day.
//!
//! `fconc_core::determ` judges: an approval records what somebody with the authority decided, it covers only the thing
//! it names, on its conditions and within its days, and none is a permission to dispatch. This module reads the file,
//! adds the day on which an approval came on file, and says in words why an approval does not cover a use.

use super::binding::{date, midnight};
use super::{CliError, Json, JsonDocument, VerbOutput, scenario as s};
use fconc_core::blake3::hash_bytes;
use fconc_core::determ::{ExternalDetermination, Issuer, Key, Recorded, Revocation, Scope, Use, Verification};
use fconc_core::ids::{IdMint, Source};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{CalendarRef, ConcreteTime};

const SCHEMA: &str = "fconc.quality.approvals.v1";
const KINDS: [(&str, Scope); 5] = [
    ("MixApproval", Scope::MixApproval),
    ("SourceApproval", Scope::SourceApproval),
    ("EpdVerification", Scope::EpdVerification),
    ("Qualification", Scope::Qualification),
    ("Dispatch", Scope::Dispatch),
];
const DAY_US: i64 = 86_400_000_000;
/// Every use is held against every approval.
const MAX_PAIRS: usize = 100_000;
const LIMITATION: &str = "The file says what was approved; this command authenticates no letter, signature or list, and it approves nothing. A use is covered only by an approval of the same kind for exactly the same name, so write the version of a mix into its name. Days are whole days: an approval covers its first and its last day, and a revocation counts from the day it takes effect, once it is on file. Nothing here says that a mix meets its specification, or that a truck may leave.";

/// A day as it stands in the file, and its first moment.
#[derive(Clone, Copy)]
struct Day<'a> {
    iso: &'a str,
    at: ConcreteTime,
}

struct Approval<'a> {
    id: &'a str,
    kind: (&'static str, Scope),
    subject: &'a str,
    conditions: Vec<&'a str>,
    from: Day<'a>,
    through: Day<'a>,
    on_file: Day<'a>,
    /// The days on which each revocation takes effect and came on file.
    revoked: Vec<(Day<'a>, Day<'a>)>,
    /// The record; or why there is none, with the code.
    record: Result<Recorded, (RefusalCode, Vec<&'static str>)>,
}

struct Asked<'a> {
    id: &'a str,
    kind: (&'static str, Scope),
    subject: &'a str,
    meets: Vec<&'a str>,
    on: Day<'a>,
    known_on: Day<'a>,
}

fn key(words: &str) -> Key {
    Key(hash_bytes(words.as_bytes()))
}

fn label<'a>(row: &'a Json, name: &str) -> Result<&'a str, CliError> {
    let words = s::text(s::required(row, name)?, name)?;
    if words.is_empty() || words.len() > 512 || words.trim() != words || words.chars().any(char::is_control) {
        return Err(CliError::usage(format!("{name} needs 1 to 512 bytes, without spaces at its ends")));
    }
    Ok(words)
}

fn labels<'a>(row: &'a Json, name: &str) -> Result<Vec<&'a str>, CliError> {
    s::array(s::required(row, name)?, name)?.iter().map(|word| s::text(word, name)).collect()
}

fn kind(row: &Json, name: &str) -> Result<(&'static str, Scope), CliError> {
    let word = label(row, name)?;
    let known = KINDS.map(|(word, _)| word).join(", ");
    KINDS
        .into_iter()
        .find(|(kind, _)| *kind == word)
        .ok_or_else(|| CliError::usage(format!("{name} is {word:?}; it must be one of {known}")))
}

fn day<'a>(calendar: CalendarRef, row: &'a Json, name: &str) -> Result<Day<'a>, CliError> {
    let iso = label(row, name)?;
    let found = date(calendar, iso)
        .ok_or_else(|| CliError::usage(format!("{name} {iso:?} is no day; write it as 2026-12-25")))?;
    Ok(Day { iso, at: midnight(&found) })
}

fn approval<'a>(calendar: CalendarRef, row: &'a Json) -> Result<Approval<'a>, CliError> {
    let fields = [
        "id",
        "kind",
        "subject",
        "issuer",
        "conditions",
        "valid_from",
        "valid_through",
        "document",
        "verified",
        "on_file",
        "revocations",
    ];
    s::object(row, "approval", &fields)?;
    let issuer = s::required(row, "issuer")?;
    s::object(issuer, "issuer", &["kind", "name"])?;
    let (who, name) = (label(issuer, "kind")?, key(label(issuer, "name")?));
    let issuer = match who {
        "Human" => Issuer::Human(name),
        "Organization" => Issuer::Organization(name),
        "Agent" => Issuer::Agent(name),
        "Service" => Issuer::Service(name),
        _ => {
            return Err(CliError::usage(format!(
                "issuer kind is {who:?}; it must be one of Human, Organization, Agent, Service"
            )));
        }
    };
    let verified = s::required(row, "verified")?;
    let verification = if verified == &Json::Null {
        Verification::Unverified
    } else {
        s::object(verified, "verified", &["by", "record"])?;
        let record = key(label(verified, "record")?);
        match label(verified, "by")? {
            "Signature" => Verification::Signature(record),
            "VerifyAgainstSource" => Verification::VerifyAgainstSource(record),
            other => {
                return Err(CliError::usage(format!(
                    "verified by {other:?}; it must be Signature or VerifyAgainstSource, or null for neither"
                )));
            }
        }
    };
    let (from, through) = (day(calendar, row, "valid_from")?, day(calendar, row, "valid_through")?);
    let (kind, subject) = (kind(row, "kind")?, label(row, "subject")?);
    if kind.1 == Scope::Dispatch {
        return Err(CliError::usage("no approval is a permission to dispatch; only a use may ask for Dispatch"));
    }
    let conditions = labels(row, "conditions")?;
    let mut why = Vec::new();
    if matches!(issuer, Issuer::Agent(_) | Issuer::Service(_)) {
        why.push("software issued it, and software has no authority to approve");
    }
    if verification == Verification::Unverified {
        why.push("nobody verified its document");
    }
    if through.at < from.at {
        why.push("it ends before it begins");
    }
    let given = ExternalDetermination {
        issuer,
        scope: kind.1,
        subject_version: key(subject),
        conditions: conditions.iter().map(|words| key(words)).collect(),
        valid_from: from.at,
        valid_to: ConcreteTime::from_micros(through.at.micros() + DAY_US),
        source: Key(s::hash(s::required(row, "document")?, "document")?),
        verification,
    };
    let mut record = given.record().map_err(|code| (code, why));
    let mut revoked = Vec::new();
    for row in s::array(s::required(row, "revocations")?, "revocations")? {
        s::object(row, "revocation", &["document", "effective", "on_file"])?;
        let source = Key(s::hash(s::required(row, "document")?, "document")?);
        let (effective, on_file) = (day(calendar, row, "effective")?, day(calendar, row, "on_file")?);
        if let Ok(record) = &mut record {
            record.revoke(Revocation { source, effective: effective.at, recorded: on_file.at });
        }
        revoked.push((effective, on_file));
    }
    Ok(Approval {
        id: label(row, "id")?,
        kind,
        subject,
        conditions,
        from,
        through,
        on_file: day(calendar, row, "on_file")?,
        revoked,
        record,
    })
}

fn asked<'a>(calendar: CalendarRef, row: &'a Json) -> Result<Asked<'a>, CliError> {
    s::object(row, "use", &["id", "needs", "subject", "meets", "on", "known_on"])?;
    let on = day(calendar, row, "on")?;
    Ok(Asked {
        id: label(row, "id")?,
        kind: kind(row, "needs")?,
        subject: label(row, "subject")?,
        meets: labels(row, "meets")?,
        on,
        known_on: if row.get("known_on").is_some() { day(calendar, row, "known_on")? } else { on },
    })
}

impl Approval<'_> {
    /// Whether this approval covers the use. One that came on file later was not known.
    fn covers(&self, asked: &Asked) -> bool {
        let need = Use {
            scope: asked.kind.1,
            subject_version: key(asked.subject),
            conditions: asked.meets.iter().map(|words| key(words)).collect(),
        };
        let applies = |record: &Recorded| record.applies(&need, asked.on.at, asked.known_on.at).is_ok();
        self.on_file.at <= asked.known_on.at && self.record.as_ref().is_ok_and(applies)
    }

    /// The same in words; empty if it covers the use.
    fn why_not(&self, asked: &Asked) -> Vec<String> {
        let mut why = Vec::new();
        if self.record.is_err() {
            why.push("it was never recorded as an approval".to_owned());
        }
        if asked.kind.1 == Scope::Dispatch {
            why.push("no approval is a permission to dispatch".to_owned());
        } else if self.kind.1 != asked.kind.1 {
            why.push(format!("it is of kind {}, not {}", self.kind.0, asked.kind.0));
        }
        if self.subject != asked.subject {
            why.push(format!("it is for {:?}", self.subject));
        }
        for words in self.conditions.iter().filter(|words| !asked.meets.contains(words)) {
            why.push(format!("it asks for {words:?}"));
        }
        if asked.on.at < self.from.at {
            why.push(format!("it begins on {}", self.from.iso));
        }
        if asked.on.at > self.through.at {
            why.push(format!("it ended with {}", self.through.iso));
        }
        for (effective, on_file) in &self.revoked {
            if effective.at <= asked.on.at && on_file.at <= asked.known_on.at {
                why.push(format!("it was revoked from {}", effective.iso));
            }
        }
        if self.on_file.at > asked.known_on.at {
            why.push(format!("it came on file on {}", self.on_file.iso));
        }
        why
    }

    /// The first day of a revocation that is on file and has not taken effect yet.
    fn ends_early(&self, asked: &Asked) -> Json {
        let known = self.revoked.iter().filter(|(_, on_file)| on_file.at <= asked.known_on.at);
        known.map(|(effective, _)| effective.iso).min().map_or(Json::Null, Json::str)
    }
}

fn unique<'a>(what: &str, ids: impl Iterator<Item = &'a str>) -> Result<(), CliError> {
    let mut seen = std::collections::BTreeSet::new();
    for id in ids {
        if !seen.insert(id) {
            return Err(CliError::usage(format!("two {what} have the id {id:?}")));
        }
    }
    Ok(())
}

fn reference(code: RefusalCode) -> Json {
    Json::Str(format!("FCONC-REF-{}", code.number()))
}

fn strings<T: AsRef<str>>(words: &[T]) -> Json {
    Json::Arr(words.iter().map(|word| Json::str(word.as_ref())).collect())
}

fn judge(approvals: &[Approval], asked: &Asked) -> Json {
    let covering = approvals.iter().filter(|approval| approval.covers(asked)).map(|approval| {
        Json::obj(vec![
            ("approval", Json::str(approval.id)),
            ("through", Json::str(approval.through.iso)),
            ("revoked_from", approval.ends_early(asked)),
        ])
    });
    let covered_by: Vec<Json> = covering.collect();
    let covered = !covered_by.is_empty();
    let near = |approval: &Approval| approval.kind.1 == asked.kind.1 || approval.subject == asked.subject;
    let others = approvals.iter().filter(|approval| !covered && near(approval)).map(|approval| {
        Json::obj(vec![("approval", Json::str(approval.id)), ("why", strings(&approval.why_not(asked)))])
    });
    Json::obj(vec![
        ("id", Json::str(asked.id)),
        ("needs", Json::str(asked.kind.0)),
        ("subject", Json::str(asked.subject)),
        ("on", Json::str(asked.on.iso)),
        ("known_on", Json::str(asked.known_on.iso)),
        ("covered", Json::Bool(covered)),
        ("refusal", if covered { Json::Null } else { reference(RefusalCode::DeterminationOutOfScope) }),
        ("covered_by", Json::Arr(covered_by)),
        ("why_not", Json::Arr(others.collect())),
    ])
}

pub(super) fn approvals(args: &[String]) -> Result<VerbOutput, CliError> {
    let input = s::load(args)?;
    s::object(&input.value, "approvals file", &["schema", "approvals", "uses"])?;
    if s::text(s::required(&input.value, "schema")?, "schema")? != SCHEMA {
        return Err(CliError::usage(format!("schema must be {SCHEMA}")));
    }
    let source = IdMint::new(1).and_then(|mut mint| mint.mint::<Source>()).expect("one source has a number");
    let calendar = CalendarRef::Publisher(source);
    let rows = |name: &str| s::required(&input.value, name).and_then(|rows| s::array(rows, name));
    let (given, uses) = (rows("approvals")?, rows("uses")?);
    if given.len() * uses.len() > MAX_PAIRS {
        return Err(CliError::usage(format!("approvals times uses exceeds {MAX_PAIRS}; split the uses")));
    }
    let given = given.iter().map(|row| approval(calendar, row)).collect::<Result<Vec<_>, _>>()?;
    let uses = uses.iter().map(|row| asked(calendar, row)).collect::<Result<Vec<_>, _>>()?;
    unique("approvals", given.iter().map(|approval| approval.id))?;
    unique("uses", uses.iter().map(|asked| asked.id))?;
    let on_file = given.iter().map(|approval| {
        let (code, why) = match &approval.record {
            Ok(_) => (Json::Null, Vec::new()),
            Err((code, why)) => (reference(*code), why.clone()),
        };
        Json::obj(vec![
            ("id", Json::str(approval.id)),
            ("kind", Json::str(approval.kind.0)),
            ("subject", Json::str(approval.subject)),
            ("recorded", Json::Bool(approval.record.is_ok())),
            ("refusal", code),
            ("why", strings(&why)),
        ])
    });
    let answers: Vec<Json> = uses.iter().map(|asked| judge(&given, asked)).collect();
    let open = answers.iter().filter(|answer| answer.get("covered") == Some(&Json::Bool(false)));
    let uncovered: Vec<Json> = open.filter_map(|answer| answer.get("id").cloned()).collect();
    Ok(VerbOutput::QualityApprovals(JsonDocument(Json::obj(vec![
        ("scope", Json::str("SuppliedRecords")),
        ("input_digest", Json::Str(input.digest.to_hex())),
        ("issued_by_fc", Json::Bool(false)),
        ("approvals", Json::Arr(on_file.collect())),
        ("uses", Json::Arr(answers)),
        ("uncovered", Json::Arr(uncovered)),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
