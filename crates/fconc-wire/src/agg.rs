//! FrankenQuarries (`franken_aggregates`) exchange types and `SeamMass` (`GATE-FQ-MASS-01`, P5A §35.4–§35.6).
//!
//! All masses cross this seam in `fconc_core::units::Mass` (micrograms, `i128`) via [`SeamMass`], retaining
//! the sibling's exact [`SourceQuantity`] and receipted [`QuantizationEvent`]s. `MassLb` is absent by design
//! (code 569). Moisture ratio conversions use the shared [`MoistureBasisBridge`] (code 570).

use crate::Json;
use crate::decode::{WireDecodeError, parse_exact_i64, parse_exact_i128, parse_strict_json};
use crate::exchange::ExactInt;
use fconc_core::blake3::{ContentHash, hash_domain};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::ConcreteTime;
use fconc_core::units::bridge;
use fconc_core::units::exact::{self, QuantizationEvent as ExactQuantizationEvent, apportion};
use fconc_core::units::measure::{FractionBasis, MoistureFraction};
use fconc_core::units::rational::{QuantizationEvent, Rational, Resolution, quantize_half_even};
use fconc_core::units::{Mass, MassBasis, Material, MoistureState, Quantity, Support};

/// Exact mass quantum counts per unit (in µg; international 1959 pound = 0.45359237 kg exact).
pub const UG_PER_KG: i128 = 1_000_000_000;
/// Exact µg per metric tonne (1,000 kg).
pub const UG_PER_METRIC_TONNE: i128 = 1_000_000_000_000;
/// Exact µg per international pound (0.45359237 kg).
pub const UG_PER_POUND: i128 = 453_592_370;
/// Exact µg per US short ton (2,000 lb).
pub const UG_PER_SHORT_TON: i128 = 907_184_740_000;

/// The four FQ seam object kinds (P5A §35.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SeamObjectKind {
    /// Delivered aggregate custody receipt.
    AggCustodyReceipt,
    /// Reference to a pinned FQ aggregate property row.
    AggPropertyRef,
    /// Aggregate commercial offer.
    AggOffer,
    /// Aggregate supply disruption or schedule event.
    AggSupplyEvent,
}

impl SeamObjectKind {
    /// Canonical wire name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AggCustodyReceipt => "AggCustodyReceipt",
            Self::AggPropertyRef => "AggPropertyRef",
            Self::AggOffer => "AggOffer",
            Self::AggSupplyEvent => "AggSupplyEvent",
        }
    }
}

/// Source mass unit preserved verbatim in [`SourceQuantity`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TonUnit {
    /// Microgram (`ug`).
    Microgram,
    /// Gram (`g`).
    Gram,
    /// Kilogram (`kg`).
    Kilogram,
    /// International pound (`lb`).
    Pound,
    /// US short ton (`st`).
    ShortTon,
    /// Metric tonne (`t`).
    MetricTonne,
}

impl TonUnit {
    /// Exact µg per 1 unit.
    #[must_use]
    pub const fn ug_per_unit(self) -> i128 {
        match self {
            Self::Microgram => 1,
            Self::Gram => 1_000_000,
            Self::Kilogram => UG_PER_KG,
            Self::Pound => UG_PER_POUND,
            Self::ShortTon => UG_PER_SHORT_TON,
            Self::MetricTonne => UG_PER_METRIC_TONNE,
        }
    }

    /// Canonical wire symbol.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Microgram => "ug",
            Self::Gram => "g",
            Self::Kilogram => "kg",
            Self::Pound => "lb",
            Self::ShortTon => "st",
            Self::MetricTonne => "t",
        }
    }

    /// Parses a wire unit symbol.
    pub fn parse(s: &str) -> Result<Self, WireDecodeError> {
        match s {
            "ug" => Ok(Self::Microgram),
            "g" => Ok(Self::Gram),
            "kg" => Ok(Self::Kilogram),
            "lb" => Ok(Self::Pound),
            "st" => Ok(Self::ShortTon),
            "t" => Ok(Self::MetricTonne),
            other => Err(WireDecodeError::refused(
                RefusalCode::RetiredMassRepresentation,
                format!("unsupported seam mass unit {other:?}"),
            )),
        }
    }
}

/// Exact rational quantity in the sibling's native unit, preserved byte for byte (`SeamMass.source`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceQuantity {
    /// Reduced numerator.
    pub value: Rational,
    /// Sibling's stated unit.
    pub unit: TonUnit,
}

impl SourceQuantity {
    /// Constructs a source quantity from exact reduced rational and unit.
    #[must_use]
    pub const fn new(value: Rational, unit: TonUnit) -> Self {
        Self { value, unit }
    }

    /// Canonical JSON projection.
    #[must_use]
    pub fn to_json(self) -> Json {
        Json::obj(vec![
            ("numerator", ExactInt(self.value.num()).to_json()),
            ("denominator", ExactInt(self.value.den()).to_json()),
            ("unit", Json::str(self.unit.as_str())),
        ])
    }

    /// Strict JSON decode (rejects unknown keys and non-canonical integers).
    pub fn from_json(value: &Json, path: &str) -> Result<Self, WireDecodeError> {
        let Json::Obj(pairs) = value else {
            return Err(WireDecodeError::verification(format!("{path}: expected object")));
        };
        const SOURCE_KEYS: [&str; 3] = ["numerator", "denominator", "unit"];
        for (k, _) in pairs {
            if !SOURCE_KEYS.contains(&k.as_str()) {
                return Err(WireDecodeError::verification(format!("{path}: unexpected key {k:?}")));
            }
        }
        let num = parse_exact_i128(
            value.get("numerator").ok_or_else(|| WireDecodeError::verification(format!("{path}: missing numerator")))?,
            &format!("{path}.numerator"),
        )?;
        let den = parse_exact_i128(
            value.get("denominator").ok_or_else(|| WireDecodeError::verification(format!("{path}: missing denominator")))?,
            &format!("{path}.denominator"),
        )?;
        let unit_str = match value.get("unit") {
            Some(Json::Str(s)) => s.as_str(),
            _ => return Err(WireDecodeError::verification(format!("{path}: missing unit string"))),
        };
        let unit = TonUnit::parse(unit_str)?;
        let rational = Rational::new(num, den).map_err(|e| WireDecodeError::refused(e.code, e.detail))?;
        Ok(Self { value: rational, unit })
    }
}

/// Canonical seam mass (`Mass` in µg) preserving exact source quantity and optional quantization receipt.
///
/// Rejects lossy pre-rounding (e.g. rounding a metric-tonne source to whole pounds, `PX-SEAM-02`) via
/// [`SeamMass::verify_no_lossy_rounding`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeamMass {
    /// Canonical µg mass with explicit material/moisture/support basis.
    pub mass: Quantity<Mass>,
    /// Sibling's exact source value and unit.
    pub source: SourceQuantity,
    /// Optional source measurement representation (e.g., `"scale:10lb"`).
    pub measurement: Option<String>,
    /// Quantization receipt when `source` does not lie exactly on the 1 µg lattice.
    pub quantization: Option<QuantizationEvent>,
}

impl SeamMass {
    /// Converts an exact sibling [`SourceQuantity`] into canonical [`SeamMass`] on the 1 µg lattice.
    ///
    /// Exact values land with `quantization: None`; values off the µg lattice (such as `1/3 st`) emit a
    /// receipted half-even [`QuantizationEvent`].
    pub fn from_source(
        source: SourceQuantity,
        basis: MassBasis,
        measurement: Option<String>,
    ) -> Result<Self, WireDecodeError> {
        let exact_ug = source
            .value
            .checked_mul(Rational::integer(source.unit.ug_per_unit()))
            .map_err(|e| WireDecodeError::refused(e.code, e.detail))?;
        if exact_ug.is_integer() {
            Ok(Self {
                mass: Quantity::from_quanta(exact_ug.num(), basis),
                source,
                measurement,
                quantization: None,
            })
        } else {
            let ev = quantize_half_even(exact_ug, Resolution { quantum: 1 })
                .map_err(|e| WireDecodeError::refused(e.code, e.detail))?;
            Ok(Self {
                mass: Quantity::from_quanta(ev.output, basis),
                source,
                measurement,
                quantization: Some(ev),
            })
        }
    }

    /// Reconstructs a `SeamMass` from an explicit µg count and source, rejecting silent lossy rounding (`PX-SEAM-02`).
    pub fn from_declared_ug(
        ug: i128,
        source: SourceQuantity,
        basis: MassBasis,
        measurement: Option<String>,
    ) -> Result<Self, WireDecodeError> {
        let expected = Self::from_source(source, basis, measurement)?;
        if expected.mass.quanta() != ug {
            return Err(WireDecodeError::refused(
                RefusalCode::RetiredMassRepresentation,
                format!(
                    "declared mass {} ug disagrees with exact source conversion {} ug (lossy intermediate rounding refused)",
                    ug,
                    expected.mass.quanta()
                ),
            ));
        }
        Ok(expected)
    }

    /// Splits `self` into `n` equal shares on the µg lattice via largest-remainder Hamilton apportionment
    /// (`fconc_core::units::exact::apportion`), ensuring every share is within 1 quantum of the exact share and
    /// all receipts conserve the exact total with zero net residual (`FX-FQ-MASS-02`).
    pub fn split_equal(&self, n: usize) -> Result<(Vec<Quantity<Mass>>, Vec<ExactQuantizationEvent>), WireDecodeError> {
        if n == 0 {
            return Err(WireDecodeError::verification("split count must be >= 1"));
        }
        let n_i128 = i128::try_from(n).map_err(|_| WireDecodeError::verification("split count overflow"))?;
        let weight = exact::Rational::new(1, n_i128).map_err(|e| {
            WireDecodeError::refused(e.refusal_code(), format!("split weight: {e}"))
        })?;
        let weights: Vec<(String, exact::Rational)> = (0..n).map(|idx| (format!("part-{idx:06}"), weight)).collect();
        let parts = apportion(self.mass.quanta(), &weights, "SeamMass::split_equal").map_err(|e| {
            WireDecodeError::refused(e.refusal_code(), format!("split apportion: {e}"))
        })?;
        let mut shares = Vec::with_capacity(n);
        let mut events = Vec::with_capacity(n);
        for part in parts {
            shares.push(Quantity::from_quanta(part.event.output, self.mass.basis().clone()));
            events.push(part.event);
        }
        Ok((shares, events))
    }

    /// Canonical JSON projection (mass in µg as canonical decimal string + exact source).
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("mass_ug", ExactInt(self.mass.quanta()).to_json()),
            ("source", self.source.to_json()),
            ("measurement", self.measurement.as_deref().map_or(Json::Null, Json::str)),
            ("quantized", Json::Bool(self.quantization.is_some())),
        ])
    }
}

/// Water term carried on an FQ custody receipt: either an explicit water mass or a moisture ratio.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WaterTerm {
    /// Explicit water mass (cannot be fed into [`MoistureBasisBridge`]; refuses code 570).
    Mass(Box<SeamMass>),
    /// Dimensionless moisture fraction on wet or dry basis.
    Ratio(MoistureFraction),
}

/// Shared moisture ratio bridge (`ADR-FQ-03`, `FX-FQ-MOIST-01`): converts ratios only, refusing code 570
/// on out-of-domain inputs (`m_w >= 1`, `m_w < 0`, `m_d < 0`) or when applied to a [`WaterTerm::Mass`].
pub struct MoistureBasisBridge;

impl MoistureBasisBridge {
    /// Converts a [`WaterTerm`] between wet and dry moisture ratio bases; refuses code 570 on mass inputs or
    /// invalid ratio domains.
    pub fn convert(term: &WaterTerm, to: FractionBasis) -> Result<MoistureFraction, WireDecodeError> {
        let frac = match term {
            WaterTerm::Mass(_) => {
                return Err(WireDecodeError::refused(
                    RefusalCode::MoistureRatioDomain,
                    "MoistureBasisBridge converts dimensionless ratios only, never masses",
                ));
            }
            WaterTerm::Ratio(f) => *f,
        };
        if frac.value.num() < 0 {
            return Err(WireDecodeError::refused(
                RefusalCode::MoistureRatioDomain,
                format!("moisture ratio {} cannot be negative", frac.value),
            ));
        }
        if frac.basis == FractionBasis::WetBasis && frac.value.num() >= frac.value.den() {
            return Err(WireDecodeError::refused(
                RefusalCode::MoistureRatioDomain,
                format!("wet-basis moisture ratio {} must be strictly below 1", frac.value),
            ));
        }
        bridge::moisture_fraction(frac, to).map_err(|e| WireDecodeError::refused(RefusalCode::MoistureRatioDomain, e.detail))
    }
}

/// Reference to a pinned FQ aggregate property row (`AggPropertyRef`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AggPropertyRef {
    /// Stable pack row identifier.
    pub row_id: String,
    /// Pinned pack digest.
    pub pack_digest: ContentHash,
}

impl AggPropertyRef {
    /// Canonical JSON projection.
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("kind", Json::str(SeamObjectKind::AggPropertyRef.as_str())),
            ("row_id", Json::str(&self.row_id)),
            ("pack_digest", Json::str(&self.pack_digest.to_hex())),
        ])
    }
}

/// Delivered aggregate custody receipt crossing the FQ → FC seam (`AggCustodyReceipt`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AggCustodyReceipt {
    /// Receipt identifier.
    pub receipt_id: String,
    /// Reference to the aggregate product's properties.
    pub property_ref: AggPropertyRef,
    /// Delivered mass in canonical `SeamMass` (µg, never `MassLb`).
    pub delivered: SeamMass,
    /// Delivered moisture or water term.
    pub water: WaterTerm,
    /// Mapped occurrence timestamp (`ConcreteTime` in µs).
    pub occurred_at: ConcreteTime,
    /// Registered bridge id used for basis alignment.
    pub bridge_id: String,
}

impl AggCustodyReceipt {
    /// Canonical JSON projection.
    #[must_use]
    pub fn to_json(&self) -> Json {
        let water_json = match &self.water {
            WaterTerm::Mass(m) => Json::obj(vec![("kind", Json::str("Mass")), ("mass", m.to_json())]),
            WaterTerm::Ratio(r) => Json::obj(vec![
                ("kind", Json::str("Ratio")),
                ("numerator", ExactInt(r.value.num()).to_json()),
                ("denominator", ExactInt(r.value.den()).to_json()),
                (
                    "basis",
                    Json::str(match r.basis {
                        FractionBasis::DryBasis => "DryBasis",
                        FractionBasis::WetBasis => "WetBasis",
                    }),
                ),
            ]),
        };
        Json::obj(vec![
            ("kind", Json::str(SeamObjectKind::AggCustodyReceipt.as_str())),
            ("receipt_id", Json::str(&self.receipt_id)),
            ("property_ref", self.property_ref.to_json()),
            ("delivered", self.delivered.to_json()),
            ("water", water_json),
            ("occurred_at_us", ExactInt(i128::from(self.occurred_at.micros())).to_json()),
            ("bridge_id", Json::str(&self.bridge_id)),
        ])
    }

    /// Decodes a receipt JSON string, enforcing canonical µg strings and rejecting `MassLb`, unknown keys,
    /// invalid moisture ratio domains, or lossy rounding.
    pub fn decode_json(raw: &str, support: Support) -> Result<Self, WireDecodeError> {
        let parsed = parse_strict_json(raw)?;
        let Json::Obj(pairs) = &parsed else {
            return Err(WireDecodeError::verification("AggCustodyReceipt must be a JSON object"));
        };
        if has_forbidden_mass_key(&parsed) {
            return Err(WireDecodeError::refused(
                RefusalCode::RetiredMassRepresentation,
                "AggCustodyReceipt carries retired MassLb field",
            ));
        }
        const ALLOWED_RECEIPT_KEYS: [&str; 7] = [
            "kind",
            "receipt_id",
            "property_ref",
            "delivered",
            "water",
            "occurred_at_us",
            "bridge_id",
        ];
        for (k, _) in pairs {
            if !ALLOWED_RECEIPT_KEYS.contains(&k.as_str()) {
                return Err(WireDecodeError::verification(format!(
                    "AggCustodyReceipt: unexpected key {k:?}"
                )));
            }
        }
        match parsed.get("kind") {
            Some(Json::Str(k)) if k == SeamObjectKind::AggCustodyReceipt.as_str() => {}
            Some(Json::Str(other)) => {
                return Err(WireDecodeError::verification(format!(
                    "AggCustodyReceipt.kind mismatch: expected AggCustodyReceipt, got {other:?}"
                )));
            }
            _ => {
                return Err(WireDecodeError::refused(
                    RefusalCode::AdapterFieldMissing,
                    "missing AggCustodyReceipt.kind",
                ));
            }
        }
        let receipt_id = match parsed.get("receipt_id") {
            Some(Json::Str(s)) if !s.is_empty() => s.clone(),
            _ => return Err(WireDecodeError::refused(RefusalCode::AdapterFieldMissing, "missing receipt_id")),
        };
        let prop = parsed
            .get("property_ref")
            .ok_or_else(|| WireDecodeError::refused(RefusalCode::AdapterFieldMissing, "missing property_ref"))?;
        let Json::Obj(prop_pairs) = prop else {
            return Err(WireDecodeError::refused(RefusalCode::AggPropertyRefUnresolved, "property_ref must be an object"));
        };
        for (k, _) in prop_pairs {
            if !matches!(k.as_str(), "kind" | "row_id" | "pack_digest") {
                return Err(WireDecodeError::verification(format!("property_ref: unexpected key {k:?}")));
            }
        }
        if let Some(kind_v) = prop.get("kind")
            && kind_v != &Json::str(SeamObjectKind::AggPropertyRef.as_str())
        {
            return Err(WireDecodeError::verification("property_ref.kind must be AggPropertyRef"));
        }
        let row_id = match prop.get("row_id") {
            Some(Json::Str(s)) if !s.is_empty() => s.clone(),
            _ => return Err(WireDecodeError::refused(RefusalCode::AggPropertyRefUnresolved, "missing property_ref.row_id")),
        };
        let pack_hex = match prop.get("pack_digest") {
            Some(Json::Str(s)) => s.as_str(),
            _ => return Err(WireDecodeError::refused(RefusalCode::AggPropertyRefUnresolved, "missing property_ref.pack_digest")),
        };
        let pack_digest = ContentHash::from_hex(pack_hex).ok_or_else(|| {
            WireDecodeError::refused(RefusalCode::AggPropertyRefUnresolved, "invalid property_ref.pack_digest hex")
        })?;
        let deliv = parsed
            .get("delivered")
            .ok_or_else(|| WireDecodeError::refused(RefusalCode::AdapterFieldMissing, "missing delivered"))?;
        let Json::Obj(deliv_pairs) = deliv else {
            return Err(WireDecodeError::verification("delivered must be a JSON object"));
        };
        for (k, _) in deliv_pairs {
            if !matches!(k.as_str(), "mass_ug" | "source" | "measurement" | "quantized") {
                return Err(WireDecodeError::verification(format!("delivered: unexpected key {k:?}")));
            }
        }
        let ug = parse_exact_i128(
            deliv.get("mass_ug").ok_or_else(|| WireDecodeError::refused(RefusalCode::AdapterFieldMissing, "missing mass_ug"))?,
            "delivered.mass_ug",
        )?;
        let source = SourceQuantity::from_json(
            deliv.get("source").ok_or_else(|| WireDecodeError::refused(RefusalCode::AdapterFieldMissing, "missing source"))?,
            "delivered.source",
        )?;
        let measurement = match deliv.get("measurement") {
            Some(Json::Str(s)) => Some(s.clone()),
            Some(Json::Null) | None => None,
            _ => return Err(WireDecodeError::verification("delivered.measurement must be string or null")),
        };
        let basis = MassBasis::new(Material::Aggregate, MoistureState::AsBatched, support)
            .map_err(|e| WireDecodeError::refused(e.code, e.detail))?;
        let delivered = SeamMass::from_declared_ug(ug, source, basis, measurement)?;
        if let Some(q_val) = deliv.get("quantized") {
            match q_val {
                Json::Bool(b) if *b == delivered.quantization.is_some() => {}
                Json::Bool(_) => {
                    return Err(WireDecodeError::refused(
                        RefusalCode::RetiredMassRepresentation,
                        "delivered.quantized flag disagrees with source lattice exactness",
                    ));
                }
                _ => return Err(WireDecodeError::verification("delivered.quantized must be a boolean")),
            }
        }
        let occurred_us = parse_exact_i64(
            parsed.get("occurred_at_us").ok_or_else(|| WireDecodeError::refused(RefusalCode::AdapterFieldMissing, "missing occurred_at_us"))?,
            "occurred_at_us",
        )?;
        let bridge_id = match parsed.get("bridge_id") {
            Some(Json::Str(s)) if !s.is_empty() => s.clone(),
            _ => return Err(WireDecodeError::refused(RefusalCode::AdapterFieldMissing, "missing bridge_id")),
        };
        let water_obj = parsed
            .get("water")
            .ok_or_else(|| WireDecodeError::refused(RefusalCode::AdapterFieldMissing, "missing water"))?;
        let Json::Obj(water_pairs) = water_obj else {
            return Err(WireDecodeError::verification("water must be a JSON object"));
        };
        let water = match water_obj.get("kind") {
            Some(Json::Str(k)) if k == "Ratio" => {
                for (wk, _) in water_pairs {
                    if !matches!(wk.as_str(), "kind" | "numerator" | "denominator" | "basis") {
                        return Err(WireDecodeError::verification(format!("water: unexpected key {wk:?}")));
                    }
                }
                let n = parse_exact_i128(
                    water_obj.get("numerator").ok_or_else(|| WireDecodeError::verification("water.numerator missing"))?,
                    "water.numerator",
                )?;
                let d = parse_exact_i128(
                    water_obj.get("denominator").ok_or_else(|| WireDecodeError::verification("water.denominator missing"))?,
                    "water.denominator",
                )?;
                let b = match water_obj.get("basis") {
                    Some(Json::Str(s)) if s == "DryBasis" => FractionBasis::DryBasis,
                    Some(Json::Str(s)) if s == "WetBasis" => FractionBasis::WetBasis,
                    _ => return Err(WireDecodeError::refused(RefusalCode::MoistureRatioDomain, "invalid water.basis")),
                };
                let r = Rational::new(n, d).map_err(|e| WireDecodeError::refused(e.code, e.detail))?;
                if r < Rational::ZERO || (b == FractionBasis::WetBasis && r >= Rational::ONE) {
                    return Err(WireDecodeError::refused(
                        RefusalCode::MoistureRatioDomain,
                        format!("moisture ratio {r} outside valid {b:?} domain"),
                    ));
                }
                WaterTerm::Ratio(MoistureFraction { value: r, basis: b })
            }
            Some(Json::Str(k)) if k == "Mass" => {
                for (wk, _) in water_pairs {
                    if !matches!(wk.as_str(), "kind" | "mass") {
                        return Err(WireDecodeError::verification(format!("water: unexpected key {wk:?}")));
                    }
                }
                let mobj = water_obj.get("mass").ok_or_else(|| WireDecodeError::verification("water.mass missing"))?;
                let Json::Obj(mpairs) = mobj else {
                    return Err(WireDecodeError::verification("water.mass must be a JSON object"));
                };
                for (mk, _) in mpairs {
                    if !matches!(mk.as_str(), "mass_ug" | "source" | "measurement" | "quantized") {
                        return Err(WireDecodeError::verification(format!("water.mass: unexpected key {mk:?}")));
                    }
                }
                let w_ug = parse_exact_i128(
                    mobj.get("mass_ug").ok_or_else(|| WireDecodeError::verification("water.mass.mass_ug missing"))?,
                    "water.mass.mass_ug",
                )?;
                let w_src = SourceQuantity::from_json(
                    mobj.get("source").ok_or_else(|| WireDecodeError::verification("water.mass.source missing"))?,
                    "water.mass.source",
                )?;
                let w_meas = match mobj.get("measurement") {
                    Some(Json::Str(s)) => Some(s.clone()),
                    Some(Json::Null) | None => None,
                    _ => return Err(WireDecodeError::verification("water.mass.measurement must be string or null")),
                };
                let w_basis = MassBasis::new(Material::Water, MoistureState::AsBatched, support)
                    .map_err(|e| WireDecodeError::refused(e.code, e.detail))?;
                let water_mass = SeamMass::from_declared_ug(w_ug, w_src, w_basis, w_meas)?;
                if let Some(q_val) = mobj.get("quantized") {
                    match q_val {
                        Json::Bool(b) if *b == water_mass.quantization.is_some() => {}
                        Json::Bool(_) => {
                            return Err(WireDecodeError::refused(
                                RefusalCode::RetiredMassRepresentation,
                                "water.mass.quantized flag disagrees with source lattice exactness",
                            ));
                        }
                        _ => return Err(WireDecodeError::verification("water.mass.quantized must be a boolean")),
                    }
                }
                WaterTerm::Mass(Box::new(water_mass))
            }
            _ => return Err(WireDecodeError::verification("water.kind must be Ratio or Mass")),
        };
        Ok(Self {
            receipt_id,
            property_ref: AggPropertyRef { row_id, pack_digest },
            delivered,
            water,
            occurred_at: ConcreteTime::from_micros(occurred_us),
            bridge_id,
        })
    }
}

fn has_forbidden_mass_key(value: &Json) -> bool {
    match value {
        Json::Obj(pairs) => pairs.iter().any(|(k, v)| {
            let lower = k.to_ascii_lowercase();
            lower == "mass_lb" || lower == "masslb" || has_forbidden_mass_key(v)
        }),
        Json::Arr(items) => items.iter().any(has_forbidden_mass_key),
        _ => false,
    }
}

/// Aggregate commercial offer crossing the FQ → FC seam (`AggOffer`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AggOffer {
    /// Offer identifier.
    pub offer_id: String,
    /// Reference to the offered aggregate product.
    pub property_ref: AggPropertyRef,
    /// Offered mass quantity.
    pub quantity: SeamMass,
    /// Unit price in minor currency quanta (canonical integer).
    pub price_minor_per_unit: ExactInt,
    /// Offer expiry instant.
    pub valid_until: ConcreteTime,
}

/// Aggregate supply event crossing the FQ → FC seam (`AggSupplyEvent`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AggSupplyEvent {
    /// Event identifier.
    pub event_id: String,
    /// Affected aggregate product.
    pub property_ref: AggPropertyRef,
    /// Signed mass delta on the canonical µg lattice.
    pub mass_delta: SeamMass,
    /// Occurrence instant.
    pub occurred_at: ConcreteTime,
}

/// Provenance attached to every aggregate value held locally under [`SeamMode::Copied`] (`KILL-FQ-BYREF`, P5A §35.8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CopiedProvenance {
    /// Sibling revisions exist but their IDs churned; values are copied with sibling revision and row provenance.
    CopiedFrom {
        /// Sibling revision identifier (e.g. git commit SHA).
        sibling_rev: String,
        /// Row identifier in the sibling corpus.
        row: String,
    },
    /// No sibling code exists by M3; values enter from FC's own evidence with no sibling references.
    FcSourced {
        /// Evidence source identifier (e.g. supplier submittal or public dataset).
        source: String,
        /// Receipt digest authenticating the local evidence entry.
        receipt: ContentHash,
    },
}

impl CopiedProvenance {
    /// Validates that provenance fields are non-empty and non-zero.
    ///
    /// # Errors
    /// Refuses `FCONC-REF-560` if required provenance identifiers are empty or all-zero.
    pub fn validate(&self) -> Result<(), WireDecodeError> {
        match self {
            Self::CopiedFrom { sibling_rev, row } => {
                if sibling_rev.trim().is_empty() || row.trim().is_empty() {
                    return Err(WireDecodeError::refused(
                        RefusalCode::AggSchemaDrift,
                        "CopiedFrom provenance requires non-empty sibling_rev and row",
                    ));
                }
            }
            Self::FcSourced { source, receipt } => {
                if source.trim().is_empty() || *receipt == ContentHash([0u8; 32]) {
                    return Err(WireDecodeError::refused(
                        RefusalCode::AggSchemaDrift,
                        "FcSourced provenance requires non-empty source and non-zero receipt digest",
                    ));
                }
            }
        }
        Ok(())
    }

    /// Canonical JSON projection.
    #[must_use]
    pub fn to_json(&self) -> Json {
        match self {
            Self::CopiedFrom { sibling_rev, row } => Json::obj(vec![
                ("kind", Json::str("CopiedFrom")),
                ("sibling_rev", Json::str(sibling_rev)),
                ("row", Json::str(row)),
            ]),
            Self::FcSourced { source, receipt } => Json::obj(vec![
                ("kind", Json::str("FcSourced")),
                ("source", Json::str(source)),
                ("receipt", Json::str(&receipt.to_hex())),
            ]),
        }
    }
}

/// FQ seam operating mode (`KILL-FQ-BYREF`, P5A §35.8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SeamMode {
    /// Normal mode: FC resolves sibling properties via [`AggPropertyRef`].
    ByReference,
    /// Fallback mode after `KILL-FQ-BYREF`: values are held locally in `cemdb/agg/` with explicit provenance.
    Copied(CopiedProvenance),
}

/// One field entry in FC's compiled FQ seam schema copy (`GATE-FQ-IFACE-00`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FqSchemaField {
    /// Field name.
    pub name: &'static str,
    /// Canonical type spelling.
    pub ty: &'static str,
}

/// One object schema in FC's compiled FQ seam schema copy (`GATE-FQ-IFACE-00`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FqObjectSchema {
    /// Object or supporting seam type name.
    pub name: &'static str,
    /// Ordered field declarations.
    pub fields: &'static [FqSchemaField],
}

/// Compiled M0 FQ seam schema copy (`fconc-wire::agg`, diffed by `GATE-FQ-IFACE-00` / `check-fq-schema`).
pub const FQ_SCHEMA_COPY: &[FqObjectSchema] = &[
    FqObjectSchema {
        name: "AggCustodyReceipt",
        fields: &[
            FqSchemaField { name: "receipt_id", ty: "String" },
            FqSchemaField { name: "property_ref", ty: "AggPropertyRef" },
            FqSchemaField { name: "delivered", ty: "SeamMass" },
            FqSchemaField { name: "water", ty: "WaterTerm" },
            FqSchemaField { name: "occurred_at", ty: "ConcreteTime" },
            FqSchemaField { name: "bridge_id", ty: "String" },
        ],
    },
    FqObjectSchema {
        name: "AggPropertyRef",
        fields: &[
            FqSchemaField { name: "row_id", ty: "String" },
            FqSchemaField { name: "pack_digest", ty: "ContentHash" },
        ],
    },
    FqObjectSchema {
        name: "AggOffer",
        fields: &[
            FqSchemaField { name: "offer_id", ty: "String" },
            FqSchemaField { name: "property_ref", ty: "AggPropertyRef" },
            FqSchemaField { name: "quantity", ty: "SeamMass" },
            FqSchemaField { name: "price_minor_per_unit", ty: "ExactInt" },
            FqSchemaField { name: "valid_until", ty: "ConcreteTime" },
        ],
    },
    FqObjectSchema {
        name: "AggSupplyEvent",
        fields: &[
            FqSchemaField { name: "event_id", ty: "String" },
            FqSchemaField { name: "property_ref", ty: "AggPropertyRef" },
            FqSchemaField { name: "mass_delta", ty: "SeamMass" },
            FqSchemaField { name: "occurred_at", ty: "ConcreteTime" },
        ],
    },
    FqObjectSchema {
        name: "SeamMass",
        fields: &[
            FqSchemaField { name: "mass", ty: "Quantity<Mass>" },
            FqSchemaField { name: "source", ty: "SourceQuantity" },
            FqSchemaField { name: "measurement", ty: "Option<String>" },
            FqSchemaField { name: "quantization", ty: "Option<QuantizationEvent>" },
        ],
    },
    FqObjectSchema {
        name: "WaterTerm",
        fields: &[
            FqSchemaField { name: "Mass", ty: "Box<SeamMass>" },
            FqSchemaField { name: "Ratio", ty: "MoistureFraction" },
        ],
    },
];

/// Canonical JSON representation of [`FQ_SCHEMA_COPY`].
#[must_use]
pub fn fq_schema_manifest_json() -> Json {
    Json::obj(vec![(
        "objects",
        Json::Arr(
            FQ_SCHEMA_COPY
                .iter()
                .map(|obj| {
                    Json::obj(vec![
                        ("name", Json::str(obj.name)),
                        (
                            "fields",
                            Json::Arr(
                                obj.fields
                                    .iter()
                                    .map(|f| Json::obj(vec![("name", Json::str(f.name)), ("type", Json::str(f.ty))]))
                                    .collect(),
                            ),
                        ),
                    ])
                })
                .collect(),
        ),
    )])
}

/// Domain-separated BLAKE3 digest of FC's compiled FQ seam schema copy (`GATE-FQ-IFACE-00`).
#[must_use]
pub fn fq_schema_digest() -> ContentHash {
    hash_domain("org.frankenconcrete.fq-schema-copy.v1", fq_schema_manifest_json().encode().as_bytes())
}

/// One field-level drift entry reported by [`diff_fq_schema`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FqFieldDrift {
    /// Affected object name.
    pub object: String,
    /// Affected field name (or `"*"` for object-level mismatch).
    pub field: String,
    /// Drift category (`missing_object`, `extra_object`, `missing_field`, `extra_field`, `type_changed`, `forbidden_mass_lb`).
    pub kind: &'static str,
    /// Human-readable field-level detail.
    pub detail: String,
}

/// Compares FC's compiled [`FQ_SCHEMA_COPY`] against a pinned object/field table (`GATE-FQ-IFACE-00`).
///
/// # Errors
/// Returns `FCONC-REF-560` (`AggSchemaDrift`, exit 8) plus every field-level drift entry when the schemas differ
/// or any field names the retired `MassLb` representation.
pub fn diff_fq_schema(pinned: &[(String, Vec<(String, String)>)]) -> Result<(), (WireDecodeError, Vec<FqFieldDrift>)> {
    let mut diffs = Vec::new();
    let mut seen_objects = std::collections::BTreeSet::new();
    for (pin_obj, pin_fields) in pinned {
        if !seen_objects.insert(pin_obj.as_str()) {
            diffs.push(FqFieldDrift {
                object: pin_obj.clone(),
                field: "*".to_owned(),
                kind: "duplicate_object",
                detail: format!("pinned object {pin_obj} is declared more than once"),
            });
        }
        let mut seen_fields = std::collections::BTreeSet::new();
        for (pin_name, _) in pin_fields {
            if !seen_fields.insert(pin_name.as_str()) {
                diffs.push(FqFieldDrift {
                    object: pin_obj.clone(),
                    field: pin_name.clone(),
                    kind: "duplicate_field",
                    detail: format!("pinned field {pin_obj}.{pin_name} is declared more than once"),
                });
            }
        }
    }
    for obj in FQ_SCHEMA_COPY {
        for f in obj.fields {
            if f.name.eq_ignore_ascii_case("mass_lb") || f.ty.contains("MassLb") {
                diffs.push(FqFieldDrift {
                    object: obj.name.to_owned(),
                    field: f.name.to_owned(),
                    kind: "forbidden_mass_lb",
                    detail: format!("compiled field {}.{} references retired MassLb ({})", obj.name, f.name, f.ty),
                });
            }
        }
        match pinned.iter().find(|(name, _)| name == obj.name) {
            None => diffs.push(FqFieldDrift {
                object: obj.name.to_owned(),
                field: "*".to_owned(),
                kind: "extra_object",
                detail: format!("compiled object {} is absent from pinned schema table", obj.name),
            }),
            Some((_, pin_fields)) => {
                for f in obj.fields {
                    match pin_fields.iter().find(|(n, _)| n == f.name) {
                        None => diffs.push(FqFieldDrift {
                            object: obj.name.to_owned(),
                            field: f.name.to_owned(),
                            kind: "extra_field",
                            detail: format!("compiled field {}.{} ({}) is absent from pin", obj.name, f.name, f.ty),
                        }),
                        Some((_, pin_ty)) if pin_ty != f.ty => diffs.push(FqFieldDrift {
                            object: obj.name.to_owned(),
                            field: f.name.to_owned(),
                            kind: "type_changed",
                            detail: format!("field {}.{} has compiled type {} vs pinned {}", obj.name, f.name, f.ty, pin_ty),
                        }),
                        Some(_) => {}
                    }
                }
                for (pin_name, pin_ty) in pin_fields {
                    if pin_name.eq_ignore_ascii_case("mass_lb") || pin_ty.contains("MassLb") {
                        diffs.push(FqFieldDrift {
                            object: obj.name.to_owned(),
                            field: pin_name.clone(),
                            kind: "forbidden_mass_lb",
                            detail: format!("pinned field {}.{pin_name} references retired MassLb ({pin_ty})", obj.name),
                        });
                    }
                    if !obj.fields.iter().any(|f| f.name == pin_name) {
                        diffs.push(FqFieldDrift {
                            object: obj.name.to_owned(),
                            field: pin_name.clone(),
                            kind: "missing_field",
                            detail: format!("pinned field {}.{pin_name} ({pin_ty}) is absent from compiled copy", obj.name),
                        });
                    }
                }
            }
        }
    }
    for (pin_obj, _) in pinned {
        if !FQ_SCHEMA_COPY.iter().any(|o| o.name == pin_obj) {
            diffs.push(FqFieldDrift {
                object: pin_obj.clone(),
                field: "*".to_owned(),
                kind: "missing_object",
                detail: format!("pinned object {pin_obj} is absent from compiled FQ_SCHEMA_COPY"),
            });
        }
    }
    if diffs.is_empty() {
        Ok(())
    } else {
        Err((
            WireDecodeError::refused(
                RefusalCode::AggSchemaDrift,
                format!("FQ schema copy drifted from pinned table ({} field-level differences)", diffs.len()),
            ),
            diffs,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fconc_core::blake3::hash_bytes;
    use fconc_core::units::{Spatial, Temporal};

    fn agg_basis() -> MassBasis {
        MassBasis::new(
            Material::Aggregate,
            MoistureState::AsBatched,
            Support { spatial: Spatial::Load, temporal: Temporal::Instant },
        )
        .unwrap()
    }

    #[test]
    fn fx_fq_mass_01_round_trips_sub_pound_and_billion_short_tons() {
        let cases = [
            (SourceQuantity::new(Rational::integer(1), TonUnit::Microgram), 1i128),
            (SourceQuantity::new(Rational::integer(1), TonUnit::Gram), 1_000_000),
            (SourceQuantity::new(Rational::new(1, 2).unwrap(), TonUnit::Pound), UG_PER_POUND / 2),
            (SourceQuantity::new(Rational::integer(1), TonUnit::Kilogram), UG_PER_KG),
            (SourceQuantity::new(Rational::integer(1), TonUnit::MetricTonne), UG_PER_METRIC_TONNE),
            (SourceQuantity::new(Rational::integer(1_000_000_000), TonUnit::ShortTon), 907_184_740_000_000_000_000),
        ];
        for (src, want_ug) in cases {
            let sm = SeamMass::from_source(src, agg_basis(), None).unwrap();
            assert_eq!(sm.mass.quanta(), want_ug);
            assert!(sm.quantization.is_none());
            // Exceeds u64::MAX for 10^9 st without precision loss.
            if src.unit == TonUnit::ShortTon {
                assert!(sm.mass.quanta() > i128::from(u64::MAX));
            }
            let rt = SourceQuantity::from_json(&sm.source.to_json(), "source").unwrap();
            assert_eq!(rt, src);
        }
    }

    #[test]
    fn fx_fq_mass_02_third_short_ton_and_three_way_ug_split_conserve_total() {
        // 1/3 st lands off the µg lattice and emits a QuantizationEvent.
        let third_st = SourceQuantity::new(Rational::new(1, 3).unwrap(), TonUnit::ShortTon);
        let sm = SeamMass::from_source(third_st, agg_basis(), None).unwrap();
        assert!(sm.quantization.is_some());

        // 1 µg three-way split emits QuantizationEvents and sums strictly to 1 µg.
        let one_ug = SeamMass::from_source(SourceQuantity::new(Rational::integer(1), TonUnit::Microgram), agg_basis(), None).unwrap();
        let (shares, events) = one_ug.split_equal(3).unwrap();
        assert_eq!(shares.len(), 3);
        assert!(!events.is_empty());
        let sum: i128 = shares.iter().map(Quantity::quanta).sum();
        assert_eq!(sum, 1);
    }

    #[test]
    fn fx_fq_moist_01_wet_dry_round_trip_and_570_refusals() {
        let dry = MoistureFraction { value: Rational::new(1, 20).unwrap(), basis: FractionBasis::DryBasis };
        let wet = MoistureBasisBridge::convert(&WaterTerm::Ratio(dry), FractionBasis::WetBasis).unwrap();
        assert_eq!(wet.value, Rational::new(1, 21).unwrap());
        let back = MoistureBasisBridge::convert(&WaterTerm::Ratio(wet), FractionBasis::DryBasis).unwrap();
        assert_eq!(back, dry);

        // m_w = 1 refuses 570.
        let mw1 = WaterTerm::Ratio(MoistureFraction { value: Rational::ONE, basis: FractionBasis::WetBasis });
        assert_eq!(MoistureBasisBridge::convert(&mw1, FractionBasis::DryBasis).unwrap_err().refusal, Some(RefusalCode::MoistureRatioDomain));
        // m_w < 0 refuses 570.
        let mw_neg = WaterTerm::Ratio(MoistureFraction { value: Rational::new(-1, 100).unwrap(), basis: FractionBasis::WetBasis });
        assert_eq!(MoistureBasisBridge::convert(&mw_neg, FractionBasis::DryBasis).unwrap_err().refusal, Some(RefusalCode::MoistureRatioDomain));
        // Ratio bridge applied to a mass refuses 570.
        let water_mass = WaterTerm::Mass(Box::new(SeamMass::from_source(SourceQuantity::new(Rational::integer(10), TonUnit::Kilogram), agg_basis(), None).unwrap()));
        assert_eq!(MoistureBasisBridge::convert(&water_mass, FractionBasis::DryBasis).unwrap_err().refusal, Some(RefusalCode::MoistureRatioDomain));
    }

    #[test]
    fn fx_fq_cons_01_and_px_seam_02_lossy_pound_rounding_refused() {
        let support = Support { spatial: Spatial::Load, temporal: Temporal::Instant };
        // Dispatch 20 metric tonnes -> silo receipt -> return 3 metric tonnes -> residual == 0.
        let dispatched = SeamMass::from_source(SourceQuantity::new(Rational::integer(20), TonUnit::MetricTonne), agg_basis(), None).unwrap();
        let receipt = AggCustodyReceipt {
            receipt_id: "FQ-REC-001".to_owned(),
            property_ref: AggPropertyRef { row_id: "AGG-57".to_owned(), pack_digest: hash_bytes(b"pack-v1") },
            delivered: dispatched.clone(),
            water: WaterTerm::Ratio(MoistureFraction { value: Rational::new(3, 100).unwrap(), basis: FractionBasis::DryBasis }),
            occurred_at: ConcreteTime::from_micros(1_796_000_000_000_000),
            bridge_id: "exact-st-t".to_owned(),
        };
        let encoded = receipt.to_json().encode();
        let decoded = AggCustodyReceipt::decode_json(&encoded, support).unwrap();
        assert_eq!(decoded.delivered.mass.quanta(), dispatched.mass.quanta());
        let returned = SeamMass::from_source(SourceQuantity::new(Rational::integer(3), TonUnit::MetricTonne), agg_basis(), None).unwrap();
        let net_silo = decoded.delivered.mass.quanta() - returned.mass.quanta();
        assert_eq!(net_silo + returned.mass.quanta() - dispatched.mass.quanta(), 0);

        // PX-SEAM-02: rounding a metric-tonne source (1 t = 2204.62262... lb) to whole pounds (2205 lb) refuses 569.
        let rounded_to_2205_lb_ug = 2205 * UG_PER_POUND;
        let px = SeamMass::from_declared_ug(
            rounded_to_2205_lb_ug,
            SourceQuantity::new(Rational::integer(1), TonUnit::MetricTonne),
            agg_basis(),
            None,
        );
        assert_eq!(px.unwrap_err().refusal, Some(RefusalCode::RetiredMassRepresentation));
    }
}
