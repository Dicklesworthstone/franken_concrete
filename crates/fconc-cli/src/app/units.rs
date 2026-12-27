//! Units, bases and the registered ways between them (`fconc units …`; plan §8.3 to §8.5 and §8.11).
//!
//! A result is a fraction of whole numbers, and `decimal` is only how it is printed. The library knows sixteen units and
//! refuses a ton that does not say which. A wet mass becomes a dry one only through a registered bridge, and a mass
//! becomes a volume only by a unit weight; the caller supplies the numbers and says what it is an amount of.

use super::{CliError, Json, JsonDocument, Options, VerbOutput, decimal, options, scenario as s};
use fconc_core::blake3::hash_bytes;
use fconc_core::refusal::RefusalCode;
use fconc_core::units::bridge::{self, BRIDGES, BasisBridge, BridgeMethod, UnitWeight};
use fconc_core::units::measure::{FractionBasis, MoistureFraction};
use fconc_core::units::rational::{QuantizationEvent, Rational, Resolution, quantize_half_even};
use fconc_core::units::{
    self, Basis, Dim, Mass, MassBasis, Material, MoistureState, Quantity, Support, UNITS, Unit, UnitError, Volume,
    VolumeBasis, VolumeOrigin,
};
use fconc_wire::decode::WireDecodeError;
use fconc_wire::quality::rational;
use fconc_wire::quantity::{AnyQuantity, MATERIALS, PLACES, TIMES, receipt};

const CONVERTED: &str = "The arithmetic is exact. The answer is no better than the numbers that were given: it does not say how well they were weighed or measured, and nobody checked a moisture, an absorption or a unit weight. A volume from a unit weight is the yield of that mass, and no measured volume. The free water of a wet aggregate is what counts as mixing water; a negative one is water that the aggregate takes from the mix.";
const LISTED: &str = "These are all the units and all the ways between bases that the program knows. One more way is no bridge, because the number for it comes from you: a mass becomes the volume that it yields by `units convert --unit-weight-pcf`. Any other pair is refused, because no rule for it is registered: for example between a higher and a lower heating value, between specimens of two sizes, or from a volume back to a mass. A bridge with `usable` false is known and shut: its constant has not been read in the rule itself.";
const EXPLAINED: &str = "This says what the amount is and what can be done with it, not whether it is right. The same number of a unit in another moisture state, for another place or for another time is another amount.";

/// Whole quanta, the finest step that the format has.
const QUANTUM: Resolution = Resolution { quantum: 1 };
const STATES: [(&str, MoistureState); 3] =
    [("oven_dry", MoistureState::OvenDry), ("ssd", MoistureState::Ssd), ("as_batched", MoistureState::AsBatched)];
const NAMES: [(&str, &str); 16] = [
    ("ug", "microgram"),
    ("g", "gram"),
    ("kg", "kilogram"),
    ("lb", "pound"),
    ("st", "short ton, 2,000 lb"),
    ("t", "metric ton, 1,000 kg"),
    ("1e-12m3", "cube of a tenth of a millimetre"),
    ("m3", "cubic metre"),
    ("yd3", "cubic yard"),
    ("ft3", "cubic foot"),
    ("1e-8J", "hundred-millionth of a joule"),
    ("J", "joule"),
    ("MJ", "megajoule"),
    ("kWh", "kilowatt-hour"),
    ("Btu", "British thermal unit (International Table)"),
    ("mmBtu", "million Btu"),
];

/// A registered unit, or one per another, such as lb/yd3.
#[derive(Clone, Copy)]
struct Measure {
    top: Unit,
    per: Option<Unit>,
}

impl Measure {
    fn name(self) -> String {
        self.per.map_or_else(|| self.top.id.to_owned(), |per| format!("{}/{}", self.top.id, per.id))
    }

    /// What it measures, such as mass or mass/volume.
    fn kind(self) -> String {
        self.per.map_or_else(|| self.top.dim.to_owned(), |per| format!("{}/{}", self.top.dim, per.dim))
    }

    /// Its size in quanta, or in quanta per quantum.
    fn size(self) -> Result<Rational, UnitError> {
        Rational::new(self.top.quanta, self.per.map_or(1, |per| per.quanta))
    }
}

fn unit(name: &str) -> Result<Unit, CliError> {
    let name = match name {
        "ton:short" => "st",
        "ton:metric" => "t",
        name => name,
    };
    if let Some(found) = UNITS.iter().find(|each| each.id == name) {
        return Ok(*found);
    }
    match units::unit(name, "mass") {
        Err(error) if error.code == RefusalCode::TonBasisUnstated => Err(CliError::domain(
            error.code,
            format!("{name:?} does not say which ton: write st (2,000 lb) or t (1,000 kg)"),
        )),
        _ => {
            let known: Vec<_> = UNITS.iter().map(|each| each.id).collect();
            let what = format!("no unit is called {name:?}; there are {}, and one per another", known.join(", "));
            Err(CliError::domain(RefusalCode::SilentConversion, what))
        }
    }
}

fn measure(text: &str) -> Result<Measure, CliError> {
    match text.split_once('/') {
        None => Ok(Measure { top: unit(text)?, per: None }),
        Some((top, per)) => Ok(Measure { top: unit(top)?, per: Some(unit(per)?) }),
    }
}

/// `value` in decimals: all of them if there are at most twelve, else seven digits that count.
fn printed(value: Rational) -> (String, bool) {
    let rounded = |places: u32| {
        let scaled = value.checked_mul(Rational::integer(10_i128.pow(places))).ok()?;
        let event = quantize_half_even(scaled, QUANTUM).ok()?;
        Some((event.output, places, event.residual == Rational::ZERO))
    };
    let whole = (0..=12).filter_map(rounded).find(|(_, _, exact)| *exact);
    let short = || (0..=36).map_while(rounded).find(|(digits, ..)| digits.unsigned_abs() >= 1_000_000);
    let Some((digits, places, exact)) = whole.or_else(short) else {
        return (value.to_string(), false);
    };
    let places = places as usize;
    let text = format!("{:0>width$}", digits.unsigned_abs(), width = places + 1);
    let (before, after) = text.split_at(text.len() - places);
    let (sign, point) = (if digits < 0 { "-" } else { "" }, if places == 0 { "" } else { "." });
    (format!("{sign}{before}{point}{after}"), exact)
}

/// A number with its unit: in decimals, and as the exact fraction.
fn amount(value: Rational, unit: &str) -> Json {
    let (decimal, exact) = printed(value);
    let mut fields =
        vec![("decimal".to_owned(), Json::Str(decimal)), ("decimal_is_exact".to_owned(), Json::Bool(exact))];
    if let Json::Obj(parts) = rational(value.into(), unit) {
        fields.extend(parts);
    }
    Json::Obj(fields)
}

/// The value that a word stands for. Capitals and the kind of dash don't matter.
fn chosen<T: Copy>(given: &str, option: &str, words: &[(&str, T)]) -> Result<T, CliError> {
    let given = given.trim().replace('-', "_");
    let found = words.iter().find(|(name, _)| name.eq_ignore_ascii_case(&given));
    found.map(|(_, value)| *value).ok_or_else(|| {
        let names: Vec<_> = words.iter().map(|(name, _)| name.to_lowercase()).collect();
        CliError::usage(format!("--{option}: {given:?} is not one of {}", names.join(", ")))
    })
}

fn support(text: &str) -> Result<Support, CliError> {
    let Some((place, time)) = text.split_once(',') else {
        return Err(CliError::usage("--support is a place and a time, such as load,instant or plant,period"));
    };
    Ok(Support { spatial: chosen(place, "support", &PLACES)?, temporal: chosen(time, "support", &TIMES)? })
}

fn wire(error: WireDecodeError) -> CliError {
    CliError { exit: error.exit, code: error.refusal, also: Vec::new(), what: error.detail }
}

/// An amount as somebody gave it.
struct Given {
    value: Rational,
    from: Measure,
    /// The amount with its whole basis, if that is known.
    held: Option<AnyQuantity>,
    /// What is missing for that.
    needs: Vec<&'static str>,
    receipts: Vec<Json>,
    digest: Json,
}

impl Given {
    fn read(opts: &Options) -> Result<Self, CliError> {
        let Some(path) = opts.optional("input") else { return Self::typed(opts) };
        for name in ["value", "from", "material", "state", "support"] {
            if opts.optional(name).is_some() {
                return Err(CliError::usage(format!(
                    "the file of --input already says what --{name} would; leave one out"
                )));
            }
        }
        let bytes = s::bytes("input", path)?;
        let source = std::str::from_utf8(&bytes).map_err(|_| CliError::usage("--input must contain UTF-8 JSON"))?;
        let held = AnyQuantity::decode(source).map_err(wire)?;
        Ok(Self {
            value: Rational::integer(held.quanta()),
            from: measure(held.quantum())?,
            held: Some(held),
            needs: Vec::new(),
            receipts: Vec::new(),
            digest: Json::Str(hash_bytes(&bytes).to_hex()),
        })
    }

    fn typed(opts: &Options) -> Result<Self, CliError> {
        let (value, from) = (decimal(opts.required("value")?, "value")?, measure(opts.required("from")?)?);
        let material = opts.optional("material").map(|word| chosen(word, "material", &MATERIALS)).transpose()?;
        let state = opts.optional("state").map(|word| chosen(word, "state", &STATES)).transpose()?;
        let place = opts.optional("support").map(support).transpose()?;
        let mut result = Self { value, from, held: None, needs: Vec::new(), receipts: Vec::new(), digest: Json::Null };
        let dimension = if from.per.is_some() { "" } else { from.top.dim };
        if from.per.is_some() && (material.is_some() || state.is_some() || place.is_some()) {
            return Err(CliError::usage(format!(
                "{} is a rate; --material, --state and --support describe an amount",
                from.name()
            )));
        }
        if material.is_some() && dimension != Mass::NAME && dimension != Volume::NAME {
            return Err(CliError::usage(format!(
                "only a mass or a volume is of a material, and {} is neither",
                from.name()
            )));
        }
        if state.is_some() && dimension != Mass::NAME {
            return Err(CliError::usage(format!("only a mass has a moisture state, and {} is none", from.name())));
        }
        let lacks = [
            ("--material", material.is_none()),
            ("--state", state.is_none() && dimension == Mass::NAME),
            ("--support", place.is_none()),
        ];
        let lacks = lacks.into_iter().filter_map(|(name, missing)| missing.then_some(name)).collect();
        let event = match dimension {
            Mass::NAME => {
                let (Some(material), Some(state), Some(place)) = (material, state, place) else {
                    result.needs = lacks;
                    return Ok(result);
                };
                if material == Material::Co2 {
                    let what = "a mass of CO₂ needs its origin, boundary, denominator and method; give it in a file with --input";
                    return Err(CliError::domain(RefusalCode::BasisMismatch, what));
                }
                let basis = MassBasis::new(material, state, place)?;
                let (mass, event) = Quantity::<Mass>::from_rational(value, from.top.id, basis, Some(QUANTUM))?;
                result.held = Some(AnyQuantity::Mass(mass));
                event
            }
            Volume::NAME => {
                let (Some(material), Some(support)) = (material, place) else {
                    result.needs = lacks;
                    return Ok(result);
                };
                // Somebody states it, and no mass is behind it.
                let basis = VolumeBasis { material, origin: VolumeOrigin::Reported, support };
                let (volume, event) = Quantity::<Volume>::from_rational(value, from.top.id, basis, Some(QUANTUM))?;
                result.held = Some(AnyQuantity::Volume(volume));
                event
            }
            "" => {
                result.needs = vec!["an amount: this is a rate, and the format holds amounts"];
                None
            }
            _ => {
                result.needs = vec!["--input: whether a heating value is higher or lower can only be given in a file"];
                None
            }
        };
        result.receipts.extend(event.map(|event| receipt(&event, "the given amount in whole quanta")));
        Ok(result)
    }
}

/// The bridges on the way.
type Bridges = Vec<&'static BasisBridge>;

fn bridge_named(id: &str) -> Result<&'static BasisBridge, CliError> {
    let found = bridge::bridge(id).map_err(|error| {
        let known: Vec<_> = BRIDGES.iter().map(|each| each.id).collect();
        CliError::domain(error.code, format!("no bridge is called {id:?}; there are {}", known.join(", ")))
    })?;
    if !found.usable {
        return Err(CliError::domain(
            RefusalCode::BasisMismatch,
            format!("the bridge {id} is known and shut: {}", found.evidence),
        ));
    }
    Ok(found)
}

/// Notes the bridge between two kinds of ton, if the two units are that.
fn across_tons(from: Unit, to: Unit, way: &mut Bridges) -> Result<(), CliError> {
    let id = match (from.id, to.id) {
        ("st", "t") => "exact-st-t",
        ("t", "st") => "exact-t-st",
        _ => return Ok(()),
    };
    way.push(bridge_named(id)?);
    Ok(())
}

/// A number that is a share of water, by whichever mass.
fn water_share(text: &str, option: &str) -> Result<Rational, CliError> {
    let value = decimal(text, option)?;
    if !(Rational::ZERO..=Rational::ONE).contains(&value) {
        return Err(CliError::usage(format!("--{option}: a share of water is from 0 to 1, and 6% is 0.06")));
    }
    Ok(value)
}

/// A share of water by the oven-dry mass. One by the wet mass is converted.
fn share(opts: &Options, name: &str, way: &mut Bridges) -> Result<Option<MoistureFraction>, CliError> {
    let Some(text) = opts.optional(name) else { return Ok(None) };
    let form = || {
        CliError::usage(format!("--{name} is dry:SHARE of the oven-dry mass or wet:SHARE of the wet mass; 6% is 0.06"))
    };
    let (basis, value) = text.split_once(':').ok_or_else(form)?;
    let (basis, value) = match basis {
        "dry" => (FractionBasis::DryBasis, water_share(value, name)?),
        "wet" => (FractionBasis::WetBasis, water_share(value, name)?),
        _ => return Err(form()),
    };
    if basis == FractionBasis::WetBasis {
        way.push(bridge_named("moisture-wet-dry")?);
    }
    Ok(Some(bridge::moisture_fraction(MoistureFraction { value, basis }, FractionBasis::DryBasis)?))
}

/// Whether a mass of this material can be wet or dry.
fn holds_water(material: Material) -> bool {
    !matches!(material, Material::Co2 | Material::Water)
}

/// A mass in another moisture state, and the free water of the aggregate if both of its numbers are known.
fn restated(
    opts: &Options,
    mass: &Quantity<Mass>,
    to: MoistureState,
    way: &mut Bridges,
    receipts: &mut Vec<Json>,
) -> Result<(Quantity<Mass>, Option<Quantity<Mass>>), CliError> {
    if !holds_water(mass.basis().material) {
        return Err(CliError::usage("--to-state: only a solid has a moisture state, and neither CO₂ nor water is one"));
    }
    let from = mass.basis().moisture;
    if from == to {
        return Err(CliError::usage("--to-state is the state that the mass already has"));
    }
    let (moisture, absorption) = (share(opts, "moisture", way)?, share(opts, "absorption", way)?);
    let water = |state: MoistureState| {
        let (known, name, what) = match state {
            MoistureState::Ssd => (absorption, "absorption", "an SSD mass holds the water that it absorbs"),
            _ => (moisture, "moisture", "a mass as batched holds all of its water"),
        };
        known.ok_or_else(|| CliError::usage(format!("Missing required option --{name}: {what}")))
    };
    let mut kept = |event: QuantizationEvent, cause: &str| receipts.push(receipt(&event, cause));
    let dry = if from == MoistureState::OvenDry {
        mass.clone()
    } else {
        let (dry, event) = bridge::to_oven_dry(mass, water(from)?, QUANTUM)?;
        way.push(bridge_named(if from == MoistureState::Ssd { "mass-ssd-dry" } else { "mass-batched-dry" })?);
        kept(event, "the oven-dry mass");
        dry
    };
    let free = match (moisture, absorption) {
        (Some(moisture), Some(absorption)) => {
            let (free, event) = bridge::surface_water(&dry, moisture, absorption, QUANTUM)?;
            kept(event, "the free water");
            Some(free)
        }
        _ => None,
    };
    if to == MoistureState::OvenDry {
        return Ok((dry, free));
    }
    let (found, event) = bridge::from_oven_dry(&dry, to, water(to)?, QUANTUM)?;
    way.push(bridge_named(if to == MoistureState::Ssd { "mass-dry-ssd" } else { "mass-dry-batched" })?);
    kept(event, "the mass in its new state");
    Ok((found, free))
}

fn why(way: &[&BasisBridge]) -> Json {
    let row = |each: &&BasisBridge| Json::obj(vec![("id", Json::str(each.id)), ("why", Json::str(each.evidence))]);
    Json::Arr(way.iter().map(row).collect())
}

/// Refuses a bridge that the caller names and that is not on the way.
fn as_named(opts: &Options, way: &[&BasisBridge]) -> Result<(), CliError> {
    match opts.optional("bridge") {
        Some(id) if !way.iter().any(|each| each.id == id) => {
            let used: Vec<_> = way.iter().map(|each| each.id).collect();
            let used = if used.is_empty() { "no bridge".to_owned() } else { used.join(", ") };
            Err(CliError::usage(format!("--bridge {id} is not on this way, which uses {used}")))
        }
        _ => Ok(()),
    }
}

/// `fconc units convert`.
pub(super) fn convert(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(
        args,
        &[
            "value",
            "from",
            "to",
            "material",
            "state",
            "support",
            "to-state",
            "moisture",
            "absorption",
            "unit-weight-pcf",
            "bridge",
            "input",
        ],
        &[],
    )?;
    if let Some(id) = opts.optional("bridge") {
        bridge_named(id)?;
    }
    if opts.optional("from").is_some_and(|name| name.starts_with("fraction:")) {
        return moisture_share(&opts);
    }
    let Given { value, from, held, needs, mut receipts, digest } = Given::read(&opts)?;
    let to = measure(opts.required("to")?)?;
    let mut way = Bridges::new();
    let mut free = None;
    let mut changed = None;
    let whole_basis = || {
        CliError::usage(format!(
            "an amount on a new basis has to say what it is; give a mass and {}",
            if needs.is_empty() { "its basis".to_owned() } else { needs.join(", ") }
        ))
    };
    if let Some(state) = opts.optional("to-state") {
        let state = chosen(state, "to-state", &STATES)?;
        let Some(AnyQuantity::Mass(mass)) = &held else { return Err(whole_basis()) };
        let (found, water) = restated(&opts, mass, state, &mut way, &mut receipts)?;
        free = water;
        changed = Some(AnyQuantity::Mass(found));
    } else if let Some(name) = ["moisture", "absorption"].into_iter().find(|name| opts.optional(name).is_some()) {
        return Err(CliError::usage(format!("--{name} is used only with --to-state")));
    }
    if from.kind() == Mass::NAME && to.kind() == Volume::NAME {
        let Some(weight) = opts.optional("unit-weight-pcf") else {
            let what = "a mass becomes a volume only by its unit weight; give --unit-weight-pcf, in lb/ft3";
            return Err(CliError::domain(RefusalCode::DimensionMismatch, what));
        };
        let weight = decimal(weight, "unit-weight-pcf")?;
        if weight <= Rational::ZERO || weight > Rational::integer(1_000) {
            let what =
                "--unit-weight-pcf is above 0 and at most 1000 lb/ft3; turn kg/m3 into lb/ft3 with units convert first";
            return Err(CliError::usage(what));
        }
        let Some(AnyQuantity::Mass(mass)) = changed.as_ref().or(held.as_ref()) else { return Err(whole_basis()) };
        if mass.basis().material == Material::Co2 {
            return Err(CliError::usage(
                "--unit-weight-pcf: a volume would lose what a mass of CO₂ says about its origin",
            ));
        }
        let weight = UnitWeight::lb_per_ft3(weight)?;
        let (volume, event) = bridge::volume_from_mass(mass, weight, Some(QUANTUM))?;
        receipts.extend(event.map(|event| receipt(&event, "the volume of the mass at its unit weight")));
        changed = Some(AnyQuantity::Volume(volume));
    } else if opts.optional("unit-weight-pcf").is_some() {
        return Err(CliError::usage("--unit-weight-pcf is used only from a mass to a volume"));
    } else if from.kind() != to.kind() {
        return Err(CliError::domain(
            RefusalCode::DimensionMismatch,
            format!("{} is a {}, and {} is a {}", from.name(), from.kind(), to.name(), to.kind()),
        ));
    } else {
        across_tons(from.top, to.top, &mut way)?;
        if let (Some(from), Some(to)) = (from.per, to.per) {
            across_tons(from, to, &mut way)?;
        }
    }
    as_named(&opts, &way)?;
    let result = match &changed {
        Some(quantity) => quantity.to_units(to.top.id)?,
        None => value.checked_mul(from.size()?.checked_div(to.size()?)?)?,
    };
    let free_unit = if to.kind() == Mass::NAME { to.top.id } else { "lb" };
    let free = free.map(|water| water.to_units(free_unit)).transpose()?;
    let quantity = changed.or(held);
    Ok(VerbOutput::UnitsConvert(JsonDocument(Json::obj(vec![
        ("given", amount(value, &from.name())),
        ("result", amount(result, &to.name())),
        ("bridges", why(&way)),
        ("free_water", free.map_or(Json::Null, |water| amount(water, free_unit))),
        ("quantity", quantity.as_ref().map_or(Json::Null, AnyQuantity::to_json)),
        ("quantity_needs", Json::Arr(needs.into_iter().map(Json::str).collect())),
        ("receipts", Json::Arr(receipts)),
        ("input_digest", digest),
        ("limitation", Json::str(CONVERTED)),
    ]))))
}

/// A share of water by the wet mass as one by the dry mass, or the other way round.
fn moisture_share(opts: &Options) -> Result<VerbOutput, CliError> {
    for name in ["material", "state", "support", "to-state", "moisture", "absorption", "unit-weight-pcf", "input"] {
        if opts.optional(name).is_some() {
            return Err(CliError::usage(format!("--{name} does not go with a share of water")));
        }
    }
    let basis = |option: &str| match opts.required(option)? {
        "fraction:dry" => Ok(FractionBasis::DryBasis),
        "fraction:wet" => Ok(FractionBasis::WetBasis),
        other => {
            Err(CliError::usage(format!("--{option}: a share of water is fraction:dry or fraction:wet, not {other:?}")))
        }
    };
    let (from, to) = (basis("from")?, basis("to")?);
    let given = MoistureFraction { value: water_share(opts.required("value")?, "value")?, basis: from };
    let found = bridge::moisture_fraction(given, to)?;
    let mut way = Bridges::new();
    if from != to {
        way.push(bridge_named(if to == FractionBasis::DryBasis { "moisture-wet-dry" } else { "moisture-dry-wet" })?);
    }
    as_named(opts, &way)?;
    Ok(VerbOutput::UnitsConvert(JsonDocument(Json::obj(vec![
        ("given", amount(given.value, opts.required("from")?)),
        ("result", amount(found.value, opts.required("to")?)),
        ("bridges", why(&way)),
        ("free_water", Json::Null),
        ("quantity", Json::Null),
        ("quantity_needs", Json::Arr(vec![Json::str("an amount: this is a share, and the format holds amounts")])),
        ("receipts", Json::Arr(Vec::new())),
        ("input_digest", Json::Null),
        ("limitation", Json::str(CONVERTED)),
    ]))))
}

fn unit_row(each: &Unit) -> Json {
    let name = NAMES.iter().find(|(id, _)| *id == each.id).map_or("", |(_, name)| name);
    Json::obj(vec![
        ("id", Json::str(each.id)),
        ("name", Json::str(name)),
        ("dimension", Json::str(each.dim)),
        ("quanta", Json::Str(each.quanta.to_string())),
    ])
}

fn bridge_row(each: &BasisBridge) -> Json {
    let (rule, constant) = match each.method {
        BridgeMethod::Exact => (Json::Null, Json::Null),
        BridgeMethod::Regulatory { rule, num, den } => (Json::str(rule), Json::Str(format!("{num}/{den}"))),
    };
    Json::obj(vec![
        ("id", Json::str(each.id)),
        ("from", Json::str(each.from)),
        ("to", Json::str(each.to)),
        ("why", Json::str(each.evidence)),
        ("rule", rule),
        ("constant", constant),
        ("usable", Json::Bool(each.usable)),
    ])
}

/// `fconc units bridges`.
pub(super) fn bridges(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["from", "to"], &[])?;
    let side = |option: &str, bases: Vec<&'static str>| match opts.optional(option) {
        Some(name) if !bases.contains(&name) => {
            let mut known: Vec<_> = bases;
            known.sort_unstable();
            known.dedup();
            Err(CliError::usage(format!(
                "--{option}: no bridge has the basis {name:?}; there are {}",
                known.join(", ")
            )))
        }
        given => Ok(given),
    };
    let from = side("from", BRIDGES.iter().map(|each| each.from).collect())?;
    let to = side("to", BRIDGES.iter().map(|each| each.to).collect())?;
    let on = |given: Option<&str>, basis: &str| given.is_none_or(|name| name == basis);
    let rows = BRIDGES.iter().filter(|each| on(from, each.from) && on(to, each.to)).map(bridge_row).collect();
    Ok(VerbOutput::UnitsBridges(JsonDocument(Json::obj(vec![
        ("bridges", Json::Arr(rows)),
        ("units", Json::Arr(UNITS.iter().map(unit_row).collect())),
        ("limitation", Json::str(LISTED)),
    ]))))
}

/// What keeps two amounts on this same basis from being added, if anything does.
fn no_sum(quantity: &AnyQuantity) -> Option<UnitError> {
    match quantity {
        AnyQuantity::Mass(q) => q.basis().combine(q.basis()),
        AnyQuantity::Volume(q) => q.basis().combine(q.basis()),
        AnyQuantity::Energy(q) => q.basis().combine(q.basis()),
    }
}

/// `fconc units explain`.
pub(super) fn explain(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["value", "from", "material", "state", "support", "input"], &[])?;
    let Given { value, from, held, needs, receipts, digest } = Given::read(&opts)?;
    if from.per.is_some() {
        return Err(CliError::usage("this explains an amount; turn a rate such as lb/yd3 with units convert"));
    }
    let quanta = value.checked_mul(Rational::integer(from.top.quanta))?;
    let mut in_units = Vec::new();
    for each in UNITS.iter().filter(|each| each.dim == from.top.dim) {
        in_units.push(amount(quanta.checked_div(Rational::integer(each.quanta))?, each.id));
    }
    let from_basis = match &held {
        Some(AnyQuantity::Mass(mass)) if holds_water(mass.basis().material) => {
            STATES.iter().find(|(_, state)| *state == mass.basis().moisture)
        }
        _ => None,
    };
    let from_basis = from_basis.map(|(name, _)| format!("moisture:{name}"));
    let ton = match from.top.id {
        "st" => Some("ton:short"),
        "t" => Some("ton:metric"),
        _ => None,
    };
    let ways = BRIDGES.iter().filter(|each| ton == Some(each.from) || from_basis.as_deref() == Some(each.from));
    let blocked = held.as_ref().and_then(no_sum);
    Ok(VerbOutput::UnitsExplain(JsonDocument(Json::obj(vec![
        ("dimension", Json::str(from.top.dim)),
        ("given", amount(value, from.top.id)),
        ("in_units", Json::Arr(in_units)),
        ("largest", amount(Rational::integer(i128::MAX / from.top.quanta), from.top.id)),
        ("quantity", held.as_ref().map_or(Json::Null, AnyQuantity::to_json)),
        ("quantity_needs", Json::Arr(needs.into_iter().map(Json::str).collect())),
        ("adds_up", held.as_ref().map_or(Json::Null, |_| Json::Bool(blocked.is_none()))),
        ("why_not", blocked.map_or(Json::Null, |error| Json::Str(error.to_string()))),
        ("bridges", Json::Arr(ways.map(bridge_row).collect())),
        ("receipts", Json::Arr(receipts)),
        ("input_digest", digest),
        ("limitation", Json::str(EXPLAINED)),
    ]))))
}
