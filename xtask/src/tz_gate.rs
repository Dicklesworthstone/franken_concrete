//! GATE-TZ-01 (plan §8.11; FX-TZ-01) over `fconc_core::time`. The transition tables are built here from the US
//! statutory rules (1987–2006: first Sunday of April to the last Sunday of October; from 2007: second Sunday of
//! March to the first Sunday of November; both at 02:00 local), and every expected UTC instant comes from a
//! year-and-month day walk in this file, not from the module's own day arithmetic. The tables are authored
//! fixtures with fixture labels, not a tzdb release.

use fconc_core::blake3::hash_bytes;
use fconc_core::ids::{IdMint, Plant};
use fconc_core::time::{
    CalendarRef, CivilProjection, CivilRules, ConcreteTime, FoldRule, GapRule, Interval, LocalDateTime,
    OffsetTransition, SiteCivilTime, TimeError,
};
use fconc_core::units::exact::Rational;

use super::{CheckRun, violation};

const TZ: (&str, &str, i32) = ("GATE-TZ-01", "CivilTimeFixtureFailed", 8);
const HOUR: i64 = 3_600_000_000;
/// The pin label of the 2026 tables.
pub const TZDB_2026: &str = "fixture-us-rules-from-2007";

/// Pinned cross-ISA BLAKE3 prefix (16 lowercase hex chars) over all 1,152 `FX-TZ-01` quarter-hour round-trip
/// projections across Chicago and Denver, verified identically on both `aarch64-apple-darwin` and
/// `x86_64-unknown-linux-gnu` (`GATE-TZ-01`).
pub const FX_TZ_01_PROJECTION_DIGEST_16: &str = "518dfb05390a09fa";

/// The US daylight-saving rule a table is built from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsRule {
    /// 1987–2006: first Sunday of April to the last Sunday of October.
    Pre2007,
    /// From 2007 (Energy Policy Act of 2005): second Sunday of March to the first Sunday of November.
    From2007,
}

/// A fixture site: its registry namespace, zone label and standard offset in seconds east of UTC.
#[derive(Clone, Copy, Debug)]
pub struct Site {
    /// Namespace of the site's `PlantId`.
    pub id: u64,
    /// Zone label (never sufficient as a pin alone).
    pub zone: &'static str,
    /// Standard-time offset, seconds east of UTC.
    pub standard: i32,
}

/// The two US sites of FX-TZ-01.
pub const SITES: [Site; 2] = [
    Site { id: 11, zone: "America/Chicago", standard: -21_600 },
    Site { id: 12, zone: "America/Denver", standard: -25_200 },
];

/// Named fixture outcomes.
type Cases = Vec<(&'static str, Result<(), String>)>;

const POLICY: CivilRules = CivilRules { fold: FoldRule::Earlier, gap: GapRule::Refuse };

fn leap(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

/// Days from 1970-01-01 by walking whole years and months (years from 1970 on).
#[must_use]
pub fn walk_days(y: i32, m: u8, d: u8) -> i64 {
    const LEN: [i64; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let mut n = 0_i64;
    for year in 1970..y {
        n += if leap(year) { 366 } else { 365 };
    }
    for month in 1..m {
        n += LEN[usize::from(month - 1)] + i64::from(month == 2 && leap(y));
    }
    n + i64::from(d) - 1
}

/// 0 is Sunday; 1970-01-01 was a Thursday.
fn weekday(y: i32, m: u8, d: u8) -> i64 {
    (walk_days(y, m, d) + 4).rem_euclid(7)
}

fn nth_sunday(y: i32, m: u8, n: u8) -> u8 {
    (1..=7).find(|&d| weekday(y, m, d) == 0).unwrap_or(1) + 7 * (n - 1)
}

fn last_sunday_of_october(y: i32) -> u8 {
    (25..=31).rev().find(|&d| weekday(y, 10, d) == 0).unwrap_or(31)
}

/// The UTC instant of a wall reading at a fixed offset.
#[must_use]
pub fn at(y: i32, m: u8, d: u8, h: i64, mi: i64, offset: i32) -> ConcreteTime {
    let seconds = walk_days(y, m, d) * 86_400 + h * 3_600 + mi * 60 - i64::from(offset);
    ConcreteTime::from_micros(seconds * 1_000_000)
}

/// `(start month, start day, end month, end day)` of daylight time in year `y`.
fn rule_dates(y: i32, rule: UsRule) -> (u8, u8, u8, u8) {
    match rule {
        UsRule::Pre2007 => (4, nth_sunday(y, 4, 1), 10, last_sunday_of_october(y)),
        UsRule::From2007 => (3, nth_sunday(y, 3, 2), 11, nth_sunday(y, 11, 1)),
    }
}

/// The two transition instants of year `y`.
fn transitions_of(site: Site, y: i32, rule: UsRule) -> (ConcreteTime, ConcreteTime) {
    let (sm, sd, em, ed) = rule_dates(y, rule);
    (at(y, sm, sd, 2, 0, site.standard), at(y, em, ed, 2, 0, site.standard + 3_600))
}

/// A site's table over whole UTC years `from..=to` under one rule.
pub fn table(site: Site, tzdb: &str, from: i32, to: i32, rule: UsRule, rules: CivilRules) -> Result<SiteCivilTime, String> {
    let plant = IdMint::new(site.id).map_err(|e| format!("{e:?}"))?.mint::<Plant>().map_err(|e| format!("{e:?}"))?;
    let mut transitions = Vec::new();
    for y in from..=to {
        let (spring, fall) = transitions_of(site, y, rule);
        transitions.push(OffsetTransition { at: spring, offset_after_seconds: site.standard + 3_600 });
        transitions.push(OffsetTransition { at: fall, offset_after_seconds: site.standard });
    }
    let interval = Interval::new(at(from, 1, 1, 0, 0, 0), at(to + 1, 1, 1, 0, 0, 0)).map_err(|e| format!("{e:?}"))?;
    SiteCivilTime::new(CalendarRef::Site(plant), site.zone, tzdb, interval, site.standard, transitions, rules)
        .map_err(|e| format!("{e:?}"))
}

fn local(y: i32, m: u8, d: u8, h: u8, mi: u8) -> Result<LocalDateTime, String> {
    LocalDateTime::new(y, m, d, h, mi, 0, 0).map_err(|e| format!("{e:?}"))
}

fn refused(e: TimeError) -> String {
    format!("refused {}", e.refusal().number())
}

fn resolve(t: &SiteCivilTime, l: LocalDateTime, offset: Option<i32>) -> Result<CivilProjection, String> {
    t.resolve(l, offset).map_err(refused)
}

/// A civil day from a local start to the same clock reading on the next date.
#[derive(Clone, Copy, Debug)]
pub struct DayCase {
    /// Fixture id.
    pub id: &'static str,
    /// Start date.
    pub date: (i32, u8, u8),
    /// Start hour (0 for an operating day; the HOS day's designated start otherwise).
    pub hour: u8,
    /// Whether daylight time is in force at the start and at the end.
    pub dst: (bool, bool),
    /// Expected elapsed hours.
    pub hours: i64,
}

/// FX-TZ-01's days at each site in 2026. The HOS day's 05:00 start is an authored designation.
#[must_use]
pub fn day_cases() -> Vec<DayCase> {
    vec![
        DayCase { id: "OPERATING-DAY-SPRING", date: (2026, 3, 8), hour: 0, dst: (false, true), hours: 23 },
        DayCase { id: "OPERATING-DAY-FALL", date: (2026, 11, 1), hour: 0, dst: (true, false), hours: 25 },
        DayCase { id: "OPERATING-DAY-ORDINARY", date: (2026, 6, 15), hour: 0, dst: (true, true), hours: 24 },
        DayCase { id: "HOS-DAY-SPRING", date: (2026, 3, 7), hour: 5, dst: (false, true), hours: 23 },
        DayCase { id: "HOS-DAY-FALL", date: (2026, 10, 31), hour: 5, dst: (true, false), hours: 25 },
    ]
}

fn next_date(y: i32, m: u8, d: u8) -> (i32, u8, u8) {
    let len = walk_days(if m == 12 { y + 1 } else { y }, if m == 12 { 1 } else { m + 1 }, 1) - walk_days(y, m, 1);
    if i64::from(d) < len {
        (y, m, d + 1)
    } else if m == 12 {
        (y + 1, 1, 1)
    } else {
        (y, m + 1, 1)
    }
}

fn day_case(t: &SiteCivilTime, site: Site, c: DayCase) -> Result<(), String> {
    let (y, m, d) = c.date;
    let (ny, nm, nd) = next_date(y, m, d);
    let a = resolve(t, local(y, m, d, c.hour, 0)?, None)?;
    let b = resolve(t, local(ny, nm, nd, c.hour, 0)?, None)?;
    let off = |dst: bool| site.standard + if dst { 3_600 } else { 0 };
    let want = (at(y, m, d, i64::from(c.hour), 0, off(c.dst.0)), at(ny, nm, nd, i64::from(c.hour), 0, off(c.dst.1)));
    let hours = (b.utc.micros() - a.utc.micros()) / HOUR;
    if (a.utc, b.utc) != want || hours != c.hours {
        return Err(format!("{} h from {:?} to {:?}, expected {} h from {:?} to {:?}", hours, a.utc, b.utc, c.hours, want.0, want.1));
    }
    Ok(())
}

/// Gap, fold and transition-edge cases at one site in 2026.
fn gap_fold_cases(site: Site) -> Result<Cases, String> {
    let std = site.standard;
    let dst = std + 3_600;
    let base = table(site, TZDB_2026, 2026, 2026, UsRule::From2007, POLICY)?;
    let source_gap = table(site, TZDB_2026, 2026, 2026, UsRule::From2007, CivilRules { fold: FoldRule::Earlier, gap: GapRule::SourceOffset })?;
    let strict_fold = table(site, TZDB_2026, 2026, 2026, UsRule::From2007, CivilRules { fold: FoldRule::RequireSourceOffset, gap: GapRule::Refuse })?;
    let (spring, fall) = transitions_of(site, 2026, UsRule::From2007);
    let gap = local(2026, 3, 8, 2, 30)?;
    let fold = local(2026, 11, 1, 1, 30)?;
    let expect_code = |r: Result<CivilProjection, String>, code: &str| match r {
        Err(e) if e == format!("refused {code}") => Ok(()),
        other => Err(format!("{other:?}, expected refused {code}")),
    };
    let expect_utc = |r: Result<CivilProjection, String>, utc: ConcreteTime, offset: i32, gap_flag: bool| match r {
        Ok(p) if p.utc == utc && p.offset_seconds == offset && p.source_resolved_gap == gap_flag => Ok(()),
        other => Err(format!("{other:?}, expected {utc:?} at offset {offset} (gap flag {gap_flag})")),
    };
    let edge = |t: ConcreteTime, fields: (i32, u8, u8, u8, u8, u8, u32), offset: i32| match base.project(t) {
        Ok(p) if p.local.fields() == fields && p.offset_seconds == offset => Ok(()),
        other => Err(format!("{other:?}, expected {fields:?} at offset {offset}")),
    };
    let before = |t: ConcreteTime| ConcreteTime::from_micros(t.micros() - 1);
    Ok(vec![
        ("GAP-REFUSE", expect_code(resolve(&base, gap, None), "238")),
        ("GAP-REFUSE-EVEN-WITH-OFFSET", expect_code(resolve(&base, gap, Some(std)), "238")),
        ("GAP-SOURCE-OFFSET", expect_utc(resolve(&source_gap, gap, Some(std)), at(2026, 3, 8, 2, 30, std), std, true)),
        ("GAP-SOURCE-RULE-NO-OFFSET", expect_code(resolve(&source_gap, gap, None), "238")),
        ("FOLD-EARLIER", expect_utc(resolve(&base, fold, None), at(2026, 11, 1, 1, 30, dst), dst, false)),
        ("FOLD-STATED-LATER", expect_utc(resolve(&base, fold, Some(std)), at(2026, 11, 1, 1, 30, std), std, false)),
        ("FOLD-REQUIRE-OFFSET", expect_code(resolve(&strict_fold, fold, None), "238")),
        ("FOLD-REQUIRE-OFFSET-STATED", expect_utc(resolve(&strict_fold, fold, Some(dst)), at(2026, 11, 1, 1, 30, dst), dst, false)),
        ("EDGE-SPRING", edge(spring, (2026, 3, 8, 3, 0, 0, 0), dst).and(edge(before(spring), (2026, 3, 8, 1, 59, 59, 999_999), std))),
        ("EDGE-FALL", edge(fall, (2026, 11, 1, 1, 0, 0, 0), std).and(edge(before(fall), (2026, 11, 1, 1, 59, 59, 999_999), dst))),
    ])
}

/// Every quarter hour of two three-day UTC windows around 2026's transitions: the projected offset equals the
/// independently computed one, and resolving the projection with its offset returns the same instant.
fn round_trip(site: Site, digest: &mut Vec<u8>) -> Result<(usize, usize, Vec<String>), String> {
    let t = table(site, TZDB_2026, 2026, 2026, UsRule::From2007, POLICY)?;
    let (spring, fall) = transitions_of(site, 2026, UsRule::From2007);
    let (mut ok, mut total, mut bad) = (0, 0, Vec::new());
    for start in [at(2026, 3, 7, 0, 0, 0), at(2026, 10, 31, 0, 0, 0)] {
        for q in 0..(3 * 96) {
            let utc = ConcreteTime::from_micros(start.micros() + q * HOUR / 4);
            let want = site.standard + if spring <= utc && utc < fall { 3_600 } else { 0 };
            total += 1;
            let got = t.project(utc).map_err(refused).and_then(|p| {
                let back = resolve(&t, p.local, Some(p.offset_seconds))?;
                Ok((p, back.utc))
            });
            match got {
                Ok((p, back)) if p.offset_seconds == want && back == utc => {
                    ok += 1;
                    let f = p.local.fields();
                    digest.extend_from_slice(&utc.micros().to_le_bytes());
                    digest.extend_from_slice(&p.offset_seconds.to_le_bytes());
                    digest.extend_from_slice(format!("{f:?}{}{}", p.date.iso_date(), p.month.iso_month()).as_bytes());
                }
                other => bad.push(format!("{} {utc:?}: {other:?}, expected offset {want}", site.zone)),
            }
        }
    }
    Ok((ok, total, bad))
}

/// One site's interval before and after a rule edit: 2006 under the pre-2007 rule, and 2007 under the editions
/// before and after the Energy Policy Act edit. The zone label is the same throughout.
fn rule_edit(site: Site) -> Result<Cases, String> {
    let y2006 = table(site, "fixture-us-rules-1987-2006", 2006, 2006, UsRule::Pre2007, POLICY)?;
    let pre = table(site, "fixture-pre-epact-2005-edit", 2007, 2007, UsRule::Pre2007, POLICY)?;
    let post = table(site, "fixture-post-epact-2005-edit", 2007, 2007, UsRule::From2007, POLICY)?;
    let again = table(site, "fixture-post-epact-2005-edit", 2007, 2007, UsRule::From2007, POLICY)?;
    let hours = |t: &SiteCivilTime, (y, m, d): (i32, u8, u8)| -> Result<i64, String> {
        let (ny, nm, nd) = next_date(y, m, d);
        let a = resolve(t, local(y, m, d, 0, 0)?, None)?;
        let b = resolve(t, local(ny, nm, nd, 0, 0)?, None)?;
        Ok((b.utc.micros() - a.utc.micros()) / HOUR)
    };
    let expect_hours = |t: &SiteCivilTime, date: (i32, u8, u8), want: i64| match hours(t, date) {
        Ok(h) if h == want => Ok(()),
        other => Err(format!("{date:?}: {other:?}, expected {want} h")),
    };
    let probe = at(2007, 3, 20, 12, 0, 0);
    let hour_at = |t: &SiteCivilTime| t.project(probe).map(|p| p.local.fields().3).map_err(refused);
    let gap = local(2007, 3, 11, 2, 30)?;
    Ok(vec![
        ("2006-SPRING-23H", expect_hours(&y2006, (2006, 4, 2), 23)),
        ("2006-FALL-25H", expect_hours(&y2006, (2006, 10, 29), 25)),
        ("PINS-DIFFER-SAME-ZONE", if pre.pin().zone == post.pin().zone && pre.pin().table_digest != post.pin().table_digest {
            Ok(())
        } else {
            Err(format!("pre {:?} post {:?}", pre.pin(), post.pin()))
        }),
        ("PROBE-PRE-0600", match hour_at(&pre) { Ok(6) => Ok(()), other => Err(format!("{other:?}, expected 6")) }),
        ("PROBE-POST-0700", match hour_at(&post) { Ok(7) => Ok(()), other => Err(format!("{other:?}, expected 7")) }),
        ("2007-03-11-PRE-24H", expect_hours(&pre, (2007, 3, 11), 24)),
        ("2007-03-11-POST-23H", expect_hours(&post, (2007, 3, 11), 23)),
        ("2007-04-01-PRE-23H", expect_hours(&pre, (2007, 4, 1), 23)),
        ("2007-04-01-POST-24H", expect_hours(&post, (2007, 4, 1), 24)),
        ("0230-PRE-RESOLVES", resolve(&pre, gap, None).map(|_| ())),
        ("0230-POST-REFUSES-238", match resolve(&post, gap, None) {
            Err(e) if e == "refused 238" => Ok(()),
            other => Err(format!("{other:?}, expected refused 238")),
        }),
        ("REBUILD-REPRODUCES", if again.pin() == post.pin() && again.project(probe) == post.project(probe) {
            Ok(())
        } else {
            Err("a rebuilt table differs from its first build".to_owned())
        }),
    ])
}

/// Deliveries and a −2.5 t adjustment at 23:30 local on 31 October, stored as UTC instants (1 November in UTC):
/// projected through the site's table, the adjustment falls in the October MIS month.
fn mis_month(site: Site) -> Result<(), String> {
    let t = table(site, TZDB_2026, 2026, 2026, UsRule::From2007, POLICY)?;
    let dst = site.standard + 3_600;
    let records = [
        (at(2026, 10, 5, 10, 0, dst), Rational::from_integer(10)),
        (at(2026, 10, 20, 14, 0, dst), Rational::new(15, 2).map_err(|e| format!("{e:?}"))?),
        (at(2026, 10, 31, 23, 30, dst), Rational::new(-5, 2).map_err(|e| format!("{e:?}"))?),
    ];
    if records[2].0 < at(2026, 11, 1, 0, 0, 0) {
        return Err("fixture defect: the adjustment does not cross the UTC month boundary".to_owned());
    }
    let (mut october, mut november) = (Rational::from_integer(0), Rational::from_integer(0));
    for (utc, tonnes) in records {
        let month = t.project(utc).map_err(refused)?.month.iso_month();
        let total = match month.as_str() {
            "2026-10" => &mut october,
            "2026-11" => &mut november,
            other => return Err(format!("{utc:?} projected to month {other}")),
        };
        *total = total.checked_add(tonnes).map_err(|e| format!("{e:?}"))?;
    }
    if october != Rational::from_integer(15) || november != Rational::from_integer(0) {
        return Err(format!("October {october:?} t, November {november:?} t; expected 15 and 0"));
    }
    Ok(())
}

/// Unpinned or malformed tables refuse 237; support never extrapolates (171).
fn pins(site: Site) -> Result<Cases, String> {
    let code = |r: Result<SiteCivilTime, String>, want: &str| match r {
        Err(e) if e.contains(want) => Ok(()),
        Err(e) => Err(format!("refused {e}, expected {want}")),
        Ok(_) => Err(format!("built, expected {want}")),
    };
    let plant = IdMint::new(site.id).map_err(|e| format!("{e:?}"))?.mint::<Plant>().map_err(|e| format!("{e:?}"))?;
    let interval = || Interval::new(at(2026, 1, 1, 0, 0, 0), at(2027, 1, 1, 0, 0, 0)).map_err(|e| format!("{e:?}"));
    let build = |zone: &str, tzdb: &str, transitions: Vec<OffsetTransition>| -> Result<SiteCivilTime, String> {
        SiteCivilTime::new(CalendarRef::Site(plant), zone, tzdb, interval()?, site.standard, transitions, POLICY)
            .map_err(|e| e.refusal().number().to_string())
    };
    let (spring, fall) = transitions_of(site, 2026, UsRule::From2007);
    let swapped = vec![
        OffsetTransition { at: fall, offset_after_seconds: site.standard },
        OffsetTransition { at: spring, offset_after_seconds: site.standard + 3_600 },
    ];
    let t = table(site, TZDB_2026, 2026, 2026, UsRule::From2007, POLICY)?;
    Ok(vec![
        ("EMPTY-TZDB-237", code(build(site.zone, "", Vec::new()), "237")),
        ("EMPTY-ZONE-237", code(build("", TZDB_2026, Vec::new()), "237")),
        ("PADDED-TZDB-237", code(build(site.zone, " 2026", Vec::new()), "237")),
        ("TRANSITIONS-OUT-OF-ORDER-171", code(build(site.zone, TZDB_2026, swapped), "171")),
        ("PROJECT-OUTSIDE-171", match t.project(at(2027, 1, 1, 0, 0, 0)) {
            Err(e) if e.refusal().number() == 171 => Ok(()),
            other => Err(format!("{other:?}, expected refused 171")),
        }),
        ("RESOLVE-OUTSIDE-171", match resolve(&t, local(2027, 6, 1, 12, 0)?, None) {
            Err(e) if e == "refused 171" => Ok(()),
            other => Err(format!("{other:?}, expected refused 171")),
        }),
    ])
}

fn tally(run: &mut CheckRun, family: &str, cases: Vec<(String, Result<(), String>)>) -> (usize, usize) {
    let total = cases.len();
    let mut ok = 0;
    for (id, r) in cases {
        match r {
            Ok(()) => {
                ok += 1;
                run.step(&id, "as expected");
            }
            Err(e) => {
                run.step(&id, format!("failed: {e}"));
                run.violations.push(violation(TZ, format!("{family} {id}: {e}")));
            }
        }
    }
    (ok, total)
}

fn labelled(site: Site, cases: Cases) -> Vec<(String, Result<(), String>)> {
    cases.into_iter().map(|(id, r)| (format!("{} {id}", site.zone), r)).collect()
}

/// GATE-TZ-01 over the given day cases.
#[must_use]
pub fn check_tz(days: &[DayCase]) -> CheckRun {
    let mut run = CheckRun::default();
    let fixture = |r: Result<Cases, String>| {
        r.unwrap_or_else(|e| vec![("FIXTURE-SETUP", Err(e))])
    };
    let mut day_rows = Vec::new();
    let (mut gap_rows, mut edit_rows, mut month_rows, mut pin_rows) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let (mut rt_ok, mut rt_total, mut digest) = (0, 0, Vec::new());
    for site in SITES {
        match table(site, TZDB_2026, 2026, 2026, UsRule::From2007, POLICY) {
            Ok(t) => day_rows.extend(days.iter().map(|c| (format!("{} {}", site.zone, c.id), day_case(&t, site, *c)))),
            Err(e) => day_rows.push((format!("{} FIXTURE-SETUP", site.zone), Err(e))),
        }
        gap_rows.extend(labelled(site, fixture(gap_fold_cases(site))));
        month_rows.push((format!("{} MIS-MONTH-NEGATIVE-ADJUSTMENT", site.zone), mis_month(site)));
        pin_rows.extend(labelled(site, fixture(pins(site))));
        match round_trip(site, &mut digest) {
            Ok((ok, total, bad)) => {
                rt_ok += ok;
                rt_total += total;
                for b in bad.into_iter().take(5) {
                    run.violations.push(violation(TZ, format!("round trip {b}")));
                }
            }
            Err(e) => run.violations.push(violation(TZ, format!("round trip {} setup: {e}", site.zone))),
        }
    }
    edit_rows.extend(labelled(SITES[0], fixture(rule_edit(SITES[0]))));
    let (d_ok, d_n) = tally(&mut run, "days", day_rows);
    let (g_ok, g_n) = tally(&mut run, "gap/fold", gap_rows);
    let (e_ok, e_n) = tally(&mut run, "rule edit", edit_rows);
    let (m_ok, m_n) = tally(&mut run, "MIS month", month_rows);
    let (p_ok, p_n) = tally(&mut run, "pins", pin_rows);
    let line = |run: &mut CheckRun, name: &str, text: String| run.arith.push((name.to_owned(), text));
    line(&mut run, "FX-TZ-01 days", format!(
        "{d_ok} of {d_n} operating and HOS days at Chicago and Denver have their 23, 24 or 25 elapsed hours and UTC bounds; pass rule: all"
    ));
    line(&mut run, "FX-TZ-01 gap/fold", format!(
        "{g_ok} of {g_n} gap, fold and transition-edge cases as expected (238 without a registered rule or offset); pass rule: all"
    ));
    line(&mut run, "round trip", format!(
        "{rt_ok} of {rt_total} quarter-hour instants project to the independently computed offset and resolve back exactly; pass rule: all"
    ));
    line(&mut run, "rule edit", format!(
        "{e_ok} of {e_n} cases on one zone label across 2006, 2007 pre-edit and 2007 post-edit tables as expected; pass rule: all"
    ));
    line(&mut run, "MIS month", format!(
        "{m_ok} of {m_n} sites put a -2.5 t adjustment at 23:30 local on 31 Oct (1 Nov in UTC) in October: October 15 t, November 0 t; pass rule: all"
    ));
    line(&mut run, "pins", format!(
        "{p_ok} of {p_n} unpinned or malformed tables refuse 237 or 171, and projections outside support refuse 171; pass rule: all"
    ));
    let got_digest16 = hash_bytes(&digest).to_hex()[..16].to_owned();
    let cross_isa_match = got_digest16 == FX_TZ_01_PROJECTION_DIGEST_16;
    if !cross_isa_match {
        run.violations.push(violation(
            TZ,
            format!(
                "cross-ISA projection digest mismatch: got {got_digest16}, pinned {FX_TZ_01_PROJECTION_DIGEST_16}"
            ),
        ));
    }
    line(&mut run, "projection digest", format!(
        "BLAKE3 {got_digest16} over the 1,152 round-trip projections matches pinned cross-ISA digest {FX_TZ_01_PROJECTION_DIGEST_16} (match={cross_isa_match}); pass rule: exact match on both ISAs"
    ));
    run
}
