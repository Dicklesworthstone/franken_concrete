//! A forecast of one's own on one of the project's lanes (plan §10.3, ADR-FCST-01; §33.7; BD-009).
//!
//! [`draft`] takes quantiles for some of a lane's series and adds what the lane fixes for everybody: what is forecast,
//! from which release it resolves, the score and the cutoff. Each series becomes one `FMT-PRELEDGER-1` line, the form
//! that the project's own scripts write, so [`crate::preledger`] keeps and counts it by the same rules.
//! [`Line::request`] is what a timestamp authority has to sign, and [`Line::witness`] turns its answer into the line
//! that shows when the forecast existed.
//!
//! Nothing here knows the present time or uses a network. A forecast says itself when it was written; only the
//! authority's signature can show that it existed before its cutoff.

use crate::forecast_registry::{Quantile, QuantileForecast};
use crate::preledger::{FORECAST, WITNESS, bytes, cutoff, hex, in_form, instant, text};
use crate::witness::{self, Verifier};
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_core::sha256::sha256;
use fconc_core::source_registry::micros;
use fconc_core::units::{Rational, UnitError};
use std::collections::BTreeSet;
use std::fmt;

/// What each lane fixes, written by `tools/week1/forecast_lanes.py` from the lanes' own tapes.
const TERMS: &str = include_str!("../../../archive/forecasts/terms.json");
/// The `schema` of a file of forecasts.
pub const FORM: &str = "FMT-FORECAST-REGISTER-IN-1";
/// Where the authority that [`Verifier::digicert`] trusts takes requests.
pub const AUTHORITY_URL: &str = "http://timestamp.digicert.com";
/// By how many days after its period a release that only the file names may come. The lanes' own came after 14 to 46.
const LATEST: i64 = 120;
const DAY: i64 = 86_400_000_000;
/// The most decimals and the largest size of a quantile's value. With these every exact score and sum of scores fits.
const DECIMALS: usize = 15;
const LARGEST: i128 = 1_000_000;
/// The project's own forecasters are called `week1-…`; nobody else's forecast may pass for one of theirs.
const OWN: &str = "week1-";
const KEYS: [&str; 9] = [
    "schema",
    "forecaster",
    "learning_protocol",
    "build_sha256",
    "input_snapshot_sha256",
    "input_captured_at",
    "recorded_at",
    "posted_release_at",
    "forecasts",
];

/// Why a file of forecasts cannot be put on a lane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegisterError {
    /// The file, the lane or the period is not in the form that is taken.
    Form(String),
    /// It breaks a registered rule.
    Refused(RefusalCode, String),
}

impl fmt::Display for RegisterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Form(what) | Self::Refused(_, what) => f.write_str(what),
        }
    }
}

impl std::error::Error for RegisterError {}

/// The functions shared with the tapes' reader say what is wrong with a file's form.
impl From<String> for RegisterError {
    fn from(what: String) -> Self {
        Self::Form(what)
    }
}

/// The release from which a cutoff counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Release {
    /// When the figures come out, in microseconds since 1970.
    pub at: i64,
    /// Whether the project's own forecasts for this period name the same moment. Otherwise it is only the file's word.
    pub on_tape: bool,
}

/// One series' forecast, ready to be signed and kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// The published series.
    pub series: String,
    /// The SHA-256 of the forecast in lower-case hexadecimal digits, which is its identity from now on.
    pub digest: String,
    /// The `FMT-PRELEDGER-1` line, without a newline.
    pub text: String,
    id: [u8; 32],
}

/// A file's forecasts with everything that their lane adds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    /// The lane's entry in `archive/forecasts/terms.json`.
    pub terms: Json,
    /// The last moment at which the forecasts can count, in microseconds since 1970.
    pub cutoff: i64,
    /// The release behind the cutoff, on lanes that count from one.
    pub release: Option<Release>,
    /// The forecasts, in the file's order.
    pub lines: Vec<Line>,
    /// The period after this one, and its cutoff if that is known by now.
    pub next: (String, Option<i64>),
}

fn form<T>(what: impl Into<String>) -> Result<T, RegisterError> {
    Err(RegisterError::Form(what.into()))
}

/// A moment as the tapes write it: `2026-12-15T00:00:00.000000Z`.
#[must_use]
pub fn utc(micros: i64) -> String {
    let (seconds, fraction) = (micros.div_euclid(1_000_000), micros.rem_euclid(1_000_000));
    let (days, clock) = (seconds.div_euclid(86_400), seconds.rem_euclid(86_400));
    // Civil from days (proleptic Gregorian), after H. Hinnant; years begin in March.
    let shifted = days + 719_468;
    let (era, day) = (shifted.div_euclid(146_097), shifted.rem_euclid(146_097));
    let year = (day - day / 1_460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let month = (5 * day + 2) / 153;
    let day = day - (153 * month + 2) / 5 + 1;
    let (month, next) = if month < 10 { (month + 3, 0) } else { (month - 9, 1) };
    let year = era * 400 + year + next;
    let (hour, minute, second) = (clock / 3_600, clock / 60 % 60, clock % 60);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{fraction:06}Z")
}

/// The moment that a text like `2026-12-15T00:00:00Z` names, with up to six decimals of a second. Nothing for any other
/// form, and for a day that its month doesn't have.
#[must_use]
pub fn from_utc(stamp: &str) -> Option<i64> {
    let at = if in_form(stamp) { micros(stamp)? } else { return None };
    (stamp.get(..19) == utc(at).get(..19)).then_some(at)
}

/// A moment of the file. A day that its month doesn't have is refused and not moved into the next one.
fn moment(given: &Json, key: &str) -> Result<i64, RegisterError> {
    let (stamp, at) = (text(given, key)?, instant(given, key)?);
    if stamp.get(..19) != utc(at).get(..19) {
        return form(format!("{key} is no moment of the calendar: {stamp:?}"));
    }
    Ok(at)
}

/// A name that stays readable in a tape: letters, digits and a few signs.
fn name<'a>(given: &'a Json, key: &str) -> Result<&'a str, RegisterError> {
    let value = text(given, key)?;
    let plain = |byte: u8| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.');
    if value.is_empty() || value.len() > 80 || !value.bytes().all(plain) {
        return form(format!("{key} must have 1 to 80 letters, digits, dots, hyphens or underscores: {value:?}"));
    }
    Ok(value)
}

fn only(given: &Json, what: &str, keys: &[&str]) -> Result<(), RegisterError> {
    let Json::Obj(fields) = given else { return form(format!("{what} is not an object")) };
    match fields.iter().find(|(key, _)| !keys.contains(&key.as_str())) {
        Some((key, _)) => form(format!("{what} has a field {key:?}; it takes {}", keys.join(", "))),
        None => Ok(()),
    }
}

/// The strings of a list in the lanes' terms.
fn words<'a>(terms: &'a Json, key: &str) -> Vec<&'a str> {
    let Some(Json::Arr(items)) = terms.get(key) else { return Vec::new() };
    items.iter().filter_map(|item| if let Json::Str(word) = item { Some(word.as_str()) } else { None }).collect()
}

/// The entry of a lane in `archive/forecasts/terms.json`.
fn terms(lane: &str) -> Result<Json, RegisterError> {
    let all = Json::parse(TERMS).map_err(|error| error.to_string())?;
    let Some(Json::Arr(lanes)) = all.get("lanes") else { return form("the lanes' terms cannot be read") };
    let names: Vec<_> = lanes.iter().filter_map(|entry| text(entry, "lane").ok()).collect();
    match lanes.iter().find(|entry| entry.get("lane") == Some(&Json::str(lane))) {
        Some(found) => Ok(found.clone()),
        None => form(format!("no lane {lane:?} takes forecasts; these do: {}", names.join(", "))),
    }
}

/// The release from which the lane counts, if it counts from one.
fn release(terms: &Json, given: &Json, period: &str) -> Result<Option<Release>, RegisterError> {
    let lane = text(terms, "lane")?;
    let own = match given.get("posted_release_at") {
        None | Some(Json::Null) => None,
        Some(_) => Some(moment(given, "posted_release_at")?),
    };
    if text(terms, "cutoff_rule")? != "T-2d" {
        return match own {
            None => Ok(None),
            Some(_) => form(format!("{lane}'s cutoff counts from the period, so leave posted_release_at out")),
        };
    }
    let Some(later) = cutoff(Some("M+45d"), period, None) else { return form(format!("{period:?} is no month")) };
    let ended = later - 44 * DAY;
    let releases = terms.get("releases").unwrap_or(&Json::Null);
    match (releases.get(period), own) {
        (Some(_), own) => {
            let at = instant(releases, period)?;
            if own.is_some_and(|own| own != at) {
                let what =
                    format!("the project's own forecasts have {lane}'s figures for {period} come out {}", utc(at));
                return Err(RegisterError::Refused(RefusalCode::ResolutionSourceMismatch, what));
            }
            Ok(Some(Release { at, on_tape: true }))
        }
        (None, Some(at)) if at < ended || at > ended + LATEST * DAY => form(format!(
            "posted_release_at is {}, and figures for {period} can come out from {} on, within {LATEST} days",
            utc(at),
            utc(ended)
        )),
        (None, Some(at)) => Ok(Some(Release { at, on_tape: false })),
        (None, None) => form(format!(
            "{lane}'s cutoff is two days before the figures come out, and no forecast of the project names the day for \
             {period}: give the publisher's date as posted_release_at"
        )),
    }
}

/// The month after a month, or the quarter after a quarter.
fn following(period: &str) -> Option<String> {
    let (year, part) = period.split_once('-')?;
    let (mark, last) = if part.starts_with('Q') { ("Q", 4) } else { ("", 12) };
    let (year, part): (u32, u32) = (year.parse().ok()?, part.trim_start_matches('Q').parse().ok()?);
    let (year, part) = if part < last { (year, part + 1) } else { (year + 1, 1) };
    Some(if mark.is_empty() { format!("{year:04}-{part:02}") } else { format!("{year:04}-Q{part}") })
}

/// The three quantiles of one series, checked and with the lane's weights.
fn quantiles(series: &str, row: &Json, levels: &[&str]) -> Result<Json, RegisterError> {
    let Some(Json::Arr(items)) = row.get("quantiles") else {
        return form(format!("{series}: quantiles is not a list"));
    };
    let mut given = Vec::new();
    for item in items {
        only(item, "a quantile", &["level", "value"])?;
        let (level, value) = (text(item, "level")?, text(item, "value")?);
        if value.split_once('.').is_some_and(|(_, decimals)| decimals.len() > DECIMALS) {
            return form(format!("{series}: {value:?} has more than {DECIMALS} decimals"));
        }
        given.push((level, value));
    }
    if !given.iter().map(|(level, _)| level).eq(levels) {
        let what =
            format!("{series}: the lane scores the quantiles {}, each once and in this order", levels.join(", "));
        return Err(RegisterError::Refused(RefusalCode::ImproperScore, what));
    }
    let refused = |error: UnitError| RegisterError::Refused(error.refusal_code(), format!("{series}: {error}"));
    let grid = given
        .iter()
        .map(|(level, value)| {
            let (level, value) = (Rational::parse_decimal(level)?, Rational::parse_decimal(value)?);
            Ok(Quantile { level, value, weight: Rational::ONE })
        })
        .collect::<Result<Vec<_>, UnitError>>()
        .map_err(refused)?;
    let limit = Rational::integer(LARGEST);
    if grid.iter().any(|one| one.value > limit || one.value < Rational::integer(-LARGEST)) {
        return form(format!("{series}: a value lies beyond {LARGEST}"));
    }
    QuantileForecast::new(grid).map_err(refused)?;
    let row = |(level, value): (&str, &str)| {
        Json::obj(vec![("level", Json::str(level)), ("value", Json::str(value)), ("weight", Json::str("1"))])
    };
    Ok(Json::Arr(given.into_iter().map(row).collect()))
}

/// Puts a file's forecasts on a lane.
///
/// # Errors
/// What is wrong with the file, or the rule that it breaks: 216 for a series that the lane doesn't have or a release
/// date that contradicts the project's own forecasts, 244 for quantiles that the lane's score doesn't take, and 172 or
/// 175 for a number that is no exact decimal.
pub fn draft(given: &Json, lane: &str, period: &str) -> Result<Draft, RegisterError> {
    let terms = terms(lane)?;
    only(given, "the file", &KEYS)?;
    if text(given, "schema")? != FORM {
        return form(format!("schema must be {FORM}"));
    }
    let (forecaster, protocol) = (name(given, "forecaster")?, name(given, "learning_protocol")?);
    if forecaster.to_ascii_lowercase().starts_with(OWN) {
        return form(format!("names that begin with {OWN} belong to the project's own forecasters"));
    }
    let (build, snapshot) = (text(given, "build_sha256")?, text(given, "input_snapshot_sha256")?);
    if bytes(build).is_none() || bytes(snapshot).is_none() {
        return form("build_sha256 and input_snapshot_sha256 must have 64 lower-case hexadecimal digits");
    }
    let (captured, recorded) = (moment(given, "input_captured_at")?, moment(given, "recorded_at")?);
    if captured > recorded {
        return form("input_captured_at is later than recorded_at: a forecast cannot use what came after it");
    }
    let rule = text(&terms, "cutoff_rule")?;
    if rule.starts_with('Q') != period.contains('Q') {
        let shape = if rule.starts_with('Q') { "a quarter, such as 2027-Q1" } else { "a month, such as 2027-01" };
        return form(format!("{lane} forecasts {shape}, and the period is {period:?}"));
    }
    let release = release(&terms, given, period)?;
    let cutoff = cutoff(Some(rule), period, release.map(|release| release.at))
        .ok_or_else(|| format!("the period {period:?} is neither a month (2027-01) nor a quarter (2027-Q1)"))?;
    let after = following(period).ok_or_else(|| format!("no period follows {period:?}"))?;
    let known = terms.get("releases").filter(|releases| releases.get(&after).is_some());
    let known = known.map(|releases| instant(releases, &after)).transpose()?;
    let next = (after.clone(), self::cutoff(Some(rule), &after, known));

    let Some(Json::Arr(rows)) = given.get("forecasts") else { return form("forecasts is not a list") };
    if rows.is_empty() {
        return form("forecasts is empty");
    }
    let (known, levels) = (words(&terms, "series"), words(&terms, "levels"));
    let mut taken = BTreeSet::new();
    let mut lines = Vec::new();
    for row in rows {
        only(row, "a forecast", &["series", "quantiles"])?;
        let series = text(row, "series")?;
        if !known.contains(&series) {
            let what =
                format!("{lane} has no series {series:?}. `robot-docs file archive/forecasts/terms.json` lists them");
            return Err(RegisterError::Refused(RefusalCode::ResolutionSourceMismatch, what));
        }
        if !taken.insert(series) {
            return form(format!("{series} is forecast twice"));
        }
        let fixed = |key| text(&terms, key).map(Json::str);
        let registration = Json::obj(vec![
            ("basis", fixed("basis")?),
            ("build_sha256", Json::str(build)),
            ("counted", Json::str(if recorded >= cutoff { "Late" } else { "Unwitnessed" })),
            ("cutoff_rule", Json::str(rule)),
            ("forecaster", Json::str(forecaster)),
            ("information_cutoff", Json::str(&utc(cutoff))),
            ("input_captured_at", Json::str(&utc(captured))),
            ("input_origin", Json::str("ObservedPublic")),
            ("input_snapshot_sha256", Json::str(snapshot)),
            ("lane", Json::str(lane)),
            ("learning_protocol", Json::str(protocol)),
            ("measurand", fixed("measurand")?),
            ("posted_release_at", release.map_or(Json::Null, |release| Json::str(&utc(release.at)))),
            ("quantiles", quantiles(series, row, &levels)?),
            ("recorded_at", Json::str(&utc(recorded))),
            ("resolution", fixed("resolution")?),
            ("schema", Json::str(FORECAST)),
            ("score", fixed("score")?),
            ("series", Json::str(series)),
            ("size_receipt", Json::Null),
            ("target_period", Json::str(period)),
            ("unit", fixed("unit")?),
            ("witness_token", Json::Null),
            ("world", Json::str("Shadow")),
        ]);
        let id = sha256(registration.encode().as_bytes());
        let digest = hex(&id);
        let text = Json::obj(vec![("registration", registration), ("sha256", Json::str(&digest))]).encode();
        lines.push(Line { series: series.to_owned(), digest, text, id });
    }
    Ok(Draft { terms, cutoff, release, lines, next })
}

impl Line {
    /// The number that goes with the request and comes back in the answer. It follows from the digest: an answer to an
    /// older request for the same forecast shows that the forecast existed even then.
    fn nonce(&self) -> u64 {
        let seed = sha256(&[b"fconc forecast register\0", &self.id[..]].concat());
        seed[..8].iter().fold(0, |sum, byte| (sum << 8) | u64::from(*byte)) >> 1
    }

    /// The RFC 3161 request for a timestamp, as DER. It holds the forecast's digest and nothing else about it.
    #[must_use]
    pub fn request(&self) -> Vec<u8> {
        witness::request(&self.id, self.nonce())
    }

    /// The witness line for the authority's answer to [`Line::request`], without a newline.
    ///
    /// # Errors
    /// Why the answer shows nothing about this forecast.
    pub fn witness(&self, answer: &[u8], verifier: &mut Verifier) -> Result<String, String> {
        let token = witness::token(answer)?;
        let stamp = verifier.check(&token, &self.id, self.nonce())?;
        Ok(Json::obj(vec![
            ("gen_time", Json::str(&utc(stamp.made))),
            ("nonce", Json::str(&self.nonce().to_string())),
            ("registration_sha256", Json::str(&self.digest)),
            ("schema", Json::str(WITNESS)),
            ("serial", Json::str(&stamp.serial)),
            ("t_hi", Json::str(&utc(stamp.latest))),
            ("token", Json::str(&witness::to_base64(&token))),
            ("tsa", Json::str(verifier.authority())),
            ("tsa_url", Json::str(AUTHORITY_URL)),
        ])
        .encode())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIGEST: &str = "fc39f533221e43a82152181abe171027259ee1c7b0daa9daee59e39d5366f7d8";

    fn file(changes: &[(&str, Json)]) -> Json {
        let quantile = |level, value| Json::obj(vec![("level", Json::str(level)), ("value", Json::str(value))]);
        let grid = Json::Arr(vec![quantile("0.1", "-0.01"), quantile("0.5", "0"), quantile("0.9", "0.01")]);
        let mut fields = vec![
            ("schema", Json::str(FORM)),
            ("forecaster", Json::str("somebody")),
            ("learning_protocol", Json::str("guess-v1")),
            ("build_sha256", Json::str(DIGEST)),
            ("input_snapshot_sha256", Json::str(DIGEST)),
            ("input_captured_at", Json::str("2026-12-01T16:18:33.681749Z")),
            ("recorded_at", Json::str("2026-12-26T20:00:00Z")),
            ("forecasts", Json::Arr(vec![Json::obj(vec![("series", Json::str("C30:Office")), ("quantiles", grid)])])),
        ];
        for (key, value) in changes {
            fields.retain(|(name, _)| name != key);
            fields.push((key, value.clone()));
        }
        Json::obj(fields)
    }

    fn refusal(changes: &[(&str, Json)], lane: &str, period: &str) -> (Option<u16>, String) {
        match draft(&file(changes), lane, period).unwrap_err() {
            RegisterError::Form(what) => (None, what),
            RegisterError::Refused(code, what) => (Some(code.number()), what),
        }
    }

    fn one(series: &str, values: &[(&str, &str)]) -> Json {
        let quantile =
            |(level, value): &(&str, &str)| Json::obj(vec![("level", Json::str(level)), ("value", Json::str(value))]);
        let grid = Json::Arr(values.iter().map(quantile).collect());
        Json::obj(vec![("series", Json::str(series)), ("quantiles", grid)])
    }

    #[test]
    fn moments_are_written_as_they_are_read() {
        for stamp in [
            "1970-01-01T00:00:00.000000Z",
            "2000-02-29T23:59:59.999999Z",
            "2026-12-31T00:00:00.000001Z",
            "2027-03-01T12:34:56.700000Z",
            "1969-12-31T23:59:59.000000Z",
            "2100-02-28T06:00:00.000000Z",
        ] {
            assert_eq!(utc(from_utc(stamp).unwrap()), stamp);
        }
        for day in -200_000..200_000 {
            let at = day * 86_400_000_000;
            assert_eq!(from_utc(&utc(at)), Some(at));
        }
        for wrong in [
            "2026-02-31T00:00:00Z",
            "300000-01-01T00:00:00Z",
            "2026-12-31",
            "2026-12-31T00:00:00",
            "+026-12-31T00:00:00Z",
        ] {
            assert_eq!(from_utc(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn the_lane_adds_its_terms_and_the_cutoff() {
        let found = draft(&file(&[]), "RL-CON-04", "2026-11").unwrap();
        // The project's own forecasts name the release on 4 January 2027 at 15:00.
        assert_eq!(utc(found.cutoff), "2027-01-02T15:00:00.000000Z");
        assert_eq!(found.next.0, "2026-12");
        assert!(found.release.unwrap().on_tape);
        let line = Json::parse(&found.lines[0].text).unwrap();
        let row = line.get("registration").unwrap();
        for (key, wanted) in [("basis", "Census-C30-first-print-SAAR"), ("counted", "Unwitnessed"), ("world", "Shadow")]
        {
            assert_eq!(row.get(key), Some(&Json::str(wanted)), "{key}");
        }
        assert_eq!(line.get("sha256"), Some(&Json::str(&found.lines[0].digest)));
        assert_eq!(hex(&sha256(row.encode().as_bytes())), found.lines[0].digest);
        // The tapes' reader takes the line as it is, and counts nothing without a timestamp.
        let book = crate::preledger::read(&found.lines[0].text, "", &mut Verifier::digicert()).unwrap();
        assert_eq!(book.standing(&found.lines[0].digest), Some(crate::preledger::Standing::Unwitnessed));

        // Written at the cutoff is too late.
        let late = [("recorded_at", Json::str("2027-01-02T15:00:00Z"))];
        let found = draft(&file(&late), "RL-CON-04", "2026-11").unwrap();
        assert!(found.lines[0].text.contains("\"counted\":\"Late\""));

        // A month that no forecast of the project names needs the publisher's date.
        assert!(refusal(&[], "RL-CON-04", "2027-02").1.contains("posted_release_at"));
        let dated = [("posted_release_at", Json::str("2027-04-01T14:00:00Z"))];
        let found = draft(&file(&dated), "RL-CON-04", "2027-02").unwrap();
        assert_eq!(
            (utc(found.cutoff).as_str(), found.release.unwrap().on_tape),
            ("2027-03-30T14:00:00.000000Z", false)
        );
        // No day before the month has ended, and none that would leave years for a forecast of known figures.
        for (at, taken) in [
            ("2027-02-28T23:59:59Z", false),
            ("2027-03-01T00:00:00Z", true),
            ("2027-06-29T00:00:00Z", true),
            ("2027-06-29T00:00:01Z", false),
            ("2030-01-01T15:00:00Z", false),
        ] {
            let dated = [("posted_release_at", Json::str(at))];
            assert_eq!(draft(&file(&dated), "RL-CON-04", "2027-02").is_ok(), taken, "{at}");
        }
    }

    #[test]
    fn what_a_lane_does_not_take_is_refused() {
        let office = |values: &[(&str, &str)]| [("forecasts", Json::Arr(vec![one("C30:Office", values)]))];
        let ordered = [("0.1", "-1"), ("0.5", "0"), ("0.9", "1")];
        for (changes, code) in [
            (vec![("forecasts", Json::Arr(vec![one("C30:Bridges", &ordered)]))], 216),
            (vec![("posted_release_at", Json::str("2027-01-05T15:00:00Z"))], 216),
            (office(&[("0.1", "1"), ("0.5", "0"), ("0.9", "2")]).to_vec(), 244),
            (office(&[("0.1", "-1"), ("0.9", "1")]).to_vec(), 244),
            (office(&[("0.1", "-1"), ("0.5", "0"), ("0.90", "1")]).to_vec(), 244),
            (office(&[("0.1", "-1"), ("0.5", "1e-3"), ("0.9", "1")]).to_vec(), 175),
        ] {
            assert_eq!(refusal(&changes, "RL-CON-04", "2026-11").0, Some(code), "{changes:?}");
        }
        let twice = Json::Arr(vec![one("C30:Office", &ordered), one("C30:Office", &ordered)]);
        for (changes, word) in [
            (vec![("forecasts", twice)], "twice"),
            (vec![("forecasts", Json::Arr(Vec::new()))], "empty"),
            (vec![("forecaster", Json::str("Week1-c30-script"))], "week1-"),
            (vec![("forecaster", Json::str("a \"name\""))], "forecaster"),
            (vec![("build_sha256", Json::str(&DIGEST.to_uppercase()))], "build_sha256"),
            (vec![("input_captured_at", Json::str("2026-12-26T20:00:01Z"))], "input_captured_at"),
            (vec![("recorded_at", Json::str("2027-02-29T00:00:00Z"))], "recorded_at"),
            (vec![("recorded_at", Json::str("99999999999-1-1T0:0:0Z"))], "recorded_at"),
            (vec![("recorded_at", Json::str("2026-12-26T-9223372036854775808:0:0Z"))], "recorded_at"),
            (vec![("recorded_at", Json::str("2026-12-26 20:00"))], "recorded_at"),
            (vec![("note", Json::Null)], "note"),
            (office(&[("0.1", "0"), ("0.5", "0.0000000000000001"), ("0.9", "1")]).to_vec(), "15 decimals"),
            (office(&[("0.1", "0"), ("0.5", "1"), ("0.9", "1000000.1")]).to_vec(), "beyond 1000000"),
            (office(&[("0.1", "-1000001"), ("0.5", "1"), ("0.9", "2")]).to_vec(), "beyond 1000000"),
            (vec![("schema", Json::str("FMT-PRELEDGER-1"))], FORM),
        ] {
            let (code, what) = refusal(&changes, "RL-CON-04", "2026-11");
            assert!(code.is_none() && what.contains(word), "{changes:?}: {what}");
        }
        for (lane, period, word) in [
            ("RL-CON-4", "2026-11", "RL-CON-04"),
            // The project's second registrations forecast the figures of RL-CON-01 and RL-CON-02.
            ("RL-CON-01-WX", "2026-11", "RL-CON-01,"),
            ("RL-CON-04", "2026-Q4", "a month"),
            ("RL-CON-08", "2026-12", "a quarter"),
            ("RL-CON-01", "2026-13", "2026-13"),
            ("RL-CON-04", "2026-13", "is no month"),
        ] {
            let (code, what) = refusal(&[], lane, period);
            assert!(code.is_none() && what.contains(word), "{lane} {period}: {what}");
        }
        // A lane whose cutoff follows from the period takes no release date.
        let dated = [("posted_release_at", Json::str("2027-04-01T14:00:00Z"))];
        assert!(refusal(&dated, "RL-CON-01", "2026-12").1.contains("counts from the period"));
    }

    #[test]
    fn the_next_period_has_its_cutoff_as_soon_as_it_is_known() {
        for (period, next) in
            [("2026-11", "2026-12"), ("2026-12", "2027-01"), ("2026-Q4", "2027-Q1"), ("2027-Q1", "2027-Q2")]
        {
            assert_eq!(following(period).as_deref(), Some(next));
        }
        let forecast = |series: &str| {
            let grid = [("0.1", "-1"), ("0.5", "0"), ("0.9", "1")];
            [("forecasts", Json::Arr(vec![one(series, &grid)]))]
        };
        // Quarters and shipments count from the period, so their next cutoff is always known.
        let all = Json::parse(TERMS).unwrap();
        let Some(Json::Arr(lanes)) = all.get("lanes") else { panic!("no lanes") };
        let first = |lane: &str| {
            let entry = lanes.iter().find(|entry| entry.get("lane") == Some(&Json::str(lane))).unwrap();
            words(entry, "series")[0].to_owned()
        };
        for (lane, period, next, cutoff) in [
            ("RL-CON-08", "2026-Q4", "2027-Q1", "2027-04-15T00:00:00.000000Z"),
            ("RL-CON-01", "2026-12", "2027-01", "2027-03-17T00:00:00.000000Z"),
        ] {
            let found = draft(&file(&forecast(&first(lane))), lane, period).unwrap();
            assert_eq!((found.next.0.as_str(), found.next.1.map(utc).as_deref()), (next, Some(cutoff)), "{lane}");
        }
        // The project hasn't forecast February 2099 yet, so its release is not known.
        let dated = [("posted_release_at", Json::str("2099-03-02T15:00:00Z"))];
        assert_eq!(draft(&file(&dated), "RL-CON-04", "2099-01").unwrap().next, ("2099-02".to_owned(), None));
    }

    #[test]
    fn every_lane_of_the_terms_can_be_read() {
        let all = Json::parse(TERMS).unwrap();
        let Some(Json::Arr(lanes)) = all.get("lanes") else { panic!("no lanes") };
        assert!(lanes.len() >= 7);
        for entry in lanes {
            let lane = text(entry, "lane").unwrap();
            for key in ["basis", "cutoff_rule", "measurand", "resolution", "score", "unit"] {
                assert!(!text(entry, key).unwrap().is_empty(), "{lane} {key}");
            }
            assert_eq!(text(entry, "score"), Ok("QuantileScore"), "{lane}");
            assert_eq!((words(entry, "levels").len(), words(entry, "series").is_empty()), (3, false), "{lane}");
            let Some(Json::Obj(releases)) = entry.get("releases") else { panic!("{lane} has no releases") };
            for (period, _) in releases {
                let at = instant(entry.get("releases").unwrap(), period).unwrap();
                assert!(cutoff(Some("T-2d"), period, Some(at)).is_some(), "{lane} {period}");
            }
        }
    }
}
