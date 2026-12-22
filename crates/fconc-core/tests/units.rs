//! Known answers for `fconc-core::{units, money, time}` (plan §8). Expected values were computed independently with
//! Python's exact `fractions.Fraction` and pinned here; the plan's rounded figures are checked at their printed
//! precision.

use fconc_core::money::{Currency, Money, PriceBasis, PricePerTon, PriceYear};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime, QuadStamp, Span};
use fconc_core::units::bridge::{self, UnitWeight};
use fconc_core::units::measure::{Cure, FractionBasis, MoistureFraction, Specimen, StrengthMeasurand};
use fconc_core::units::rational::{Rational, Resolution, mul_div, quantize_half_even};
use fconc_core::units::wire::{format_exact, parse_exact};
use fconc_core::units::{Mass, MassBasis, Material, MoistureState, Quantity, Spatial, Support, Temporal, UNITS, unit};

const PLANT: Support = Support { spatial: Spatial::Plant, temporal: Temporal::Period };
const UG: Resolution = Resolution { quantum: 1 };

fn r(n: i128, d: i128) -> Rational {
    Rational::new(n, d).expect("a valid rational")
}

fn mass(q: i128, material: Material, moisture: MoistureState) -> Quantity<Mass> {
    Quantity::from_quanta(q, MassBasis::new(material, moisture, PLANT).expect("a non-CO2 basis"))
}

fn dry(n: i128, d: i128) -> MoistureFraction {
    MoistureFraction { value: r(n, d), basis: FractionBasis::DryBasis }
}

/// `x` rounded half-even to a whole number, for comparing with the plan's printed figures.
fn printed(x: Rational) -> i128 {
    quantize_half_even(x, UG).expect("fits").output
}

#[test]
fn unit_table_is_exact() {
    let q = |id: &str| UNITS.iter().find(|u| u.id == id).expect("registered").quanta;
    assert_eq!(q("lb"), 453_592_370);
    assert_eq!(q("st"), 2_000 * q("lb"));
    assert_eq!(q("yd3"), 27 * q("ft3"));
    assert_eq!(q("ft3"), 1_728 * 16_387_064, "1 in³ = 16.387064 cm³ = 16,387,064 quanta");
    // IT Btu = 4.1868 J/(g·K) × 453.59237 g × 5/9 K = 1,055.05585262 J.
    assert_eq!(Rational::new(q("Btu"), q("J")).expect("ok"), r(41_868 * 45_359_237 * 5, 9 * 10_000 * 100_000));
    assert_eq!(q("mmBtu"), 1_000_000 * q("Btu"));
    assert_eq!(q("kWh"), 3_600_000 * q("J"));
    assert_eq!(unit("ton", "mass").expect_err("unstated").code, RefusalCode::TonBasisUnstated);
    assert_eq!(unit("kg", "volume").expect_err("wrong dimension").code, RefusalCode::DimensionMismatch);
    assert_eq!(unit("lbs", "mass").expect_err("unregistered").code, RefusalCode::SilentConversion);
}

#[test]
fn ka_con_23_volume_is_mass_over_unit_weight() {
    // 39,500 lb at 144 pcf is 10.16 yd³ (§8.4; R2:655).
    let m = Quantity::<Mass>::from_units(39_500, "lb", MassBasis::new(Material::Concrete, MoistureState::AsBatched, PLANT).expect("ok"))
        .expect("fits");
    let (v, ev) = bridge::volume_from_mass(&m, UnitWeight::lb_per_ft3(Rational::integer(144)).expect("ok"), None).expect("on the lattice");
    assert!(ev.is_none(), "39,500/144 ft³ is a whole number of quanta");
    assert_eq!(v.quanta(), 7_767_468_336_000);
    let yd3 = v.to_units("yd3").expect("ok");
    assert_eq!(printed(yd3.checked_mul(Rational::integer(100)).expect("ok")), 1_016);
}

#[test]
fn ka_con_24_ssd_sand_to_oven_dry_and_free_water() {
    // 1,300 lb SSD sand at a = 1.2% and m = 6% is 1,284.58 lb oven-dry with 61.66 lb free water (§8.5).
    let ssd = mass(1_300 * 453_592_370, Material::Aggregate, MoistureState::Ssd);
    let (d, ev) = bridge::to_oven_dry(&ssd, dry(12, 1_000), UG).expect("bridge");
    assert_eq!(d.basis().moisture, MoistureState::OvenDry);
    assert_eq!(d.quanta(), 582_677_945_652);
    assert_eq!(ev.input, r(13_401_592_750_000, 23));
    assert_eq!(ev.residual, r(4, 23));
    let lb = |q: i128| r(q * 100, 453_592_370);
    assert_eq!(printed(lb(d.quanta())), 128_458);
    let (w, _) = bridge::surface_water(&d, dry(60, 1_000), dry(12, 1_000), UG).expect("bridge");
    assert_eq!(w.basis().material, Material::Water);
    assert_eq!(w.quanta(), 27_968_541_391);
    assert_eq!(printed(lb(w.quanta())), 6_166);
}

#[test]
fn fx_qty_moist_01_wet_tonne_to_dry_and_back() {
    let wet = mass(1_000_000_000_000, Material::Aggregate, MoistureState::AsBatched);
    let (d, ev) = bridge::to_oven_dry(&wet, dry(6, 100), UG).expect("bridge");
    assert_eq!(ev.input, r(50_000_000_000_000, 53));
    assert_eq!((d.quanta(), ev.residual), (943_396_226_415, r(5, 53)));
    let (back, ev2) = bridge::from_oven_dry(&d, MoistureState::AsBatched, dry(6, 100), UG).expect("bridge");
    assert_eq!(ev2.input, r(9_999_999_999_999, 10));
    assert_eq!((back.quanta(), ev2.residual), (1_000_000_000_000, r(-1, 10)));
    assert_eq!(back, wet);
}

#[test]
fn wet_basis_fraction_converts_exactly() {
    let w = MoistureFraction { value: r(5, 100), basis: FractionBasis::WetBasis };
    let d = bridge::moisture_fraction(w, FractionBasis::DryBasis).expect("in domain");
    assert_eq!(d.value, r(1, 19), "5% wet basis is 5.263% dry basis");
    assert_eq!(bridge::moisture_fraction(d, FractionBasis::WetBasis).expect("in domain"), w);
}

#[test]
fn fx_qty_price_01_overflowing_naive_product_is_exact() {
    // 10⁸ t × $150/t × CAD/USD 1.362345678912 = 20,435,185,183,680,000 quanta; the naive product of the three
    // integers is 2.04 × 10⁴⁰ > i128::MAX.
    let usd = Money::from_major(Rational::integer(150), Currency::Usd, PriceYear::Nominal { year: 2024 }, PriceBasis::MillNet).expect("ok");
    let price = PricePerTon { price: usd, ton: fconc_core::units::measure::TonBasis::Metric };
    let m = mass(100_000_000_000_000_000_000, Material::Cement, MoistureState::OvenDry);
    let (cost, ev) = price.cost(&m, None).expect("exact");
    assert!(ev.is_none());
    assert_eq!(cost.quanta(), 15_000_000_000_000_000);
    let (cad, ev) = cost.convert(Currency::Cad, r(1_362_345_678_912, 1_000_000_000_000), None).expect("exact");
    assert!(ev.is_none());
    assert_eq!((cad.quanta(), cad.currency), (20_435_185_183_680_000, Currency::Cad));
    let big = 10_i128.pow(30);
    assert_eq!(mul_div(big, 10_i128.pow(20), 10_i128.pow(25)).expect("fits"), Rational::integer(10_i128.pow(25)));
    assert_eq!(mul_div(big, 10_i128.pow(20), 7).expect_err("does not fit").code, RefusalCode::QuantityOverflow);
}

#[test]
fn fx_qty_neg_01_half_even_is_sign_symmetric() {
    for (x, want) in [((5, 2), 2), ((-5, 2), -2), ((3, 2), 2), ((-3, 2), -2), ((7, 2), 4), ((1, 3), 0), ((2, 3), 1)] {
        let ev = quantize_half_even(r(x.0, x.1), UG).expect("fits");
        assert_eq!(ev.output, want, "{x:?}");
        assert_eq!(Rational::integer(ev.output).checked_add(ev.residual).expect("ok"), ev.input, "input = output + residual");
    }
    let up = quantize_half_even(r(5, 2), UG).expect("fits");
    let down = quantize_half_even(r(-5, 2), UG).expect("fits");
    assert_eq!(up.residual.checked_add(down.residual).expect("ok"), Rational::ZERO, "a reversal nets to zero");
    let coarse = quantize_half_even(r(25, 1), Resolution { quantum: 10 }).expect("fits");
    assert_eq!(coarse.output, 20, "25 at a 10-quantum resolution is a half, rounded to the even step");
}

#[test]
fn off_lattice_needs_a_receipt() {
    let b = MassBasis::new(Material::Cement, MoistureState::OvenDry, PLANT).expect("ok");
    let third = Quantity::<Mass>::from_rational(r(1, 3), "ug", b.clone(), None).expect_err("no resolution");
    assert_eq!(third.code, RefusalCode::QuantizationUnreceipted);
    let (q, ev) = Quantity::<Mass>::from_rational(r(1, 3), "ug", b.clone(), Some(UG)).expect("receipted");
    assert_eq!((q.quanta(), ev.expect("an event").residual), (0, r(1, 3)));
    let (q, ev) = Quantity::<Mass>::from_rational(r(3, 2), "kg", b, None).expect("on the lattice");
    assert_eq!((q.quanta(), ev), (1_500_000_000, None));
}

#[test]
fn overflow_refuses_and_never_wraps() {
    let a = mass(i128::MAX, Material::Cement, MoistureState::OvenDry);
    assert_eq!(a.checked_add(&mass(1, Material::Cement, MoistureState::OvenDry)).expect_err("overflow").code, RefusalCode::QuantityOverflow);
    assert_eq!(a.checked_mul_int(2).expect_err("overflow").code, RefusalCode::QuantityOverflow);
    assert_eq!(Rational::new(1, 0).expect_err("zero").code, RefusalCode::QuantityOverflow);
    assert_eq!(Rational::new(i128::MIN, -1).expect_err("unnegatable").code, RefusalCode::QuantityOverflow);
    assert_eq!(ConcreteTime(i64::MAX).checked_add(Span(1)).expect_err("overflow").code, RefusalCode::TimeOverflow);
    assert_eq!(ConcreteTime(i64::MIN).since(ConcreteTime(1)).expect_err("overflow").code, RefusalCode::TimeOverflow);
    assert_eq!(Span::from_days(i64::MAX / 86_400_000_000 + 1).expect_err("overflow").code, RefusalCode::TimeOverflow);
}

#[test]
fn fx_wire_int_01_canonical_strings_round_trip() {
    for q in [(1_i128 << 53) + 1, i128::from(u64::MAX) + 1, i128::MIN, i128::MAX, -1, 0] {
        let s = format_exact(q);
        assert_eq!(parse_exact(&s).expect("canonical"), q, "{s}");
    }
    for bad in ["-0", "007", "+1", "1e3", " 1", "1 ", "", "-", "1.0", "--1", "0x10"] {
        assert_eq!(parse_exact(bad).expect_err(bad).code, RefusalCode::NonCanonicalExactInteger, "{bad:?}");
    }
    assert_eq!(parse_exact("170141183460469231731687303715884105728").expect_err("i128::MAX + 1").code, RefusalCode::QuantityOverflow);
}

/// G-MEAS-1 (plan §7.7, §44.15 item 4) in both directions: a contract result settles only a contract claim, a
/// measurement of the element only a claim about the element, and a mix design neither.
#[test]
fn a_strength_result_settles_only_a_claim_of_its_own_family() {
    let cylinder =
        StrengthMeasurand::AcceptanceTest { specimen: Specimen::Cyl6x12, cure: Cure::StandardCured, age_days: 28 };
    let cube = StrengthMeasurand::MortarCube { age_days: 28 };
    let crossing = |r: Result<(), fconc_core::units::UnitError>| r.map_err(|e| e.code);
    for (measurand, contract, world) in [
        (cylinder, true, false),
        (cube, true, false),
        (StrengthMeasurand::Core, false, true),
        (StrengthMeasurand::MaturityEstimate, false, true),
        (StrengthMeasurand::MixDesign, false, false),
    ] {
        let want = |ok: bool| if ok { Ok(()) } else { Err(RefusalCode::MeasurandFamilyCrossing) };
        assert_eq!(crossing(measurand.resolve_contract()), want(contract), "{measurand:?} for a contract claim");
        assert_eq!(crossing(measurand.resolve_world()), want(world), "{measurand:?} for a world claim");
    }
}

#[test]
fn as_of_admits_only_what_was_available_and_recorded() {
    let t = |s: i64| ConcreteTime::EPOCH.checked_add(Span::from_secs(s).expect("ok")).expect("ok");
    let stamp = QuadStamp::new(t(0), t(100), t(150), t(200), t(300)).expect("ordered");
    assert!(stamp.admits(t(200), t(300)));
    assert!(!stamp.admits(t(199), t(300)), "not yet available at the decision time");
    assert!(!stamp.admits(t(500), t(299)), "a backfill recorded after the anchor never improves the earlier view");
    assert_eq!(QuadStamp::new(t(100), t(0), t(0), t(0), t(0)).expect_err("reversed").code, RefusalCode::TimeOverflow);
    assert_eq!(t(300).since(t(100)).expect("ok"), Span::from_secs(200).expect("ok"));
}
