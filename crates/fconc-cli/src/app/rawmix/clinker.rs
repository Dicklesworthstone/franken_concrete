//! The cheapest raw mix for a wanted clinker, with the ash of the fuels counted in (plan §44.46, BD-133).
//!
//! By the rule of `kiln ash`, a dry tonne of a lot with `five` percent of the five oxides becomes five/room tonnes of
//! clinker and brings its part of the ash along. So each lot has a fixed analysis as clinker, and every window is a
//! straight line in the tonnes drawn. `tools/twin/clinker_mix.py` works the same answers out with another solver, and
//! `tests/rawmix_clinker.rs` holds the two together.

use super::super::kiln_ash::{
    self as ash, Alkalis, Fuel, MOST_TOTAL, NANO, OXIDES, Oxides, UNIT, decimal, half_up, number,
};
use super::super::plants::field;
use super::super::{CliError, Json, JsonDocument, VerbOutput, scenario as s};
use super::{array, lot, text};
use fconc_core::solver::lp::rawmix::{Lot, MODULI};
use fconc_core::solver::lp::{Certificate, Program, Row, SolveOutcome};
use fconc_core::{refusal::RefusalCode, units::Rational as R, wide_lp};

const SCHEMA: &str = "fconc.rawmix.clinker.v1";
const LIMITS: [&str; 4] = ["clinker_mgo_pct", "clinker_na2oeq_pct", "feed_so3_pct", "feed_cl_pct"];
/// One step by which a limit is loosened, in ten-thousandths. A stock's is a hundredth of the clinker's tonnes.
const MODULI_STEP: [i128; 3] = [10_000, 1_000, 1_000];
const LIMITS_STEP: [i128; 4] = [1_000, 100, 100, 10];
const MOST_STEPS: i128 = 64;
/// Every ratio needs something to divide by, so a clinker has at least 0.1% iron oxide.
const LEAST_IRON: i128 = NANO / 10;
/// With less of the five oxides, rounding would show in a lot's analysis as clinker.
const LEAST_TOTAL: i128 = 10 * UNIT;
const MOST_LOTS: usize = 12;
const MOST_MEMBERS: usize = 6;
const MOST_FIRES: usize = 12;
const MOST_PIVOTS: u32 = 4096;
const PICO: i128 = 1_000_000_000_000;
const LIMITATION: &str = "The cheapest recipe for these assays, prices and stocks, proved by the multipliers of the linear program. One recipe has to do for every assay in `members`, and makes at least a tonne of clinker by each of them; stone unlike the samples can still miss the windows. The ash of the fuels joins the feed by the rule of `kiln ash`, which was held against thirteen burns at one kiln. All of the feed, of the ash and of their alkalis is taken to end up in the clinker. At that kiln 96 to 99% of the potassium did. A kiln that bleeds gas or throws dust away keeps less, and then `clinker_na2oeq_pct` is stricter than it needs to be. Sulfur and chloride are limited in the feed only: much of them circles in the kiln, and what the fuels bring is not counted. A cheapest recipe lies on its limits, so give windows narrower than the clinker needs, by as much as your analyses and feeders miss. Nothing here says that the feed can be ground or burned, or that the cement meets a specification.";

/// What one lot has in one member, in ten-thousandths of a percent of the dry lot.
struct Assay {
    oxides: Oxides,
    alkalis: Option<Alkalis>,
    /// Sulfur and chloride.
    volatile: [Option<i128>; 2],
}

struct Member<'a> {
    id: &'a str,
    /// In the order of the lots.
    assays: Vec<Assay>,
}

/// What the recipe has to keep to.
#[derive(Clone)]
struct Bounds {
    /// Tonnes of each lot for a tonne of clinker.
    stocks: Vec<R>,
    /// Lowest and highest lime saturation, silica ratio and alumina ratio, in ten-thousandths.
    windows: [[i128; 2]; 3],
    /// In the order of `LIMITS`, in ten-thousandths.
    limits: [Option<i128>; 4],
}

/// One of them, or what the program asks for itself: a tonne of clinker, and `LEAST_IRON` in it.
#[derive(Clone, Copy, PartialEq)]
enum Limit {
    Made,
    Iron,
    Stock(usize),
    Low(usize),
    High(usize),
    Most(usize),
}

struct Asked<'a> {
    heat: i128,
    major: i128,
    /// Tonnes of clinker, in ten-thousandths.
    made: i128,
    bounds: Bounds,
    lots: Vec<Lot>,
    members: Vec<Member<'a>>,
}

/// A choice of fuels, and what they leave in the clinker.
struct Fire<'a> {
    id: &'a str,
    fuels: &'a [Fuel<'a>],
    burnt: Oxides,
    salts: Alkalis,
    room: i128,
}

/// The cheapest draw of each lot for a tonne of clinker and what it costs, if there is one, and the limits in the proof.
struct Found {
    draw: Option<(Vec<R>, R)>,
    held: Vec<Limit>,
}

fn assay(row: &Json) -> Result<(&str, Assay), CliError> {
    s::object(row, "assay", &["lot", "cao", "sio2", "al2o3", "fe2o3", "mgo", "k2o", "na2o", "so3", "cl"])?;
    let mut oxides = [0; 5];
    for (slot, oxide) in oxides.iter_mut().zip(OXIDES) {
        *slot = number(row, oxide, 0, 100)?;
    }
    if oxides.iter().sum::<i128>() < LEAST_TOTAL {
        return Err(CliError::usage("each lot needs at least 10% of cao, sio2, al2o3, fe2o3 and mgo together"));
    }
    let alkalis = ash::alkalis(row, "an assay")?;
    let volatile = |name: &str| row.get(name).map(|_| number(row, name, 0, 100)).transpose();
    let volatile = [volatile("so3")?, volatile("cl")?];
    let all = oxides.iter().chain(alkalis.iter().flatten()).chain(volatile.iter().flatten());
    if all.sum::<i128>() > MOST_TOTAL {
        return Err(CliError::usage("an assay comes to more than 102%"));
    }
    Ok((text(row, "lot")?, Assay { oxides, alkalis, volatile }))
}

fn member<'a>(lots: &[Lot], row: &'a Json) -> Result<Member<'a>, CliError> {
    s::object(row, "member", &["id", "support", "assays"])?;
    let id = text(row, "id")?;
    if id.trim().is_empty() || text(row, "support")?.trim().is_empty() {
        return Err(CliError::usage("each member needs an id and the support of its samples"));
    }
    let mut given = array(row, "assays")?.iter().map(assay).collect::<Result<Vec<_>, _>>()?;
    if given.len() != lots.len() {
        return Err(CliError::usage(format!("member {id:?} needs exactly one assay of every lot")));
    }
    let mut assays = Vec::new();
    for lot in lots {
        let at = given.iter().position(|(name, _)| *name == lot.id);
        let at = at.ok_or_else(|| CliError::usage(format!("member {id:?} has no assay of lot {:?}", lot.id)))?;
        assays.push(given.swap_remove(at).1);
    }
    Ok(Member { id, assays })
}

/// The lots, checked as `rawmix solve` checks them.
fn lots(asked: &Json) -> Result<Vec<Lot>, CliError> {
    let lots = array(asked, "lots")?.iter().map(lot).collect::<Result<Vec<_>, _>>()?;
    if lots.is_empty() || lots.len() > MOST_LOTS {
        return Err(CliError::usage(format!("lots needs 1 to {MOST_LOTS} entries")));
    }
    let outside = |value: R, most: i128| value < R::ZERO || value > R::integer(most);
    for (at, lot) in lots.iter().enumerate() {
        if lot.id.trim().is_empty() || lots[..at].iter().any(|other| other.id == lot.id) {
            return Err(CliError::usage("every lot needs an id of its own"));
        }
        if outside(lot.tonnes, 1_000_000_000) || outside(lot.cost, 100_000) {
            return Err(CliError::usage("available_dry_t must be from 0 to 1000000000 and usd_per_dry_t to 100000"));
        }
        if lot.custody.trim().is_empty() {
            return Err(CliError::domain(RefusalCode::KilnFeedWithoutCustody, "missing stockpile custody reference"));
        }
        if lot.loi_ref.trim().is_empty() {
            return Err(CliError::domain(RefusalCode::OxideBasisUndeclared, "missing loss-on-ignition reference"));
        }
    }
    Ok(lots)
}

fn read<'a>(table: &Json, asked: &'a Json) -> Result<Asked<'a>, CliError> {
    let fields = [
        "schema",
        "basis",
        "lsf_convention",
        "heat_basis",
        "heat_gj_per_t",
        "major_pct",
        "nominal_usd_year",
        "clinker_t",
        "windows",
        "limits",
        "lots",
        "members",
        "fires",
    ];
    s::object(asked, "rawmix clinker", &fields)?;
    if text(asked, "schema")? != SCHEMA {
        return Err(CliError::usage(format!("schema must be {SCHEMA}")));
    }
    if text(asked, "basis")? != "OvenDryMassPercent" || text(asked, "lsf_convention")? != "Uncorrected_2.8S_1.18A_0.65F"
    {
        return Err(CliError::domain(
            RefusalCode::OxideBasisUndeclared,
            "expected oven-dry oxide mass percentages and the registered uncorrected 1.18 convention",
        ));
    }
    if !(1..=9999).contains(&s::integer(s::required(asked, "nominal_usd_year")?, "nominal_usd_year")?) {
        return Err(CliError::usage("nominal_usd_year must be a year from 1 to 9999"));
    }
    let (heat, major) = ash::kiln(table, asked)?;
    let given = s::required(asked, "windows")?;
    s::object(given, "windows", &MODULI)?;
    let mut windows = [[0; 2]; 3];
    for (window, name) in windows.iter_mut().zip(MODULI) {
        let row = s::required(given, name)?;
        s::object(row, name, &["low", "high"])?;
        *window = [number(row, "low", 0, 200)?, number(row, "high", 0, 200)?];
        if window[0] > window[1] {
            return Err(CliError::usage(format!("the window of {name} has its low above its high")));
        }
    }
    let mut limits = [None; 4];
    if let Some(given) = asked.get("limits") {
        s::object(given, "limits", &LIMITS)?;
        for (limit, name) in limits.iter_mut().zip(LIMITS) {
            *limit = given.get(name).map(|_| number(given, name, 0, 100)).transpose()?;
        }
    }
    let lots = lots(asked)?;
    let given = array(asked, "members")?;
    if given.is_empty() || given.len() > MOST_MEMBERS {
        return Err(CliError::domain(
            RefusalCode::FeasibilitySetUnstated,
            format!("give 1 to {MOST_MEMBERS} members, each a set of assays that the recipe has to do for"),
        ));
    }
    let members = given.iter().map(|row| member(&lots, row)).collect::<Result<Vec<_>, _>>()?;
    if (1..members.len()).any(|at| members[..at].iter().any(|other| other.id == members[at].id)) {
        return Err(CliError::usage("two members have the same id"));
    }
    let every = |known: fn(&Assay) -> bool| members.iter().flat_map(|member| &member.assays).all(known);
    let missing = |what: &str| CliError::usage(format!("{what} needs its analysis in every assay"));
    if limits[1].is_some() && !every(|assay| assay.alkalis.is_some()) {
        return Err(missing("clinker_na2oeq_pct"));
    }
    if limits[2].is_some() && !every(|assay| assay.volatile[0].is_some()) {
        return Err(missing("feed_so3_pct"));
    }
    if limits[3].is_some() && !every(|assay| assay.volatile[1].is_some()) {
        return Err(missing("feed_cl_pct"));
    }
    let made = number(asked, "clinker_t", 1, 1_000_000_000)?;
    let whole = R::new(made, UNIT)?;
    let stocks = lots.iter().map(|lot| lot.tonnes.checked_div(whole)).collect::<Result<Vec<_>, _>>()?;
    Ok(Asked { heat, major, made, bounds: Bounds { stocks, windows, limits }, lots, members })
}

impl Bounds {
    /// With one limit loosened by so many steps, but no low end below nothing.
    fn loosened(&self, limit: Limit, steps: i128) -> Result<Self, CliError> {
        let mut new = self.clone();
        match limit {
            Limit::Made | Limit::Iron => {}
            Limit::Stock(at) => new.stocks[at] = self.stocks[at].checked_add(R::new(steps, 100)?)?,
            Limit::Low(at) => new.windows[at][0] = (self.windows[at][0] - steps * MODULI_STEP[at]).max(0),
            Limit::High(at) => new.windows[at][1] += steps * MODULI_STEP[at],
            Limit::Most(at) => new.limits[at] = self.limits[at].map(|most| most + steps * LIMITS_STEP[at]),
        }
        Ok(new)
    }
}

impl Asked<'_> {
    fn name(&self, limit: Limit) -> String {
        match limit {
            Limit::Made => "clinker_t".to_owned(),
            Limit::Iron => "clinker.fe2o3.least_0.1_pct".to_owned(),
            Limit::Stock(at) => format!("lots.{}.available_dry_t", self.lots[at].id),
            Limit::Low(at) => format!("windows.{}.low", MODULI[at]),
            Limit::High(at) => format!("windows.{}.high", MODULI[at]),
            Limit::Most(at) => format!("limits.{}", LIMITS[at]),
        }
    }

    fn value(&self, bounds: &Bounds, limit: Limit) -> Json {
        let end = |at: usize, end: usize| decimal(bounds.windows[at][end], UNIT, if at == 0 { 1 } else { 2 });
        match limit {
            Limit::Made | Limit::Iron => Json::Null,
            Limit::Stock(at) => decimal(in_units(bounds.stocks[at], PICO) * self.made, PICO * UNIT, 1),
            Limit::Low(at) => end(at, 0),
            Limit::High(at) => end(at, 1),
            Limit::Most(at) => bounds.limits[at].map_or(Json::Null, |most| decimal(most, UNIT, 3)),
        }
    }

    /// The rows for a tonne of clinker, each with its limit. Analyses are rounded to one part in `places` of a percent,
    /// which keeps the exact numbers of the search short.
    fn rows(
        &self,
        members: &[Member<'_>],
        bounds: &Bounds,
        fire: &Fire<'_>,
        places: i128,
    ) -> Result<Vec<(Limit, Row)>, CliError> {
        let n = self.lots.len();
        let mut all = Vec::new();
        for (at, stock) in bounds.stocks.iter().enumerate() {
            let a = (0..n).map(|other| R::integer(i128::from(other == at))).collect();
            all.push((Limit::Stock(at), Row { a, limit: *stock }));
        }
        let mut add = |of: Limit, values: &[i128], unit: i128, limit: R| -> Result<(), CliError> {
            let a = values.iter().map(|value| R::new(*value, unit)).collect::<Result<Vec<_>, _>>()?;
            all.push((of, Row { a, limit }));
            Ok(())
        };
        for member in members {
            let assays = &member.assays;
            let five: Vec<i128> = assays.iter().map(|assay| assay.oxides.iter().sum()).collect();
            // A lot's own `share`, in 1/`scale` of a ten-thousandth, and its part of what the ash brings.
            let as_clinker = |share: &dyn Fn(&Assay) -> i128, brought: i128, scale: i128| -> Vec<i128> {
                let step = scale * (UNIT / places) * fire.room;
                let lots = assays.iter().zip(&five);
                lots.map(|(assay, five)| half_up(share(assay) * fire.room + brought * five, step)).collect()
            };
            let of = |at: usize, less: i128| as_clinker(&|assay| assay.oxides[at], fire.burnt[at] - less, 1);

            let made: Vec<i128> = five.iter().map(|five| -half_up(*five, UNIT / places)).collect();
            add(Limit::Made, &made, places, R::new(-half_up(fire.room, NANO / places), places)?)?;
            let iron: Vec<i128> = of(3, LEAST_IRON).iter().map(|value| -value).collect();
            add(Limit::Iron, &iron, places, R::ZERO)?;

            let (c, si, a, f) = (of(0, 0), of(1, 0), of(2, 0), of(3, 0));
            let bound: Vec<i128> = (0..n).map(|at| 280 * si[at] + 118 * a[at] + 65 * f[at]).collect();
            let lime: Vec<i128> = c.iter().map(|c| 10_000 * c).collect();
            let both: Vec<i128> = a.iter().zip(&f).map(|(a, f)| a + f).collect();
            let ratios = [(&lime, &bound, 100), (&si, &both, 1), (&a, &f, 1)];
            for (at, ([low, high], (above, below, scale))) in bounds.windows.iter().zip(ratios).enumerate() {
                let too_low: Vec<i128> = above.iter().zip(below).map(|(n, d)| low * d - UNIT * n).collect();
                let too_high: Vec<i128> = above.iter().zip(below).map(|(n, d)| UNIT * n - high * d).collect();
                add(Limit::Low(at), &too_low, UNIT * scale * places, R::ZERO)?;
                add(Limit::High(at), &too_high, UNIT * scale * places, R::ZERO)?;
            }

            if let Some(most) = bounds.limits[0] {
                add(Limit::Most(0), &of(4, most * 100_000), places, R::ZERO)?;
            }
            if let Some(most) = bounds.limits[1] {
                // Na2O + 0.658 K2O, a thousand times.
                let brought = 658 * fire.salts[0] + 1000 * fire.salts[1] - 1000 * most * 100_000;
                let own = |assay: &Assay| assay.alkalis.map_or(0, |[k2o, na2o]| 658 * k2o + 1000 * na2o);
                add(Limit::Most(1), &as_clinker(&own, brought, 1000), places, R::ZERO)?;
            }
            for at in [0, 1] {
                if let Some(most) = bounds.limits[2 + at] {
                    let over: Vec<i128> = assays.iter().map(|assay| assay.volatile[at].unwrap_or(0) - most).collect();
                    add(Limit::Most(2 + at), &over, UNIT, R::ZERO)?;
                }
            }
        }
        Ok(all)
    }

    fn cheapest(
        &self,
        members: &[Member<'_>],
        bounds: &Bounds,
        fire: &Fire<'_>,
        places: i128,
    ) -> Result<Found, CliError> {
        let (names, rows): (Vec<_>, Vec<_>) = self.rows(members, bounds, fire, places)?.into_iter().unzip();
        let program = Program { cost: self.lots.iter().map(|lot| lot.cost).collect(), rows };
        let (draw, weights) = match wide_lp::solve(&program, MOST_PIVOTS)? {
            SolveOutcome::Complete(Certificate::Optimal { point, weights, cost }) => (Some((point, cost)), weights),
            SolveOutcome::Complete(Certificate::Infeasible { weights }) => (None, weights),
            SolveOutcome::Complete(Certificate::Unbounded { .. }) => {
                return Err(CliError::domain(
                    RefusalCode::CertificateRejected,
                    "a clinker that costs less than nothing",
                ));
            }
            SolveOutcome::Budget(_) => {
                return Err(CliError::domain(
                    RefusalCode::SolveBudgetExhausted,
                    format!(
                        "no proof of a cheapest recipe for fire {:?} after {MOST_PIVOTS} steps; give fewer lots or members",
                        fire.id
                    ),
                ));
            }
        };
        let mut held = Vec::new();
        for (name, weight) in names.into_iter().zip(weights) {
            if weight != R::ZERO && name != Limit::Made && !held.contains(&name) {
                held.push(name);
            }
        }
        Ok(Found { draw, held })
    }

    /// The value of a limit at which it alone, by the fewest steps, lets a mix through; null if `MOST_STEPS` do not.
    fn enough(&self, fire: &Fire<'_>, places: i128, limit: Limit) -> Result<Json, CliError> {
        if limit == Limit::Iron {
            return Ok(Json::Null);
        }
        let works = |steps: i128| -> Result<bool, CliError> {
            Ok(self.cheapest(&self.members, &self.bounds.loosened(limit, steps)?, fire, places)?.draw.is_some())
        };
        let (mut short, mut long) = (0, 1);
        while !works(long)? {
            if long == MOST_STEPS {
                return Ok(Json::Null);
            }
            (short, long) = (long, 2 * long);
        }
        while long - short > 1 {
            let middle = (short + long) / 2;
            if works(middle)? {
                long = middle;
            } else {
                short = middle;
            }
        }
        Ok(self.value(&self.bounds.loosened(limit, long)?, limit))
    }

    /// What a recipe for this member alone would cost; null if there is none.
    fn alone(&self, member: &Member<'_>, fire: &Fire<'_>, places: i128) -> Result<Json, CliError> {
        let found = self.cheapest(std::slice::from_ref(member), &self.bounds, fire, places)?;
        Ok(found.draw.map_or(Json::Null, |(_, cost)| decimal(in_units(cost, PICO), PICO, 3)))
    }

    /// What the recipe makes in one member. `drawn` holds billionths of a tonne of each lot.
    fn seen(&self, member: &Member<'_>, drawn: &[i128], fire: &Fire<'_>, alone: Json) -> Result<Json, CliError> {
        let blend = |of: &dyn Fn(&Assay) -> Option<i128>| -> Option<i128> {
            drawn.iter().zip(&member.assays).map(|(draw, assay)| of(assay).map(|share| draw * share)).sum()
        };
        let mut feed = [0; 5];
        for (at, oxide) in feed.iter_mut().enumerate() {
            *oxide = blend(&|assay| Some(assay.oxides[at])).unwrap_or_default();
        }
        let salt = |at: usize| blend(&|assay| assay.alkalis.map(|both| both[at]));
        let salts = match (salt(0), salt(1)) {
            (Some(k2o), Some(na2o)) if fire.fuels.iter().all(|fuel| fuel.alkalis.is_some()) => Some([k2o, na2o]),
            _ => None,
        };
        let made = ash::fire((&feed, salts), self.heat, self.major, None, fire.id, fire.fuels)?;
        let total: i128 = drawn.iter().sum();
        let volatile =
            |at: usize| blend(&|assay| assay.volatile[at]).map_or(Json::Null, |share| decimal(share, total * UNIT, 3));
        let mut own: Vec<(&str, Json)> = if feed[3] == 0 {
            MODULI.iter().map(|name| (*name, Json::Null)).collect()
        } else {
            ash::moduli(&feed).into()
        };
        own.extend([("so3_pct", volatile(0)), ("cl_pct", volatile(1))]);
        let mut said = vec![("id", Json::str(member.id)), ("alone_usd_per_t", alone), ("feed", Json::obj(own))];
        for name in ["clinker", "lsf", "sm", "am", "phases", "alkalis"] {
            said.push((name, field(&made, name).clone()));
        }
        Ok(Json::obj(said))
    }

    fn mix(&self, fire: &Fire<'_>, places: i128) -> Result<Json, CliError> {
        let Found { draw, held } = self.cheapest(&self.members, &self.bounds, fire, places)?;
        let Some((point, cost)) = draw else {
            let mut conflict = Vec::new();
            for limit in held {
                conflict.push(Json::obj(vec![
                    ("limit", Json::Str(self.name(limit))),
                    ("enough_alone", self.enough(fire, places, limit)?),
                ]));
            }
            let mut members = Vec::new();
            for member in &self.members {
                let alone = self.alone(member, fire, places)?;
                members.push(Json::obj(vec![("id", Json::str(member.id)), ("alone_usd_per_t", alone)]));
            }
            return Ok(Json::obj(vec![
                ("id", Json::str(fire.id)),
                ("feasible", Json::Bool(false)),
                ("conflict", Json::Arr(conflict)),
                ("members", Json::Arr(members)),
            ]));
        };
        let drawn: Vec<i128> = point.iter().map(|draw| in_units(*draw, NANO)).collect();
        let mut members = Vec::new();
        for member in &self.members {
            members.push(self.seen(member, &drawn, fire, self.alone(member, fire, places)?)?);
        }
        let fine: Vec<i128> = point.iter().map(|draw| in_units(*draw, PICO)).collect();
        let total: i128 = fine.iter().sum();
        let recipe = self.lots.iter().zip(&fine).map(|(lot, draw)| {
            Json::obj(vec![
                ("lot", Json::str(&lot.id)),
                ("dry_kg_per_t", decimal(1000 * draw, PICO, 1)),
                ("feed_share_pct", decimal(100 * draw, total, 2)),
                ("dry_t", decimal(draw * self.made, PICO * UNIT, 1)),
            ])
        });
        let cost = in_units(cost, PICO);
        let mut worth = Vec::new();
        for limit in held.into_iter().filter(|limit| *limit != Limit::Iron) {
            let bounds = self.bounds.loosened(limit, 1)?;
            let less =
                self.cheapest(&self.members, &bounds, fire, places)?.draw.map(|(_, less)| cost - in_units(less, PICO));
            worth.push(Json::obj(vec![
                ("limit", Json::Str(self.name(limit))),
                ("loosened_to", self.value(&bounds, limit)),
                ("saves_usd_per_t", less.map_or(Json::Null, |less| decimal(less, PICO, 3))),
            ]));
        }
        let alone = ash::fire((&[1; 5], None), self.heat, self.major, None, fire.id, fire.fuels)?;
        Ok(Json::obj(vec![
            ("id", Json::str(fire.id)),
            ("feasible", Json::Bool(true)),
            ("ash_kg_per_t", field(&alone, "ash_kg_per_t").clone()),
            ("usd_per_t", decimal(cost, PICO, 3)),
            ("usd", decimal(cost * self.made, PICO * UNIT, 0)),
            ("feed_kg_per_t", decimal(1000 * total, PICO, 1)),
            ("recipe", Json::Arr(recipe.collect())),
            ("members", Json::Arr(members)),
            ("worth", Json::Arr(worth)),
            ("assays_rounded_to_pct", Json::str(if places == 1000 { "0.001" } else { "0.01" })),
        ]))
    }

    fn answer(&self, id: &str, fuels: &[Fuel<'_>]) -> Result<Json, CliError> {
        if self.bounds.limits[1].is_some() && fuels.iter().any(|fuel| fuel.alkalis.is_none()) {
            return Err(CliError::usage(format!(
                "clinker_na2oeq_pct needs k2o and na2o of the ash of every fuel of fire {id:?}"
            )));
        }
        let (burnt, salts) = ash::left_behind(self.heat, fuels);
        let fire = Fire { id, fuels, burnt, salts, room: ash::room(self.major, &burnt, id)? };
        match self.mix(&fire, 1000) {
            // An exact answer of more than 38 digits; coarser analyses make it shorter.
            Err(error) if error.code == Some(RefusalCode::QuantityOverflow) => self.mix(&fire, 100),
            answer => answer,
        }
    }
}

/// A number, not below nothing, in units of 1/`unit`. A long fraction is first cut to what the sums have room for.
fn in_units(value: R, unit: i128) -> i128 {
    let (mut n, mut d) = (value.num(), value.den());
    while n.abs() > i128::MAX / (4 * unit) || d > i128::MAX / 4 {
        n /= 2;
        d /= 2;
    }
    half_up(n * unit, d)
}

/// One fire's conflict in words.
fn why(fire: &Json) -> String {
    let words = |value: &Json| match value {
        Json::Str(text) => text.clone(),
        other => other.encode(),
    };
    let Json::Arr(conflict) = field(fire, "conflict") else { return String::new() };
    let limits: Vec<_> = conflict
        .iter()
        .map(|one| match field(one, "enough_alone") {
            Json::Null => format!("{} cannot mend it alone", words(field(one, "limit"))),
            value => format!("{} alone would do at {}", words(field(one, "limit")), words(value)),
        })
        .collect();
    format!("{}: {}", words(field(fire, "id")), limits.join(", "))
}

/// `fconc rawmix clinker --input PATH`.
pub(in crate::app) fn clinker(args: &[String]) -> Result<VerbOutput, CliError> {
    let input = s::load(args)?;
    let table = ash::table();
    let asked = read(&table, &input.value)?;
    let fires = ash::fires(&table, &input.value, MOST_FIRES)?;
    let found = fires.iter().map(|(id, fuels)| asked.answer(id, fuels)).collect::<Result<Vec<_>, _>>()?;
    if found.iter().all(|one| one.get("feasible") == Some(&Json::Bool(false))) {
        let why: Vec<_> = found.iter().map(why).collect();
        return Err(CliError::domain(
            RefusalCode::InfeasibleCertified,
            format!("No recipe from these lots makes the wanted clinker. {}.", why.join("; ")),
        ));
    }
    Ok(VerbOutput::RawmixClinker(JsonDocument(Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::Str(input.digest.to_hex())),
        ("credit", field(&table, "credit").clone()),
        ("certificate_scope", Json::str("TestedMembers")),
        ("nominal_usd_year", field(&input.value, "nominal_usd_year").clone()),
        ("clinker_t", decimal(asked.made, UNIT, 1)),
        ("heat_gj_per_t", decimal(asked.heat, UNIT, 2)),
        ("major_pct", decimal(asked.major, UNIT, 1)),
        ("fires", Json::Arr(found)),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_fractions_are_cut_and_not_lost() {
        assert_eq!(in_units(R::new(3, 2).unwrap(), 10), 15);
        assert_eq!(in_units(R::new(1, i128::MAX).unwrap(), PICO), 0);
        let long = R::new(i128::MAX - 1, i128::MAX / 3).unwrap();
        assert_eq!(in_units(long, NANO), 3 * NANO);
        assert_eq!(in_units(R::new(i128::MAX / 7, i128::MAX - 6).unwrap(), 7_000), 1_000);
    }
}
