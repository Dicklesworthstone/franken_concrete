//! A year's CO2 of a cement plant's kilns as EPA's rule works it out (40 CFR 98 subparts H and C; plan §24, BD-035).
//!
//! | Equation | What it says |
//! |---|---|
//! | H-3, H-4 | factor = (CaO − uncalcined CaO) × 0.785 + (MgO − uncalcined MgO) × 1.092 |
//! | H-2 | CO2 of the clinker = the sum over months of tons × factor × 2000/2205, and the same for dust by quarters |
//! | H-5 | CO2 of the raw materials = the sum of dry tons × organic carbon × 44/12 × 2000/2205 |
//! | C-1, C-2 | CO2 of a fuel = amount × heat × kg of CO2 a million Btu / 1000 |
//! | C-3 | CO2 of a solid fuel = short tons × carbon × 44/12 × 0.91 |
//! | C-8, C-9 | methane and nitrous oxide = amount × heat × kg a million Btu / 1000 |
//!
//! Every number is an exact fraction, and whoever prints one rounds it. Parts of a whole are fractions of one, not
//! percentages. All of it is mass of CO2, methane or nitrous oxide, never an equivalent of CO2.
//! `reference/kiln_carbon.py` was written from the rule's words and must find the same.

use fconc_core::gaterec::json::Json;
use fconc_core::units::{Rational, Result};

const ZERO: Rational = Rational::ZERO;

/// The numbers of the rule.
#[derive(Clone, Copy, Debug)]
pub struct Rule {
    /// CO2 for each part of lime that was a carbonate.
    pub lime: Rational,
    /// CO2 for each part of magnesia that was a carbonate.
    pub magnesia: Rational,
    /// Metric tons in a short ton, as equations H-2 and H-5 have it.
    pub metric: Rational,
    /// CO2 for each part of carbon.
    pub gas: Rational,
    /// Organic carbon in a raw material that nobody analysed.
    pub organic: Rational,
    /// Metric tons in a short ton, as equation C-3 has it.
    pub solid: Rational,
    /// Millions of Btu an hour above which a kiln's fuels need their own carbon or heat.
    pub large: Rational,
    /// The part of the heat below which a fuel does not.
    pub small: Rational,
    /// The part of the heat up to which waste-derived fuels do not, if tires are burned.
    pub tires: Rational,
}

/// A month's clinker or a quarter's dust.
#[derive(Clone, Copy, Debug)]
pub struct Lot {
    /// Short tons.
    pub tons: Rational,
    /// CaO, uncalcined CaO, MgO and uncalcined MgO. What nobody measured counts as nothing.
    pub oxides: [Option<Rational>; 4],
}

/// So many short tons and the CO2 that they stand for in tonnes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Given {
    /// Short tons.
    pub tons: Rational,
    /// Tonnes of CO2.
    pub co2: Rational,
}

impl Rule {
    /// Reads the field `rule` of `archive/twin/carbon.json`, or None if a number is missing there or is none.
    #[must_use]
    pub fn read(of: &Json) -> Option<Self> {
        let number = |key: &str| {
            let Some(Json::Str(words)) = of.get(key) else { return None };
            let (above, below) = words.split_once('/').unwrap_or((words, "1"));
            Rational::parse_decimal(above).ok()?.checked_div(Rational::parse_decimal(below).ok()?).ok()
        };
        let part = |key: &str| number(key)?.checked_div(Rational::integer(100)).ok();
        Some(Self {
            lime: number("lime_ratio")?,
            magnesia: number("magnesia_ratio")?,
            metric: number("short_to_metric")?,
            gas: number("carbon_to_co2")?,
            organic: part("organic_carbon_pct")?,
            solid: number("solid_fuel_to_metric")?,
            large: number("large_mmbtu_per_hour")?,
            small: part("small_fuel_pct")?,
            tires: part("tires_pct")?,
        })
    }

    /// Equations H-3 and H-4: tonnes of CO2 a tonne.
    ///
    /// # Errors
    /// 172 if the exact result does not fit.
    pub fn factor(&self, of: &Lot) -> Result<Rational> {
        let [cao, left_cao, mgo, left_mgo] = of.oxides.map(|part| part.unwrap_or(ZERO));
        let lime = cao.checked_sub(left_cao)?.checked_mul(self.lime)?;
        lime.checked_add(mgo.checked_sub(left_mgo)?.checked_mul(self.magnesia)?)
    }

    /// Equation H-2's sums over the months of clinker or the quarters of dust.
    ///
    /// # Errors
    /// 172 if the exact result does not fit.
    pub fn stone(&self, lots: &[Lot]) -> Result<Given> {
        let mut found = Given { tons: ZERO, co2: ZERO };
        for lot in lots {
            found.tons = found.tons.checked_add(lot.tons)?;
            found.co2 = found.co2.checked_add(lot.tons.checked_mul(self.factor(lot)?)?)?;
        }
        found.co2 = found.co2.checked_mul(self.metric)?;
        Ok(found)
    }

    /// Equation H-5: the CO2 of raw materials, each with its dry short tons and its organic carbon.
    ///
    /// # Errors
    /// 172 if the exact result does not fit.
    pub fn organic(&self, materials: &[(Rational, Option<Rational>)]) -> Result<Rational> {
        let mut carbon = ZERO;
        for (tons, part) in materials {
            carbon = carbon.checked_add(tons.checked_mul(part.unwrap_or(self.organic))?)?;
        }
        carbon.checked_mul(self.gas)?.checked_mul(self.metric)
    }
}

/// What the rule makes of a fuel when it says how its CO2 is to be known.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    /// Coal, coke and every other fuel that a large kiln has to analyse for carbon.
    Fossil,
    /// Natural gas and distillate oils, for which measured heat is enough.
    Clean,
    /// Biomass and municipal waste, which may always use the rule's numbers.
    Free,
    /// Tires, which may use them while waste-derived fuels give little of the heat.
    Tires,
}

/// A row of the rule's tables C-1 and C-2.
#[derive(Clone, Copy, Debug)]
pub struct Fuel {
    /// How the rule treats it.
    pub kind: Kind,
    /// Whether it is one of the solid fuels derived from waste.
    pub waste: bool,
    /// Millions of Btu a unit.
    pub heat: Rational,
    /// Kilograms of CO2, methane and nitrous oxide a million Btu.
    pub gases: [Rational; 3],
    /// The part of its CO2 that is biogenic.
    pub biogenic: Rational,
}

/// How a fuel's CO2 was found.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Way {
    /// From its measured carbon, equation C-3.
    Carbon,
    /// From the heat that a bill names.
    Bill,
    /// From its measured heat.
    Heat,
    /// From the rule's heat.
    Default,
}

/// What a kiln burned of one fuel in the year.
#[derive(Clone, Copy, Debug)]
pub struct Burn {
    /// Its row in the rule's tables.
    pub of: Fuel,
    /// Units, or millions of Btu if `billed`.
    pub amount: Rational,
    /// Whether the amount is heat.
    pub billed: bool,
    /// Millions of Btu a unit, if it was measured.
    pub heat: Option<Rational>,
    /// Carbon, if it was measured. Only for solid fuels in short tons.
    pub carbon: Option<Rational>,
    /// The biogenic part of its CO2, if it was measured.
    pub biogenic: Option<Rational>,
}

/// What the rule still wants of a fuel.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Wanted {
    /// Nothing more.
    Nothing,
    /// Its measured carbon.
    Carbon,
    /// Its measured heat.
    Heat,
}

/// What came of one fuel.
#[derive(Clone, Copy, Debug)]
pub struct Burned {
    /// How the CO2 was found.
    pub way: Way,
    /// Millions of Btu.
    pub heat: Rational,
    /// The part of the kiln's heat.
    pub part: Rational,
    /// Tonnes of CO2, methane and nitrous oxide.
    pub gases: [Rational; 3],
    /// Tonnes of CO2 that are biogenic.
    pub biogenic: Rational,
    /// What the rule still wants. None if nobody told the size of the kiln.
    pub wanted: Option<Wanted>,
}

/// Sums over the fuels of a kiln, or over kilns.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Fire {
    /// Millions of Btu.
    pub heat: Rational,
    /// Tonnes of CO2, methane and nitrous oxide.
    pub gases: [Rational; 3],
    /// Tonnes of CO2 that are biogenic.
    pub biogenic: Rational,
}

impl Fire {
    /// Nothing burned.
    pub const NONE: Self = Self { heat: ZERO, gases: [ZERO; 3], biogenic: ZERO };

    /// Both together.
    ///
    /// # Errors
    /// 172 if the exact result does not fit.
    pub fn and(self, heat: Rational, gases: [Rational; 3], biogenic: Rational) -> Result<Self> {
        let [co2, methane, nitrous] = self.gases;
        Ok(Self {
            heat: self.heat.checked_add(heat)?,
            gases: [co2.checked_add(gases[0])?, methane.checked_add(gases[1])?, nitrous.checked_add(gases[2])?],
            biogenic: self.biogenic.checked_add(biogenic)?,
        })
    }
}

/// A kiln with what is known of its year.
#[derive(Clone, Debug)]
pub struct Kiln {
    /// Clinker by months.
    pub clinker: Vec<Lot>,
    /// Dust that did not go back into the kiln, by quarters.
    pub dust: Vec<Lot>,
    /// Dry short tons and organic carbon of the raw materials.
    pub raw: Vec<(Rational, Option<Rational>)>,
    /// Its fuels, if they are told.
    pub fuels: Option<Vec<Burn>>,
    /// Millions of Btu an hour that it is rated for, if told.
    pub size: Option<Rational>,
    /// Tonnes of CO2 that its stack was measured to give off, if it was.
    pub measured: Option<Rational>,
}

/// What came of a kiln's year. Tonnes, where nothing else is said.
#[derive(Clone, Debug)]
pub struct Worked {
    /// Clinker, and the CO2 of its stone.
    pub clinker: Given,
    /// Dust that did not go back, and the CO2 of its stone.
    pub dust: Given,
    /// CO2 of the organic carbon in the raw materials.
    pub organic: Rational,
    /// Equation H-1: all CO2 of the raw materials.
    pub stone: Rational,
    /// Each fuel, if they are told.
    pub fuels: Option<Vec<Burned>>,
    /// Their sum, if they are told.
    pub fire: Option<Fire>,
    /// CO2 of the raw materials and the fuels, biogenic CO2 too.
    pub whole: Option<Rational>,
    /// What counts: the measured CO2, or else the worked-out CO2, without the biogenic part.
    pub counts: Option<Rational>,
}

/// The CO2 of a fuel and the other two gases, and how it was found.
fn burned(rule: &Rule, burn: &Burn) -> Result<Burned> {
    let (heat, way) = match (burn.billed, burn.heat) {
        (true, _) => (burn.amount, Way::Bill),
        (false, Some(own)) => (burn.amount.checked_mul(own)?, Way::Heat),
        (false, None) => (burn.amount.checked_mul(burn.of.heat)?, Way::Default),
    };
    let tonnes = |kilograms: Rational| by_factor(heat, kilograms);
    let [co2, methane, nitrous] = burn.of.gases;
    let (co2, way) = match burn.carbon {
        Some(carbon) => {
            let gas = burn.amount.checked_mul(carbon)?.checked_mul(rule.gas)?;
            (gas.checked_mul(rule.solid)?, Way::Carbon)
        }
        None => (tonnes(co2)?, way),
    };
    Ok(Burned {
        way,
        heat,
        part: ZERO,
        gases: [co2, tonnes(methane)?, tonnes(nitrous)?],
        biogenic: co2.checked_mul(burn.biogenic.unwrap_or(burn.of.biogenic))?,
        wanted: Some(Wanted::Nothing),
    })
}

/// 98.33(b): whether a fuel of a kiln whose stack nobody measures needs more than what is known of it.
fn wanted(rule: &Rule, size: Option<Rational>, of: Kind, row: &Burned, wastes: Rational) -> Option<Wanted> {
    if row.way == Way::Carbon {
        return Some(Wanted::Nothing);
    }
    let small = size? <= rule.large || row.part < rule.small;
    Some(match of {
        _ if small => Wanted::Nothing,
        Kind::Free => Wanted::Nothing,
        Kind::Tires if wastes <= rule.tires => Wanted::Nothing,
        Kind::Clean if row.way == Way::Default => Wanted::Heat,
        Kind::Clean => Wanted::Nothing,
        Kind::Tires | Kind::Fossil => Wanted::Carbon,
    })
}

/// Works out one kiln.
///
/// # Errors
/// 172 if an exact result does not fit.
pub fn work_out(rule: &Rule, kiln: &Kiln) -> Result<Worked> {
    let (clinker, dust) = (rule.stone(&kiln.clinker)?, rule.stone(&kiln.dust)?);
    let organic = rule.organic(&kiln.raw)?;
    let stone = clinker.co2.checked_add(dust.co2)?.checked_add(organic)?;
    let (mut fuels, mut fire) = (None, None);
    if let Some(burns) = &kiln.fuels {
        let mut rows = burns.iter().map(|burn| burned(rule, burn)).collect::<Result<Vec<_>>>()?;
        let (mut sum, mut wastes) = (Fire::NONE, ZERO);
        for (burn, row) in burns.iter().zip(&rows) {
            sum = sum.and(row.heat, row.gases, row.biogenic)?;
            if burn.of.waste {
                wastes = wastes.checked_add(row.heat)?;
            }
        }
        if sum.heat > ZERO {
            wastes = wastes.checked_div(sum.heat)?;
        }
        for (burn, row) in burns.iter().zip(&mut rows) {
            if sum.heat > ZERO {
                row.part = row.heat.checked_div(sum.heat)?;
            }
            if kiln.measured.is_none() {
                row.wanted = wanted(rule, kiln.size, burn.of.kind, row, wastes);
            }
        }
        (fuels, fire) = (Some(rows), Some(sum));
    }
    let whole = fire.map(|fire| stone.checked_add(fire.gases[0])).transpose()?;
    let counts = kiln.measured.or(whole);
    let counts = counts.map(|all| all.checked_sub(fire.map_or(ZERO, |fire| fire.biogenic))).transpose()?;
    Ok(Worked { clinker, dust, organic, stone, fuels, fire, whole, counts })
}

/// Tonnes of a gas from so many units of a thing, each of which gives off so many kilograms.
///
/// # Errors
/// 172 if the exact result does not fit.
pub fn by_factor(units: Rational, kilograms: Rational) -> Result<Rational> {
    units.checked_mul(kilograms)?.checked_div(Rational::integer(1_000))
}
