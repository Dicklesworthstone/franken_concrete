//! What a producer agreed to charge, what it charged and what it gave back (`fconc.recon.billing.v1`; plan §19.11).
//!
//! [`recon`](mod@crate::recon) holds these against the delivery tickets. Prices have up to four decimals and amounts
//! two. A field that the document may leave open is `null`, and never missing.

use crate::Json;
use crate::decode::{WireDecodeError, parse_strict_json};
use crate::records::{Fields, WORLDS, World, bad, id};
use fconc_core::ids::{OrderId, TicketId};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::ConcreteTime;
use fconc_core::units::Rational;
use std::collections::BTreeSet;

type Result<T> = std::result::Result<T, WireDecodeError>;

const DAY: i64 = 86_400_000_000;
const MINUTE: i64 = 60_000_000;
/// No single number may be larger, so that no sum of a document's numbers overflows.
const LARGEST: i128 = 1_000_000_000;
/// The charge for the concrete itself.
pub const CONCRETE: &str = "concrete";
/// The charge for a small load or order.
pub const SHORT_LOAD: &str = "short_load";
/// The charge for a truck that stood too long.
pub const WAITING: &str = "waiting";
/// The charge for concrete in winter.
pub const WINTER: &str = "winter";
/// The charge for a delivery outside of working hours.
pub const AFTER_HOURS: &str = "after_hours";
/// The charge for concrete that came back.
pub const RETURNED: &str = "returned";
const KNOWN: [&str; 6] = [CONCRETE, SHORT_LOAD, WAITING, WINTER, AFTER_HOURS, RETURNED];

/// What a price is for.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Per {
    /// One load.
    Load,
    /// One order, however many loads it takes.
    Order,
    /// One cubic yard.
    Yard,
    /// One minute.
    Minute,
    /// One hour, charged by the minute.
    Hour,
}

const BY_SIZE: [(&str, Per); 2] = [("load", Per::Load), ("order", Per::Order)];
const BY_VOLUME: [(&str, Per); 2] = [("load", Per::Load), ("yd3", Per::Yard)];
const BY_TIME: [(&str, Per); 2] = [("minute", Per::Minute), ("hour", Per::Hour)];

/// The price of a cubic yard of one mix from a day on.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Price {
    /// The producer's code for the mix.
    pub code: String,
    /// The first day, counted from 1970-01-01.
    pub from: i64,
    /// Ten-thousandths of a dollar.
    pub rate: i128,
}

/// The charge for a load or an order that is too small.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ShortLoad {
    /// Whether the size of the load or that of the order counts.
    pub per: Per,
    /// Thousandths of a cubic yard from which on nothing is due.
    pub below: u32,
    /// Each size in thousandths of a cubic yard, smallest first, and the cents due up to it.
    pub steps: Vec<(u32, i128)>,
    /// Or ten-thousandths of a dollar for each cubic yard that is missing.
    pub missing: Option<i128>,
}

/// The charge for a truck that is not unloaded in time.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Waiting {
    /// Ten-thousandths of a minute that are free for any load.
    pub free: i128,
    /// Ten-thousandths of a minute that are free for each cubic yard. The larger of the two counts.
    pub free_per_yard: i128,
    /// Ten-thousandths of a dollar.
    pub rate: i128,
    /// For a minute or an hour.
    pub per: Per,
}

/// The charge for concrete in winter.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Winter {
    /// The first month and day.
    pub from: (i64, i64),
    /// The month and day that it ends before.
    pub until: (i64, i64),
    /// Ten-thousandths of a dollar for a cubic yard.
    pub rate: i128,
}

/// The charge for trucks that arrive outside of working hours.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AfterHours {
    /// The minute of the day from which on it is due.
    pub after: Option<i64>,
    /// The minute of the day before which it is due.
    pub before: Option<i64>,
    /// Whether it is due all Saturday.
    pub saturday: bool,
    /// Whether it is due all Sunday.
    pub sunday: bool,
    /// Ten-thousandths of a dollar.
    pub rate: i128,
    /// For a load or a cubic yard.
    pub per: Per,
}

/// The charge for concrete that the site ordered and did not need.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Returned {
    /// Thousandths of a cubic yard from which on it is due.
    pub from: u32,
    /// Ten-thousandths of a dollar.
    pub rate: i128,
    /// For a load or a cubic yard.
    pub per: Per,
}

/// What a customer agreed to pay for some orders in a span of days.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Contract {
    /// Its name.
    pub name: String,
    /// The orders that it covers.
    pub orders: Vec<OrderId>,
    /// The first day, counted from 1970-01-01.
    pub from: i64,
    /// The day that it ends before.
    pub until: i64,
    /// The prices of concrete.
    pub prices: Vec<Price>,
    /// For small loads or orders.
    pub short_load: Option<ShortLoad>,
    /// For slow unloading.
    pub waiting: Option<Waiting>,
    /// For winter.
    pub winter: Option<Winter>,
    /// For odd hours.
    pub after_hours: Option<AfterHours>,
    /// For leftover concrete.
    pub returned: Option<Returned>,
    /// What each delivered load costs besides, by name, in cents.
    pub each_load: Vec<(String, i128)>,
}

/// One line of an invoice.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Line {
    /// The invoice.
    pub invoice: String,
    /// The line's place on it, counted from 1.
    pub number: usize,
    /// The ticket that it charges.
    pub ticket: TicketId,
    /// What for.
    pub charge: String,
    /// Ten-thousandths of the unit.
    pub quantity: i128,
    /// Ten-thousandths of a dollar for each.
    pub each: i128,
    /// Cents.
    pub cents: i128,
}

/// Why money was given back.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Cause {
    /// The site refused the load.
    Rejected,
    /// The load was past its discharge limit.
    Late,
    /// The invoice charged more than was due.
    OverBilled,
    /// To please the customer.
    Goodwill,
}

const CAUSES: [(&str, Cause); 4] = [
    ("rejected", Cause::Rejected),
    ("late", Cause::Late),
    ("over_billed", Cause::OverBilled),
    ("goodwill", Cause::Goodwill),
];

/// One credit memo.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Credit {
    /// Its name.
    pub name: String,
    /// The ticket that it is for.
    pub ticket: TicketId,
    /// The charge that it gives back.
    pub charge: String,
    /// Cents.
    pub cents: i128,
    /// Why, if it says so.
    pub cause: Option<Cause>,
}

/// A `fconc.recon.billing.v1` document.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Billing {
    /// The kind of world that it comes from.
    pub world: World,
    /// What the clock on the wall showed: an instant, and the local time then as microseconds since 1970-01-01T00:00.
    /// Each row holds until the next.
    clock: Vec<(ConcreteTime, i64)>,
    /// The contracts.
    pub contracts: Vec<Contract>,
    /// Every invoice's lines.
    pub lines: Vec<Line>,
    /// The credit memos.
    pub credits: Vec<Credit>,
}

/// A decimal from 0 to less than a billion with at most `places` places, in units of the last one.
pub(crate) fn decimal(f: &Fields<'_>, key: &str, places: u32) -> Result<i128> {
    let Json::Str(text) = f.get(key)? else {
        let what = format!("{key} must be a decimal number in quotes");
        return Err(WireDecodeError::refused(RefusalCode::NonCanonicalExactInteger, what));
    };
    let value = Rational::parse_decimal(text)
        .map_err(|error| WireDecodeError::refused(error.code, format!("{key} {text:?}: {}", error.detail)))?;
    let (unit, over) = (10_i128.pow(places), value.denominator());
    if value.numerator() < 0 || value.numerator() / over >= LARGEST {
        return Err(bad(format!("{key} {text:?} must be from 0 to less than a billion")));
    }
    // The denominator divides the unit exactly when the text needs no more places.
    if unit % over == 0 {
        Ok(value.numerator() * (unit / over))
    } else {
        Err(bad(format!("{key} {text:?} has more than {places} decimals")))
    }
}

fn cents(f: &Fields<'_>, key: &str) -> Result<i128> {
    decimal(f, key, 2)
}

/// A decimal with at most four places, in ten-thousandths.
pub(crate) fn rate(f: &Fields<'_>, key: &str) -> Result<i128> {
    decimal(f, key, 4)
}

/// Thousandths of a cubic yard.
fn yards(f: &Fields<'_>, key: &str) -> Result<u32> {
    let value = decimal(f, key, 3)?;
    u32::try_from(value).map_err(|_| bad(format!("{key} is more than a truck or an order can hold")))
}

fn yes(f: &Fields<'_>, key: &str) -> Result<bool> {
    match f.get(key)? {
        Json::Bool(value) => Ok(*value),
        _ => Err(bad(format!("{key} must be true or false"))),
    }
}

/// `text` as digits in the places of `form`, whose other bytes must be the same.
fn digits(text: &str, form: &str, what: &str) -> Result<Vec<i64>> {
    let wrong = || bad(format!("{what} {text:?} must be written as {form}"));
    if text.len() != form.len() {
        return Err(wrong());
    }
    let mut numbers = vec![0_i64];
    for (byte, place) in text.bytes().zip(form.bytes()) {
        if place.is_ascii_alphabetic() && place != b'T' {
            let last = numbers.last_mut().ok_or_else(wrong)?;
            if !byte.is_ascii_digit() {
                return Err(wrong());
            }
            *last = *last * 10 + i64::from(byte - b'0');
        } else if byte == place {
            numbers.push(0);
        } else {
            return Err(wrong());
        }
    }
    Ok(numbers)
}

/// Days from 1970-01-01 to a day of the Gregorian calendar.
fn days(year: i64, month: i64, day: i64) -> i64 {
    // Years that start in March have their odd day at the end.
    let (y, m) = if month > 2 { (year, month - 3) } else { (year - 1, month + 9) };
    365 * y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + (153 * m + 2) / 5 + day - 1 - 719_468
}

/// The year, month and day of a day counted from 1970-01-01.
#[must_use]
pub fn civil(day: i64) -> (i64, i64, i64) {
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let of_era = z.rem_euclid(146_097);
    let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let m = (5 * of_year + 2) / 153;
    let (month, day) = (if m < 10 { m + 3 } else { m - 9 }, of_year - (153 * m + 2) / 5 + 1);
    (year + era * 400 + i64::from(month <= 2), month, day)
}

/// A day as it is written.
#[must_use]
pub fn written(day: i64) -> String {
    let (year, month, day) = civil(day);
    format!("{year:04}-{month:02}-{day:02}")
}

fn day_of(numbers: &[i64], text: &str) -> Result<i64> {
    let day = days(numbers[0], numbers[1], numbers[2]);
    if (1..=12).contains(&numbers[1]) && civil(day) == (numbers[0], numbers[1], numbers[2]) {
        Ok(day)
    } else {
        Err(bad(format!("{text:?} is no day of the calendar")))
    }
}

/// The day that a text such as 2027-02-08 names, counted from 1970-01-01.
#[must_use]
pub fn named(text: &str) -> Option<i64> {
    digits(text, "YYYY-MM-DD", "the day").and_then(|numbers| day_of(&numbers, text)).ok()
}

fn date(f: &Fields<'_>, key: &str) -> Result<i64> {
    let text = f.text(key)?;
    day_of(&digits(&text, "YYYY-MM-DD", key)?, &text)
}

fn month_day(f: &Fields<'_>, key: &str) -> Result<(i64, i64)> {
    let text = f.text(key)?;
    let numbers = digits(&text, "MM-DD", key)?;
    // A leap year has every day that a year can have.
    day_of(&[2024, numbers[0], numbers[1]], &text)?;
    Ok((numbers[0], numbers[1]))
}

fn minute_of(numbers: &[i64], text: &str) -> Result<i64> {
    if numbers[0] < 24 && numbers[1] < 60 {
        Ok(numbers[0] * 60 + numbers[1])
    } else {
        Err(bad(format!("{text:?} is no time of a day")))
    }
}

fn clock_time(f: &Fields<'_>, key: &str) -> Result<i64> {
    let text = f.text(key)?;
    minute_of(&digits(&text, "hh:mm", key)?, &text)
}

fn price(value: &Json) -> Result<Price> {
    let f = Fields::new(value, "a price", &["mix_code", "from", "usd_per_yd3"])?;
    Ok(Price { code: f.text("mix_code")?, from: date(&f, "from")?, rate: rate(&f, "usd_per_yd3")? })
}

/// The value of `key`, read by `read` with only `keys` allowed, or nothing for null.
fn clause<T>(
    f: &Fields<'_>,
    key: &'static str,
    keys: &[&str],
    read: impl FnOnce(&Fields<'_>) -> Result<T>,
) -> Result<Option<T>> {
    match f.get(key)? {
        Json::Null => Ok(None),
        value => read(&Fields::new(value, key, keys)?).map(Some),
    }
}

fn short_load(f: &Fields<'_>) -> Result<ShortLoad> {
    let steps = f.list("steps", |value| {
        let step = Fields::new(value, "a step", &["up_to_yd3", "usd"])?;
        Ok((yards(&step, "up_to_yd3")?, cents(&step, "usd")?))
    })?;
    let missing = f.maybe("usd_per_missing_yd3", rate)?;
    if steps.is_empty() == missing.is_none() {
        return Err(bad("short_load needs either steps or usd_per_missing_yd3"));
    }
    if steps.windows(2).any(|pair| pair[1].0 <= pair[0].0) {
        return Err(bad("the steps of short_load must grow"));
    }
    Ok(ShortLoad { per: f.word("per", &BY_SIZE)?, below: yards(f, "below_yd3")?, steps, missing })
}

fn after_hours(f: &Fields<'_>) -> Result<AfterHours> {
    Ok(AfterHours {
        after: f.maybe("after", clock_time)?,
        before: f.maybe("before", clock_time)?,
        saturday: yes(f, "saturday")?,
        sunday: yes(f, "sunday")?,
        rate: rate(f, "usd")?,
        per: f.word("per", &BY_VOLUME)?,
    })
}

const CONTRACT: [&str; 11] = [
    "contract_id",
    "orders",
    "from",
    "until",
    "prices",
    "short_load",
    "waiting",
    "winter",
    "after_hours",
    "returned",
    "each_load",
];

fn contract(value: &Json) -> Result<Contract> {
    let f = Fields::new(value, "a contract", &CONTRACT)?;
    let contract = Contract {
        name: f.text("contract_id")?,
        orders: f.list("orders", id)?,
        from: date(&f, "from")?,
        until: date(&f, "until")?,
        prices: f.list("prices", price)?,
        short_load: clause(&f, "short_load", &["per", "below_yd3", "steps", "usd_per_missing_yd3"], short_load)?,
        waiting: clause(&f, "waiting", &["free_min", "free_min_per_yd3", "usd", "per"], |f| {
            Ok(Waiting {
                free: rate(f, "free_min")?,
                free_per_yard: rate(f, "free_min_per_yd3")?,
                rate: rate(f, "usd")?,
                per: f.word("per", &BY_TIME)?,
            })
        })?,
        winter: clause(&f, "winter", &["from", "until", "usd_per_yd3"], |f| {
            Ok(Winter { from: month_day(f, "from")?, until: month_day(f, "until")?, rate: rate(f, "usd_per_yd3")? })
        })?,
        after_hours: clause(&f, "after_hours", &["after", "before", "saturday", "sunday", "usd", "per"], after_hours)?,
        returned: clause(&f, "returned", &["from_yd3", "usd", "per"], |f| {
            Ok(Returned { from: yards(f, "from_yd3")?, rate: rate(f, "usd")?, per: f.word("per", &BY_VOLUME)? })
        })?,
        each_load: f.list("each_load", |value| {
            let f = Fields::new(value, "a charge for each load", &["charge", "usd"])?;
            Ok((f.text("charge")?, cents(&f, "usd")?))
        })?,
    };
    let name = &contract.name;
    if contract.until <= contract.from {
        return Err(bad(format!("the contract {name:?} ends before it begins")));
    }
    let mut seen = BTreeSet::new();
    if let Some(twice) = contract.prices.iter().find(|price| !seen.insert((&price.code, price.from))) {
        return Err(bad(format!("the contract {name:?} has two prices for {:?} from the same day", twice.code)));
    }
    let mut names: BTreeSet<&str> = KNOWN.into_iter().collect();
    if let Some((twice, _)) = contract.each_load.iter().find(|each| !names.insert(each.0.as_str())) {
        return Err(bad(format!("the contract {name:?} uses the name {twice:?} for two charges")));
    }
    Ok(contract)
}

fn invoice(value: &Json) -> Result<Vec<Line>> {
    let f = Fields::new(value, "an invoice", &["invoice_id", "lines"])?;
    let invoice = f.text("invoice_id")?;
    let mut number = 0;
    f.list("lines", |value| {
        let f = Fields::new(value, "an invoice line", &["ticket_id", "charge", "quantity", "usd_each", "usd"])?;
        number += 1;
        Ok(Line {
            invoice: invoice.clone(),
            number,
            ticket: f.id("ticket_id")?,
            charge: f.text("charge")?,
            quantity: rate(&f, "quantity")?,
            each: rate(&f, "usd_each")?,
            cents: cents(&f, "usd")?,
        })
    })
}

fn credit(value: &Json) -> Result<Credit> {
    let f = Fields::new(value, "a credit", &["credit_id", "ticket_id", "charge", "usd", "cause"])?;
    Ok(Credit {
        name: f.text("credit_id")?,
        ticket: f.id("ticket_id")?,
        charge: f.text("charge")?,
        cents: cents(&f, "usd")?,
        cause: f.maybe("cause", |f, key| f.word(key, &CAUSES))?,
    })
}

/// The first of `names` that comes twice.
fn twice<'a>(mut names: impl Iterator<Item = &'a String>) -> Option<&'a String> {
    let mut seen = BTreeSet::new();
    names.find(|name| !seen.insert(*name))
}

impl Billing {
    /// Reads a document.
    ///
    /// # Errors
    ///
    /// Exit 8 for another form or a number out of range, 175 for a number that is not written exactly or a key that
    /// comes twice, and 172 for one that does not fit 128 bits.
    pub fn decode_json(text: &str) -> Result<Self> {
        let value = parse_strict_json(text)?;
        let keys = ["schema", "world", "clock", "contracts", "invoices", "credits"];
        let f = Fields::new(&value, "fconc.recon.billing.v1", &keys)?;
        if f.text("schema")? != "fconc.recon.billing.v1" {
            return Err(bad("\"schema\" must be fconc.recon.billing.v1"));
        }
        let world = f.word("world", &WORLDS)?;
        let clock = f.list("clock", |value| {
            let f = Fields::new(value, "a reading of the clock", &["at_us", "local"])?;
            let text = f.text("local")?;
            let numbers = digits(&text, "YYYY-MM-DDThh:mm", "local")?;
            let local = day_of(&numbers, &text)? * DAY + minute_of(&numbers[3..], &text)? * MINUTE;
            Ok((f.time("at_us")?, local))
        })?;
        if clock.is_empty() || clock.windows(2).any(|pair| pair[1].0 <= pair[0].0) {
            return Err(bad("the clock needs at least one reading, and each must be later than the one before"));
        }
        let contracts = f.list("contracts", contract)?;
        if let Some(name) = twice(contracts.iter().map(|contract| &contract.name)) {
            return Err(bad(format!("two contracts have the name {name:?}")));
        }
        let mut invoices = Vec::new();
        let lines = f.list("invoices", |value| {
            invoices.push(Fields::new(value, "an invoice", &["invoice_id", "lines"])?.text("invoice_id")?);
            invoice(value)
        })?;
        if let Some(name) = twice(invoices.iter()) {
            return Err(bad(format!("two invoices have the name {name:?}")));
        }
        let credits = f.list("credits", credit)?;
        if let Some(name) = twice(credits.iter().map(|credit| &credit.name)) {
            return Err(bad(format!("two credits have the name {name:?}")));
        }
        Ok(Self { world, clock, contracts, lines: lines.into_iter().flatten().collect(), credits })
    }

    /// The local day, counted from 1970-01-01, and the microsecond of it, at an instant.
    ///
    /// # Errors
    ///
    /// Exit 8 for an instant before the clock's first reading, or too far after it for the calendar.
    pub fn local(&self, at: ConcreteTime) -> Result<(i64, i64)> {
        let row = self.clock.iter().rev().find(|(from, _)| *from <= at);
        let (from, shown) = row.ok_or_else(|| bad(format!("the clock has no reading for {} us", at.0)))?;
        let since = at.0.checked_sub(from.0).and_then(|since| since.checked_add(*shown));
        let local = since.ok_or_else(|| bad(format!("{} us is too far from the clock's reading", at.0)))?;
        Ok((local.div_euclid(DAY), local.rem_euclid(DAY)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_and_dates_are_each_others_inverse() {
        assert_eq!((days(1970, 1, 1), days(2000, 3, 1), days(2026, 6, 13)), (0, 11_017, 20_617));
        for day in -800_000..800_000 {
            let (year, month, of_month) = civil(day);
            assert_eq!(days(year, month, of_month), day);
        }
        assert_eq!(written(days(2024, 2, 29)), "2024-02-29");
        assert_eq!(named("2024-02-29"), Some(days(2024, 2, 29)));
        assert_eq!(["2027-02-29", "2027-2-28", "2027-13-01", "today"].map(named), [None; 4]);
    }

    #[test]
    fn a_text_must_have_the_form_and_name_a_real_day() {
        let read = |text: &str| digits(text, "YYYY-MM-DD", "from").and_then(|numbers| day_of(&numbers, text));
        assert_eq!(read("2026-06-13").unwrap(), 20_617);
        for wrong in ["2026-6-13", "2026/06/13", "2026-02-29", "2026-13-01", "2026-00-10", "2026-01-00", "x026-01-01"] {
            assert_eq!(read(wrong).unwrap_err().exit, 8, "{wrong}");
        }
    }
}
