//! Where a scenario's carbon ends up, and which CO₂ moved (plan §14.4, §24.3 and §24.4; ADR-CO2-01).
//!
//! Carbon atoms are conserved, so every kilogram is in one [`CarbonState`] at the end. CO₂ is not: reactions make it, so
//! each movement is a record of its own that names the CO₂'s origin. A captured kilogram that is then stored has a
//! record for each move, so these records are never added up over directions.
//!
//! A gas stock is taken as well mixed. What leaves it carries the origins in the proportions of the stock at that
//! moment. Inside one event the reactions come first, then the transfers and the outflows, each in the order listed.

use super::{Chemistry, ConservedLedger, Direction, Stock, StockKey, Transition, evidence, name, violation};
use fconc_core::blake3::ContentHash;
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_core::units::balance::Element;
use fconc_core::units::measure::{
    Co2Basis, Co2Boundary, Co2Denominator, Co2Method, Co2Origin, OriginShare, ProcessCarbon,
};
use fconc_core::units::{Rational, Result, UnitError, parse_exact_integer};
use std::collections::BTreeMap;

// The plan's one atomic-weight table (§32.5, IR-22), in 10⁻⁴ g/mol.
const CARBON: i128 = 120_107;
const OXYGEN: i128 = 159_994;

fn basis(detail: impl Into<String>) -> UnitError {
    UnitError::new(RefusalCode::BasisMismatch, detail)
}

/// Kilograms of `moles` of something that weighs `weight` 10⁻⁴ g/mol.
fn kilograms(moles: Rational, weight: i128) -> Result<Rational> {
    moles.checked_mul(Rational::new(weight, 10_000_000)?)
}

/// Where conserved carbon is (P2 §12.4; the one definition, IR-28 G04).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CarbonState {
    /// In raw meal or fuel.
    Feed,
    /// In clinker, as carbonate that did not decompose.
    Clinker,
    /// In the kiln's gas, or in the air.
    Gas,
    /// Held by the capture plant.
    Captured,
    /// In permanent storage.
    Stored,
    /// In something that leaves as a product or a by-product.
    Product {
        /// Which one, such as `ckd` for cement kiln dust.
        stream: String,
    },
}

impl CarbonState {
    /// Its name, as in `gas` or `product:ckd`.
    #[must_use]
    pub fn name(&self) -> String {
        match self {
            Self::Feed => "feed".to_owned(),
            Self::Clinker => "clinker".to_owned(),
            Self::Gas => "gas".to_owned(),
            Self::Captured => "captured".to_owned(),
            Self::Stored => "stored".to_owned(),
            Self::Product { stream } => format!("product:{stream}"),
        }
    }

    /// Reads a name.
    ///
    /// # Errors
    /// 226 for any other name, and for a product without a stream.
    pub fn decode(text: &str) -> Result<Self> {
        Ok(match text {
            "feed" => Self::Feed,
            "clinker" => Self::Clinker,
            "gas" => Self::Gas,
            "captured" => Self::Captured,
            "stored" => Self::Stored,
            other => {
                let stream = other
                    .strip_prefix("product:")
                    .ok_or_else(|| violation(format!("{other:?} is not a state of carbon")))?;
                name(stream, "product stream")?;
                Self::Product { stream: stream.to_owned() }
            }
        })
    }
}

/// Carbon in one state, as kilograms of the element (P3C §24.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElementalCarbon {
    /// Kilograms of carbon.
    pub mass: Rational,
    /// Where it is.
    pub state: CarbonState,
    /// The digest of the ledger that says so.
    pub ledger: ContentHash,
}

/// A gas that the plan's atomic-weight table can weigh. It has no weight for hydrogen or nitrogen, so no CH₄ or N₂O.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gas {
    /// CO₂.
    Co2,
    /// CO.
    Co,
}

impl Gas {
    /// The gas with this formula, if it is one of them.
    fn of(atoms: &BTreeMap<Element, u32>) -> Option<Self> {
        let count = |element| atoms.get(&element).copied().unwrap_or(0);
        match (atoms.len(), count(Element::C), count(Element::O)) {
            (2, 1, 2) => Some(Self::Co2),
            (2, 1, 1) => Some(Self::Co),
            _ => None,
        }
    }

    fn weight(self) -> i128 {
        match self {
            Self::Co2 => CARBON + 2 * OXYGEN,
            Self::Co => CARBON + OXYGEN,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Co2 => "co2",
            Self::Co => "co",
        }
    }
}

/// Which way a gas moved (P3C §24.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlowDir {
    /// Out of the kiln's gas into the air.
    Emitted,
    /// Out of the kiln's gas into the capture plant.
    Captured,
    /// Into permanent storage.
    Stored,
    /// Into a product.
    Utilized,
    /// Out of capture or storage without reaching either storage or a product.
    Leaked,
}

impl FlowDir {
    const ALL: [(Self, &'static str); 5] = [
        (Self::Emitted, "emitted"),
        (Self::Captured, "captured"),
        (Self::Stored, "stored"),
        (Self::Utilized, "utilized"),
        (Self::Leaked, "leaked"),
    ];

    fn name(self) -> &'static str {
        Self::ALL.iter().find(|(dir, _)| *dir == self).map_or("", |(_, name)| name)
    }

    /// The direction of a transfer between two states, if it is one that is reported.
    fn between(from: &CarbonState, to: &CarbonState) -> Option<Self> {
        match (from, to) {
            _ if from == to => None,
            (_, CarbonState::Captured) => Some(Self::Captured),
            (_, CarbonState::Stored) => Some(Self::Stored),
            (_, CarbonState::Product { .. }) => Some(Self::Utilized),
            _ => Some(Self::Leaked),
        }
    }
}

/// One movement of a gas from one origin (P3C §24.4). It comes from a simulated ledger and from nothing else, so its
/// method is always that ledger.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpeciesMass {
    /// The gas.
    pub gas: Gas,
    /// Where its carbon came from. Never a mix.
    pub origin: Co2Origin,
    /// Which way it moved.
    pub dir: FlowDir,
    /// Kilograms of the gas.
    pub mass: Rational,
    /// What the mass is per, and which boundary it crossed. Its origin is `origin`.
    pub basis: Co2Basis,
    /// The digest of the ledger that the mass was read from.
    pub method: ContentHash,
    /// The scenario's own name for its period.
    pub period: String,
    /// The event that moved it.
    pub evidence: ContentHash,
}

/// What a scenario must say so that its carbon can be reported.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Accounts {
    /// The scenario's own name for its period.
    pub period: String,
    /// What its masses are per.
    pub denominator: Co2Denominator,
    /// For each reaction that makes a gas with carbon, where that carbon came from.
    pub origins: BTreeMap<String, Co2Origin>,
    /// The state of the carbon in each stock that holds any.
    pub states: BTreeMap<StockKey, CarbonState>,
}

/// A scenario's carbon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarbonReport {
    /// Every reported movement of a gas, in the order of the events.
    pub flows: Vec<SpeciesMass>,
    /// The carbon in each state at the end. What went into the air counts as gas.
    pub states: Vec<ElementalCarbon>,
    /// All carbon that the scenario began with or took in: the sum of `states`.
    pub total: Rational,
}

/// Moles of a gas stock by origin.
type Pool = Vec<(Co2Origin, Rational)>;

fn put(pool: &mut Pool, origin: &Co2Origin, moles: Rational) -> Result<()> {
    match pool.iter_mut().find(|(known, _)| known == origin) {
        Some((_, held)) => *held = held.checked_add(moles)?,
        None => pool.push((origin.clone(), moles)),
    }
    Ok(())
}

/// Takes `moles` out of a stock, in the proportions of its origins.
fn draw(pools: &mut BTreeMap<StockKey, Pool>, key: &StockKey, moles: Rational) -> Result<Pool> {
    let pool = pools.entry(key.clone()).or_default();
    let mut held = Rational::ZERO;
    for (_, part) in pool.iter() {
        held = held.checked_add(*part)?;
    }
    if moles > held {
        return Err(violation(format!(
            "{} leaves {} before it is there; list the movements of an event in the order they happen",
            key.species, key.compartment
        )));
    }
    let share = moles.checked_div(held)?;
    let mut taken = Pool::new();
    for (origin, part) in pool.iter_mut() {
        let out = part.checked_mul(share)?;
        *part = part.checked_sub(out)?;
        taken.push((origin.clone(), out));
    }
    pool.retain(|(_, part)| *part != Rational::ZERO);
    Ok(taken)
}

struct Books<'a> {
    chemistry: &'a Chemistry,
    accounts: &'a Accounts,
    ledger: ContentHash,
    pools: BTreeMap<StockKey, Pool>,
    states: BTreeMap<CarbonState, Rational>,
    flows: Vec<SpeciesMass>,
    total: Rational,
}

impl Books<'_> {
    /// Moles of carbon in `moles` of a species.
    fn carbon(&self, species: &str, moles: Rational) -> Result<Rational> {
        let atoms = self.chemistry.species(species)?.atoms.get(&Element::C).copied().unwrap_or(0);
        moles.checked_mul(Rational::integer(i128::from(atoms)))
    }

    /// The gas in a stock whose carbon is not solid; `None` for a stock without carbon or with solid carbon.
    fn gas(&self, key: &StockKey) -> Result<Option<Gas>> {
        let atoms = &self.chemistry.species(&key.species)?.atoms;
        if !atoms.contains_key(&Element::C) {
            return Ok(None);
        }
        let gas = Gas::of(atoms);
        match (self.state(key)?, gas) {
            (CarbonState::Feed | CarbonState::Clinker, None) | (CarbonState::Product { .. }, _) => Ok(gas),
            (CarbonState::Gas | CarbonState::Captured | CarbonState::Stored, Some(_)) => Ok(gas),
            (state, _) => Err(violation(format!(
                "{} in {} cannot be in the state {}",
                key.species,
                key.compartment,
                state.name()
            ))),
        }
    }

    fn state(&self, key: &StockKey) -> Result<&CarbonState> {
        self.accounts.states.get(key).ok_or_else(|| {
            violation(format!(
                "the carbon of {} in {} has no state, so it would go missing",
                key.species, key.compartment
            ))
        })
    }

    fn hold(&mut self, state: CarbonState, carbon: Rational) -> Result<()> {
        if carbon != Rational::ZERO {
            let held = self.states.entry(state).or_insert(Rational::ZERO);
            *held = held.checked_add(carbon)?;
        }
        Ok(())
    }

    fn record(&mut self, gas: Gas, dir: FlowDir, parts: &Pool, evidence: ContentHash) -> Result<()> {
        for (origin, moles) in parts {
            self.flows.push(SpeciesMass {
                gas,
                origin: origin.clone(),
                dir,
                mass: kilograms(*moles, gas.weight())?,
                basis: Co2Basis {
                    origin: origin.clone(),
                    boundary: Co2Boundary::PhysicalStack,
                    denominator: self.accounts.denominator,
                    method: Co2Method::Inventory,
                },
                method: self.ledger,
                period: self.accounts.period.clone(),
                evidence,
            });
        }
        Ok(())
    }

    fn react(&mut self, transition: &Transition) -> Result<()> {
        // What the reactions of an event make is there before any of them uses it up.
        for making in [true, false] {
            for extent in &transition.reactions {
                for (species, coefficient) in &self.chemistry.reaction(&extent.reaction)?.stoichiometry {
                    let key = StockKey { compartment: extent.compartment.clone(), species: species.clone() };
                    if (*coefficient > 0) != making || self.gas(&key)?.is_none() {
                        continue;
                    }
                    let moles = extent.moles.checked_mul(Rational::integer(i128::from(coefficient.unsigned_abs())))?;
                    if !making {
                        draw(&mut self.pools, &key, moles)?;
                        continue;
                    }
                    let origin = self.accounts.origins.get(&extent.reaction).ok_or_else(|| {
                        basis(format!("the origin of the {species} that {} makes is not named", extent.reaction))
                    })?;
                    let pool = self.pools.entry(key).or_default();
                    if let Co2Origin::Mixed { shares } = origin {
                        for OriginShare { origin, share } in shares {
                            put(pool, origin, moles.checked_mul(*share)?)?;
                        }
                    } else {
                        put(pool, origin, moles)?;
                    }
                }
            }
        }
        Ok(())
    }

    fn follow(&mut self, transition: &Transition) -> Result<()> {
        for flow in transition.flows.iter().filter(|flow| flow.direction == Direction::Input) {
            if self.gas(&flow.key)?.is_some() {
                return Err(basis(format!("{} enters {} without an origin", flow.key.species, flow.key.compartment)));
            }
            self.total = self.total.checked_add(self.carbon(&flow.key.species, flow.moles)?)?;
        }
        self.react(transition)?;
        for transfer in &transition.transfers {
            let [from, to] = [&transfer.from, &transfer.to]
                .map(|place| StockKey { compartment: place.clone(), species: transfer.species.clone() });
            let (Some(gas), Some(_)) = (self.gas(&from)?, self.gas(&to)?) else { continue };
            let parts = draw(&mut self.pools, &from, transfer.moles)?;
            let pool = self.pools.entry(to.clone()).or_default();
            for (origin, moles) in &parts {
                put(pool, origin, *moles)?;
            }
            let dir = FlowDir::between(self.state(&from)?, self.state(&to)?);
            if let Some(dir) = dir {
                self.record(gas, dir, &parts, transition.cause)?;
            }
        }
        for flow in transition.flows.iter().filter(|flow| flow.direction == Direction::Output) {
            let carbon = self.carbon(&flow.key.species, flow.moles)?;
            if carbon == Rational::ZERO {
                continue;
            }
            let gas = self.gas(&flow.key)?;
            let state = self.state(&flow.key)?.clone();
            let Some(gas) = gas else {
                self.hold(state, carbon)?;
                continue;
            };
            let parts = draw(&mut self.pools, &flow.key, flow.moles)?;
            match state {
                // It was counted when it went into the product, and it leaves inside it.
                CarbonState::Product { .. } => self.hold(state, carbon)?,
                state => {
                    let dir = if state == CarbonState::Gas { FlowDir::Emitted } else { FlowDir::Leaked };
                    self.record(gas, dir, &parts, flow.evidence)?;
                    self.hold(CarbonState::Gas, carbon)?;
                }
            }
        }
        Ok(())
    }
}

/// Replays a scenario and reports its carbon. `ledger` is the digest that the records name as their source.
///
/// # Errors
/// What [`ConservedLedger::apply`] refuses. 161 for a gas whose origin nothing names, and for a stated mix whose
/// shares do not add up. 226 for carbon in a stock without a state, or in one that its species cannot have, and for
/// carbon that the states do not add up to. 172 when an exact number does not fit.
pub fn report(
    chemistry: &Chemistry,
    opening: &[Stock],
    transitions: &[Transition],
    accounts: &Accounts,
    ledger: ContentHash,
) -> Result<CarbonReport> {
    evidence(ledger, "ledger digest")?;
    name(&accounts.period, "period")?;
    for (reaction, origin) in &accounts.origins {
        chemistry.reaction(reaction)?;
        if let Co2Origin::Mixed { shares } = origin {
            Co2Origin::mixed(shares.clone())?;
        }
    }
    for key in accounts.states.keys() {
        chemistry.stock_key(key)?;
    }
    let mut replay = ConservedLedger::new(chemistry.clone(), opening.to_vec())?;
    let mut books = Books {
        chemistry,
        accounts,
        ledger,
        pools: BTreeMap::new(),
        states: BTreeMap::new(),
        flows: Vec::new(),
        total: Rational::ZERO,
    };
    for stock in opening.iter().filter(|stock| stock.moles != Rational::ZERO) {
        if books.gas(&stock.key)?.is_some() {
            return Err(basis(format!(
                "{} is in {} from the start, without an origin",
                stock.key.species, stock.key.compartment
            )));
        }
        books.total = books.total.checked_add(books.carbon(&stock.key.species, stock.moles)?)?;
    }
    for transition in transitions {
        replay.apply(transition)?;
        books.follow(transition)?;
    }
    for stock in replay.inventory() {
        let carbon = books.carbon(&stock.key.species, stock.moles)?;
        if carbon != Rational::ZERO {
            let state = books.state(&stock.key)?.clone();
            books.hold(state, carbon)?;
        }
    }
    let mut sum = Rational::ZERO;
    let mut states = Vec::new();
    for (state, moles) in books.states {
        sum = sum.checked_add(moles)?;
        states.push(ElementalCarbon { mass: kilograms(moles, CARBON)?, state, ledger });
    }
    if sum != books.total {
        return Err(violation("the carbon in all states is not the carbon that the scenario took in"));
    }
    Ok(CarbonReport { flows: books.flows, states, total: kilograms(sum, CARBON)? })
}

// ---------------------------------------------------------------------------------------------------------------
// The records as JSON.

const DENOMINATORS: [(Co2Denominator, &str); 5] = [
    (Co2Denominator::FacilityYear, "facility_year"),
    (Co2Denominator::PerTonneClinker, "tonne_clinker"),
    (Co2Denominator::PerTonneCement, "tonne_cement"),
    (Co2Denominator::PerCubicYard, "cubic_yard"),
    (Co2Denominator::PerCubicMetre, "cubic_metre"),
];

/// Reads what masses are per.
///
/// # Errors
/// 161 for any other name.
pub fn denominator(text: &str) -> Result<Co2Denominator> {
    let found = DENOMINATORS.iter().find(|(_, name)| *name == text);
    found.map(|(value, _)| *value).ok_or_else(|| basis(format!("{text:?} is nothing that a mass of CO₂ can be per")))
}

/// The name that [`Co2Origin::decode`] reads. A mix has none.
fn origin_name(origin: &Co2Origin) -> &'static str {
    match origin {
        Co2Origin::Process { source: ProcessCarbon::RawCarbonate } => "process_raw_carbonate",
        Co2Origin::Process { source: ProcessCarbon::RawOrganic } => "process_raw_organic",
        Co2Origin::FossilFuel => "fossil_fuel",
        Co2Origin::BiogenicFuel => "biogenic_fuel",
        Co2Origin::PurchasedElectricity => "purchased_electricity",
        Co2Origin::Mixed { .. } => "mixed",
    }
}

fn mass(value: Rational) -> Json {
    Json::obj(vec![
        ("numerator", Json::Str(value.num().to_string())),
        ("denominator", Json::Str(value.den().to_string())),
        ("unit", Json::str("kg")),
    ])
}

/// The one text under `key` of an object that has exactly `keys`.
fn exactly<'a>(value: &'a Json, what: &str, keys: &[&str]) -> Result<impl Fn(&str) -> Result<&'a str> + use<'a>> {
    let mut found = value.keys();
    found.sort_unstable();
    let mut wanted = keys.to_vec();
    wanted.sort_unstable();
    if found != wanted {
        return Err(basis(format!("{what} has the fields {found:?}, not {wanted:?}")));
    }
    let what = what.to_owned();
    Ok(move |key: &str| match value.get(key) {
        Some(Json::Str(text)) => Ok(text.as_str()),
        _ => Err(basis(format!("{what}.{key} is not a text"))),
    })
}

fn read_mass(value: &Json) -> Result<Rational> {
    let text = exactly(value, "mass", &["numerator", "denominator", "unit"])?;
    if text("unit")? != "kg" {
        return Err(basis("a mass of a carbon record is in kg"));
    }
    let [top, bottom] = [parse_exact_integer(text("numerator")?)?, parse_exact_integer(text("denominator")?)?];
    if bottom <= 0 || top <= 0 {
        return Err(violation("a carbon record has a positive mass"));
    }
    let reduced = Rational::new(top, bottom)?;
    if (reduced.num(), reduced.den()) != (top, bottom) {
        return Err(UnitError::new(RefusalCode::NonCanonicalExactInteger, "a mass is a reduced fraction"));
    }
    Ok(reduced)
}

fn digest(text: &str) -> Result<ContentHash> {
    let value = ContentHash::from_hex(text)
        .ok_or_else(|| UnitError::new(RefusalCode::MissingProvenance, format!("{text:?} is not a digest")))?;
    evidence(value, "digest of a carbon record")?;
    Ok(value)
}

fn part<'a>(value: &'a Json, key: &str) -> &'a Json {
    value.get(key).unwrap_or(&Json::Null)
}

impl ElementalCarbon {
    /// The record as JSON.
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("mass", mass(self.mass)),
            ("state", Json::Str(self.state.name())),
            ("ledger", Json::Str(self.ledger.to_hex())),
        ])
    }

    /// Reads a record.
    ///
    /// # Errors
    /// 161 for other fields than its own, 226 for an unknown state or a mass that is not positive, 204 for a missing
    /// digest, 175 for a number in another spelling.
    pub fn from_json(value: &Json) -> Result<Self> {
        let keys = ["mass", "state", "ledger"];
        let text = exactly(value, "an elemental carbon record", &keys)?;
        Ok(Self {
            mass: read_mass(part(value, "mass"))?,
            state: CarbonState::decode(text("state")?)?,
            ledger: digest(text("ledger")?)?,
        })
    }
}

impl SpeciesMass {
    /// The record as JSON.
    #[must_use]
    pub fn to_json(&self) -> Json {
        let per = DENOMINATORS.iter().find(|(value, _)| *value == self.basis.denominator).map_or("", |(_, name)| name);
        Json::obj(vec![
            ("gas", Json::str(self.gas.name())),
            ("origin", Json::str(origin_name(&self.origin))),
            ("dir", Json::str(self.dir.name())),
            ("mass", mass(self.mass)),
            (
                "basis",
                Json::obj(vec![
                    ("origin", Json::str(origin_name(&self.basis.origin))),
                    ("boundary", Json::str("physical_stack")),
                    ("denominator", Json::str(per)),
                    ("method", Json::str("inventory")),
                ]),
            ),
            ("method", Json::obj(vec![("physical_ledger", Json::Str(self.method.to_hex()))])),
            ("period", Json::Str(self.period.clone())),
            ("evidence", Json::Str(self.evidence.to_hex())),
        ])
    }

    /// Reads a record.
    ///
    /// # Errors
    /// 161 for other fields than its own, for an origin that cannot be named, and when the origin is not the one of the
    /// basis. 226 for a mass that is not positive, 204 for a missing digest, 175 for a number in another spelling.
    pub fn from_json(value: &Json) -> Result<Self> {
        let keys = ["gas", "origin", "dir", "mass", "basis", "method", "period", "evidence"];
        let text = exactly(value, "a species mass record", &keys)?;
        let base = exactly(part(value, "basis"), "the basis", &["origin", "boundary", "denominator", "method"])?;
        let source = exactly(part(value, "method"), "the method", &["physical_ledger"])?;
        let gas = match text("gas")? {
            "co2" => Gas::Co2,
            "co" => Gas::Co,
            other => return Err(basis(format!("{other:?} is not a gas of these records"))),
        };
        let dir = text("dir")?;
        let dir = FlowDir::ALL.iter().find(|(_, name)| *name == dir).map(|(dir, _)| *dir);
        let origin = Co2Origin::decode(text("origin")?)?;
        if Co2Origin::decode(base("origin")?)? != origin {
            return Err(basis("the origin of a species mass is not the one of its basis"));
        }
        if (base("boundary")?, base("method")?) != ("physical_stack", "inventory") {
            return Err(basis("a simulated ledger reports what crossed the stack, by inventory"));
        }
        let period = text("period")?.to_owned();
        name(&period, "period")?;
        Ok(Self {
            gas,
            dir: dir.ok_or_else(|| basis("that is not a direction of a species mass"))?,
            mass: read_mass(part(value, "mass"))?,
            basis: Co2Basis {
                origin: origin.clone(),
                boundary: Co2Boundary::PhysicalStack,
                denominator: denominator(base("denominator")?)?,
                method: Co2Method::Inventory,
            },
            origin,
            method: digest(source("physical_ledger")?)?,
            period,
            evidence: digest(text("evidence")?)?,
        })
    }
}
