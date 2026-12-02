//! Exact clinker assay, carbonate reaction and capture fixtures for plan §14.9.

use fconc_core::kiln::{CarbonateFeed, ClinkerChemistry, OxidePartition};
use fconc_core::refusal::RefusalCode;
use fconc_core::units::Rational;

fn d(s: &str) -> Rational {
    Rational::parse_decimal(s).unwrap()
}

fn part(total: &str, residual: &str, noncarbonate: &str) -> OxidePartition {
    OxidePartition::new(d(total), d(residual), d(noncarbonate)).unwrap()
}

fn clinker(cao: OxidePartition, mgo: OxidePartition) -> ClinkerChemistry {
    ClinkerChemistry::new(cao, mgo).unwrap()
}

fn within(value: Rational, lo: &str, hi: &str) {
    assert!(value >= d(lo) && value <= d(hi), "expected {value} between {lo} and {hi}");
}

#[test]
fn h3_example_and_molar_route_have_different_coefficients() {
    let clinker = clinker(part("65.5", "0.2", "0.3"), part("1.5", "0", "0"));
    let factor = clinker.h3_factor().unwrap();
    assert_eq!(factor.cao_term, d("0.51025"));
    assert_eq!(factor.mgo_term, d("0.01638"));
    assert_eq!(factor.total, d("0.52663"));
    within(clinker.carbonate_model().unwrap().gross_co2, "0.5264984", "0.5264985");
}

#[test]
fn kat_kiln_03_noncalcined_magnesia_and_residual_calcite() {
    let cao = part("64.09", "0", "0");
    let mgo = part("4.81", "0", "0");
    let base = clinker(cao, mgo);
    let nc_mgo = clinker(cao, part("4.81", "0.2", "0.8"));
    assert_eq!(base.h3_factor().unwrap().total, d("0.5556317"));
    assert_eq!(nc_mgo.h3_factor().unwrap().total, d("0.5447117"));
    let molar = base.carbonate_model().unwrap();
    let delta = molar.gross_co2.checked_sub(nc_mgo.carbonate_model().unwrap().gross_co2).unwrap();
    within(delta, "0.0109192", "0.0109193");

    let unreacted = clinker(part("64.09", "0.3", "0"), mgo);
    let fixed = base.h3_factor().unwrap().total.checked_sub(unreacted.h3_factor().unwrap().total).unwrap();
    assert_eq!(fixed, d("0.002355"));
    let delta = molar.calcite_co2.checked_sub(unreacted.carbonate_model().unwrap().calcite_co2).unwrap();
    within(delta, "0.0023543", "0.0023544");
}

#[test]
fn kat_kiln_04_source_changes_reference_heat_and_co2_at_fixed_assay() {
    let mgo = part("4.81", "0", "0");
    let a = clinker(part("64.09", "0", "0"), mgo);
    let b = clinker(part("64.09", "0", "6.409"), mgo);
    assert_eq!(a.h3_factor().unwrap().cao_term, d("0.5031065"));
    assert_eq!(b.h3_factor().unwrap().cao_term, d("0.45279585"));
    let a = a.carbonate_model().unwrap();
    let b = b.carbonate_model().unwrap();
    within(a.calcite_co2, "0.5029778", "0.5029779");
    within(b.calcite_co2, "0.4526800", "0.4526801");
    within(a.calcite_heat_gj_per_t, "2.0380033", "2.0380034");
    within(b.calcite_heat_gj_per_t, "1.8342030", "1.8342031");
    within(a.magnesite_co2, "0.0525217", "0.0525218");
    within(a.magnesite_heat_gj_per_t, "0.1200471", "0.1200472");
    assert_eq!(a.magnesite_heat_gj_per_t, b.magnesite_heat_gj_per_t);
    let kat_18 = clinker(part("64.09", "0", "0.50"), mgo).carbonate_model().unwrap();
    within(kat_18.calcite_heat_gj_per_t, "2.02210", "2.02211");
}

#[test]
fn fx_kiln_calc_01_exact_thousand_kg_and_capture_01() {
    let feed = CarbonateFeed::new(d("1000"), d("0")).unwrap();
    let uncaptured = feed.calcine_and_capture(d("1"), d("0"), d("0")).unwrap();
    let captured = feed.calcine_and_capture(d("1"), d("0"), d("0.8")).unwrap();
    assert_eq!(uncaptured.gross_co2_kg, Rational::new(440_095_000, 1_000_869).unwrap());
    assert_eq!(uncaptured.cao_kg, Rational::new(560_774_000, 1_000_869).unwrap());
    assert_eq!(uncaptured.cao_kg.checked_add(uncaptured.gross_co2_kg).unwrap(), d("1000"));
    within(uncaptured.stack_carbon_kg, "120.00271", "120.00272");
    assert_eq!(captured.gross_co2_kg, uncaptured.gross_co2_kg);
    assert_eq!(captured.stack_co2_kg.checked_add(captured.stored_co2_kg).unwrap(), uncaptured.stack_co2_kg);
    assert_eq!(captured.stored_co2_kg, uncaptured.stack_co2_kg.checked_mul(d("0.8")).unwrap());
    assert_eq!(captured.stack_carbon_kg.checked_add(captured.stored_carbon_kg).unwrap(), uncaptured.stack_carbon_kg);
    assert_eq!(captured.residual_carbon_kg, d("0"));
}

#[test]
fn partial_extents_close_ca_mg_c_and_o_in_all_streams() {
    // 2 kmol calcite and 4 kmol magnesite. Decompose 1 kmol of each,
    // then capture one quarter of the combined CO₂.
    let feed = CarbonateFeed::new(d("200.1738"), d("337.2556")).unwrap();
    let products = feed.calcine_and_capture(d("0.5"), d("0.25"), d("0.25")).unwrap();
    assert_eq!(products.unreacted_calcite_kg, d("100.0869"));
    assert_eq!(products.unreacted_magnesite_kg, d("252.9417"));
    assert_eq!(products.cao_kg, d("56.0774"));
    assert_eq!(products.mgo_kg, d("40.3044"));
    assert_eq!(products.gross_co2_kg, d("88.019"));
    assert_eq!(products.stack_co2_kg, d("66.01425"));
    assert_eq!(products.stored_co2_kg, d("22.00475"));
    assert_eq!(products.residual_carbon_kg, d("48.0428"));
    assert_eq!(products.stored_carbon_kg, d("6.00535"));
    assert_eq!(products.stack_carbon_kg, d("18.01605"));
    let residual_ca = products.unreacted_calcite_kg.checked_div(d("100.0869")).unwrap();
    let residual_mg = products.unreacted_magnesite_kg.checked_div(d("84.3139")).unwrap();
    let ca_oxide = products.cao_kg.checked_div(d("56.0774")).unwrap();
    let mg_oxide = products.mgo_kg.checked_div(d("40.3044")).unwrap();
    assert_eq!(residual_ca.checked_add(ca_oxide).unwrap(), d("2"));
    assert_eq!(residual_mg.checked_add(mg_oxide).unwrap(), d("4"));
    let gas = products.stack_co2_kg.checked_add(products.stored_co2_kg).unwrap().checked_div(d("44.0095")).unwrap();
    let solid = residual_ca.checked_add(residual_mg).unwrap();
    assert_eq!(solid.checked_add(gas).unwrap(), d("6")); // carbon, kmol
    let solid_o = solid.checked_mul(d("3")).unwrap().checked_add(ca_oxide.checked_add(mg_oxide).unwrap()).unwrap();
    assert_eq!(solid_o.checked_add(gas.checked_mul(d("2")).unwrap()).unwrap(), d("18")); // oxygen, kmol
}

#[test]
fn zero_extents_and_full_capture_have_no_phantom_flux() {
    let feed = CarbonateFeed::new(d("20"), d("40")).unwrap();
    let cold = feed.calcine_and_capture(d("0"), d("0"), d("1")).unwrap();
    assert_eq!((cold.unreacted_calcite_kg, cold.unreacted_magnesite_kg), (d("20"), d("40")));
    assert_eq!((cold.cao_kg, cold.mgo_kg, cold.gross_co2_kg), (d("0"), d("0"), d("0")));
    assert_eq!(cold.stored_carbon_kg, d("0"));
    let full = feed.calcine_and_capture(d("1"), d("1"), d("1")).unwrap();
    assert_eq!(full.gross_co2_kg, full.stored_co2_kg);
    assert_eq!(full.stack_co2_kg, d("0"));
    assert_eq!(full.residual_carbon_kg, d("0"));
    let all_nc = clinker(part("0", "0", "0"), part("100", "0", "100"));
    assert_eq!(all_nc.h3_factor().unwrap().total, d("0"));
    assert_eq!(all_nc.carbonate_model().unwrap().gross_co2, d("0"));
}

#[test]
fn retained_carbonate_must_fit_the_dry_clinker_mass() {
    // Each residual here contributes 4.40095 mass-% of retained CO₂.
    // The remaining oxides and any noncarbonate inputs already reside in the total oxide assay.
    let cao = part("80", "5.60774", "10");
    let mgo = part("11.19810", "4.03044", "1");
    let exact = clinker(cao, mgo);
    assert_eq!(exact.h3_factor().unwrap().cao_term, d("64.39226").checked_mul(d("0.00785")).unwrap());
    assert_eq!(exact.h3_factor().unwrap().mgo_term, d("6.16766").checked_mul(d("0.01092")).unwrap());
    assert!(exact.carbonate_model().unwrap().gross_co2 > Rational::ZERO);
    for (ca, mg) in [
        (cao, part("11.19811", "4.03044", "1")),
        (part("95", "10", "0"), part("4", "0", "0")),
        (part("65", "0", "0"), part("30", "5", "0")),
    ] {
        assert_eq!(ClinkerChemistry::new(ca, mg).unwrap_err().code, RefusalCode::ProcessCo2Identity);
    }
}

#[test]
fn rejects_impossible_partitions_masses_extents_and_overflow() {
    for (total, residual, noncarbonate) in
        [("-1", "0", "0"), ("101", "0", "0"), ("80", "-2", "0"), ("9", "0", "-1"), ("2", "1", "2")]
    {
        assert_eq!(
            OxidePartition::new(d(total), d(residual), d(noncarbonate)).unwrap_err().code,
            RefusalCode::ProcessCo2Identity
        );
    }
    assert_eq!(
        ClinkerChemistry::new(part("99", "0", "0"), part("2", "0", "0")).unwrap_err().code,
        RefusalCode::ProcessCo2Identity
    );
    assert_eq!(CarbonateFeed::new(d("-0.01"), d("10")).unwrap_err().code, RefusalCode::ProcessCo2Identity);
    let feed = CarbonateFeed::new(d("0"), d("0")).unwrap();
    for (ca, mg, capture) in [("-1", "0", "0"), ("1", "1.1", "0"), ("1", "0", "2")] {
        assert_eq!(
            feed.calcine_and_capture(d(ca), d(mg), d(capture)).unwrap_err().code,
            RefusalCode::ProcessCo2Identity
        );
    }
    let huge = CarbonateFeed::new(Rational::integer(i128::MAX), d("0")).unwrap();
    assert_eq!(huge.calcine_and_capture(d("1"), d("0"), d("0")).unwrap_err().code.number(), 172);
}
