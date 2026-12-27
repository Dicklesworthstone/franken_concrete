//! The project's real forecasts in a durable cell (plan §10.5, §10.6; INV-FCST-1 and INV-FCST-4; BD-009).
//!
//! Since the first week, scripts have written one JSON line for every forecast, and a timestamp authority has signed
//! each line's digest ([`crate::witness`]). [`import`] reads such a tape and its witness file and keeps the lines
//! unchanged, so every digest and cutoff stays the original one. Everything is checked before anything is written, and
//! everything held is checked again at each import. A second import of the same lines adds nothing.
//!
//! A forecast counts if it was written, and its digest signed, no later than its cutoff:
//! `recorded_at < t_hi + 1 s <= information_cutoff`. The second allows for authorities that cut the time down to whole
//! seconds. A forecast that was written after its cutoff stays in the cell and is `Late`; one without a timely
//! timestamp is `Unwitnessed`.
//!
//! Not checked here: that a release date in a line is the publisher's own, and that the forecast follows from its
//! input by the script it names. The lane's Python reader replays both.

use crate::durable::{DurableJournal, LoadLimits, StoreError, verified_snapshot_bounded};
use crate::forecast_registry::{Quantile, QuantileForecast};
use crate::journal::{CellId, Checkpoint, Journal, Principal, Stream, WorldKind};
use crate::witness::{Verifier, base64};
use fconc_core::blake3::hash_domain;
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_core::sha256::sha256;
use fconc_core::source_registry::micros;
use fconc_core::units::Rational;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;

pub(crate) const FORECAST: &str = "FMT-PRELEDGER-1";
pub(crate) const WITNESS: &str = "preledger-witness/1";
const SECOND: i64 = 1_000_000;
const DAY: i64 = 86_400 * SECOND;
/// The tapes and their timestamps grow by about 3 MB a month; a cell far beyond that is not one of these.
const LIMITS: LoadLimits = LoadLimits { rows: 10_000, body_bytes: 128 << 20, history_bytes: 1 << 30 };

/// Why nothing was imported.
#[derive(Debug)]
pub enum ImportError {
    /// The file is not a tape of forecasts.
    NotATape(String),
    /// A line doesn't hold what it claims (222).
    Refused(String),
    /// The cell refused, or the disk did.
    Store(StoreError),
}

impl ImportError {
    /// The registered refusal, if a rule was broken.
    #[must_use]
    pub fn refusal(&self) -> Option<RefusalCode> {
        match self {
            Self::NotATape(_) => None,
            Self::Refused(_) => Some(RefusalCode::DigestMismatch),
            Self::Store(error) => error.refusal(),
        }
    }

    /// The process exit class.
    #[must_use]
    pub fn exit(&self) -> u8 {
        match self {
            Self::NotATape(_) => 2,
            Self::Refused(_) => RefusalCode::DigestMismatch.exit(),
            Self::Store(error) => error.exit(),
        }
    }
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotATape(what) | Self::Refused(what) => f.write_str(what),
            Self::Store(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for ImportError {}

impl From<StoreError> for ImportError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}

/// Whether a forecast counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Standing {
    /// Written and signed by its cutoff.
    Counted,
    /// Written at or after its cutoff.
    Late,
    /// Written in time, as far as its own line says, and not signed in time.
    Unwitnessed,
}

/// One forecast of the tape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Registration {
    /// The lane, such as `RL-CON-01`.
    pub lane: String,
    /// The published series.
    pub series: String,
    /// The month or quarter forecast.
    pub target: String,
    /// When the line was written, in microseconds since 1970.
    pub recorded: i64,
    /// The last moment at which it could count.
    pub cutoff: i64,
    /// Who made it.
    pub forecaster: String,
    /// The method, by the name its maker gave it.
    pub protocol: String,
    /// What it says.
    pub quantiles: QuantileForecast,
    /// What is forecast, from which publication it is settled and how it is scored: [`TERMS`], as far as it names them.
    pub terms: Json,
}

/// The fields by which a forecast says what it is about.
pub const TERMS: [&str; 5] = ["basis", "measurand", "resolution", "score", "unit"];

/// Those fields of a line or of a lane.
pub(crate) fn terms(row: &Json) -> Json {
    Json::obj(TERMS.iter().filter_map(|key| Some((*key, row.get(key)?.clone()))).collect())
}

/// How many forecasts of one lane count.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LaneCount {
    /// All forecasts held.
    pub registrations: usize,
    /// Those that count.
    pub counted: usize,
    /// Those written too late.
    pub late: usize,
    /// Those without a timely timestamp.
    pub unwitnessed: usize,
    /// The months or quarters forecast.
    pub targets: BTreeSet<String>,
}

/// The forecasts of a cell and what their timestamps say.
#[derive(Clone, Debug, Default)]
pub struct Book {
    by_digest: BTreeMap<String, Registration>,
    /// Lane, series, target, forecaster and protocol; each stands for one forecast only.
    taken: BTreeSet<[String; 5]>,
    /// The earliest moment by which each digest was signed.
    signed: BTreeMap<String, i64>,
    lines: BTreeSet<[u8; 32]>,
}

/// What an import did and what the cell holds now.
#[derive(Clone, Debug)]
pub struct Import {
    /// Whether the cell is new.
    pub created: bool,
    /// Forecasts added.
    pub registrations: usize,
    /// Timestamps added.
    pub timestamps: usize,
    /// Lines that were there already.
    pub known: usize,
    /// The cell's state after the import.
    pub checkpoint: Checkpoint,
    /// Every forecast held.
    pub book: Book,
}

pub(crate) fn text<'a>(row: &'a Json, key: &str) -> Result<&'a str, String> {
    match row.get(key) {
        Some(Json::Str(value)) => Ok(value),
        _ => Err(format!("{key} is not a string")),
    }
}

pub(crate) fn instant(row: &Json, key: &str) -> Result<i64, String> {
    let stamp = text(row, key)?;
    let at = if in_form(stamp) { micros(stamp) } else { None };
    at.ok_or_else(|| format!("{key} is not a UTC time: {stamp:?}"))
}

/// Whether a stamp has the form `2026-12-15T00:00:00Z`, with up to six decimals of a second. The count of
/// microseconds must not be worked out for any other: a year or an hour of many digits doesn't fit in it.
pub(crate) fn in_form(stamp: &str) -> bool {
    let picture = b"0000-00-00T00:00:00";
    let Some((moment, rest)) = stamp.as_bytes().split_at_checked(picture.len()) else { return false };
    let alike = |(byte, wanted): (&u8, &u8)| if *wanted == b'0' { byte.is_ascii_digit() } else { byte == wanted };
    let ended = match rest {
        [b'Z'] => true,
        [b'.', decimals @ .., b'Z'] => (1..=6).contains(&decimals.len()) && decimals.iter().all(u8::is_ascii_digit),
        _ => false,
    };
    ended && moment.iter().zip(picture).all(alike)
}

/// Object keys in order at every depth, as the scripts write them.
fn sorted(value: &Json) -> bool {
    match value {
        Json::Arr(items) => items.iter().all(sorted),
        Json::Obj(pairs) => pairs.is_sorted_by(|a, b| a.0 < b.0) && pairs.iter().all(|(_, value)| sorted(value)),
        _ => true,
    }
}

/// The cutoff that a line's own rule gives for its target or release.
pub(crate) fn cutoff(rule: Option<&str>, target: &str, release: Option<i64>) -> Option<i64> {
    // A number's reader would also take a sign, and one month would then have two names.
    if target.contains('+') {
        return None;
    }
    let (year, part) = target.split_once('-')?;
    let year: i64 = year.parse().ok().filter(|_| year.len() == 4)?;
    let (first, last) = match (part.strip_prefix('Q'), part.len()) {
        (Some(quarter), 2) => {
            let quarter: i64 = quarter.parse().ok().filter(|q| (1..=4).contains(q))?;
            (3 * quarter - 2, 3 * quarter)
        }
        (None, 2) => {
            let month: i64 = part.parse().ok().filter(|m| (1..=12).contains(m))?;
            (month, month)
        }
        _ => return None,
    };
    let start = |year: i64, month: i64| micros(&format!("{year:04}-{month:02}-01T00:00:00Z"));
    // The rules count days from the period's last day, or from its first.
    let last_day = if last == 12 { start(year + 1, 1)? } else { start(year, last + 1)? } - DAY;
    match (rule, release) {
        (None | Some("T-2d"), Some(release)) => Some(release - 2 * DAY),
        (Some("M+0d"), None) => start(year, first),
        (Some("M+45d"), None) => Some(last_day + 45 * DAY),
        (Some("Q+15d"), None) => Some(last_day + 15 * DAY),
        _ => None,
    }
}

/// A forecast that can be scored: levels in order, values that don't cross, weights that aren't all zero.
fn quantiles(row: &Json) -> Result<QuantileForecast, String> {
    let Some(Json::Arr(items)) = row.get("quantiles") else { return Err("quantiles is not a list".to_owned()) };
    let number = |item: &Json, key: &str| Rational::parse_decimal(text(item, key)?).map_err(|error| error.to_string());
    let grid = items
        .iter()
        .map(|item| {
            let (level, value, weight) = (number(item, "level")?, number(item, "value")?, number(item, "weight")?);
            Ok(Quantile { level, value, weight })
        })
        .collect::<Result<Vec<_>, String>>()?;
    QuantileForecast::new(grid).map_err(|error| error.to_string())
}

impl Book {
    /// The forecast with this digest, in lower-case hexadecimal digits.
    #[must_use]
    pub fn get(&self, digest: &str) -> Option<&Registration> {
        self.by_digest.get(digest)
    }

    /// Whether the forecast with this digest counts; `None` if there is none.
    #[must_use]
    pub fn standing(&self, digest: &str) -> Option<Standing> {
        self.standing_at(digest, self.by_digest.get(digest)?.cutoff)
    }

    /// Whether the forecast with this digest would count if its cutoff had been this one.
    pub(crate) fn standing_at(&self, digest: &str, cutoff: i64) -> Option<Standing> {
        let forecast = self.by_digest.get(digest)?;
        Some(if forecast.recorded >= cutoff {
            Standing::Late
        } else if self.signed.get(digest).is_some_and(|by| *by <= cutoff) {
            Standing::Counted
        } else {
            Standing::Unwitnessed
        })
    }

    /// The moment before which the authority signed this forecast's digest, in microseconds since 1970.
    #[must_use]
    pub fn signed_by(&self, digest: &str) -> Option<i64> {
        self.signed.get(digest).copied()
    }

    /// Leaves only the forecasts for which `wanted` is true.
    pub fn keep(&mut self, wanted: impl Fn(&Registration) -> bool) {
        self.by_digest.retain(|_, forecast| wanted(forecast));
    }

    /// Every forecast with its digest, in the order of the digests.
    pub fn forecasts(&self) -> impl Iterator<Item = (&str, &Registration)> {
        self.by_digest.iter().map(|(digest, forecast)| (digest.as_str(), forecast))
    }

    /// The counts of every lane.
    #[must_use]
    pub fn lanes(&self) -> BTreeMap<&str, LaneCount> {
        let mut lanes: BTreeMap<&str, LaneCount> = BTreeMap::new();
        for (digest, forecast) in &self.by_digest {
            let lane = lanes.entry(forecast.lane.as_str()).or_default();
            lane.registrations += 1;
            match self.standing(digest) {
                Some(Standing::Counted) => lane.counted += 1,
                Some(Standing::Late) => lane.late += 1,
                _ => lane.unwitnessed += 1,
            }
            lane.targets.insert(forecast.target.clone());
        }
        lanes
    }

    fn forecast(&mut self, line: &Json, row: &Json) -> Result<(), String> {
        let digest = hex(&sha256(row.encode().as_bytes()));
        if text(line, "sha256")? != digest {
            return Err("the forecast doesn't have the digest that its line gives".to_owned());
        }
        for (key, wanted) in [("schema", FORECAST), ("world", "Shadow"), ("input_origin", "ObservedPublic")] {
            if text(row, key)? != wanted {
                return Err(format!("{key} is {:?} and not {wanted:?}", text(row, key)?));
            }
        }
        let (recorded, stated) = (instant(row, "recorded_at")?, instant(row, "information_cutoff")?);
        if instant(row, "input_captured_at")? > recorded {
            return Err("the forecast uses an input that was fetched after it was written".to_owned());
        }
        let release = match row.get("posted_release_at") {
            None | Some(Json::Null) => None,
            Some(_) => Some(instant(row, "posted_release_at")?),
        };
        let rule = row.get("cutoff_rule").map(|_| text(row, "cutoff_rule")).transpose()?;
        let target = text(row, "target_period")?;
        if cutoff(rule, target, release) != Some(stated) {
            return Err(format!("information_cutoff does not follow from {} for {target}", rule.unwrap_or("T-2d")));
        }
        let (marked, wanted) = (text(row, "counted")?, if recorded >= stated { "Late" } else { "Unwitnessed" });
        if marked != wanted {
            return Err(format!("the line calls itself {marked:?}, which its own times contradict"));
        }
        let quantiles = quantiles(row)?;
        let key = ["lane", "series", "target_period", "forecaster", "learning_protocol"];
        let [lane, series, target, forecaster, protocol] = key.map(|key| text(row, key).map(str::to_owned));
        let (lane, series, target, forecaster, protocol) = (lane?, series?, target?, forecaster?, protocol?);
        let method = [&lane, &series, &target, &forecaster, &protocol].map(String::clone);
        if !self.taken.insert(method) {
            return Err(format!("{lane} already has another forecast of {series} for {target} by the same method"));
        }
        let (cutoff, terms) = (stated, terms(row));
        let forecast = Registration { lane, series, target, recorded, cutoff, forecaster, protocol, quantiles, terms };
        self.by_digest.insert(digest, forecast);
        Ok(())
    }

    fn timestamp(&mut self, line: &Json, verifier: &mut Verifier) -> Result<(), String> {
        let digest = text(line, "registration_sha256")?;
        let forecast = self.by_digest.get(digest).ok_or("the timestamp is for a forecast that is not on the tape")?;
        if text(line, "tsa")? != verifier.authority() {
            return Err(format!("the timestamp is from {:?}, not {:?}", text(line, "tsa")?, verifier.authority()));
        }
        let nonce = text(line, "nonce")?.parse().map_err(|_| "nonce is not a number".to_owned())?;
        let token = base64(text(line, "token")?).ok_or("token is not base64")?;
        let stamp = verifier.check(&token, &bytes(digest).ok_or("registration_sha256 is not a digest")?, nonce)?;
        let stated = (instant(line, "gen_time")?, instant(line, "t_hi")?, text(line, "serial")?);
        if stated != (stamp.made, stamp.latest, stamp.serial.as_str()) {
            return Err("the times or the serial number beside the token are not the token's".to_owned());
        }
        // The token was made before this moment.
        let by = stamp.latest.checked_add(SECOND).ok_or("the token's time is out of range")?;
        if by <= forecast.recorded {
            return Err("the token was made before the forecast says it was written".to_owned());
        }
        let earliest = self.signed.entry(digest.to_owned()).or_insert(by);
        *earliest = by.min(*earliest);
        Ok(())
    }

    /// Adds one line; `false` if it was there already.
    fn add(&mut self, line: &str, verifier: &mut Verifier) -> Result<bool, String> {
        let key = sha256(line.as_bytes());
        if self.lines.contains(&key) {
            return Ok(false);
        }
        let value = Json::parse(line).map_err(|error| error.to_string())?;
        if !line.is_ascii() || !sorted(&value) || value.encode() != line {
            return Err("the line is not in the one form that the scripts write".to_owned());
        }
        match value.get("registration") {
            Some(row) => self.forecast(&value, row)?,
            None if value.get("schema") == Some(&Json::str(WITNESS)) => self.timestamp(&value, verifier)?,
            None => return Err("the line is neither a forecast nor a timestamp".to_owned()),
        }
        self.lines.insert(key);
        Ok(true)
    }

    /// Adds the lines of a file and returns the new ones, each with its newline.
    fn extend(&mut self, name: &str, body: &str, verifier: &mut Verifier) -> Result<Vec<String>, ImportError> {
        let mut new = Vec::new();
        for (number, line) in body.split_terminator('\n').enumerate() {
            let place = |what| ImportError::Refused(format!("{name}, line {}: {what}", number + 1));
            if self.add(line, verifier).map_err(place)? {
                new.push(format!("{line}\n"));
            }
        }
        Ok(new)
    }

    /// Checks everything that a cell holds.
    fn read(journal: &Journal, verifier: &mut Verifier) -> Result<Self, ImportError> {
        let mut book = Self::default();
        for (seq, body) in journal.projection().entries(stream()) {
            let mut bytes = Vec::new();
            journal.cas().chunks(*body, |chunk| bytes.extend_from_slice(chunk)).map_err(StoreError::Refused)?;
            let lines = String::from_utf8(bytes)
                .map_err(|_| ImportError::Refused(format!("entry {seq} of the cell is not text")))?;
            book.extend(&format!("entry {seq} of the cell"), &lines, verifier)?;
        }
        Ok(book)
    }
}

pub(crate) fn hex(digest: &[u8; 32]) -> String {
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// A digest from its lower-case hexadecimal digits.
pub(crate) fn bytes(digest: &str) -> Option<[u8; 32]> {
    let mut out = [0; 32];
    if digest.len() != 64 || !digest.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return None;
    }
    for (place, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&digest[2 * place..2 * place + 2], 16).ok()?;
    }
    Some(out)
}

fn stream() -> Stream {
    let segment = hash_domain("org.frankenconcrete.forecast.preledger.v1", FORECAST.as_bytes());
    Stream { world: WorldKind::Shadow, segment }
}

/// Reads and checks every forecast and timestamp that the cell at `store` holds. It changes nothing.
///
/// # Errors
/// A line that doesn't hold what it claims, or a store that is damaged, busy or was interrupted.
pub fn held(store: &Path, verifier: &mut Verifier) -> Result<(Book, Checkpoint), ImportError> {
    let journal = verified_snapshot_bounded(store, LIMITS)?;
    Ok((Book::read(&journal, verifier)?, journal.checkpoint()))
}

/// Reads a tape and its witness file without keeping them.
///
/// # Errors
/// The first line that doesn't hold what it claims, or that the file is no tape of forecasts.
pub fn read(tape: &str, witnesses: &str, verifier: &mut Verifier) -> Result<Book, ImportError> {
    let mut book = Book::default();
    add_files(&mut book, tape, witnesses, verifier)?;
    Ok(book)
}

/// The new lines of both files.
fn add_files(
    book: &mut Book,
    tape: &str,
    witnesses: &str,
    verifier: &mut Verifier,
) -> Result<(Vec<String>, Vec<String>), ImportError> {
    let first = tape.lines().next().unwrap_or_default();
    let schema = Json::parse(first).ok().and_then(|line| line.get("registration")?.get("schema").cloned());
    if schema != Some(Json::str(FORECAST)) {
        let what = match schema {
            Some(Json::Str(other)) => format!("its first line is a {other}"),
            _ => "its first line is not a registration".to_owned(),
        };
        return Err(ImportError::NotATape(format!("this is no tape of {FORECAST} forecasts: {what}")));
    }
    let forecasts = book.extend("the tape", tape, verifier)?;
    Ok((forecasts, book.extend("the witness file", witnesses, verifier)?))
}

/// Puts the new lines of a tape and its witness file into the cell at `store`, which is made if there is none.
///
/// # Errors
/// The first line that doesn't hold what it claims; then nothing is written. A failure of the store itself can leave an
/// interrupted publication, which `ledger recover` shows.
pub fn import(store: &Path, tape: &str, witnesses: &str, verifier: &mut Verifier) -> Result<Import, ImportError> {
    let created = !store.try_exists().map_err(StoreError::Io)?;
    let (mut cell, (book, (forecasts, timestamps))) = if created {
        let mut book = Book::default();
        let new = add_files(&mut book, tape, witnesses, verifier)?;
        (DurableJournal::create(store, CellId::MIN)?, (book, new))
    } else {
        DurableJournal::open_bounded_validated(store, LIMITS, |journal| {
            let mut book = Book::read(journal, verifier)?;
            let new = add_files(&mut book, tape, witnesses, verifier)?;
            Ok::<_, ImportError>((book, new))
        })?
    };
    let body = [forecasts.concat(), timestamps.concat()].concat();
    if !body.is_empty() {
        let author =
            Principal::Service(hash_domain("org.frankenconcrete.service.v1", b"fconc forecast import-preledger"));
        let writer = cell.writer();
        cell.append(writer, author, stream(), body.as_bytes())?;
    }
    let given = tape.split_terminator('\n').count() + witnesses.split_terminator('\n').count();
    Ok(Import {
        created,
        registrations: forecasts.len(),
        timestamps: timestamps.len(),
        known: given - forecasts.len() - timestamps.len(),
        checkpoint: cell.checkpoint()?,
        book,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cutoffs_follow_the_lane_table() {
        let at = |stamp: &str| micros(stamp).unwrap();
        for (rule, target, expected) in [
            ("M+45d", "2026-10", "2026-12-15T00:00:00Z"),
            ("M+45d", "2026-12", "2027-02-14T00:00:00Z"),
            ("M+0d", "2027-01", "2027-01-01T00:00:00Z"),
            ("Q+15d", "2026-Q4", "2027-01-15T00:00:00Z"),
            ("Q+15d", "2027-Q1", "2027-04-15T00:00:00Z"),
        ] {
            assert_eq!(cutoff(Some(rule), target, None), Some(at(expected)), "{rule} {target}");
        }
        let release = Some(at("2026-12-15T13:30:00Z"));
        for rule in [None, Some("T-2d")] {
            assert_eq!(cutoff(rule, "2026-11", release), Some(at("2026-12-13T13:30:00Z")));
        }
        // A rule without what it counts from, an unknown rule, and targets that are no period.
        assert_eq!(cutoff(None, "2026-11", None), None);
        assert_eq!(cutoff(Some("M+45d"), "2026-10", release), None);
        assert_eq!(cutoff(Some("M+60d"), "2026-10", None), None);
        for target in
            ["2026", "2026-13", "2026-Q5", "26-10", "2026-1", "2026-Q", "2026-010", "2026-+1", "+026-01", "2026-Q+"]
        {
            assert_eq!(cutoff(Some("M+45d"), target, None), None, "{target}");
        }
    }

    #[test]
    fn digests_have_one_spelling() {
        let digest = hex(&sha256(b"line"));
        assert_eq!(bytes(&digest), Some(sha256(b"line")));
        assert_eq!(bytes(&digest.to_uppercase()), None);
        assert_eq!(bytes(&digest[1..]), None);
    }
}
