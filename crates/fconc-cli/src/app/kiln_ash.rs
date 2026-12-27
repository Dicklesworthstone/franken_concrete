//! What the ash of a kiln's fuels does to its clinker (plan §44.45, BD-132).
//!
//! `tools/twin/clinker_table.py` judges the rule on thirteen burns of a kiln in Alabama and writes
//! `archive/twin/clinker.json`, which is compiled in with what U.S. coals hold. The program works by the same rule, and
//! `tests/kiln_ash.rs` holds both to the same answers. All sums are in whole numbers. `rawmix clinker` counts the ash in
//! by the same functions.

use super::plants::{field, items, text};
use super::{CliError, Json, JsonDocument, VerbOutput, scenario as s};
use fconc_core::refusal::RefusalCode;

const TABLE: &str = include_str!("../../../../archive/twin/clinker.json");
const SCHEMA: &str = "fconc.kiln.ash.v1";
pub(super) const OXIDES: [&str; 5] = ["cao", "sio2", "al2o3", "fe2o3", "mgo"];
const ALKALIS: [&str; 2] = ["k2o", "na2o"];
/// Inputs are held in ten-thousandths, and parts of the clinker in billionths of a percent.
pub(super) const UNIT: i128 = 10_000;
pub(super) const NANO: i128 = 1_000_000_000;
/// What the oxides of an analysis may come to. Laboratories' totals often lie a little above 100%.
pub(super) const MOST_TOTAL: i128 = 102 * UNIT;
const MOST_FIRES: usize = 100;
const MOST_FUELS: usize = 20;
const LIMITATION: &str = "This adds up a feed and the ash of the fuels and takes nothing away. All of the ash is taken to end up in the clinker. A kiln also gives off dust that is richer in lime than its feed, and it keeps alkalis and sulfur, for which `major_pct` leaves room. The rule was held against thirteen burns at one kiln. On average it told the clinker's lime saturation nearer than the feed's own does. It did not tell one burn from the next: the kiln kept its clinker nearly alike, and to name the mean every time would have come closer (`checks`). So the burns do not show that the difference between two fuels is told right; it follows from adding up. The heat per tonne was not printed, so the check stands at two values. A coal's heat and ash are those of the middle power plant that bought it in 2025, and its ash's oxides come from USGS's samples of beds with about as much ash in the counties that sold it; the coal of one mine can be far from that. Petroleum coke has the heat and the little ash of what power plants bought, but the oxides of cokes burnt at that kiln, which had 9 to 13% ash. So give your own fuel's heat and ash analysis where you have them. The phases are Bogue's, which take all lime as bound. `feed_lsf_for_target` changes only the feed's lime and lets its other oxides keep their proportions. Nothing here says that a kiln can burn the feed, or that the cement meets a specification.";

pub(super) type Oxides = [i128; 5];
/// Potassium and sodium oxide.
pub(super) type Alkalis = [i128; 2];

pub(super) struct Fuel<'a> {
    id: &'a str,
    coal: Option<&'a str>,
    share: i128,
    /// GJ per tonne.
    heat: i128,
    ash: i128,
    oxides: Oxides,
    /// None if nobody told them.
    pub(super) alkalis: Option<Alkalis>,
}

/// n/d to the nearest whole number, halves away from zero.
pub(super) fn half_up(n: i128, d: i128) -> i128 {
    (2 * n.abs() + d) / (2 * d) * n.signum()
}

/// n/d with so many decimals.
pub(super) fn decimal(n: i128, d: i128, places: u32) -> Json {
    let unit = 10_i128.pow(places);
    let value = half_up(n * unit, d);
    let sign = if value < 0 { "-" } else { "" };
    let (whole, part) = (value.abs() / unit, value.abs() % unit);
    if places == 0 {
        return Json::Str(format!("{sign}{whole}"));
    }
    Json::Str(format!("{sign}{whole}.{part:0width$}", width = places as usize))
}

/// A field in ten-thousandths, no less than `low` and no more than `high`.
pub(super) fn number(row: &Json, name: &str, low: i128, high: i128) -> Result<i128, CliError> {
    within(s::required(row, name)?, name, low, high)
}

/// A number in ten-thousandths, no less than `low` and no more than `high`.
pub(super) fn within(value: &Json, name: &str, low: i128, high: i128) -> Result<i128, CliError> {
    let given = s::rational(value, name)?;
    let (n, d) = (given.num(), given.den());
    let most = i128::MAX / (4 * UNIT);
    if n.unsigned_abs() > most.unsigned_abs() || d > most {
        return Err(CliError::usage(format!("{name} has too many digits")));
    }
    if n < low * d || n > high * d {
        return Err(CliError::usage(format!("{name} must be from {low} to {high}")));
    }
    Ok(half_up(n * UNIT, d))
}

/// The five oxides, and potassium and sodium if both are given.
fn analysis(row: &Json, name: &str) -> Result<(Oxides, Option<Alkalis>), CliError> {
    let given = s::required(row, name)?;
    s::object(given, name, &["cao", "sio2", "al2o3", "fe2o3", "mgo", "k2o", "na2o"])?;
    let mut found = [0; 5];
    for (slot, oxide) in found.iter_mut().zip(OXIDES) {
        *slot = number(given, oxide, 0, 100)?;
    }
    let alkalis = alkalis(given, name)?;
    if found.iter().chain(alkalis.iter().flatten()).sum::<i128>() > MOST_TOTAL {
        return Err(CliError::usage(format!("the oxides of {name} come to more than 102%")));
    }
    Ok((found, alkalis))
}

/// Potassium and sodium oxide, if they are given: both or neither.
pub(super) fn alkalis(given: &Json, name: &str) -> Result<Option<Alkalis>, CliError> {
    match ALKALIS.map(|oxide| given.get(oxide).is_some()) {
        [false, false] => Ok(None),
        [true, true] => Ok(Some([number(given, "k2o", 0, 100)?, number(given, "na2o", 0, 100)?])),
        _ => Err(CliError::usage(format!("{name} needs both k2o and na2o, or neither"))),
    }
}

/// A number of the compiled table in ten-thousandths. It has at most two decimals.
fn stored(row: &Json, name: &str) -> i128 {
    let (whole, part) = text(field(row, name)).split_once('.').expect("the table's numbers have decimals");
    format!("{whole}{part:0<4}").parse().expect("the table holds decimals")
}

pub(super) fn basis(what: String) -> CliError {
    CliError::domain(RefusalCode::EnergyBasisUnstated, what)
}

pub(super) fn label(row: &Json) -> Result<&str, CliError> {
    let id = s::text(s::required(row, "id")?, "id")?;
    if id.is_empty() || id.len() > 512 || id.chars().any(char::is_control) {
        return Err(CliError::usage("id needs 1 to 512 bytes"));
    }
    Ok(id)
}

fn fuel<'a>(coals: &[Json], row: &'a Json) -> Result<Fuel<'a>, CliError> {
    s::object(row, "fuel", &["id", "coal", "heat_share_pct", "gj_per_t", "ash_pct", "ash"])?;
    let id = label(row)?;
    let coal = row.get("coal").map(|name| s::text(name, "coal")).transpose()?;
    let known = match coal {
        None => None,
        Some(name) => Some(coals.iter().find(|one| text(field(one, "id")) == name).ok_or_else(|| {
            let all: Vec<_> = coals.iter().map(|one| text(field(one, "id"))).collect();
            CliError::usage(format!("no coal {name:?} in the table; it has {}", all.join(", ")))
        })?),
    };
    let quality = |name: &str, low: i128, high: i128| match (row.get(name), known) {
        (Some(_), _) => number(row, name, low, high),
        (None, Some(coal)) => Ok(stored(coal, name)),
        (None, None) => Err(basis(format!("fuel {id:?} has no {name}; give it, or name a coal of the table"))),
    };
    let (heat, ash) = (quality("gj_per_t", 5, 150)?, quality("ash_pct", 0, 60)?);
    let (oxides, alkalis) = match (row.get("ash"), known) {
        (Some(_), _) => analysis(row, "ash")?,
        (None, Some(coal)) => (OXIDES.map(|oxide| stored(coal, oxide)), Some(ALKALIS.map(|oxide| stored(coal, oxide)))),
        (None, None) if ash == 0 => ([0; 5], None),
        (None, None) => return Err(CliError::usage(format!("fuel {id:?} leaves ash; give the ash's oxides in ash"))),
    };
    let alkalis = if ash == 0 { Some([0; 2]) } else { alkalis };
    Ok(Fuel { id, coal, share: number(row, "heat_share_pct", 0, 100)?, heat, ash, oxides, alkalis })
}

/// The kiln's choices of fuels: each one's id and fuels.
pub(super) fn fires<'a>(table: &Json, asked: &'a Json, most: usize) -> Result<Vec<(&'a str, Vec<Fuel<'a>>)>, CliError> {
    let coals = items(field(table, "coals"));
    let given = s::array(s::required(asked, "fires")?, "fires")?;
    if given.is_empty() || given.len() > most {
        return Err(CliError::usage(format!("fires needs 1 to {most} entries")));
    }
    let mut fires: Vec<(&str, Vec<Fuel<'_>>)> = Vec::new();
    for row in given {
        s::object(row, "fire", &["id", "fuels"])?;
        let id = label(row)?;
        if fires.iter().any(|(other, _)| *other == id) {
            return Err(CliError::usage(format!("two fires are called {id:?}")));
        }
        let fuels = s::array(s::required(row, "fuels")?, "fuels")?;
        if fuels.is_empty() || fuels.len() > MOST_FUELS {
            return Err(CliError::usage(format!("fire {id:?} needs 1 to {MOST_FUELS} fuels")));
        }
        let fuels = fuels.iter().map(|row| fuel(coals, row)).collect::<Result<Vec<_>, _>>()?;
        let parts: i128 = fuels.iter().map(|fuel| fuel.share).sum();
        if !(99 * UNIT..=101 * UNIT).contains(&parts) {
            return Err(CliError::usage(format!("the heat_share_pct of fire {id:?} must add up to 100")));
        }
        fires.push((id, fuels));
    }
    Ok(fires)
}

/// The compiled averages of coals and burns.
pub(super) fn table() -> Json {
    Json::parse(TABLE).expect("the compiled table is JSON")
}

/// The kiln's heat for a tonne of clinker, and how much of the clinker the five oxides are.
pub(super) fn kiln(table: &Json, asked: &Json) -> Result<(i128, i128), CliError> {
    if asked.get("heat_basis") != Some(&Json::str("Gross")) {
        return Err(basis(
            "heat_basis must be Gross: give the kiln's heat and every fuel's by the higher heating value".to_owned(),
        ));
    }
    let heat = number(asked, "heat_gj_per_t", 2, 12)?;
    let major = match asked.get("major_pct") {
        Some(_) => number(asked, "major_pct", 90, 100)?,
        None => stored(table, "major_pct"),
    };
    Ok((heat, major))
}

/// What the ashes of the fuels bring of the five oxides and of the alkalis, in billionths of a percent of the clinker.
pub(super) fn left_behind(heat: i128, fuels: &[Fuel<'_>]) -> (Oxides, Alkalis) {
    let parts: i128 = fuels.iter().map(|fuel| fuel.share).sum();
    let (mut ash, mut alkalis) = ([0; 5], [0; 2]);
    for fuel in fuels {
        let (n, d) = (heat * fuel.share * fuel.ash, 10 * parts * fuel.heat);
        for (total, oxide) in ash.iter_mut().zip(fuel.oxides) {
            *total += half_up(n * oxide, d);
        }
        for (total, oxide) in alkalis.iter_mut().zip(fuel.alkalis.unwrap_or_default()) {
            *total += half_up(n * oxide, d);
        }
    }
    (ash, alkalis)
}

/// The room that the ash leaves to the feed's five oxides, in billionths of a percent of the clinker.
pub(super) fn room(major: i128, ash: &Oxides, id: &str) -> Result<i128, CliError> {
    let room = major * 100_000 - ash.iter().sum::<i128>();
    // With less than 1% of feed an oxide could round to nothing, and the ratios need all of them.
    if room < NANO {
        return Err(CliError::usage(format!("the ash of fire {id:?} leaves no room for the feed in the clinker")));
    }
    Ok(room)
}

/// 2.8 SiO2 + 1.18 Al2O3 + 0.65 Fe2O3, times 100.
fn bases(of: &Oxides) -> i128 {
    280 * of[1] + 118 * of[2] + 65 * of[3]
}

pub(super) fn moduli(of: &Oxides) -> [(&'static str, Json); 3] {
    [
        ("lsf", decimal(10_000 * of[0], bases(of), 1)),
        ("sm", decimal(of[1], of[2] + of[3], 2)),
        ("am", decimal(of[2], of[3], 2)),
    ]
}

/// Bogue's phases in percent, from oxides in billionths of a percent. They are null where his rule does not hold: with
/// little alumina, or with so little or so much lime that a phase would be below nothing.
fn phases(of: &Oxides) -> Json {
    let [cao, sio2, al2o3, fe2o3, _] = *of;
    if 100 * al2o3 < 64 * fe2o3 {
        return Json::Null;
    }
    let c3s = 40_710 * cao - 76_000 * sio2 - 67_180 * al2o3 - 14_300 * fe2o3;
    let c2s = 28_670 * sio2 * UNIT - 7_544 * c3s;
    if c3s < 0 || c2s < 0 {
        return Json::Null;
    }
    Json::obj(vec![
        ("c3s", decimal(c3s, UNIT * NANO, 1)),
        ("c2s", decimal(c2s, UNIT * UNIT * NANO, 1)),
        ("c3a", decimal(26_500 * al2o3 - 16_920 * fe2o3, UNIT * NANO, 1)),
        ("c4af", decimal(30_430 * fe2o3, UNIT * NANO, 1)),
    ])
}

/// The feed's lime saturation at which the clinker gets `target`, or null if no lime gives it.
fn needed(feed: &Oxides, target: i128, room: i128, ash: &Oxides) -> Json {
    let (rest, own) = (feed[1] + feed[2] + feed[3] + feed[4], bases(feed));
    let lime = half_up(
        target * (own * room + bases(ash) * rest) - 10_000 * UNIT * ash[0] * rest,
        10_000 * UNIT * rest + target * own,
    );
    if lime <= 0 || lime >= room {
        return Json::Null;
    }
    decimal(10_000 * lime * rest, own * (room - lime), 1)
}

/// What the kiln makes of the feed, whose oxides may be in any unit, with these fuels.
pub(super) fn fire(
    (feed, salts): (&Oxides, Option<Alkalis>),
    heat: i128,
    major: i128,
    target: Option<i128>,
    id: &str,
    fuels: &[Fuel<'_>],
) -> Result<Json, CliError> {
    let parts: i128 = fuels.iter().map(|fuel| fuel.share).sum();
    let (ash, brought) = left_behind(heat, fuels);
    let mut whole = 0;
    let mut said = Vec::new();
    for fuel in fuels {
        let (n, d) = (heat * fuel.share, parts * fuel.heat);
        let left = half_up(n * fuel.ash * 100_000, d);
        whole += left;
        said.push(Json::obj(vec![
            ("id", Json::str(fuel.id)),
            ("coal", fuel.coal.map_or(Json::Null, Json::str)),
            ("heat_share_pct", decimal(100 * fuel.share, parts, 1)),
            ("gj_per_t", decimal(fuel.heat, UNIT, 2)),
            ("ash_pct", decimal(fuel.ash, UNIT, 1)),
            ("fuel_kg_per_t", decimal(1000 * n, d, 1)),
            ("ash_kg_per_t", decimal(left, NANO / 10, 1)),
        ]));
    }
    let room = room(major, &ash, id)?;
    if whole > 99 * NANO {
        return Err(CliError::usage(format!("the ash of fire {id:?} leaves no room for the feed in the clinker")));
    }
    let five: i128 = feed.iter().sum();
    let mut clinker = ash;
    for (total, oxide) in clinker.iter_mut().zip(feed) {
        *total += half_up(oxide * room, five);
    }
    let shares = OXIDES.iter().zip(clinker).map(|(name, oxide)| (*name, decimal(oxide, NANO, 2))).collect();
    let mut answer = vec![
        ("id", Json::str(id)),
        ("fuels", Json::Arr(said)),
        ("ash_kg_per_t", decimal(whole, NANO / 10, 1)),
        ("clinker", Json::obj(shares)),
    ];
    answer.extend(moduli(&clinker));
    answer.push(("phases", phases(&clinker)));
    answer.push((
        "from_ash",
        Json::obj(vec![("cao_pct", decimal(ash[0], NANO, 3)), ("mgo_pct", decimal(ash[4], NANO, 3))]),
    ));
    answer.push(("feed_lsf_for_target", target.map_or(Json::Null, |target| needed(feed, target, room, &ash))));
    let alkalis = salts.map(|own| {
        let [k2o, na2o] = [0, 1].map(|at| half_up(own[at] * room, five) + brought[at]);
        Json::obj(vec![
            ("k2o_pct", decimal(k2o, NANO, 2)),
            ("na2o_pct", decimal(na2o, NANO, 2)),
            // Na2O + 0.658 K2O, as specifications count alkalis.
            ("na2oeq_pct", decimal(1000 * na2o + 658 * k2o, 1000 * NANO, 2)),
        ])
    });
    answer.push(("alkalis", alkalis.unwrap_or(Json::Null)));
    Ok(Json::obj(answer))
}

/// `fconc kiln ash --input PATH`.
pub(super) fn ash(args: &[String]) -> Result<VerbOutput, CliError> {
    let input = s::load(args)?;
    let asked = &input.value;
    let fields = ["schema", "heat_basis", "heat_gj_per_t", "major_pct", "feed", "target_lsf", "fires"];
    s::object(asked, "kiln ash", &fields)?;
    if s::text(s::required(asked, "schema")?, "schema")? != SCHEMA {
        return Err(CliError::usage(format!("schema must be {SCHEMA}")));
    }
    let table = table();
    let (heat, major) = kiln(&table, asked)?;
    let target = asked.get("target_lsf").map(|_| number(asked, "target_lsf", 60, 120)).transpose()?;
    let (feed, salts) = analysis(asked, "feed")?;
    if feed[..4].contains(&0) {
        return Err(CliError::usage("the feed needs some cao, sio2, al2o3 and fe2o3"));
    }
    let (lime, bound) = (10_000 * feed[0], bases(&feed));
    if lime < 60 * bound || lime > 150 * bound {
        return Err(CliError::usage("the feed's lime saturation must be from 60 to 150"));
    }
    let fires = fires(&table, asked, MOST_FIRES)?;
    if let Some((id, _)) =
        fires.iter().find(|(_, fuels)| salts.is_some() && fuels.iter().any(|one| one.alkalis.is_none()))
    {
        return Err(CliError::usage(format!(
            "the feed has k2o and na2o, but the ash of a fuel of fire {id:?} has none: give them, or leave the feed's out"
        )));
    }
    let fires = fires
        .iter()
        .map(|(id, fuels)| fire((&feed, salts), heat, major, target, id, fuels))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(VerbOutput::KilnAsh(JsonDocument(Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::Str(input.digest.to_hex())),
        ("credit", field(&table, "credit").clone()),
        ("heat_gj_per_t", decimal(heat, UNIT, 2)),
        ("major_pct", decimal(major, UNIT, 1)),
        ("target_lsf", target.map_or(Json::Null, |target| decimal(target, UNIT, 1))),
        ("feed", Json::obj(moduli(&feed).into())),
        ("fires", Json::Arr(fires)),
        ("checks", field(&table, "checks").clone()),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
