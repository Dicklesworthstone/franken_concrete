//! `FMT-QTY-1` and `FMT-QUANT-1`: the exact bytes, every word both ways, and each form that is refused.

use fconc_core::refusal::RefusalCode;
use fconc_core::units::bridge;
use fconc_core::units::measure::{FractionBasis, MoistureFraction};
use fconc_core::units::rational::{Rational, Resolution};
use fconc_wire::Json;
use fconc_wire::quantity::{AnyQuantity, receipt};

const SAND: &str = include_str!("../../../fixtures/units/ssd_sand.json");
const KILN: &str = include_str!("../../../fixtures/units/kiln_co2.json");
const SAND_BYTES: &str = r#"{"q":"589670081000","dim":"mass","unit":"ug","basis":{"material":"Aggregate","moisture":"Ssd","support":{"spatial":"Load","temporal":"Instant"},"co2":null}}"#;
const KILN_BYTES: &str = r#"{"q":"861000000000000000","dim":"mass","unit":"ug","basis":{"material":"Co2","moisture":"OvenDry","support":{"spatial":"Facility","temporal":"Period"},"co2":{"origin":{"kind":"Mixed","shares":[{"origin":{"kind":"Process","source":"RawCarbonate"},"share":{"numerator":"3","denominator":"5"}},{"origin":{"kind":"FossilFuel"},"share":{"numerator":"2","denominator":"5"}}]},"boundary":{"kind":"FacilityGhgrp","edition":"2024"},"denominator":"FacilityYear","method":"Cems"}}}"#;
const VOLUME: &str = r#"{"q":"6116438863872","dim":"volume","unit":"1e-12m3","basis":{"material":"Concrete","origin":"Reported","support":{"spatial":"Load","temporal":"Instant"}}}"#;
const ENERGY: &str = r#"{"q":"360000000000000","dim":"energy","unit":"1e-8J","basis":{"heating_value":"NotApplicable","support":{"spatial":"Plant","temporal":"Period"}}}"#;

/// `source` with one piece of its text changed.
fn with(source: &str, old: &str, new: &str) -> String {
    assert_eq!(source.matches(old).count(), 1, "{old} in {source}");
    source.replace(old, new)
}

fn same(source: &str) -> AnyQuantity {
    let found = AnyQuantity::decode(source).unwrap_or_else(|error| panic!("{error}: {source}"));
    assert_eq!(found.to_json().encode(), source);
    assert_eq!(AnyQuantity::from_json(&found.to_json()).unwrap(), found);
    found
}

fn refused(source: &str) -> (Option<RefusalCode>, u8, String) {
    let error = AnyQuantity::decode(source).expect_err(source);
    (error.refusal, error.exit, error.detail)
}

#[test]
fn the_bytes_are_these_and_reading_them_changes_nothing() {
    assert_eq!(AnyQuantity::decode(SAND).unwrap().to_json().encode(), SAND_BYTES);
    assert_eq!(AnyQuantity::decode(KILN).unwrap().to_json().encode(), KILN_BYTES);
    let sand = same(SAND_BYTES);
    assert_eq!((sand.dimension(), sand.quantum(), sand.quanta()), ("mass", "ug", 589_670_081_000));
    assert_eq!(sand.to_units("lb").unwrap(), Rational::integer(1_300));
    assert_eq!(same(VOLUME).to_units("yd3").unwrap(), Rational::integer(8));
    assert_eq!(same(ENERGY).to_units("kWh").unwrap(), Rational::integer(1));
    assert_eq!(same(KILN_BYTES).to_units("t").unwrap(), Rational::integer(861_000));
    assert_eq!(sand.to_units("yd3").unwrap_err().code, RefusalCode::DimensionMismatch);
    assert_eq!(sand.to_units("ton").unwrap_err().code, RefusalCode::TonBasisUnstated);
}

#[test]
fn every_whole_number_of_quanta_survives() {
    // The numbers of FX-WIRE-INT-01, which a JSON number would round.
    for q in [9_007_199_254_740_993, i128::from(u64::MAX) + 1, i128::MIN, i128::MAX, -1, 0] {
        let found = same(&with(SAND_BYTES, "589670081000", &q.to_string()));
        assert_eq!(found.quanta(), q);
    }
}

#[test]
fn every_word_goes_both_ways() {
    for material in ["Clinker", "Cement", "Concrete", "Aggregate", "Water", "Fuel"] {
        same(&with(SAND_BYTES, "Aggregate", material));
        same(&with(VOLUME, "Concrete", material));
    }
    for moisture in ["OvenDry", "Ssd", "AsBatched"] {
        same(&with(SAND_BYTES, "Ssd", moisture));
    }
    for place in ["Element", "Load", "Plant", "Facility", "District", "State", "Nation"] {
        same(&with(SAND_BYTES, "\"Load\"", &format!("{place:?}")));
    }
    for time in ["Instant", "Interval", "Period"] {
        same(&with(SAND_BYTES, "Instant", time));
    }
    same(&with(VOLUME, "Reported", "FromMass"));
    for heating in ["Higher", "Lower", "NotApplicable"] {
        same(&with(ENERGY, "NotApplicable", heating));
    }
    for origin in [
        r#"{"kind":"Process","source":"RawOrganic"}"#,
        r#"{"kind":"BiogenicFuel"}"#,
        r#"{"kind":"PurchasedElectricity"}"#,
    ] {
        same(&with(KILN_BYTES, r#"{"kind":"FossilFuel"}"#, origin));
    }
    for boundary in [r#"{"kind":"ProductA1A3","pcr":"a rule for cements, 2021"}"#, r#"{"kind":"PhysicalStack"}"#] {
        same(&with(KILN_BYTES, r#"{"kind":"FacilityGhgrp","edition":"2024"}"#, boundary));
    }
    for denominator in ["PerTonneClinker", "PerTonneCement", "PerCubicYard", "PerCubicMetre"] {
        same(&with(KILN_BYTES, "FacilityYear", denominator));
    }
    for method in ["EqH3", "Inventory"] {
        same(&with(KILN_BYTES, "Cems", method));
    }
}

#[test]
fn a_number_that_is_not_a_canonical_string_is_refused() {
    let code = |source: &str| refused(source).0;
    for wrong in ["589670081000", "\"+1\"", "\"1e3\"", "\" 1\"", "\"-0\"", "\"007\"", "\"1.0\"", "\"\"", "null"] {
        let source = with(SAND_BYTES, "\"589670081000\"", wrong);
        assert_eq!(code(&source), Some(RefusalCode::NonCanonicalExactInteger), "{wrong}");
    }
    let over = with(SAND_BYTES, "589670081000", "170141183460469231731687303715884105728");
    assert_eq!(code(&over), Some(RefusalCode::QuantityOverflow));
    let twice = with(SAND_BYTES, "{\"q\":", "{\"q\":\"1\",\"q\":");
    assert_eq!(code(&twice), Some(RefusalCode::NonCanonicalExactInteger));
    let deep = with(SAND_BYTES, "{\"spatial\":", "{\"spatial\":\"Load\",\"spatial\":");
    assert_eq!(code(&deep), Some(RefusalCode::NonCanonicalExactInteger));
    let share = with(KILN_BYTES, r#"{"numerator":"3","denominator":"5"}"#, r#"{"numerator":"6","denominator":"10"}"#);
    assert_eq!(code(&share), Some(RefusalCode::NonCanonicalExactInteger));
}

#[test]
fn another_unit_is_not_converted_on_the_way_in() {
    for (source, unit) in [(SAND_BYTES, "ug"), (VOLUME, "1e-12m3"), (ENERGY, "1e-8J")] {
        for wrong in ["lb", "kg", "UG", "yd3", "kWh"] {
            let (code, exit, detail) =
                refused(&with(source, &format!("\"unit\":\"{unit}\""), &format!("\"unit\":\"{wrong}\"")));
            assert_eq!((code, exit), (Some(RefusalCode::SilentConversion), 3), "{wrong}");
            assert!(detail.contains(unit), "{detail}");
        }
    }
}

#[test]
fn an_incomplete_basis_and_an_unknown_word_are_refused() {
    let support = r#","support":{"spatial":"Load","temporal":"Instant"}"#;
    for (source, old, new, says) in [
        (SAND_BYTES, r#""material":"Aggregate","#, "", "material"),
        (SAND_BYTES, support, "", "support"),
        (SAND_BYTES, r#","co2":null"#, "", "co2"),
        (SAND_BYTES, r#","temporal":"Instant""#, "", "temporal"),
        (SAND_BYTES, "Aggregate", "aggregate", "Aggregate"),
        (SAND_BYTES, "Ssd", "Wet", "OvenDry"),
        (SAND_BYTES, r#""dim":"mass""#, r#""dim":"Mass""#, "mass, volume or energy"),
        (SAND_BYTES, r#""co2":null"#, r#""co2":null,"ton":"short""#, "ton"),
        (VOLUME, r#""origin":"Reported","#, "", "origin"),
        (ENERGY, r#""heating_value":"NotApplicable","#, "", "heating_value"),
        (KILN_BYTES, r#""method":"Cems""#, r#""method":"Guess""#, "Cems"),
        (KILN_BYTES, "FacilityGhgrp", "Fence", "Fence"),
        (KILN_BYTES, "OvenDry", "AsBatched", "OvenDry"),
        (KILN_BYTES, r#"{"kind":"FossilFuel"}"#, r#"{"kind":"FossilFuel","source":"RawOrganic"}"#, "source"),
    ] {
        let (code, exit, detail) = refused(&with(source, old, new));
        assert_eq!((code, exit), (None, 8), "{detail}");
        assert!(detail.contains(says), "{says}: {detail}");
    }
    assert_eq!(refused("[1").1, 8);
    assert_eq!(refused("\"1\"").1, 8);
}

#[test]
fn carbon_dioxide_says_where_it_comes_from_and_nothing_else_does() {
    let mixed = r#"{"kind":"Mixed","shares":[{"origin":{"kind":"FossilFuel"},"share":{"numerator":"1","denominator":"2"}},{"origin":{"kind":"BiogenicFuel"},"share":{"numerator":"1","denominator":"2"}}]}"#;
    for source in [
        // No basis of its own, one for something else, an origin that cannot be named, a mix inside a mix, shares that
        // make less than the whole, and a mix of one.
        with(SAND_BYTES, "Aggregate", "Co2"),
        with(KILN_BYTES, "\"material\":\"Co2\"", "\"material\":\"Fuel\""),
        with(KILN_BYTES, r#"{"kind":"FossilFuel"}"#, r#"{"kind":"Unknown"}"#),
        with(KILN_BYTES, r#"{"kind":"FossilFuel"}"#, mixed),
        with(KILN_BYTES, r#"{"numerator":"2","denominator":"5"}"#, r#"{"numerator":"1","denominator":"5"}"#),
        with(KILN_BYTES, r#"{"numerator":"2","denominator":"5"}"#, r#"{"numerator":"-2","denominator":"5"}"#),
        with(KILN_BYTES, r#",{"origin":{"kind":"FossilFuel"},"share":{"numerator":"2","denominator":"5"}}"#, ""),
    ] {
        let (code, exit, detail) = refused(&source);
        assert_eq!((code, exit), (Some(RefusalCode::BasisMismatch), 3), "{detail}");
    }
}

#[test]
fn the_receipt_of_a_rounding_holds_what_was_left_over() {
    let AnyQuantity::Mass(sand) = AnyQuantity::decode(SAND).unwrap() else { panic!("a mass") };
    let absorbed = MoistureFraction { value: Rational::new(12, 1_000).unwrap(), basis: FractionBasis::DryBasis };
    let (dry, event) = bridge::to_oven_dry(&sand, absorbed, Resolution { quantum: 1 }).unwrap();
    // 589,670,081,000 / 1.012 = 13,401,592,750,000 / 23.
    assert_eq!(dry.quanta(), 582_677_945_652);
    let expected = r#"{"resolution":"1","rule":"HalfEven","input":{"numerator":"13401592750000","denominator":"23"},"output":"582677945652","residual":{"numerator":"4","denominator":"23"},"cause":"the oven-dry mass"}"#;
    let written = receipt(&event, "the oven-dry mass");
    assert_eq!(written.encode(), expected);
    assert_eq!(Json::parse(expected).unwrap(), written);
}
