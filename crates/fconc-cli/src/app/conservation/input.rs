//! Strict scenario decoding; every number has an explicit exact spelling.

use super::{CliError, domain};
use crate::app::scenario::{array, hash, integer, object, rational, required, text};
use fconc_core::gaterec::json::Json;
use fconc_core::units::HeatingValue;
use fconc_core::units::balance::Element;
use fconc_core::units::measure::{Co2Origin, OriginShare};
use fconc_ledger::conservation::carbon::{Accounts, CarbonState, denominator};
use fconc_ledger::conservation::*;
use std::collections::BTreeMap;

pub(super) struct Scenario {
    pub chemistry: Chemistry,
    pub opening: Vec<Stock>,
    pub transitions: Vec<Transition>,
    pub quantizations: Vec<Quantization>,
    pub observations: Vec<Observation>,
    /// What the scenario says about its carbon, if it wants it reported.
    pub carbon: Option<Accounts>,
}

type Result<T> = std::result::Result<T, CliError>;

pub(super) fn decode(value: &Json) -> Result<Scenario> {
    object(
        value,
        "conservation scenario",
        &["schema", "species", "reactions", "opening", "transitions", "quantizations", "observations", "carbon"],
    )?;
    if text(required(value, "schema")?, "schema")? != "fconc.conservation.scenario.v1" {
        return Err(CliError::usage("unsupported conservation scenario schema"));
    }
    let chemistry =
        Chemistry::new(list(value, "species", species)?, list(value, "reactions", reaction)?).map_err(domain)?;
    Ok(Scenario {
        chemistry,
        opening: list(value, "opening", stock)?,
        transitions: list(value, "transitions", transition)?,
        quantizations: list(value, "quantizations", quantization)?,
        observations: list(value, "observations", observation)?,
        carbon: value.get("carbon").map(accounts).transpose()?,
    })
}

fn accounts(value: &Json) -> Result<Accounts> {
    object(value, "carbon", &["period", "denominator", "origins", "states"])?;
    let mut origins = BTreeMap::new();
    for (reaction, source) in fields(required(value, "origins")?, "carbon origins")? {
        origins.insert(reaction.clone(), origin(source)?);
    }
    let mut states = BTreeMap::new();
    for row in array(required(value, "states")?, "carbon states")? {
        object(row, "carbon state", &["compartment", "species", "state"])?;
        let state = CarbonState::decode(text(required(row, "state")?, "state")?).map_err(domain)?;
        if states.insert(key(row)?, state).is_some() {
            return Err(CliError::usage("a stock has one state of carbon"));
        }
    }
    Ok(Accounts {
        period: string(value, "period")?,
        denominator: denominator(text(required(value, "denominator")?, "denominator")?).map_err(domain)?,
        origins,
        states,
    })
}

/// One origin by its name, or several with their shares.
fn origin(value: &Json) -> Result<Co2Origin> {
    let Json::Obj(shares) = value else {
        return Co2Origin::decode(text(value, "carbon origin")?).map_err(domain);
    };
    let shares = shares
        .iter()
        .map(|(name, share)| {
            Ok(OriginShare {
                origin: Co2Origin::decode(name).map_err(domain)?,
                share: rational(share, "origin share")?,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    Co2Origin::mixed(shares).map_err(domain)
}

fn list<T>(value: &Json, key: &str, decode: fn(&Json) -> Result<T>) -> Result<Vec<T>> {
    array(required(value, key)?, key)?.iter().map(decode).collect()
}

fn string(value: &Json, key: &str) -> Result<String> {
    Ok(text(required(value, key)?, key)?.to_owned())
}

fn optional_string(value: &Json, key: &str) -> Result<Option<String>> {
    value.get(key).map(|item| text(item, key).map(str::to_owned)).transpose()
}

fn number(value: &Json, key: &str) -> Result<i128> {
    integer(required(value, key)?, key)
}

fn fields<'a>(value: &'a Json, context: &str) -> Result<&'a [(String, Json)]> {
    match value {
        Json::Obj(values) if values.len() <= 4096 => Ok(values),
        _ => Err(CliError::usage(format!("{context} must be an object with at most 4096 entries"))),
    }
}

fn species(value: &Json) -> Result<Species> {
    object(value, "species", &["id", "atoms"])?;
    let mut atoms = BTreeMap::new();
    for (symbol, count) in fields(required(value, "atoms")?, "species atoms")? {
        let element = Element::from_symbol(symbol)
            .ok_or_else(|| CliError::usage(format!("unsupported element symbol {symbol}")))?;
        let count = u32::try_from(integer(count, &format!("atom count of {symbol}"))?)
            .map_err(|_| CliError::usage("atom counts must fit u32"))?;
        atoms.insert(element, count);
    }
    Ok(Species { id: string(value, "id")?, atoms })
}

fn reaction(value: &Json) -> Result<Reaction> {
    object(value, "reaction", &["id", "stoichiometry", "enthalpy_claim"])?;
    let mut stoichiometry = BTreeMap::new();
    for (species, coefficient) in fields(required(value, "stoichiometry")?, "stoichiometry")? {
        let coefficient = i32::try_from(integer(coefficient, "stoichiometric coefficient")?)
            .map_err(|_| CliError::usage("stoichiometric coefficients must fit i32"))?;
        stoichiometry.insert(species.clone(), coefficient);
    }
    Ok(Reaction {
        id: string(value, "id")?,
        stoichiometry,
        enthalpy_claim: hash(required(value, "enthalpy_claim")?, "enthalpy_claim")?,
    })
}

fn stock(value: &Json) -> Result<Stock> {
    object(value, "stock", &["compartment", "species", "moles"])?;
    Ok(Stock { key: key(value)?, moles: rational(required(value, "moles")?, "moles")? })
}

fn key(value: &Json) -> Result<StockKey> {
    Ok(StockKey { compartment: string(value, "compartment")?, species: string(value, "species")? })
}

fn flow(value: &Json) -> Result<BoundaryFlow> {
    object(value, "boundary flow", &["compartment", "species", "boundary", "direction", "moles", "evidence"])?;
    let direction = match text(required(value, "direction")?, "direction")? {
        "Input" => Direction::Input,
        "Output" => Direction::Output,
        _ => return Err(CliError::usage("flow direction must be Input or Output")),
    };
    Ok(BoundaryFlow {
        key: key(value)?,
        boundary: string(value, "boundary")?,
        direction,
        moles: rational(required(value, "moles")?, "moles")?,
        evidence: hash(required(value, "evidence")?, "flow evidence")?,
    })
}

fn transfer(value: &Json) -> Result<Transfer> {
    object(value, "transfer", &["species", "from", "to", "moles"])?;
    Ok(Transfer {
        species: string(value, "species")?,
        from: string(value, "from")?,
        to: string(value, "to")?,
        moles: rational(required(value, "moles")?, "moles")?,
    })
}

fn extent(value: &Json) -> Result<ReactionExtent> {
    object(value, "reaction extent", &["reaction", "compartment", "moles"])?;
    Ok(ReactionExtent {
        reaction: string(value, "reaction")?,
        compartment: string(value, "compartment")?,
        moles: rational(required(value, "moles")?, "moles")?,
    })
}

fn basis(value: &Json) -> Result<HeatingValue> {
    match text(value, "heating-value basis")? {
        "HHV" => Ok(HeatingValue::Higher),
        "LHV" => Ok(HeatingValue::Lower),
        "NotApplicable" => Ok(HeatingValue::NotApplicable),
        _ => Err(CliError::usage("heating-value basis must be HHV, LHV or NotApplicable")),
    }
}

fn energy_amount(value: &Json) -> Result<EnergyAmount> {
    object(value, "energy amount", &["quanta", "basis"])?;
    Ok(EnergyAmount { quanta: number(value, "quanta")?, basis: basis(required(value, "basis")?)? })
}

fn energy(value: &Json) -> Result<EnergyBalance> {
    object(value, "energy balance", &["key", "basis", "opening", "inputs", "outputs", "closing"])?;
    Ok(EnergyBalance {
        key: string(value, "key")?,
        basis: basis(required(value, "basis")?)?,
        opening: energy_amount(required(value, "opening")?)?,
        inputs: list(value, "inputs", energy_amount)?,
        outputs: list(value, "outputs", energy_amount)?,
        closing: energy_amount(required(value, "closing")?)?,
    })
}

fn delivery(value: &Json) -> Result<DeliveryReconciliation> {
    object(value, "delivery reconciliation", &["load", "ticketed", "rejected", "returned", "delivered"])?;
    Ok(DeliveryReconciliation {
        load: string(value, "load")?,
        ticketed: number(value, "ticketed")?,
        rejected: number(value, "rejected")?,
        returned: number(value, "returned")?,
        delivered: number(value, "delivered")?,
    })
}

fn posting(value: &Json) -> Result<Posting> {
    object(value, "posting", &["account", "debit", "credit"])?;
    Ok(Posting { account: string(value, "account")?, debit: number(value, "debit")?, credit: number(value, "credit")? })
}

fn journal(value: &Json) -> Result<BalancedJournalEntry> {
    object(value, "journal entry", &["id", "currency", "price_year", "postings"])?;
    let price_year =
        u16::try_from(number(value, "price_year")?).map_err(|_| CliError::usage("price_year must fit u16"))?;
    Ok(BalancedJournalEntry {
        id: string(value, "id")?,
        currency: string(value, "currency")?,
        price_year,
        postings: list(value, "postings", posting)?,
    })
}

fn transition(value: &Json) -> Result<Transition> {
    object(
        value,
        "transition",
        &["cause", "flows", "transfers", "reactions", "closing", "energy", "deliveries", "journals"],
    )?;
    Ok(Transition {
        cause: hash(required(value, "cause")?, "transition cause")?,
        flows: list(value, "flows", flow)?,
        transfers: list(value, "transfers", transfer)?,
        reactions: list(value, "reactions", extent)?,
        closing: list(value, "closing", stock)?,
        energy: list(value, "energy", energy)?,
        deliveries: list(value, "deliveries", delivery)?,
        journals: list(value, "journals", journal)?,
    })
}

fn quantization(value: &Json) -> Result<Quantization> {
    object(value, "quantization", &["operation", "cause", "unit", "input", "quantum", "output", "residual"])?;
    Ok(Quantization {
        operation: string(value, "operation")?,
        cause: hash(required(value, "cause")?, "quantization cause")?,
        unit: string(value, "unit")?,
        input: rational(required(value, "input")?, "input")?,
        quantum: number(value, "quantum")?,
        output: number(value, "output")?,
        residual: rational(required(value, "residual")?, "residual")?,
    })
}

fn reading(value: &Json) -> Result<Reading> {
    object(value, "observation reading", &["raw", "quantization"])?;
    Ok(Reading {
        raw: rational(required(value, "raw")?, "raw observation")?,
        quantization: optional_string(value, "quantization")?,
    })
}

fn observation(value: &Json) -> Result<Observation> {
    object(
        value,
        "observation",
        &["id", "support", "unit", "evidence", "opening", "inputs", "outputs", "closing", "attribution"],
    )?;
    Ok(Observation {
        id: string(value, "id")?,
        support: string(value, "support")?,
        unit: string(value, "unit")?,
        evidence: hash(required(value, "evidence")?, "observation evidence")?,
        opening: reading(required(value, "opening")?)?,
        inputs: list(value, "inputs", reading)?,
        outputs: list(value, "outputs", reading)?,
        closing: reading(required(value, "closing")?)?,
        attribution: optional_string(value, "attribution")?,
    })
}
